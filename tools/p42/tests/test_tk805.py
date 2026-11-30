"""TK-805: «Разбор» сделок 01.07–30.09 — класс минуса (TK-798 без F), вид выхода для фильтра, сборка review.json (сопоставление с описью страницы, текст у каждой сделки)."""
import os
import sys

import pytest

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(HERE, 'tk805'))
import tk805_review as R  # noqa: E402

MS_JUL = 1782871800010      # 01.07.2026 02:10 UTC
MS_AUG = 1785550200000      # 01.08.2026 02:10 UTC


def lot(gross, e_L=25, touch=None, lot_no=0):
    return dict(lot=lot_no, gross=gross, e_L=e_L, touch_s=touch, net=gross)


def fact(fid='wa-001', pnl=-1.0, kind='rt', takes=0, d1=False, lots=None, sym='AUSDT', ms=MS_JUL):
    return dict(id=fid, pnl=pnl, kind=kind, takes=takes, rule=dict(d1=d1), lots=lots or [lot(pnl)], sym=sym, entry_ms=ms, gross=pnl + 0.1, fees=0.1)


def test_cls_plus_and_zero_none():
    assert R.cls(fact(pnl=0.5)) is None
    assert R.cls(fact(pnl=0.0)) is None


def test_cls_stop_by_touch():
    assert R.cls(fact(kind='stop', lots=[lot(-3), lot(-2, lot_no=1)])) == 'S1'
    assert R.cls(fact(kind='stop', lots=[lot(-3, touch=12), lot(-2, lot_no=1)])) == 'S2'


def test_cls_order_d1_then_takes_then_returns():
    assert R.cls(fact(d1=True, takes=1)) == 'D1'
    assert R.cls(fact(takes=1)) == 'T'
    assert R.cls(fact(kind='trail')) == 'T'
    assert R.cls(fact(lots=[lot(0.1), lot(0.0, lot_no=1)])) == 'R1'
    assert R.cls(fact(lots=[lot(0.2), lot(-1.0, lot_no=1)])) == 'R2'
    assert R.cls(fact(lots=[lot(-1.0, e_L=10)])) == 'R3'
    assert R.cls(fact(lots=[lot(-1.0, e_L=20)])) == 'R4'


def test_exit_kind():
    assert R.exit_kind(fact(kind='stop', takes=1)) == 'stop'
    assert R.exit_kind(fact(kind='trail')) == 'trail'
    assert R.exit_kind(fact(kind='rt')) == 'rt'
    assert R.exit_kind(fact(kind='rt', takes=2)) == 'take'
    assert R.exit_kind(fact(kind='tx')) == 'other'


def idx_of(F):
    cols = ['i', 'per', 'sym', 'entry_ms', 'pnl']
    return dict(cols=cols, trades=[[1000 + k, 'Q3', f['sym'], f['entry_ms'], f['gross'] - f['fees']] for k, f in enumerate(F)])


def test_build_maps_trades_and_texts():
    F = [fact('wa-001', pnl=-1.0, sym='AUSDT', ms=MS_JUL), fact('wb-002', pnl=2.0, kind='rt', takes=1, sym='BUSDT', ms=MS_AUG)]
    r = R.build(F, idx_of(F), {'wa-001': ' текст А ', 'wb-002': 'текст Б'})
    assert set(r['trades']) == {'1000', '1001'}
    a, b = r['trades']['1000'], r['trades']['1001']
    assert (a['fid'], a['m'], a['xk'], a['cls'], a['t']) == ('wa-001', 7, 'rt', 'R4', 'текст А')
    assert (b['m'], b['xk'], b['cls']) == (8, 'take', None)
    assert 'F' not in r['cls'] and set(r['xk']) == {'stop', 'rt', 'trail', 'take', 'other'}


def test_build_rejects_missing_text_bps_and_mismatch():
    F = [fact('wa-001'), fact('wa-002', sym='BUSDT')]
    with pytest.raises(AssertionError, match='нет текста'):
        R.build(F, idx_of(F), {'wa-001': 'x', 'wa-002': '  '})
    with pytest.raises(AssertionError, match='bps'):
        R.build(F, idx_of(F), {'wa-001': 'x', 'wa-002': 'на 20 bps выше'})
    idx = idx_of(F)
    idx['trades'][1][4] += 0.5
    with pytest.raises(AssertionError, match='P&L'):
        R.build(F, idx, {'wa-001': 'x', 'wa-002': 'y'})
    with pytest.raises(AssertionError, match='нет сделки'):
        R.build(F + [fact('wa-003', sym='CUSDT')], idx_of(F), {'wa-001': 'x', 'wa-002': 'y', 'wa-003': 'z'})


def test_month_by_gmt4():
    F = [fact('wa-001', sym='AUSDT', ms=1785541260000)]      # 31.07.2026 23:41 UTC = 01.08 03:41 GMT+4
    assert R.build(F, idx_of(F), {'wa-001': 'x'})['trades']['1000']['m'] == 8
