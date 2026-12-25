"""TK-1125: the page's best / worst move of a trade starts at its fill print and ends at the print of the way out."""
import pathlib
import sys

import pytest

np = pytest.importorskip("numpy")
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "p42" / "tk1125"))
from wick_trades_export import life_span  # noqa: E402

E8 = 100_000_000
# the tape of src/wickentry/book/stopnews_tests.rs: two prints of the fill's ms (1000) precede the fill
T = np.array([1000, 1000, 1000, 1001, 1005, 1005, 1010], np.int64)
P = np.array([x * E8 for x in (110, 100, 99, 102, 99.5, 90, 105)], np.float64).astype(np.int64)
BM = np.array([0, 1, 1, 0, 1, 1, 1], np.uint8)


def moves(sd, t_in, pin, t_out):
    i, j = life_span(T, P, BM, sd, t_in, pin, t_out)
    m = sd * (P[i:j + 1] / E8 - pin) / pin * 1e4
    return round(float(max(0.0, m.max()))), round(float(min(0.0, m.min())))


def test_the_prints_before_the_fill_are_not_the_trades():
    assert life_span(T, P, BM, 1, 1000, 100.0, 1005) == (2, 4)
    assert moves(1, 1000, 100.0, 1005) == (200, -100)        # not 1000: the 110 of the fill's ms was traded before the fill


def test_the_way_out_ends_at_its_print_on_the_exit_side():
    assert moves(1, 1000, 100.0, 1010) == (500, -1000)
    assert moves(1, 1000, 100.0, 1001) == (200, -100)        # no taker sell in that ms: its last print


def test_a_short_is_filled_by_a_taker_buy():
    assert life_span(T, P, BM, -1, 1000, 105.0, 1001) == (0, 3)
