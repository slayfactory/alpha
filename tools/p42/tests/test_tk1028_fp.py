"""TK-1028 G3: the vectorised first-passage kernel equals a plain print-by-print loop (no print skipped, В-184), ties and the stop latency included."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tk1028"))
import fp_kernel as K  # noqa: E402

BP = K.BP


def ceil_div(a, b):
    return -((-a) // b)


def ref_cell(t, p, b, ent, e8, Tbp, Sbp, h, take, liq, frows, maker=K.MAKER, taker=K.TAKER):
    """one cell by walking the prints in order, grouped by equal ms; an independent statement of the protocol rules."""
    H = int(K.H_MS[h])
    n = len(t)
    Lu = ceil_div(e8 * (BP + Sbp), BP) if Sbp else None
    Ll = ceil_div(e8 * (BP + int(K.LIQ_BP[liq])), BP)
    if Tbp:
        Lt = ceil_div(e8 * (BP - Tbp), BP) - 1 if take == "strict" else (e8 * (BP - Tbp)) // BP
    tT = tS = tL = None
    i = 0
    while i < n and t[i] - ent < H:
        j = i
        while j < n and t[j] == t[i]:
            j += 1
        g = p[i:j]
        o = int(t[i] - ent)
        if tL is None and g.max() >= Ll:
            tL = o
        if Sbp and tS is None and g.max() >= Lu:
            tS = o
        if Tbp and tT is None and g.min() <= Lt:
            tT = o
        i = j
    last = [k for k in range(n) if t[k] < ent + H and b[k]] or [k for k in range(n) if t[k] < ent + H]
    tx_off, tx_px = (int(t[last[-1]] - ent), int(p[last[-1]])) if last else (-1, 0)
    ev = [(o, pr, nm) for o, pr, nm in ((tL, 0, "L"), (tS, 1, "S"), (tT, 2, "T")) if o is not None]
    if not ev:
        kind, off = "X", tx_off
        c1 = tx_px / e8 * (1 + K.SLIP)
        net = 1 - c1 - taker - taker * c1
    else:
        o, _, nm = min(ev)
        if nm == "L":
            kind, off, net = "L", o, -(1 + taker)
        elif nm == "T":
            kind, off = "T", o
            Tf = Tbp / BP
            net = Tf - taker - maker * (1 - Tf)
        else:
            k = next((k for k in range(n) if t[k] >= ent + o + K.LAT and b[k]), n - 1)
            fo, fp = int(t[k] - ent), int(p[k])
            if fo >= H:
                fo, fp = tx_off, tx_px
            if tL is not None and tL <= fo:
                kind, off, net = "L", tL, -(1 + taker)
            else:
                kind, off = "S", fo
                c1 = fp / e8 * (1 + K.SLIP)
                net = 1 - c1 - taker - taker * c1
    fund = 0.0
    for m, r, mk in frows:
        ms = m * 60000
        if ent < ms < ent + K.H_MS[2] and ms - ent < off:
            fund += r / 1e8 * mk / e8
    return kind, off, net, fund


def tape(rng, n=1500, vol=0.012):
    gaps = rng.exponential(60000, n).astype(np.int64)
    gaps[rng.random(n) < 0.15] = 0                                # equal-ms prints
    t = 1 + np.cumsum(gaps)
    t = t[t < K.H_MS[2]]
    steps = rng.normal(0, vol, len(t)) + (rng.random(len(t)) < 0.003) * rng.normal(0, 0.25, len(t))
    p = (1e10 * np.exp(np.cumsum(steps))).astype(np.int64)
    return t, p, rng.random(len(t)) < 0.5


def test_kernel_equals_loop_on_random_tapes():
    rng = np.random.default_rng(1028)
    kinds = {"T": 0, "S": 1, "L": 2, "X": 3}
    seen = set()
    for trial in range(60):
        t, p, b = tape(rng, vol=float(rng.choice([0.003, 0.012, 0.03])))
        ent, e8 = 0, int(p[0])
        frows = [(int(m), int(rng.integers(-300000, 300000)), int(e8 * (1 + rng.normal(0, 0.05)))) for m in rng.integers(1, 1440, int(rng.integers(0, 5)))]
        off, val, k = K.stamps(np.array(frows, np.int64).reshape(-1, 3), ent, e8)
        order = np.argsort(off)
        v = K.vectors(t, p, b, ent, e8)
        G = {kk: vv[None, :] for kk, vv in v.items()}
        G.update(e8=np.array([e8]), fund_off=off[order][None, :], fund_val=val[order][None, :], full=np.ones((1, 3), bool))
        for _ in range(6):
            ti = int(rng.integers(-1, K.NT))
            sj = int(rng.integers(-1, K.NS))
            h = int(rng.integers(0, 3))
            take = str(rng.choice(["strict", "touch"]))
            liq = int(rng.integers(0, 2))
            r = K.eval_cell(G, ti if ti >= 0 else None, sj if sj >= 0 else None, h, take, liq)
            kind, o, net, fund = ref_cell(t, p, b, ent, e8, int(K.T_BP[ti]) if ti >= 0 else 0, int(K.S_BP[sj]) if sj >= 0 else 0, h, take, liq, frows)
            seen.add(kind)
            assert int(r["kind"][0]) == kinds[kind], (trial, ti, sj, h, take, liq, kind, r["kind"])
            assert int(r["off"][0]) == o
            assert abs(float(r["net"][0]) - net) < 1e-12
            assert abs(float(r["fund"][0]) - fund) < 1e-12
    assert {"T", "S", "X"} <= seen


def test_equal_ms_take_and_stop_is_stop_first_and_counted():
    ent, e8 = 0, 100_000_000
    # one ms: a print through the take (-1,5 % -> strictly below 98,5) and a print at the stop (+1 % = 101): same ms 1000 -> stop first
    t = np.array([500, 1000, 1000, 9000], np.int64)
    p = np.array([100_000_000, 98_000_000, 101_000_000, 100_000_000], np.int64)
    G = {k: v[None, :] for k, v in K.vectors(t, p, np.ones(len(t), bool), ent, e8).items()}
    G.update(e8=np.array([e8]), fund_off=np.full((1, K.KS), K.INF, np.int64), fund_val=np.zeros((1, K.KS)), full=np.ones((1, 3), bool))
    ti, sj = list(K.T_BP).index(150), list(K.S_BP).index(100)
    r = K.eval_cell(G, ti, sj, 2)
    assert int(r["kind"][0]) == 1 and bool(r["ties"][0])
    assert not bool(r["inlat"][0])


def test_take_inside_the_stop_latency_is_not_credited():
    ent, e8 = 0, 100_000_000
    t = np.array([500, 1000, 1002, 1010], np.int64)               # stop trigger at 1000, take-through at 1002 (inside 4 ms), stop fill at the print after 1004
    p = np.array([100_000_000, 101_000_000, 98_000_000, 100_500_000], np.int64)
    G = {k: v[None, :] for k, v in K.vectors(t, p, np.ones(len(t), bool), ent, e8).items()}
    G.update(e8=np.array([e8]), fund_off=np.full((1, K.KS), K.INF, np.int64), fund_val=np.zeros((1, K.KS)), full=np.ones((1, 3), bool))
    r = K.eval_cell(G, list(K.T_BP).index(150), list(K.S_BP).index(100), 2)
    assert int(r["kind"][0]) == 1 and bool(r["inlat"][0]) and int(r["off"][0]) == 1010


def test_liquidation_beats_stop_and_ends_at_minus_100():
    ent, e8 = 0, 100_000_000
    t = np.array([500, 1000, 2000], np.int64)
    p = np.array([100_000_000, 150_000_000, 195_000_000], np.int64)   # stop S 30 % triggers at 1000, the fill print (2000) is already >= 1,90
    G = {k: v[None, :] for k, v in K.vectors(t, p, np.ones(len(t), bool), ent, e8).items()}
    G.update(e8=np.array([e8]), fund_off=np.full((1, K.KS), K.INF, np.int64), fund_val=np.zeros((1, K.KS)), full=np.ones((1, 3), bool))
    r = K.eval_cell(G, None, K.NS - 1, 2)
    assert int(r["kind"][0]) == 2 and abs(float(r["net"][0]) + 1 + K.TAKER) < 1e-12
    r = K.eval_cell(G, None, None, 2)                                 # no stop: liquidation at 1,90 on the print at 2000
    assert int(r["kind"][0]) == 2 and int(r["off"][0]) == 2000


def test_levels_are_integer_exact():
    e8 = 123_456_789
    assert K.up_levels(e8)[0] == -((-e8 * 10100) // 10000)
    ls, lt = K.dn_levels(e8, True), K.dn_levels(e8, False)
    assert (ls == lt - ((e8 * (BP - K.T_BP)) % BP == 0)).all()


def test_stop_fills_only_on_an_exit_side_print_at_or_after_arrival():
    ent, e8 = 0, 100_000_000
    t = np.array([500, 1000, 1004, 1006, 1020], np.int64)         # trigger 1000 -> arrival 1004; the print at 1004 is not exit-side, 1006 is
    p = np.array([100_000_000, 101_000_000, 101_100_000, 101_200_000, 101_300_000], np.int64)
    b = np.array([True, True, False, True, True])
    G = {k: v[None, :] for k, v in K.vectors(t, p, b, ent, e8).items()}
    G.update(e8=np.array([e8]), fund_off=np.full((1, K.KS), K.INF, np.int64), fund_val=np.zeros((1, K.KS)), full=np.ones((1, 3), bool))
    r = K.eval_cell(G, None, list(K.S_BP).index(100), 2)
    assert int(r["kind"][0]) == 1 and int(r["off"][0]) == 1006
    b2 = np.array([True, True, True, False, False])               # the print exactly at the arrival counts (at / after), price 101,1
    G = {k: v[None, :] for k, v in K.vectors(t, p, b2, ent, e8).items()}
    assert int(K.vectors(t, p, b2, ent, e8)["up_fill_off"][list(K.S_BP).index(100)]) == 1004
