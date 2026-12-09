"""TK-976: fill rules of stamp._paths on synthetic prints (entry = first own-side aggressor, taker exit = first opposite aggressor,
maker = only a print ≥ 1 tick THROUGH the limit, marketable at posting → taker, stop 100 bps → first opposite aggressor after trigger)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk976"))
import stamp as S  # noqa: E402

A = 10_000_000


def run(prints, tick=1):
    t = np.array([x[0] for x in prints], np.int64)
    p = np.array([x[1] for x in prints], np.int64)
    sd = np.array([x[2] for x in prints], np.int8)
    mv = np.full((2, 3, 7), np.nan)
    kd = np.zeros((2, 3, 7), np.int8)
    en = np.full((2, 3), -1, np.int64)
    lg = np.full(len(S.LEG_OFF), np.nan)
    ep = np.zeros((2, 3), np.int64)
    xt = np.zeros((2, 3, 7), np.int64)
    S._paths(t, p, sd, np.int64(tick), np.int64(A), S.ENTRIES, mv, kd, en, lg, ep, xt)
    run.xt = xt
    assert ep[0, 0] in (0, 1000, 1001)
    return mv, kd, en, lg


def test_entry_exit_taker():
    pr = [(A - 70_000, 1000, 1), (A - 60_000, 1000, -1), (A - 59_000, 1001, 1),    # long entry = first buyer-taker ≥ T−60 s → 1001
          (A + 20_000, 1010, 1), (A + 21_000, 1009, -1),                              # X16 long exit = first seller-taker ≥ T+16 s → 1009
          (A + 61_000, 990, -1), (A + 301_000, 1020, -1)]
    mv, kd, en, lg = run(pr)
    assert en[0, 0] == 1_000
    assert abs(mv[0, 0, 0] - (1009 / 1001 - 1) * 1e4) < 1e-9
    assert abs(mv[0, 0, 1] - (990 / 1001 - 1) * 1e4) < 1e-9
    assert abs(mv[0, 0, 2] - (1020 / 1001 - 1) * 1e4) < 1e-9
    assert np.isnan(mv[0, 1, 0]) and en[0, 1] == -1           # no buyer-taker in [T−10 s, T)
    # short entry at T−60 s = first seller-taker = 1000 at T−60 s; exit = first buyer-taker ≥ T+16 s = 1010
    assert abs(mv[1, 0, 0] - (-(1010 / 1000 - 1) * 1e4)) < 1e-9


def test_maker_through_only():
    pr = [(A - 60_000, 1000, 1), (A + 16_000, 1000, 1),       # at posting: equal to the limit, not marketable
          (A + 30_000, 1000, 1),                                # AT the limit → not filled
          (A + 61_000, 995, -1), (A + 100_000, 1001, 1),        # M60: time stop at 995 taker; M300: through by 1 tick → maker 0
          (A + 301_000, 990, -1)]
    mv, kd, _, _ = run(pr)
    assert kd[0, 0, 3] == 0 and abs(mv[0, 0, 3] - (995 / 1000 - 1) * 1e4) < 1e-9
    assert kd[0, 0, 4] == 1 and mv[0, 0, 4] == 0.0


def test_maker_marketable():
    pr = [(A - 60_000, 1000, 1), (A + 16_000, 1005, 1), (A + 17_000, 1004, -1), (A + 400_000, 1, -1)]
    mv, kd, _, _ = run(pr)
    assert kd[0, 0, 3] == 0 and abs(mv[0, 0, 3] - (1004 / 1000 - 1) * 1e4) < 1e-9


def test_stop():
    pr = [(A - 60_000, 1000, 1), (A + 5_000, 989, 1), (A + 6_000, 988, -1), (A + 61_000, 1050, -1), (A + 301_000, 1050, -1)]
    mv, kd, _, _ = run(pr)
    assert kd[0, 0, 5] == 2 and abs(mv[0, 0, 5] - (988 / 1000 - 1) * 1e4) < 1e-9
    assert kd[0, 0, 6] == 2
    assert run.xt[0, 0, 5] == 6_000                       # stop exit time (before the stamp is possible: no payment then)
    assert abs(mv[0, 0, 1] - 500) < 1e-9                    # no-stop row keeps the recovery


def test_legs():
    pr = [(A - 1_900_000, 900, 1), (A - 61_000, 950, -1), (A + 15_000, 960, 1), (A + 299_000, 970, -1)]
    _, _, _, lg = run(pr)
    assert list(lg[:4]) == [900, 950, 960, 970]
    assert lg[7] == 950 and lg[11] == 950          # last print ≤ T and ≤ T + 10 s


def test_lat_stop_latency():
    t = np.array([A - 2_000, A + 100, A + 120, A + 200, A + 400, A + 61_000], np.int64)
    p = np.array([1000, 985, 989, 980, 970, 960], np.int64)
    sd = np.array([1, 1, -1, -1, -1, -1], np.int8)
    o = np.full((4, 4), np.nan)
    x = np.full(4, -10**9, np.int64)
    f = np.full(4, np.nan)
    assert S._lat(t, p, sd, np.int64(A), np.int64(1), np.int64(-2_000), S.LAT_STOPS, S.LAT_MS, o, x, f)
    # stop 100 bps: trigger = print 985 at A+100 (−150 bps ≤ −100); L0 → first seller-taker ≥ A+100 = 989; L50 → ≥ A+150 → 980; L250 → ≥ A+350 → 970
    assert x[1] == 100
    assert abs(o[1, 0] - (989 / 1000 - 1) * 1e4) < 1e-9
    assert abs(o[1, 1] - (980 / 1000 - 1) * 1e4) < 1e-9
    assert abs(o[1, 2] - (970 / 1000 - 1) * 1e4) < 1e-9
    assert abs(o[1, 3] - (980 / 1000 - 1) * 1e4) < 1e-9        # worst print within [A+100, A+350]
    assert x[3] == 200 and abs(o[3, 0] - (980 / 1000 - 1) * 1e4) < 1e-9   # stop 200 bps triggers at 980
