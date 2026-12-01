"""TK-810: цена выхода сделки по исполнениям журнала заявок (fill_px.exit_px) — одна часть, две части, стоп; валовой P&L по исполнениям = движку."""
import os
import sys

import pytest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import fill_px as FP  # noqa: E402

STAKE_OLD = 500.0      # прежняя формула: вход × (1 − gross / 500 $)


def f(lot, role, px, size_u, event="fill"):
    return dict(lot=str(lot), role=role, event=event, px_e8=str(px), size_u=str(size_u))


def test_one_lot_take_then_rt():
    # вошла только первая часть (e2 снята), 1/16 части по тейку, остаток — возврат к уровню
    rows = [f(0, "e1", 100_000_000, 250_000_000), f(1, "e2", 99_000_000, 250_000_000, "cancel"),
            f(0, "take1", 99_000_000, 15_625_000), f(0, "rt", 99_500_000, 234_375_000), f(0, "stop", 104_000_000, 250_000_000, "cancel")]
    px, g, n = FP.exit_px(rows)
    assert n == 1
    assert px == pytest.approx((15_625_000 * 0.99 + 234_375_000 * 0.995) / 250_000_000)
    assert g == pytest.approx(15.625 * 0.01 + 234.375 * 0.005)
    old = 1.0 * (1 - g / STAKE_OLD)
    assert abs(old - 1.0) == pytest.approx(abs(px - 1.0) / 2)      # прежняя линия — на половине хода


def test_two_lots_real_allo():
    # ALLOUSDT № wa (q3-tk805): обе части вышли по rt 25105510; движок gross −0,319952
    rows = [f(0, "e1", 25119488, 250_000_000), f(1, "e2", 25059494, 250_000_000), f(0, "rt", 25105510, 250_000_000), f(1, "rt", 25105510, 250_000_000)]
    px, g, n = FP.exit_px(rows)
    assert n == 2 and px == pytest.approx(0.25105510)
    FP.check_gross(g, -0.319952, "ALLO")
    old = 0.25119488 * (1 - g / STAKE_OLD)
    assert abs(old - px) > 1e-5       # прежняя формула мерила ход второй части от цены первой


def test_stop_two_lots_and_gross_mismatch():
    rows = [f(0, "e1", 200_000_000, 250_000_000), f(1, "e2", 198_000_000, 250_000_000), f(0, "stop", 210_000_000, 250_000_000), f(1, "stop", 210_000_000, 250_000_000)]
    px, g, n = FP.exit_px(rows)
    assert n == 2 and px == pytest.approx(2.10)
    assert g == pytest.approx(250 * (1 - 210 / 200) + 250 * (1 - 210 / 198))
    with pytest.raises(AssertionError):
        FP.check_gross(g, g + 0.01, "x")


def test_unclosed_lot_fails():
    with pytest.raises(AssertionError):
        FP.exit_px([f(0, "e1", 100, 250_000_000), f(0, "take1", 99, 15_625_000)])


def test_breakeven_one_and_two_lots():
    fees = 0.3
    one = [f(0, "e1", 100_000_000, 250_000_000), f(1, "e2", 99_000_000, 250_000_000, "cancel")]
    assert FP.breakeven(one, fees) == pytest.approx(1.0 * (1 - fees / 250))          # одна часть: комиссии на 250 $, не на 500 $
    two = [f(0, "e1", 25119488, 250_000_000), f(1, "e2", 25059494, 250_000_000)]
    x = FP.breakeven(two, fees)
    assert 250 * (1 - x / 0.25119488) + 250 * (1 - x / 0.25059494) == pytest.approx(fees)


def test_jw_line_lot_el():
    # jw: лот 1 — лот линии `el` (вместо e1), вторая часть e2; обе вышли по возврату к уровню
    rows = [f(0, "el", 100_000_000, 250_000_000), f(1, "e2", 99_000_000, 250_000_000), f(0, "rt", 99_500_000, 250_000_000), f(1, "rt", 99_500_000, 250_000_000)]
    px, g, n = FP.exit_px(rows)
    assert n == 2 and px == pytest.approx(0.995)
    assert g == pytest.approx(250 * (1 - 99.5 / 100) + 250 * (1 - 99.5 / 99))
    assert FP.breakeven(rows, 0.3) == pytest.approx((500 - 0.3) / (250 / 1.0 + 250 / 0.99))


def test_gk_ladder_steps():
    # gk: e1 (лот 0) + ступени g2 (лот 3, исполнена) и g3 (лот 4, снята); размеры ступеней свои; выход — стоп обеих
    rows = [f(0, "e1", 100_000_000, 200_000_000), f(3, "g2", 101_000_000, 100_000_000), f(4, "g3", 102_000_000, 50_000_000, "cancel"),
            f(0, "stop", 104_000_000, 200_000_000), f(3, "stop", 104_000_000, 100_000_000)]
    assert FP.is_entry("g2") and FP.is_entry("g8") and FP.is_entry("el") and not FP.is_entry("take1") and not FP.is_entry("trail_limit")
    px, g, n = FP.exit_px(rows)
    assert n == 2 and px == pytest.approx(1.04)
    assert g == pytest.approx(200 * (1 - 104 / 100) + 100 * (1 - 104 / 101))
    x = FP.breakeven(rows, 0.2)
    assert 200 * (1 - x / 1.0) + 100 * (1 - x / 1.01) == pytest.approx(0.2)
