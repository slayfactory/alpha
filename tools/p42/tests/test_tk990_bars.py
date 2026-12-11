"""TK-990: NATR30 against the engine formula (src/breakout/data.rs tr_prefix + natr_of) on synthetic bars. Run: python3 tools/p42/tests/test_tk990_bars.py"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
from tk990.bars import natr_from_bars, P  # noqa: E402


def mk(n, o=100, h=101, l=99, c=100):
    return [np.full(n, v, np.int64) for v in (o, h, l, c)]


def test_flat():
    o, h, l, c = mk(P + 60)
    assert abs(natr_from_bars(o, h, l, c) - 0.02) < 1e-12


def test_gap_uses_prev_close():
    o, h, l, c = mk(P + 60)
    # bar n-5: the previous close was 100, this bar gaps: o=h=l=c=110 -> TR = max(0, 10, 10) = 10 instead of 0
    j = len(c) - 5
    o[j], h[j], l[j], c[j] = 110, 110, 110, 110
    # the bar after it: prev close 110, h-l = 2 plus |99 - 110| -> 11 (not 2)
    exp = (28 * 2 + 10 + 11) / 30 / 100       # the bar j+1 has h=101,l=99: max(2, |101-110|, |99-110|) = 11
    assert abs(natr_from_bars(o, h, l, c) - exp) < 1e-12, (natr_from_bars(o, h, l, c), exp)


def test_empty_bars_skipped_and_need_half():
    o, h, l, c = mk(P + 60)
    o[-30:-14] = 0                                  # 16 empty of the last 30 -> k = 14, 2k < 30 -> None
    assert natr_from_bars(o, h, l, c) is None
    o, h, l, c = mk(P + 60)
    o[-30:-15] = 0                                  # 15 empty -> k = 15 -> ok, mean over k
    assert abs(natr_from_bars(o, h, l, c) - 0.02) < 1e-12


def test_prevc_seeded_by_lead():
    o, h, l, c = mk(P + 60)
    c[P + 29 - 1] = 100                              # lead bars only seed prevc
    o2, h2, l2, c2 = mk(P + 60)
    assert natr_from_bars(o2, h2, l2, c2) == natr_from_bars(o, h, l, c)


if __name__ == "__main__":
    n = 0
    for k, f in sorted(globals().items()):
        if k.startswith("test_"):
            f()
            n += 1
    print(n, "tests ok")
