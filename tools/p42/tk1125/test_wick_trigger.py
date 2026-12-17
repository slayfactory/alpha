"""Tests of wick_trigger.py / wick_trigger_agg.py (v3, the entry trigger): the settings (the v2 rows unchanged), the tape-speed statistics (only prints before the second), the coin's own walk-forward quantile (no value of the
second itself or later), the arm / pull state machine on a hand-made burst (range and speed), NO LOOK-AHEAD of the whole trigger (the future of the tape is replaced and every state up to that second is unchanged), the timing
shuffle (the armed count and the stretches stay), the kernel really trades only in armed seconds (the 4 ms of the order included), the exact sign test, the per-episode matrices.
Run on srv: `cd /data/tk1125/code-wo3 && /data/tk592/venv/bin/python -m pytest test_wick_trigger.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_kernel as wk
import wick_only as wo
import wick_trigger as wt
import wick_trigger_agg as wta
from test_coin_fit import make_tape, DIP

S = wt.SETTINGS


def test_settings():
    assert len(S) == 1 + 2 + 8 + 8 == 19
    assert [s["id"] for s in S] == list(range(len(S))) and len({s["name"] for s in S}) == len(S)
    assert S[0]["fam"] == "base" and S[0]["exit"] == -1 and S[wt.ID_CONTROL_A]["fam"] == "control" and S[wt.ID_CONTROL_B]["fam"] == "control"
    v2 = {s["name"]: s for s in wo.SETTINGS if s["exit"] == 0}
    for s in S:                                                                               # the v2 rows are v2's rule-a rows, unchanged
        if s["fam"] in ("control", "live"):
            o = v2[s["name"]]
            assert o["lad"] == s["lad"] and o["gate"] == s["gate"] and list(o["prm"]) == list(s["prm"]) and o["fs"] == s["fs"]
            assert s["v2_id"] == o["id"]
    assert len(wt.V2_GATE_IDS) == 8 and len(wt.TRIG_IDS) == 8
    h = S[wt.ID_HEAD]
    assert h["gate"] == ("trig", "range", 0.99) and h["lad"] == ("live", (40.0, 55.0, 80.0)) and wt.ID_HEAD == wt.TRIG_IDS[0]
    v = S[wt.ID_V2_HEAD]
    assert v["gate"] == ("live", 1, 1.5) and v["lad"] == ("live", (40.0, 55.0, 80.0))
    assert {s["gate"][1:] for s in S if s["fam"] == "trig"} == {(k, q) for k in wt.KINDS for q in wt.QS}
    assert all(s["prm"][lv.P_LIVE] == 1 and s["prm"][lv.P_TIMEOUT] == wo.NO_TIMEOUT and s["prm"][lv.P_LAT] == 4.0 for s in S if s["fam"] != "base")      # live target, no clock, 4 ms


def _tape(seed=3, n=60_000):
    rng = np.random.default_rng(seed)
    t = np.cumsum(rng.integers(1, 400, n)).astype(np.int64)
    p = np.round((100.0 + np.cumsum(rng.normal(0, 0.004, n))) / 0.01) * 0.01
    return t, p


def test_move_counts_only_prints_before_the_second():
    t, p = _tape()
    ns1 = int(t[-1] // 1000) + 2
    n1, n10 = wt.move_counts(t, 0, ns1)
    for s in (0, 1, 5, 11, 500, 4000, ns1 - 1):
        u = s * 1000
        assert n1[s] == int(((t >= u - 1000) & (t < u)).sum())
        assert n10[s] == int(((t >= u - 10_000) & (t < u)).sum())
    r1, r10 = wo.move_ranges(t, p, 0, ns1)                                                     # the same window convention as the range statistic
    for s in (7, 600, 3000):
        m = (t >= s * 1000 - 1000) & (t < s * 1000)
        assert abs(r1[s] - (p[m].max() - p[m].min() if m.any() else 0.0)) < 1e-9


def test_own_quantile_is_walk_forward():
    rng = np.random.default_rng(5)
    x = rng.exponential(1.0, 6000)
    q = wt.own_quantile(x, 0.99, 100, 5000)
    for s in (400, 1900, 2500, 4999):
        assert abs(q[s] - np.quantile(x[max(100, s - wt.NW):s], 0.99)) < 1e-9                  # x[s - 1800 .. s - 1] (from the span start), never x[s]
    assert np.isnan(q[99]) and np.isnan(q[5000]) and np.isnan(q[399]) and not np.isnan(q[400])      # outside the span, and < 300 values of history
    x2 = x.copy()
    x2[2500:] = 1e6                                                                           # the future of second 2500 changes
    q2 = wt.own_quantile(x2, 0.99, 100, 5000)
    assert np.array_equal(q[:2501], q2[:2501], equal_nan=True)


def test_hysteresis():
    trig = np.array([0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0], bool)
    fade = np.array([1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1], bool)
    assert wt.hysteresis(trig, fade, 0, len(trig)).tolist() == [0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0]       # a jump arms; the first later no-jump fade second pulls; a jump second never pulls
    assert wt.hysteresis(trig, fade, 3, len(trig)).tolist() == [0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0]       # nothing is armed before the span


def _burst_tape(kind):
    """10 prints a second at 100.00 for 4 000 s. 'range': in the second 3000 the prices alternate 100.20 / 100.00 (a 20-tick range); 'speed': in the second 3000 thirty more prints at 100.00 (40 prints a second)."""
    t = np.arange(0, 4_000_000, 100, dtype=np.int64)
    p = np.full(len(t), 100.0)
    if kind == "range":
        p[30_000:30_010:2] = 100.20
    else:
        te = 3_000_000 + np.arange(30, dtype=np.int64) * 33 + 7
        t = np.concatenate([t, te])
        p = np.concatenate([p, np.full(30, 100.0)])
        o = np.argsort(t, kind="stable")
        t, p = t[o], p[o]
    return t, p


def _state(kind, q, t, p, lo=2000, hi=3600):
    ns1 = 4001
    r1, r10 = wo.move_ranges(t, p, 0, ns1)
    n1, n10 = wt.move_counts(t, 0, ns1)
    return wt.trig_state(kind, q, r1, r10, n1, n10, 0.01, lo, hi)


def test_range_trigger_arms_on_the_burst_and_pulls_when_it_has_faded():
    t, p = _burst_tape("range")
    for q in (0.99, 0.95):
        on = _state("range", q, t, p)
        assert on[:3001].sum() == 0 and on[3001] == 1                                          # the burst sits in second 3000, known at its end: armed from second 3001
        assert on[3001:3011].tolist() == [1] * 10 and on[3011:3600].sum() == 0                  # the 10-s window leaves second 3000 at second 3011: pulled there, stays pulled
    assert _state("speed", 0.99, t, p)[2000:3600].sum() == 0                                   # the speed row ignores a price burst with the normal number of prints


def test_speed_trigger_arms_on_the_burst_and_pulls_when_it_has_faded():
    t, p = _burst_tape("speed")
    for q in (0.99, 0.95):
        on = _state("speed", q, t, p)
        assert on[:3001].sum() == 0 and on[3001:3011].tolist() == [1] * 10 and on[3011:3600].sum() == 0
    assert _state("range", 0.99, t, p)[2000:3600].sum() == 0                                   # flat price: no range jump (the floor is 2 ticks)


def _perturb(t, p, cut, seed):
    rng = np.random.default_rng(seed)
    keep = t < cut
    n2 = int((~keep).sum()) * 2
    t2 = np.concatenate([t[keep], cut + np.cumsum(rng.integers(1, 100, n2)).astype(np.int64)])
    p2 = np.concatenate([p[keep], np.round((100.0 + np.cumsum(rng.normal(0, 0.05, n2))) / 0.01) * 0.01])
    return t2, p2


def test_trigger_has_no_look_ahead():
    t, p = _tape()
    ns1 = int(t[-1] // 1000) + 2
    s0 = 7000
    t2, p2 = _perturb(t, p, s0 * 1000, 11)                                                     # everything at or after the start of second s0 is replaced
    fired = 0
    for kind in wt.KINDS:
        for q in wt.QS:
            def st(tt, pp):
                r1, r10 = wo.move_ranges(tt, pp, 0, ns1)
                n1, n10 = wt.move_counts(tt, 0, ns1)
                return wt.trig_state(kind, q, r1, r10, n1, n10, 0.01, 3000, ns1 - 1)
            a, b = st(t, p), st(t2, p2)
            assert np.array_equal(a[:s0 + 1], b[:s0 + 1]), (kind, q)                           # the state of second s0 and every earlier one cannot see the replaced prints
            fired += int(a[3000:s0].sum() > 0)
    assert fired >= 2                                                                          # the test is not vacuous: the trigger arms on the random tape
    r1, r10 = wo.move_ranges(t, p, 0, ns1)
    r1b, r10b = wo.move_ranges(t2, p2, 0, ns1)
    assert not np.array_equal(r1[s0 + 5:], r1b[s0 + 5:])                                       # the perturbation does change the later statistics


def test_shift_state_keeps_the_armed_count_and_the_stretches():
    state = np.zeros(100, np.int8)
    state[10:15] = 1
    state[40:42] = 1
    sel_idx = np.arange(5, 95)
    out = wt.shift_state(state, sel_idx, 17)
    assert out[:5].sum() == 0 and out[95:].sum() == 0
    assert np.array_equal(out[sel_idx], np.roll(state[sel_idx], 17)) and out.sum() == state[sel_idx].sum()
    runs = lambda a: sorted(len(r) for r in np.split(a, np.flatnonzero(np.diff(a)) + 1) if r[0] == 1)
    assert runs(out[sel_idx]) == runs(state[sel_idx]) == [2, 5]
    assert np.array_equal(wt.shift_state(state, sel_idx, len(sel_idx)), wt.shift_state(state, sel_idx, 0))     # a full turn is no shift


def _kernel_trades(armed):
    """The DIP tape of test_coin_fit through machines3 with an explicit armed state; rung 100 sigma = the buy level 98.00, the dip print 97.00 at 3 600 000 ms."""
    t, p = make_tape(DIP)
    y, c, sg = cf.grid_filter(t, p, 0, 3650)
    send, smin, smax = lv.second_arrays(t, p, 0.0, wo.LAT, len(c))
    act = np.zeros(len(c), np.int8)
    act[list(armed)] = 1
    i0, i1 = int(np.searchsorted(t, 3_000_000)), int(np.searchsorted(t, 3_650_000, side="right"))
    nofade = np.full(len(c), np.nan)
    out = np.zeros((1000, 11))
    n = wk.machines3(t, p, i0, i1, 0, y, c, sg, act, send, smin, smax, np.array([100.0]), 0.01, 0, 1.0, 0, wo._prm(), nofade, nofade, out, 0)
    return out[:n]


def test_kernel_trades_only_in_armed_seconds_with_the_4_ms():
    assert len(_kernel_trades(range(3000, 3650))) == 1                                         # always armed: the dip fills the rung
    assert len(_kernel_trades([3599])) == 1                                                    # armed in the second before the dip: the order rests from 3 599 000 + 4 ms, the print at 3 600 000 fills it
    assert len(_kernel_trades([3600])) == 0                                                    # armed only from the second of the dip: the order arrives 4 ms after the second starts, the print is at its start
    assert len(_kernel_trades([s for s in range(3000, 3650) if s != 3599])) == 0               # pulled in the second before: the resting order is gone


def test_sign_test_and_compare():
    assert abs(wta.binom_two_sided(9, 1) - 2 * 11 / 1024) < 1e-12
    assert wta.binom_two_sided(5, 5) == 1.0 and np.isnan(wta.binom_two_sided(0, 0))
    assert wta.cmp([1.0, 2.0, 3.0], [1.0, 2.001, 2.0])[:3] == (1, 0, 2)


def test_episode_data():
    F = pd.DataFrame(dict(sym=["A", "A", "A", "A", "B"], k=[0, 0, 1, 1, 0], setting=[0, 3, 0, 3, 0], usd=[1.0, 2.0, -3.0, 4.0, 5.0], d_sig=[20.0, 40.0, 50.0, 40.0, 60.0]))
    res = wta.episode_data(F)
    ks, U, NF, DU = res["A"]
    assert ks.tolist() == [0, 1] and U[:, 0].tolist() == [1.0, -3.0] and U[:, 3].tolist() == [2.0, 4.0] and NF[:, 3].tolist() == [1, 1]
    assert DU["A"].tolist() == [0.0, -3.0]                                                     # the base's fills at >= 38 sigma only (setting 0)
    assert DU["B"].tolist() == [0.0, 0.0] and res["B"][3]["B"].tolist() == [5.0]                  # the B threshold is 52 sigma: the 50-sigma fill is not deep for a B row


def test_a_draw_counts_only_when_it_fills():
    n = wta.N_DRAWS
    tot = np.zeros(n)
    nf = np.zeros(n)
    tot[:10], nf[:10] = 5.0, 1                                                                 # 10 draws filled and earned 5 $, the others are empty (0 $, 0 fills)
    up, beat = wta.count_null([(tot, nf)], [-10.0])                                            # the coin's base lost 10 $: the v2 null counted all n empty draws as a beat
    assert int(up.sum()) == 10 and int(beat.sum()) == 10 and up.shape == (n,)
    p5, p50, p95, fs, sh = wta.filled_stats(tot, nf, 5.0)
    assert (p5, p50, p95) == (5.0, 5.0, 5.0) and abs(fs - 10 / n) < 1e-12 and sh == 1.0       # quantiles over the 10 filled draws only
    assert np.isnan(wta.filled_stats(np.zeros(n), np.zeros(n), 1.0)[2])                         # never fills: no quantile, no comparison
    up2, beat2 = wta.count_null([(tot, nf), (np.full(n, 3.0), np.ones(n))], [-10.0, 4.0])      # a second coin that always fills: above zero in every draw, never above its base 4 $
    assert up2.min() == 1 and up2[:10].tolist() == [2] * 10 and int(beat2.sum()) == 10
