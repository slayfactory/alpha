"""TK-780: разбор zip aggTrades в tk753_book.py — запись Java (`1.0989775E7`) у количества и цены, плохая строка пропускается и считается."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk753_book as B  # noqa: E402


def test_dec8_plain_and_java_exponent():
    assert B.dec8('26726.0') == 2_672_600_000_000
    assert B.dec8('0.002601') == 260_100
    assert B.dec8('1.0989775E7') == 1_098_977_500_000_000      # строка из PUMPUSDT-aggTrades-2026-11-23.zip, уронившая fx300rk-jw33-0221
    assert B.dec8('9.16E-4') == 91_600                           # как tick_tests.rs::csv_parse_java_exponent_prices
    assert B.dec8('1.2345E+2') == 12_345_000_000
    assert B.dec8('0.123456789') == 12_345_678                  # хвост за 8 знаками отбрасывается, как прежде
    assert B.dec8('abc') is None and B.dec8('9.16E') is None and B.dec8('-1') is None


def test_parse_agg_csv_skips_bad_and_sorts():
    d0 = 1_795_392_000_000
    text = ('agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker\n'
            '2,0.002601,1.0989775E7,3,4,%d,true\n'
            '1,0.0026,26726.0,1,1,%d,false\n'
            '3,xx,5,5,5,%d,true\n' % (d0 + 8558, d0 + 4, d0 + 9000))
    offs, pxs, qs, bms, bad = B.parse_agg_csv(text, d0)
    assert offs == [4, 8558] and pxs == [260_000, 260_100] and qs == [2_672_600_000_000, 1_098_977_500_000_000] and bms == [0, 1]
    assert bad == ['3,xx,5,5,5,%d,true' % (d0 + 9000)]


def test_need_rebuilds_window_that_ends_before_exit(tmp_path=None):
    import json
    import tempfile
    d = tmp_path or tempfile.mkdtemp()
    f = os.path.join(str(d), 'RAYSOLUSDT-1.json')
    json.dump({'v': 2, 'sym': 'RAYSOLUSDT', 'id': 9, 'entry_ms': 1, 'signal_ms': 0, 'exit_ms': 50, 'lo': 0, 'hi': 100, 'tr': {'t': [0] * 500}}, open(f, 'w'), separators=(',', ':'))
    t = {'sym': 'RAYSOLUSDT', 'entry_ms': 1, 'lo': 10, 'hi': 300}
    assert B.need(t, f, False) == dict(t, lo=0, hi=300)       # окно другого прогона короче — объединение
    assert B.need(dict(t, hi=90), f, False) is None            # покрыто — не трогаем
    assert B.need(dict(t, hi=90), f, True) == dict(t, hi=90)   # --force
    assert B.need(t, f + '.none', False) == t                  # файла нет


# ── TK-862: days outside the store (forward-window trees, live collector)
def test_find_zip_searches_forward_window_trees_and_archive_has():
    import tempfile
    root = tempfile.mkdtemp()
    tree = os.path.join(root, 'w-2026-12-03', 'n2', 'tree', 'aggtrades', 'BILLUSDT'); os.makedirs(tree)
    z = os.path.join(tree, 'BILLUSDT-aggTrades-2026-12-03.zip'); open(z, 'wb').write(b'x')
    old = (B.ZIP_ROOTS, B.STORE)
    try:
        B.ZIP_ROOTS = (os.path.join(root, 'nope', '*', 'aggtrades'), os.path.join(root, 'w-*', 'n2', 'tree', 'aggtrades')); B.STORE = os.path.join(root, 'store')
        assert B.find_zip('BILLUSDT', '2026-12-03') == z and B.find_zip('BILLUSDT', '2026-12-04') is None
        assert B.archive_has('BILLUSDT', '2026-12-03') and not B.archive_has('BILLUSDT', '2026-12-04')
    finally:
        B.ZIP_ROOTS, B.STORE = old


def test_need_live_file_rebuilt_once_complete_and_when_archived():
    import json
    import tempfile
    import time
    d = tempfile.mkdtemp(); now = int(time.time() * 1000)
    f = os.path.join(d, 'AGTUSDT-1.json')
    json.dump({'v': 2, 'live': 1, 'sym': 'AGTUSDT', 'id': 1, 'entry_ms': 1, 'signal_ms': 0, 'exit_ms': 5, 'lo': now - 3_600_000, 'hi': now - 120_000, 'tr': {'t': [0] * 500}}, open(f, 'w'), separators=(',', ':'))
    t = {'sym': 'AGTUSDT', 'entry_ms': 1, 'lo': now - 3_600_000, 'hi': now + 600_000}      # the window is still running: the capped file stays
    assert B.need(t, f, False) is None
    done = dict(t, hi=now - 90_000)      # complete, the file ends earlier (capped) → rebuilt once; the day is not archived (no store / zip)
    assert B.need(done, f, False) == dict(done, lo=now - 3_600_000, hi=now - 90_000)
    old = B.archive_has
    try:
        B.archive_has = lambda s, d: True      # the day reached the archive → the live-collector file is replaced by the exact one
        assert B.need(dict(t, hi=now - 200_000), f, False) == dict(t, hi=now - 200_000)
    finally:
        B.archive_has = old


def test_collector_trades_reader_ids_dedupe_backfill():
    import shutil
    import subprocess
    import tempfile
    if not shutil.which('zstd') or not shutil.which('awk'): return      # srv has both
    d = tempfile.mkdtemp(); day = os.path.join(d, '2026-12-04'); os.makedirs(day)
    base = 1_796_342_400_000_000_000      # ns, 2026-12-04 00:00:00 UTC
    # t <dns> <lag> <ET> <sym> <da> <p> <q> <lf> <f> <m> ; first record of the symbol: da = absolute id, then da = a − (a_prev + 1)
    rows = ['t\t%d\t100\t20\tAGTUSDT\t500\t0.0276\t10.5\t0\t7\t1\t\t' % base,
            't\t1000000\t100\t20\tAGTUSDT\t0\t0.0277\t2\t0\t8\t0\t\t',          # a = 501, +1 ms
            't\t1000000\t100\t20\tXRPUSDT\t900\t2.1\t5\t0\t1\t0\t\t',          # not asked
            't\t1000000\t100\t20\tAGTUSDT\t1\t0.0278\t3\t0\t9\t1\t\t']          # a = 503 (502 missing: lost by the WS)
    p = os.path.join(day, 'trade00-1.tsv.zst')
    subprocess.run(['zstd', '-q', '-o', p], input='\n'.join(rows).encode() + b'\n', check=True)
    bf = os.path.join(day, 'backfill-binance-1.tsv.zst')      # REST: the lost id 502 and a repeat of 501 (a duplicate of the WS record)
    rt = ['rh\t0', 'rt\t1\tAGTUSDT\t502\t%d\t0.02775\t1.5\t8\t8\t0\t502\t502' % (base // 1_000_000 + 2 - 120), 'rt\t1\tAGTUSDT\t501\t%d\t0.0277\t2\t8\t8\t0\t502\t502' % (base // 1_000_000 + 1 - 120)]
    subprocess.run(['zstd', '-q', '-o', bf], input='\n'.join(rt).encode() + b'\n', check=True)
    old = B.COLL; B.COLL = d; B.COLL_T.clear()
    try:
        B.collector_ticks([('AGTUSDT', '2026-12-04')])
        offs, pxs, qs, bms, qd, fl = B.COLL_T[('AGTUSDT', '2026-12-04')]
        assert qd == 8 and fl == 0 and len(offs) == 4                       # 500, 501, 502 (backfill only), 503; the repeat of 501 not doubled
        assert pxs == [2_760_000, 2_770_000, 2_775_000, 2_780_000] and bms == [1, 0, 0, 1]
        assert offs == [-120, -119, -118, -117]                              # exchange time = receive − lag − ET (WS), T itself (REST)
        assert ('XRPUSDT', '2026-12-04') not in B.COLL_T
    finally:
        B.COLL = old; B.COLL_T.clear()
