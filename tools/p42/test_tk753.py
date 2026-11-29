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
