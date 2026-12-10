#!/usr/bin/env python3
"""TK-979 amendment 3, gate 1: synthetic tick paths through the SAME kernels as the engine (ev.eval_rows / ev.row_kernel / ev.stats_kernel).

  synth_ev.py            prints PASS / FAIL lines; exit code 1 on any FAIL

Part A — planted paths, every expectation computed by hand (long side and the mirrored short side): a take hit, a wall stop, a gap through
the stop (exit = the gap print), an opposite burst (and a split-burst control), a stall (and its control), E3 fill / no-fill (window edges),
the 30-min cap, entries at 4 / 50 / 250 ms, the take fallback (M5), МПП / adverse move / race table, the tape round trip, the T2 baseline rule.
Part B — 300 random paths × both sides × all rows: the kernels against a slow independent reference written with plain loops and numpy slices.
"""
import os
import sys
import tempfile

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ev as EV  # noqa: E402

T0 = 1_780_000_000_000
TICK = 1_000_000                       # 0,01
SHIFT = 200 * 10 ** 8                  # the mirror: p' = 200 − p, q' = −p' = p − 200
NB = 100.0                             # N, bps
LV_LONG = ((100.60e8, True), (101.50e8, True), (103.00e8, True))
fails = []


def px(x):
    return int(round(x * 1e8))


def check(name, cond, info=""):
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  {info}"), flush=True)
    if not cond:
        fails.append(name)


class Path:
    """Prints as (ms from T0, price, side +1 buyer-taker / −1 seller-taker, $) in the LONG picture; arrays(d) mirrors them for d = −1."""

    def __init__(self):
        self.r = [(-5000, 99.98, -1, 200.0)]

    def add(self, dt, price, side, usd):
        self.r.append((dt, price, side, float(usd)))
        return self

    def tail(self, price, start=20_000, step=10_000, end=2_000_000):
        """Flat tail: a buyer-taker $ 1 000 and 1 ms later a seller-taker $ 100 every `step` ms — no new high, own $ > exit $: no stall, no burst."""
        for t in range(start, end, step):
            self.r.append((t, price, 1, 1000.0))
            self.r.append((t + 1, price, -1, 100.0))
        return self

    def arrays(self, d):
        r = sorted(range(len(self.r)), key=lambda i: (self.r[i][0], i))
        t = np.array([T0 + self.r[i][0] for i in r], np.int64)
        p = np.array([px(self.r[i][1]) for i in r], np.int64)
        ag = np.array([self.r[i][2] for i in r], np.int8)
        u = np.array([self.r[i][3] for i in r], np.float64)
        if d == -1:
            p = px(200) - p
            ag = -ag
        return t, p, ag, u, TICK


def run(path, d, xi=2, src=1, lv=LV_LONG, nbps=NB):
    t, p, ag, u, tick = path.arrays(d)
    E = EV.prep_event((t, p, ag, u, tick), d, src, T0, 0)
    assert not isinstance(E, str), E
    lvd = [((l - (0 if d == 1 else SHIFT)), ok) for l, ok in lv]
    rows, lost = EV.eval_rows(E, xi, src, lvd, nbps)
    return {(r["row"], r.get("lat")): r for r in rows}, lost, E


def cvt(x, d):
    return x + (SHIFT if d == -1 else 0)


def gross_of(r):
    return (r["q_exit"] - r["qe"]) / abs(r["qe"]) * 1e4


