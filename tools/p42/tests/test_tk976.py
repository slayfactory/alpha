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


def test_decode_qty():
    import ticks as TK
    vals = [1, 127, 128, 300, 16384, 5]
    raw = bytearray()
    for v in vals:
        while v >= 0x80:
            raw.append((v & 0x7F) | 0x80)
            v >>= 7
        raw.append(v)
    q, ok = TK._decode_q(np.frombuffer(bytes(raw), np.uint8), len(vals), np.int64(3))
    assert ok and list(q) == [3 * x for x in [1, 127, 128, 300, 16384, 5]]
    _, ok = TK._decode_q(np.frombuffer(bytes(raw[:-1]), np.uint8), len(vals), np.int64(3))
    assert not ok


def _fill_run(prints, sizes=(0.0, 1_500.0)):
    t = np.array([x[0] for x in prints], np.int64)
    p = np.array([x[1] * 10**8 for x in prints], np.int64)
    sd = np.array([x[2] for x in prints], np.int8)
    q = np.array([x[3] for x in prints], float)
    sz = np.array(sizes)
    o = np.full((len(sz), len(S.FILL_STOPS), len(S.FILL_LAT), S.NF), np.nan)
    e = np.full((len(sz), 3), np.nan)
    S._fill(t, p, sd, q, np.int64(A), np.int64(1), sz, S.FILL_STOPS, S.FILL_LAT, o, e)
    return o, e


def test_fill_sizes_latency():
    # long receiver; entry 1 500 $: buyer-taker prints from A − 2 s: 1 000 $ at 100, 1 000 $ at 102 (500 $ taken) → VWAP 1500 / (10 + 500/102)
    pr = [(A - 2_500, 100, 1, 50), (A - 2_000, 100, 1, 10), (A - 1_000, 102, 1, 1_000 / 102), (A - 500, 101, 1, 100),
          (A + 300, 98, -1, 1),                  # −1,5 % — stop 100 triggers here (stop 50 too, 150 not: −1,6 % vs VWAP 100,67?)
          (A + 302, 97, -1, 10),                 # 970 $ seller-taker at + 2 ms
          (A + 305, 96, -1, 10),                 # + 5 ms: 960 $
          (A + 600, 95, -1, 20),
          (A + 61_000, 99, -1, 100)]
    o, e = _fill_run(pr)
    pe = 1500 / (10 + 500 / 102)
    assert e[1, 2] == 1 and abs(e[1, 0] / 1e8 - pe) < 1e-9 and e[1, 1] == 1_000
    assert e[0, 2] == 1 and e[0, 0] == 100e8                     # size 0 = the first print
    s100 = 1
    # latency 0: from the trigger print (98, 1 $... 98 $), then 97 ×10, then 96: 98 + 970 + 432 $ of 960
    got = [(98, 98.0), (97, 970.0), (96, 1_500 - 98 - 970)]
    vw = 1500 / sum(x / px for px, x in got)
    assert abs(o[1, s100, 0, 0] - (vw / pe - 1) * 1e4) < 1e-6
    assert o[1, s100, 0, 1] == 1.0 and o[1, s100, 0, 2] == 300 and o[1, s100, 0, 5] == 1
    # latency 4 ms: from A + 304 → 96 ×10 (960 $), then 95 (540 $)
    vw4 = 1500 / (960 / 96 + 540 / 95)
    assert abs(o[1, s100, 1, 0] - (vw4 / pe - 1) * 1e4) < 1e-6
    assert o[1, s100, 1, 4] == 600 - 304 and o[1, s100, 1, 3] == 0.0
    # size 0 latency 4 → first seller-taker ≥ A + 304 = 96
    assert abs(o[0, s100, 1, 0] - (96 / 100 - 1) * 1e4) < 1e-6
    # stop 150 vs VWAP ≈ 100,67: 98 is −2,65 % → triggers too; stop 50 likewise at the same print
    assert o[1, 2, 1, 2] == 300 and o[1, 0, 1, 2] == 300


def test_fill_entry_incomplete_and_preT_exit():
    pr = [(A - 2_000, 100, 1, 5), (A - 1_500, 98.9, -1, 1), (A - 1_400, 98.8, -1, 100), (A + 100, 98, -1, 100), (A + 61_000, 99, -1, 100)]
    o, e = _fill_run(pr, sizes=(0.0, 1_500.0))
    assert e[1, 2] == 0 and np.isnan(o[1]).all()                 # only 500 $ of buyer-taker prints before T
    # size 0: entry 100; stop 100 triggers at 98,9 (A − 1 500) → exit before T → held 0, trigger < 0
    assert o[0, 1, 0, 2] == -1_500 and o[0, 1, 0, 1] == 0.0


def test_safe_no_exit_before_16s():
    import safe as SF
    # long receiver, 1 500 $ entry at 100 before T; drop to 98 at T + 1 s (no exit: not an emergency), stop 100 armed at T + 16 s fires at the
    # first print ≥ T + 16 s (97,9 ≤ −100 bps), the order 4 ms later takes 97 ×20; X16 timed walk from T + 16 s: 97,9, 97,5, 97
    t = np.array([A - 1_500, A + 1_000, A + 16_000, A + 16_002, A + 16_005, A + 30_000, A + 60_000], np.int64)
    p = np.array([100.0, 98.0, 97.9, 97.5, 97.0, 99.0, 99.5])
    v = np.array([20.0, 1.0, 10.0, 1.0, 20.0, 30.0, 30.0])
    sd = np.array([1, -1, -1, -1, -1, -1, -1], np.int8)
    out = np.full((3, len(SF.XT), SF.NF), np.nan)
    ent = np.zeros((3, 2))
    SF._safe(t, p, v, sd, np.int64(A), np.int64(1), SF.EQ, SF.XQ, SF.XT, SF.XS, SF.XARM, out, ent)
    assert ent[0, 1] == 1 and ent[0, 0] == 100.0 and ent[1, 1] == 0          # 10 k$ entry incomplete before T → skipped
    assert ent[2, 1] == 1 and abs(ent[2, 0] - 100 * (1 + SF.BOOK_SLIP / 1e4)) < 1e-9
    x16 = SF.EXITS.index("X16")
    vw = 1500 / (979 / 97.9 + 97.5 / 97.5 + 423.5 / 97.0)
    assert abs(out[0, x16, 0] - (vw / 100 - 1) * 1e4) < 1e-6 and out[0, x16, 1] == 1 and out[0, x16, 2] == 0
    s100 = SF.EXITS.index("S100")
    assert out[0, s100, 2] == 1 and out[0, s100, 3] == 16_004 and out[0, s100, 1] == 1
    assert abs(out[0, s100, 0] - (97.0 / 100 - 1) * 1e4) < 1e-6
    s150 = SF.EXITS.index("S150")
    assert out[0, s150, 2] == 1 and out[0, s150, 0] == out[0, s100, 0]          # 97,9 is −210 bps: both stops fire at T + 16 s
    x60 = SF.EXITS.index("X60")
    assert out[0, x60, 2] == 0 and abs(out[0, x60, 0] - (99.5 / 100 - 1) * 1e4) < 1e-6   # −200 bps at T + 1 s is not an emergency
    t100 = SF.EXITS.index("T100 (not safe)")                     # armed at T: fires at 98 (T + 1 s), order at + 4 ms takes 97,9 ×10 + …
    assert out[0, t100, 2] == 1 and out[0, t100, 3] == 1_004 and out[0, t100, 1] == 1