def planted(d):
    sd = "long" if d == 1 else "short"
    entry = lambda: Path().add(0, 100.00, 1, 5000).add(2, 100.00, 1, 300).add(10, 100.01, 1, 400)  # noqa: E731

    # --- S1 take hit: L60 = 100,60 is the nearest level ≥ qe + 0,25 N; a touch at 100,60 does not fill, a print at 100,62 does
    p = entry().add(1000, 100.20, 1, 500).add(2000, 100.45, 1, 500).add(3000, 100.60, 1, 500).add(4000, 100.62, 1, 500).tail(100.62)
    R, lost, E = run(p, d)
    r = R[(1, 4)]
    check(f"S1 take hit E1 exit {sd}", r["kind"] == 1 and r["t_exit"] == T0 + 4000 and cvt(r["q_exit"], d) == px(100.60) and r["tlw"] == 60
          and r["take_fb"] == 0, str(r))
    check(f"S1 entry {sd}: qe = worse of window / first own print, t_e, slip", cvt(r["qe"], d) == px(100.01) and r["t_e"] == T0 + 10
          and abs(r["slip"] - 1.0) < 1e-9, str(r))
    check(f"S1 gross / МПП {sd}", abs(gross_of(r) - r["gross"]) < 1e-9 and abs(r["mpp_x"] - (px(100.62) - px(100.01)) / abs(r["qe"]) * 1e4) < 1e-6
          and r["tmpp_x"] == 3990 and r["adv_x"] == 0 and r["mae_x"] == 0, str(r))
    r2 = R[(2, 4)]
    check(f"S1 E2 on the same path = cap (no flow exit, no stall) {sd}", r2["kind"] == 5 and r2["t_x"] == T0 + 10 + EV.CAP_MS, str(r2))

    # --- S2 wall stop: stop = P* − 0,1 N = 99,90, a print AT 99,90 triggers; exit = worse of the window [t_x, t_x + 4 ms) and the first seller print ≥ t_x + 4 ms
    p = entry().add(500, 100.05, 1, 400).add(1000, 99.95, -1, 400).add(1500, 99.90, -1, 400).add(1502, 99.88, 1, 100).add(1520, 99.89, -1, 100).tail(99.91, 5000)
    R, lost, E = run(p, d)
    for row in (1, 2):
        r = R[(row, 4)]
        check(f"S2 wall stop E{row} {sd}", r["kind"] == 2 and r["t_x"] == T0 + 1500 and r["t_exit"] == T0 + 1520 and cvt(r["q_exit"], d) == px(99.88), str(r))
    r = R[(1, 4)]
    check(f"S2 МПП until exit / until cancel {sd}", r["tmpp_x"] == 490 and r["adv_x"] == 0 and r["t_cancel"] == 1490
          and abs(r["mae_x"] - (px(99.88) - px(100.01)) / abs(r["qe"]) * 1e4) < 1e-6 and abs(r["mae_c"] - (px(99.90) - px(100.01)) / abs(r["qe"]) * 1e4) < 1e-6
          and abs(r["mpp_x"] - r["mpp_c"]) < 1e-9, str(r))

    # --- S3 gap through the stop: the trigger print IS the gap print → exit at the gap price, not the stop, even though the next seller print is higher
    p = entry().add(1000, 100.05, 1, 400).add(1500, 99.50, -1, 400).add(1510, 99.80, -1, 100).tail(99.80, 5000)
    R, lost, E = run(p, d)
    r = R[(1, 4)]
    check(f"S3 gap through the stop: exit = the gap print {sd}", r["kind"] == 2 and cvt(r["q_exit"], d) == px(99.50) and r["t_exit"] == T0 + 1510
          and cvt(r["q_exit"], d) != px(99.90), str(r))
    # a later, lower seller print after the window wins too (worse of the two)
    p = entry().add(1000, 100.05, 1, 400).add(1500, 99.85, -1, 400).add(1510, 99.60, -1, 100).tail(99.80, 5000)
    R, lost, E = run(p, d)
    check(f"S3b first seller print ≥ t_x + 4 ms lower than the trigger print: exit = it {sd}", cvt(R[(2, 4)]["q_exit"], d) == px(99.60) and R[(2, 4)]["kind"] == 2, str(R[(2, 4)]))

    # --- S4 opposite burst: buys at 100,09 keep own $ above exit $ (no stall); 3 × 2 500 $ sells at ONE price 100,06 within 10 s, nothing below → burst at the 3rd
    p = entry().add(500, 100.05, 1, 400)
    for k in range(1500, 12401, 500):
        p.add(k, 100.09, 1, 3000)
    p.add(12000, 100.06, -1, 2500).add(12200, 100.06, -1, 2500).add(12400, 100.06, -1, 2500).add(12410, 100.05, -1, 100).tail(100.07, 30_000)
    R, lost, E = run(p, d)
    r = R[(2, 4)]
    check(f"S4 opposite burst E2 {sd}", r["kind"] == 3 and r["t_x"] == T0 + 12400 and r["t_exit"] == T0 + 12410 and cvt(r["q_exit"], d) == px(100.05), str(r))
    check(f"S4 E1 has no flow exit (cap) {sd}", R[(1, 4)]["kind"] == 5, str(R[(1, 4)]))
    # control: 2 × 2 500 $ at 100,06 and 2 × 2 500 $ at 100,07 — no price reaches 6 250 $; a lower print would also break «no print beyond»
    p = entry().add(500, 100.05, 1, 400)
    for k in range(1500, 12401, 500):
        p.add(k, 100.09, 1, 3000)
    p.add(12000, 100.06, -1, 2500).add(12100, 100.07, -1, 2500).add(12200, 100.06, -1, 2500).add(12400, 100.07, -1, 2500).tail(100.07, 30_000)
    R, lost, E = run(p, d)
    check(f"S4c split burst (no price ≥ 6 250 $) does not exit {sd}", R[(2, 4)]["kind"] == 5, str(R[(2, 4)]))
    # control: 7 500 $ at 100,06 but a print at 100,05 inside the 10 s window → «a print beyond» → no burst at 100,06
    p = entry().add(500, 100.05, 1, 400)
    for k in range(1500, 12401, 500):
        p.add(k, 100.09, 1, 3000)
    p.add(11000, 100.05, 1, 50).add(12000, 100.06, -1, 2500).add(12200, 100.06, -1, 2500).add(12400, 100.06, -1, 2500).tail(100.07, 30_000)
    R, lost, E = run(p, d)
    check(f"S4d a lower print inside the 10-s window blocks the burst {sd}", R[(2, 4)]["kind"] == 5, str(R[(2, 4)]))

    # --- S5 stall: new high 100,05 at +500; at +2 600 (t − t_hi = 2 100 ≥ 2 000) exit-side $ 5 500 > own-side $ 1 000 in (+600, +2 600] → stall; 5 500 < 6 250: no burst
    p = entry().add(500, 100.05, 1, 400).add(1000, 100.04, 1, 1000).add(1500, 100.03, -1, 3000).add(2400, 100.03, -1, 500).add(2600, 100.03, -1, 2000) \
        .add(2700, 100.02, -1, 100).tail(100.03, 5000)
    R, lost, E = run(p, d)
    r = R[(2, 4)]
    check(f"S5 stall E2 {sd}", r["kind"] == 4 and r["t_x"] == T0 + 2600 and r["t_exit"] == T0 + 2700 and cvt(r["q_exit"], d) == px(100.02), str(r))
    check(f"S5 E1 has no stall {sd}", R[(1, 4)]["kind"] == 5, str(R[(1, 4)]))
    # control: own-side $ 9 000 in the window → exit $ not above own $ → no stall
    p = entry().add(500, 100.05, 1, 400).add(1000, 100.04, 1, 9000).add(1500, 100.03, -1, 3000).add(2400, 100.03, -1, 500).add(2600, 100.03, -1, 2000) \
        .add(2700, 100.02, -1, 100).tail(100.03, 5000)
    R, lost, E = run(p, d)
    check(f"S5c own $ ≥ exit $: no stall {sd}", R[(2, 4)]["kind"] == 5, str(R[(2, 4)]))

    # --- S6 E3 fill: own-side prints at P* in (t0 + 4, t0 + 1 004] (the edge print at +1 004 counts) sum to a + b + 100; the print AT t0 + 4, at t0 + 1 005,
    # a seller print at P* and a buyer print at 100,01 do not count
    def e3_path(a, b):
        return (Path().add(0, 100.00, 1, 3500).add(4, 100.00, 1, 9999).add(100, 100.00, 1, a).add(900, 100.00, 1, b).add(1004, 100.00, 1, 100)
                .add(1004, 100.00, -1, 1000).add(1004, 100.01, 1, 9999).add(1005, 100.00, 1, 5000).add(2000, 100.30, 1, 500).add(3000, 100.62, 1, 500)
                .tail(100.62, 6000))
    R, lost, E = run(e3_path(1500, 1100), d, xi=1)
    r3, r4 = R[(3, 4)], R[(4, 4)]
    check(f"S6 E3 filled (2 700 $), take at L60 {sd}", r3["filled"] == 1 and abs(r3["tfill_usd"] - 2700) < 1e-9 and r3["t_e"] == T0 + 4
          and cvt(r3["qe"], d) == px(100.00) and r3["kind"] == 1 and r3["t_exit"] == T0 + 3000 and cvt(r3["q_exit"], d) == px(100.60) and r3["tlw"] == 60, str(r3))
    check(f"S6 E4 filled, no take (cap) {sd}", r4["filled"] == 1 and r4["kind"] == 5, str(r4))
    R, lost, E = run(e3_path(500, 400), d, xi=1)
    check(f"S6b E3 / E4 no-fill (1 000 $ < 2 500 $) {sd}", R[(3, 4)]["filled"] == 0 and R[(3, 4)]["kind"] == EV.KIND_UNFILLED and abs(R[(3, 4)]["tfill_usd"] - 1000) < 1e-9
          and R[(4, 4)]["filled"] == 0 and R[(4, 4)]["kind"] == EV.KIND_UNFILLED, str(R[(3, 4)]))
    # E3 stop P* − 0,25 N = 99,75: a print at 99,80 does not stop, 99,75 does
    p = Path().add(0, 100.00, 1, 3500).add(100, 100.00, 1, 3000).add(1000, 99.80, -1, 100).add(2000, 99.75, -1, 100).add(2010, 99.74, -1, 100).tail(99.74, 5000)
    R, lost, E = run(p, d, xi=1)
    check(f"S6c E3 stop at P* − 0,25 N {sd}", R[(3, 4)]["kind"] == 2 and R[(3, 4)]["t_x"] == T0 + 2000 and cvt(R[(3, 4)]["q_exit"], d) == px(99.74)
          and R[(4, 4)]["kind"] == 2, str(R[(3, 4)]))

    # --- S7 cap 30 min: t_x = t_e + 30 min; the worst print in [t_x, t_x + 4 ms) = 99,97 (a buyer print), the first seller print ≥ t_x + 4 ms = +7 ms at 100,02
    tx = 10 + EV.CAP_MS
    p = entry().tail(100.02, 20_000).add(tx + 2, 99.97, 1, 100).add(tx + 7, 100.02, -1, 100)
    R, lost, E = run(p, d)
    for row in (1, 2):
        r = R[(row, 4)]
        check(f"S7 cap 30 min E{row} {sd}", r["kind"] == 5 and r["t_x"] == T0 + tx and r["t_exit"] == T0 + tx + 7 and cvt(r["q_exit"], d) == px(99.97), str(r))

    # --- S8 entries at 4 / 50 / 250 ms
    p = entry().add(60, 100.03, 1, 400).add(300, 100.02, 1, 400).add(1000, 100.10, 1, 100).tail(100.10, 5000)
    R, lost, E = run(p, d)
    exp = {4: (px(100.01), T0 + 10), 50: (px(100.03), T0 + 60), 250: (px(100.03), T0 + 300)}
    check(f"S8 entry price / time at 4 / 50 / 250 ms {sd}", all(cvt(R[(1, lat)]["qe"], d) == exp[lat][0] and R[(1, lat)]["t_e"] == exp[lat][1] for lat in exp)
          and all(R[(1, lat)]["lat"] == lat for lat in exp), str({k: (R[(1, k)]["qe"], R[(1, k)]["t_e"]) for k in exp}))

    # --- S9 take fallback (M5): L60 100,10 and L240 100,20 are < qe + 0,25 N = 100,26 → take at qe + 1 N (≈ 101,01 – 101,02 after rounding up to the tick, the two
    # sides differ by the tick because |q| differs), filled by a print ≥ 1 tick through (101,40)
    lv9 = ((100.10e8, True), (100.20e8, True), (0.0, False))
    p = entry().add(1000, 101.00, 1, 500).add(2000, 101.40, 1, 500).tail(101.40, 5000)
    R, lost, E = run(p, d, lv=lv9)
    r = R[(1, 4)]
    want_tl = np.ceil((r["qe"] + abs(r["qe"]) * NB / 1e4) / TICK) * TICK
    check(f"S9 take fallback {sd}", r["take_fb"] == 1 and r["tlw"] == 0 and r["tl"] == want_tl and abs(cvt(r["tl"], d) - px(101.015)) <= px(0.006)
          and r["kind"] == 1 and r["t_exit"] == T0 + 2000 and r["q_exit"] == r["tl"], str(r))
    lv9b = ((100.10e8, True), (100.40e8, True), (101.0e8, True))
    R, lost, E = run(p, d, lv=lv9b)
    r = R[(1, 4)]
    check(f"S9b nearest level ≥ 0,25 N above the entry is L240 {sd}", r["take_fb"] == 0 and r["tlw"] == 240 and cvt(r["tl"], d) == px(100.40), str(r))
    lv9c = ((100.10e8, True), (100.40e8, False), (100.30e8, True))
    R, lost, E = run(p, d, lv=lv9c)
    check(f"S9c an invalid level is skipped {sd}", R[(1, 4)]["tlw"] == 1440 and cvt(R[(1, 4)]["tl"], d) == px(100.30), str(R[(1, 4)]))

    # --- S10 МПП / adverse move / race table (entry 100,01, N = 100 bps: ±0,25 / 0,5 / 1 N = ±0,250025 / 0,50005 / 1,0001)
    p = (entry().add(500, 99.95, -1, 100).add(1000, 100.20, 1, 100).add(1500, 99.92, -1, 100).add(2000, 100.40, 1, 100).add(2500, 99.89, -1, 100)
         .add(2510, 99.88, -1, 100).add(5000, 99.70, -1, 100).tail(99.70, 6000))
    R, lost, E = run(p, d)
    r = R[(1, 4)]
    ea = abs(r["qe"])
    check(f"S10 МПП until exit {sd}", abs(r["mpp_x"] - (px(100.40) - px(100.01)) / ea * 1e4) < 1e-6 and r["tmpp_x"] == 1990
          and abs(r["adv_x"] - (px(99.92) - px(100.01)) / ea * 1e4) < 1e-6 and r["kind"] == 2 and r["t_x"] == T0 + 2500 and r["t_exit"] == T0 + 2510, str(r))
    check(f"S10 МПП until cancel {sd}", abs(r["mpp_c"] - r["mpp_x"]) < 1e-9 and r["t_cancel"] == 2490 and abs(r["mae_c"] - (px(99.89) - px(100.01)) / ea * 1e4) < 1e-6
          and abs(r["adv_c"] - r["adv_x"]) < 1e-9 and r["tmpp_c"] == 1990, str(r))
    want = [1, 1, 1, 0, -1, -1, 0, -1, -1]
    check(f"S10 race table {sd}", list(r["race"]) == want, str(list(r["race"])))
    check(f"S10 race resolution times (ms from the fill, −1 unresolved) {sd}", list(r["race_t"]) == [1990, 1990, 1990, 4990, -1, -1, 4990, -1, -1], str(list(r["race_t"])))

    # --- S11 short: the span ends 20 min after the fill → kind −2 records (E1 / E2 × 4 / 50 / 250 ms), entry known, t_last / q_last = the last print, race missing
    p = entry().add(60, 100.03, 1, 400).add(300, 100.02, 1, 400).tail(100.04, 5000, 10_000, 1_200_000)
    R, lost, E = run(p, d)
    last_t = max(x[0] for x in p.r)
    last_q = [x for x in p.r if x[0] == last_t][-1][1]
    ok11 = len(R) == 6 and all(r["kind"] == EV.KIND_SHORT and r["t_last"] == T0 + last_t and cvt(r["q_last"], d) == px(last_q) and r["t_e"] == T0 + {4: 10, 50: 60, 250: 300}[r["lat"]] for r in R.values())
    check(f"S11 short → kind −2 records with t_last / q_last, entry known {sd}", ok11, str(R.get((1, 4))))
    # --- S12 noentry: no buyer-taker print at / after t0 + lat (lat 50 and 250) → kind −3, entry nan; lat 4 enters
    p = Path().add(0, 100.00, 1, 5000).add(10, 100.01, 1, 400).add(100, 100.01, -1, 400).tail(100.01, 5000)
    for i in range(len(p.r)):
        if p.r[i][0] >= 40 and p.r[i][2] == 1:
            p.r[i] = (p.r[i][0], p.r[i][1], -1, p.r[i][3])
    R, lost, E = run(p, d)
    check(f"S12 noentry → kind −3 records (lat 50 / 250), entry nan, t_last / q_last; lat 4 enters {sd}",
          all(R[(row, lat)]["kind"] == EV.KIND_NOENTRY and R[(row, lat)]["qe"] != R[(row, lat)]["qe"] and R[(row, lat)]["t_e"] != R[(row, lat)]["t_e"]
              and R[(row, lat)]["t_last"] > T0 and R[(row, lat)]["q_last"] == R[(row, lat)]["q_last"] for row in (1, 2) for lat in (50, 250))
          and all(R[(row, 4)]["kind"] >= -1 for row in (1, 2)) and len(R) == 6, str({k: r["kind"] for k, r in R.items()}))
    # --- S13 kind −1: a stop print, then buyer prints only to the end → no exit-side print after the trigger → kind −1 with t_last / q_last
    p = entry().add(1000, 99.80, 1, 400)
    for t_ in range(5000, 2_000_000, 10_000):
        p.add(t_, 99.85, 1, 100)
    R, lost, E = run(p, d)
    r = R[(1, 4)]
    check(f"S13 kind −1 carries t_last / q_last = the last print {sd}", r["kind"] == -1 and r["t_last"] == T0 + 1_995_000 and cvt(r["q_last"], d) == px(99.85)
          and R[(2, 4)]["kind"] == -1 and R[(2, 4)]["t_last"] == T0 + 1_995_000, str(r))
    # --- S14 E3 / E4: filled but short → kind −2 (entry known, filled 1); unfilled → kind −4 even on a short span
    p = Path().add(0, 100.00, 1, 3500).add(100, 100.00, 1, 3000).tail(100.00, 5000, 10_000, 600_000)
    R, lost, E = run(p, d, xi=1)
    check(f"S14 E3 / E4 filled + short → kind −2 {sd}", R[(3, 4)]["kind"] == EV.KIND_SHORT and R[(4, 4)]["kind"] == EV.KIND_SHORT and R[(3, 4)]["filled"] == 1
          and R[(3, 4)]["t_e"] == T0 + 4 and R[(3, 4)]["t_last"] > T0, str(R[(3, 4)]))
    p = Path().add(0, 100.00, 1, 3500).add(100, 100.00, 1, 1000).tail(100.00, 5000, 10_000, 600_000)
    R, lost, E = run(p, d, xi=1)
    check(f"S14b E3 / E4 unfilled on a short span → kind −4 {sd}", R[(3, 4)]["kind"] == EV.KIND_UNFILLED and R[(4, 4)]["kind"] == EV.KIND_UNFILLED and R[(3, 4)]["filled"] == 0, str(R[(3, 4)]))
    return


def part_a():
    for d in (1, -1):
        planted(d)
    # tape round trip
    p = Path().add(0, 100.00, 1, 5000).add(3, 100.01, -1, 1234.5).add(1000, 99.97, 1, 77.25).add(250_000, 100.20, -1, 10.0).add(400_000, 100.05, 1, 20.0).tail(100.05, 500_000)
    t, pp, ag, u, tick = p.arrays(1)
    E = EV.prep_event((t, pp, ag, u, tick), 1, 1, T0, 0)
    parts = EV.build_tape(E)
    with tempfile.TemporaryDirectory() as td:
        EV.save_tape(f"{td}/x.npz", [(E.t0, 1, 1, 2, E.pstar, parts), (E.t0, 1, 2, -1, E.pstar, parts)])
        z = EV.load_tape(f"{td}/x.npz")
    tt, qq, uu = z["prints"](1)
    sel = (t >= T0 - 10_000) & (t <= T0 + 300_000)
    okp = np.array_equal(tt, t[sel]) and np.array_equal(qq, pp[sel]) and np.allclose(uu, np.where(ag[sel] == 1, u[sel], -u[sel]), rtol=1e-6)
    gq, go, ge = z["grid"](0)
    s_own = np.zeros(EV.GRID_S)
    s_ex = np.zeros(EV.GRID_S)
    for ti, ai, ui in zip(t, ag, u):
        if T0 <= ti < T0 + EV.GRID_S * 1000:
            (s_own if ai == 1 else s_ex)[(ti - T0) // 1000] += ui
    last = np.array([pp[np.searchsorted(t, T0 + (j + 1) * 1000, "left") - 1] for j in range(EV.GRID_S)])
    check("tape round trip: prints (dt / px / signed $) and the 1-s grid (last price, own / exit $)", okp and np.array_equal(gq, last)
          and np.allclose(go, s_own, rtol=1e-6) and np.allclose(ge, s_ex, rtol=1e-6) and len(z["ev_t0"]) == 2 and int(z["ev_g"][0]) == 1_000_000)
    # T2 baseline: 100 $ a minute from minute 1 000 on (a 2-minute hole at 1 500) → every complete 5-min window 500 $; the median uses FINISHED minutes only
    m0 = 10_000_000
    tk = EV.TickPM("X", m0, 5000)
    for sd_ in (1, -1):
        tk.pm[sd_][1000:3000] = 100.0
        tk.pm[sd_][1500:1502] = np.nan
    tk.pm[1][2000] = 1e9                                   # the CURRENT minute at m0 + 2 000: must not enter
    tk.seen.update(range((m0 - 3000) // 1440, (m0 + 6000) // 1440 + 2))
    med, nw = tk.med5(m0 + 2000, 1)
    check("T2 baseline: 996 windows minus 6 touching the hole = 990, median 500 $, the current minute (1e9) excluded", med == 500.0 and nw == 990, f"{med} {nw}")
    med, nw = tk.med5(m0 + 1500, 1)
    check("T2 baseline: 496 complete windows (< 720 = 12 h) → nan", med != med and nw == 496, f"{med} {nw}")


# ---------------------------------------------------------------- part B: slow reference

def ref_rows(E, xi, src, lv, nbps):
    t, q, agd, usd, tick = E.t, E.q, E.agd, E.usd, float(E.tick)
    n = len(t)
    ps = float(E.pstar)
    XB = EV.XSTAR / 2

    def entry_ref(lat):
        t0 = int(t[E.i0])
        j = next((i for i in range(n) if t[i] >= t0 + lat), n)
        k = next((i for i in range(j, n) if agd[i] == 1), None)
        if k is None:
            return None
        return k, max(max(q[E.i0:max(j, E.i0 + 1)]), q[k])

    def take_ref(qe):
        ea = abs(qe)
        cand = [(lq, w) for (lq, ok), w in zip(lv, (60, 240, 1440)) if ok and lq >= qe + ea * 0.25 * nbps / 1e4]
        if cand:
            lq, w = min(cand)
            return np.ceil(lq / tick) * tick, w, 0
        return np.ceil((qe + ea * nbps / 1e4) / tick) * tick, 0, 1

    def sim(k_e, t_e, qe, tl, stopf, mode):
        ea = abs(qe)
        stopq = ps - abs(ps) * stopf * nbps / 1e4
        thr = tl + tick
        hi, t_hi = q[k_e], t_e
        kind, kx, t_x = 5, None, t_e + EV.CAP_MS
        for k in range(k_e + 1, n):
            if t[k] >= t_e + EV.CAP_MS:
                break
            if q[k] <= stopq:
                kind, kx, t_x = 2, k, t[k]
                break
            if (mode & 1) and t[k] > t_e + 5 and q[k] >= thr:
                kind, kx, t_x = 1, k, t[k]
                break
            if (mode & 2) and agd[k] == -1:
                w0 = int(np.searchsorted(t, t[k] - EV.WIN_MS, "right"))
                sl = slice(w0, k + 1)
                if q[sl].min() >= q[k] and usd[sl][(agd[sl] == -1) & (q[sl] == q[k])].sum() >= XB:
                    kind, kx, t_x = 3, k, t[k]
                    break
            if mode & 4:
                if q[k] > hi:
                    hi, t_hi = q[k], t[k]
                elif t[k] - t_hi >= EV.STALL_MS:
                    w0 = max(int(np.searchsorted(t, t[k] - EV.STALL_MS, "right")), k_e + 1)
                    sl = slice(w0, k + 1)
                    if usd[sl][agd[sl] == -1].sum() > usd[sl][agd[sl] == 1].sum() + 1e-6:
                        kind, kx, t_x = 4, k, t[k]
                        break
        res = dict(kind=float(kind), t_x=float(t_x))
        if kind == 1:
            res.update(t_exit=float(t[kx]), q_exit=tl, gross=(tl - qe) / ea * 1e4)
            kend = kx
        else:
            jx = kx if kx is not None else next(i for i in range(n) if t[i] >= t_x)
            win = [q[i] for i in range(jx, n) if t[i] < t_x + 4]
            kf = next((i for i in range(n) if t[i] >= t_x + 4 and agd[i] == -1), None)
            if kf is None:
                return dict(kind=-1.0, t_x=float(t_x))
            qx = min(win + [q[kf]])
            res.update(t_exit=float(t[kf]), q_exit=float(qx), gross=(qx - qe) / ea * 1e4)
            kend = kf
        hi2, lo, advq, tm = qe, qe, qe, 0
        for k in range(k_e + 1, kend + 1):
            if q[k] > hi2:
                hi2, advq, tm = q[k], lo, t[k] - t_e
            lo = min(lo, q[k])
        res.update(mpp_x=(hi2 - qe) / ea * 1e4, adv_x=(advq - qe) / ea * 1e4, tmpp_x=float(tm), mae_x=(lo - qe) / ea * 1e4)
        return res

    def stats(k_e, t_e, qe, stopf):
        ea = abs(qe)
        stopq = ps - abs(ps) * stopf * nbps / 1e4
        ks = [k for k in range(k_e + 1, n) if t[k] < t_e + EV.CAP_MS]
        hi, lo, advq, tm, tc = qe, qe, qe, 0, np.nan
        for k in ks:
            if q[k] > hi:
                hi, advq, tm = q[k], lo, t[k] - t_e
            lo = min(lo, q[k])
            if q[k] <= stopq:
                tc = t[k] - t_e
                break
        race, rt = [], []
        for a in EV.RA:
            for b in EV.RA:
                up = qe + ea * a * nbps / 1e4
                dn = qe - ea * b * nbps / 1e4
                ku = next((k for k in ks if q[k] >= up), None)
                kd = next((k for k in ks if q[k] <= dn), None)
                race.append(1 if ku is not None and (kd is None or ku < kd) else (0 if kd is not None else -1))
                kk = ku if race[-1] == 1 else (kd if race[-1] == 0 else None)
                rt.append(int(t[kk] - t_e) if kk is not None else -1)
        return dict(mpp_c=(hi - qe) / ea * 1e4, adv_c=(advq - qe) / ea * 1e4, tmpp_c=float(tm), mae_c=(lo - qe) / ea * 1e4, t_cancel=float(tc), race=np.array(race, np.int8),
                    race_t=np.array(rt, np.int32))

    rows = []
    if src == 2 or xi == EV.XI_FULL:
        for lat in (EV.LATS if src == 1 else (4,)):
            en = entry_ref(lat)
            if en is None:
                rows += [dict(row=row, lat=lat, kind=float(EV.KIND_NOENTRY), t_last=float(t[-1]), q_last=float(q[-1])) for row in (1, 2)]
                continue
            if t[-1] < t[en[0]] + EV.CAP_MS + 5000:
                rows += [dict(row=row, lat=lat, kind=float(EV.KIND_SHORT), qe=float(en[1]), t_e=float(t[en[0]]), t_last=float(t[-1]), q_last=float(q[-1])) for row in (1, 2)]
                continue
            k, qe = en
            st = stats(k, int(t[k]), float(qe), 0.1)
            tl, w, fb = take_ref(qe)
            for row in (1, 2):
                r = sim(k, int(t[k]), float(qe), tl if row == 1 else 0.0, EV.STOP_F[row], EV.MODE[row])
                r.update(st, row=row, lat=lat, qe=float(qe), t_e=float(t[k]), tl=tl if row == 1 else np.nan, tlw=w if row == 1 else 0, take_fb=fb if row == 1 else 0,
                         filled=1.0, t_last=float(t[-1]), q_last=float(q[-1]))
                rows.append(r)
    elif src == 1 and xi == EV.XI_HALF:
        t_e = E.t0 + 4
        k = int(np.searchsorted(t, t_e, "right")) - 1
        tf = sum(float(usd[j]) for j in range(k + 1, n) if t[j] <= t_e + 1000 and q[j] == E.pstar and agd[j] == 1)
        tl, w, fb = take_ref(ps)
        short = t[-1] < t_e + EV.CAP_MS + 5000
        for row in (3, 4):
            if tf >= 2500 and not short:
                r = sim(k, t_e, ps, tl if row == 3 else 0.0, EV.STOP_F[row], EV.MODE[row])
                r.update(stats(k, t_e, ps, 0.25), tl=tl if row == 3 else np.nan, tlw=w if row == 3 else 0, take_fb=fb if row == 3 else 0)
            else:
                r = dict(kind=float(EV.KIND_SHORT if tf >= 2500 else EV.KIND_UNFILLED), qe=ps, t_e=float(t_e))
            r.update(row=row, lat=4, filled=float(tf >= 2500), tfill_usd=tf, t_last=float(t[-1]), q_last=float(q[-1]))
            rows.append(r)
    return rows


def rand_path(rng, d, half):
    p = Path()
    sig = rng.choice((0.3, 1.0, 3.0))
    price, tt = 100.00, 0
    p.add(0, 100.00, 1, 3500)
    n_dense = int(rng.integers(150, 420))
    ts = np.sort(rng.integers(1, 90_000, n_dense))
    if half:
        for _ in range(int(rng.integers(0, 12))):
            p.add(int(rng.integers(5, 1004)), 100.00, 1, float(rng.uniform(100, 900)))
    drift = rng.normal(0, 0.0004)
    for ti in ts:
        price = max(98.0, price + round(rng.normal(drift, 0.02 * sig) * 100) / 100)
        p.add(int(ti), round(price, 2), int(rng.choice((1, -1))), float(np.exp(rng.normal(5.8, 1.1))))
    p.tail(round(price, 2), 100_000)
    return p


def part_b(n_paths=300):
    rng = np.random.default_rng(97)
    bad, n_rows, n_kind = 0, 0, {}
    keys = ("kind", "t_x", "t_exit", "q_exit", "gross", "mpp_x", "adv_x", "tmpp_x", "mae_x", "mpp_c", "adv_c", "tmpp_c", "mae_c", "t_cancel", "qe", "t_e",
            "tl", "tlw", "take_fb", "filled", "tfill_usd", "t_last", "q_last")
    for i in range(n_paths):
        d = 1 if i % 2 == 0 else -1
        half = (i % 3 == 0)
        src = 1 if i % 5 else 2
        xi = EV.XI_HALF if half else EV.XI_FULL
        if src == 2:
            xi = -1
        p = rand_path(rng, d, half and src == 1)
        t, pp, ag, u, tick = p.arrays(d)
        E = EV.prep_event((t, pp, ag, u, tick), d, src, T0, 0)
        if isinstance(E, str):
            continue
        nb = float(rng.choice((100.0, 150.0, 300.0)))
        lvl = tuple((float(px(100.0 + rng.uniform(-0.2, 1.2) + (0.8 * j))) - (SHIFT if d == -1 else 0), bool(rng.random() < 0.85)) for j in range(3))
        got, _ = EV.eval_rows(E, xi, src, lvl, nb)
        ref = ref_rows(E, xi, src, lvl, nb)
        if len(got) != len(ref):
            bad += 1
            print(f"  path {i}: rows {len(got)} vs ref {len(ref)}")
            continue
        for a, b in zip(got, ref):
            n_rows += 1
            n_kind[int(a["kind"])] = n_kind.get(int(a["kind"]), 0) + 1
            for k in keys:
                if k not in b:
                    continue
                x, y = a.get(k, np.nan), b[k]
                if not ((x == y) or (isinstance(x, float) and x != x and y != y) or (abs(x - y) <= 1e-7 * max(1.0, abs(y)))):
                    bad += 1
                    print(f"  path {i} row {a['row']} lat {a.get('lat')} field {k}: kernel {x} vs reference {y}")
            for rk in ("race", "race_t"):
                if rk in b and not np.array_equal(a[rk], b[rk]):
                    bad += 1
                    print(f"  path {i} row {a['row']} {rk} {a[rk]} vs {b[rk]}")
    check(f"B kernels = independent reference on {n_paths} random paths × both sides ({n_rows} rows; kinds {dict(sorted(n_kind.items()))})", bad == 0, f"{bad} mismatches")


if __name__ == "__main__":
    part_a()
    part_b()
    print(f"{'ALL PASS' if not fails else 'FAILS: ' + ', '.join(fails)}")
    sys.exit(1 if fails else 0)
