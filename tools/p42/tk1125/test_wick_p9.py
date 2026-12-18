#!/usr/bin/env python3
"""TK-1125 P9 tests (the driver tests need numba; run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_p9.py; the data tests skip when the stored files are absent):
 1. cells: the flat index of (phase, selector, gate), the names `ph<P>|top<N>-natr<H>h-gate0.33 / -nogate`, the default list = 4 phases x 5 selectors x 2 gates = 40 cells;
 2. the reading rule of `wick_p9_agg.read_rules` on hand-built tables (below / above R0's tail, money bar, the null counts);
 3. data (smoke run `P9_TEST_SMOKE`, default /data/tk1125/wick-p9-smoke/run-grid-smoke.npz, coins AGT / EVAA / BTR / THE):
    a. the ungated cell at phase 0 is R6's stored cell fill by fill on those coins (key coin, entry ms, exit ms, net to 1e-4 bps) for all five selectors;
    b. the gate refuses: over the smoke coins the gated cell has fewer fills than the ungated list at every phase and selector (one order per price across windows makes a per-coin inequality unsafe: a refused fill frees its price for a later one);
    c. phase 250 run alone (`P9_TEST_PH250`, a run with P9_PHASES=250) equals the phase-250 cells of the four-phase pass fill by fill (the shared tape decode changes nothing)."""
import os
import sys

import numpy as np
import pandas as pd
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
os.environ.setdefault("P7_PHASES", "0,250,500,750")
import wick_p9_agg as A                                       # noqa: E402

SMOKE = os.environ.get("P9_TEST_SMOKE", "/data/tk1125/wick-p9-smoke/run-grid-smoke.npz")
PH250 = os.environ.get("P9_TEST_PH250", "/data/tk1125/wick-p9-smoke-ph250/run-grid-smoke.npz")
R6C1 = os.environ.get("P9_TEST_R6C1", "/data/tk1125/wick-r6/run-c1.npz")
R6C2 = os.environ.get("P9_TEST_R6C2", "/data/tk1125/wick-r6/run-c2.npz")
SELS_R6 = (("top20-natr3h", R6C1, 0), ("top10-natr3h", R6C2, 0), ("top40-natr3h", R6C2, 1), ("top20-natr1h", R6C2, 2), ("top20-natr6h", R6C2, 3))


# ---------------------------------------------------------------------------------------------- 1. cells
def test_cells_and_names():
    w9 = pytest.importorskip("wick_p9")
    assert len(w9.CELLS) == len(w9.PHASES) * len(w9.SELS) * 2 == 40
    assert w9.cell_name(w9.CELLS[0]) == "ph0|top20-natr3h-gate0.33"
    assert w9.cell_name(w9.CELLS[1]) == "ph0|top20-natr3h-nogate"
    assert w9.cell_name(w9.CELLS[-1]) == "ph750|top20-natr6h-nogate"
    for pi, ph in enumerate(w9.PHASES):
        for s, (N, H) in enumerate(w9.SELS):
            for g in (0, 1):
                c = w9.CELLS[w9.flat(pi, s, g)]
                assert c[:3] == (ph, N, H) and c[3] == w9.SHARES[g]
    assert w9.SHARES == (0.33, 0.0)


# ---------------------------------------------------------------------------------------------- 2. the reading rule
def tables(dd, ddm, money, lower_hit=True):
    """SUM and NL for every selector cell (the same numbers for each), its ungated list and L0 / L1 over the four phases; dd / ddm = the cell's realised / marked drawdown by phase, L1 = 14 / 20."""
    S, N = [], []
    for i, ph in enumerate(A.PH):
        for key, d_, m_, mo in ((A.L0, 50.0, 55.0, 110.0), (A.L1, 14.0, 20.0, 100.0)):
            S.append(dict(phase_ms=ph, cell=key, fills=1000, dd_max=d_, dd_coin="PTBUSDT", dd_mtm_max=m_, money_pct_L1_same_phase=mo, dd_base_coins=d_, dd_new_coins=5.0))
        for sel, _label in A.SELS:
            for key, d_, m_, mo in ((A.SU[sel], 60.0, 65.0, 200.0), (A.SG[sel], dd[i], ddm[i], money[i])):
                S.append(dict(phase_ms=ph, cell=key, fills=1000, dd_max=d_, dd_coin="PTBUSDT", dd_mtm_max=m_, money_pct_L1_same_phase=mo, dd_base_coins=d_, dd_new_coins=5.0))
            for ref in (A.SU[sel], A.L1, A.L0):
                for excl in (A.UAI, "PTBUSDT"):
                    for mode in ("episode", "fill"):
                        for stat, obs, p5, p95 in (("episodes < -2 % ex-UAI", 10.0, 12.0 if lower_hit else 5.0, 20.0), ("ten worst episodes, loss pp ex-UAI", 30.0, 35.0 if lower_hit else 20.0, 50.0),
                                                   ("book dd % of book capital", 5.0, 6.0, 9.0), ("ex-UAI money $", 80.0, 60.0, 100.0)):
                            N.append(dict(phase_ms=ph, cell=A.SG[sel], ref=ref, excl=excl, mode=mode, q=0.2, stat=stat, obs=obs, p5=p5, p50=p5 + 1, p95=p95))
    return pd.DataFrame(S), pd.DataFrame(N)


def read(S, N):
    return A.read_rules(S, N).set_index("cell").loc[A.SG["top20-natr3h"]]


def test_selector_lowers_the_tail_when_below_r0_at_four_of_four_with_the_money():
    S, N = tables([10, 11, 12, 10], [15, 16, 17, 15], [95] * 4)
    r = read(S, N)
    assert r.reading.startswith("SELECTOR LOWERS THE TAIL")
    assert r.dd_real_below_L1 == "4 of 4" and r.dd_mtm_below_L1 == "4 of 4"
    assert r.money_ge_90_all_phases == "yes"
    assert r.lower_SU_episode_UAI == "4 of 4" and r.lower_SU_episode_worst == "4 of 4"


def test_below_the_tail_but_the_money_is_paid():
    S, N = tables([10, 11, 12, 10], [15, 16, 17, 15], [95, 95, 80, 95])
    r = read(S, N)
    assert r.reading.startswith("BELOW R0'S TAIL, money < 90 %")
    assert r.money_ge_90_all_phases == "no"


def test_gate_alone_is_not_beaten_above_and_mixed():
    S, N = tables([20, 21, 22, 20], [25, 26, 27, 25], [150] * 4, lower_hit=False)
    assert read(S, N).reading.startswith("GATE ALONE IS NOT BEATEN: tail above R0's at 4 of 4")
    S, N = tables([10, 21, 12, 20], [15, 26, 17, 25], [150] * 4)
    assert read(S, N).reading.startswith("GATE ALONE IS NOT BEATEN: mixed")
    S, N = tables([10, 11, 12, 10], [15, 16, 25, 15], [150] * 4)                   # marked tail above at one phase: not «below at 4 of 4»
    assert read(S, N).reading.startswith("GATE ALONE IS NOT BEATEN: mixed")


def test_no_null_marks_a_reference_with_fewer_fills():
    S, N = tables([10, 11, 12, 10], [15, 16, 17, 15], [95] * 4)
    N = N[N.ref == A.SU["top20-natr3h"]]                                            # only SU has a null; L1 and L0 have none (the cell has more fills)
    r = read(S, N)
    assert r.lower_L1_episode_UAI == "no null"
    assert r.lower_SU_episode_UAI == "4 of 4"


# ---------------------------------------------------------------------------------------------- 3. data
def _load(path):
    z = np.load(path, allow_pickle=True)
    cf = [str(x) for x in z["cfgs"]]
    cols = [str(c) for c in z["fcols"]]
    syms = [str(s) for s in z["syms"]]
    return z, cf, cols, syms


def _keys(F, cols, syms, coins=None):
    ci, ti, to, ni = cols.index("coin"), cols.index("t_in"), cols.index("t_out"), cols.index("net")
    out = []
    for r in F:
        s = syms[int(r[ci])]
        if coins is None or s in coins:
            out.append((s, round(float(r[ti])), round(float(r[to])), round(float(r[ni]), 4)))
    return sorted(out)


@pytest.mark.skipif(not (os.path.exists(SMOKE) and os.path.exists(R6C1) and os.path.exists(R6C2)), reason="smoke run or R6's stored runs absent (srv only)")
def test_ungated_phase0_is_r6_fill_by_fill():
    z, cf, cols, syms = _load(SMOKE)
    coins = {"AGTUSDT", "EVAAUSDT", "BTRUSDT", "THEUSDT"}
    for sel, path, k6 in SELS_R6:
        k9 = cf.index(f"ph0|{sel}-nogate")
        a = _keys(z["F"][z["F"][:, 0] == k9], cols, syms, coins)
        z6, cf6, cols6, syms6 = _load(path)
        b = _keys(z6["F"][z6["F"][:, 0] == k6], cols6, syms6, coins)
        assert len(a) > 0
        assert cf6[k6] == sel
        assert a == b, f"{sel}: {len(a)} fills here, {len(b)} in R6, only here {len(set(a) - set(b))}, only there {len(set(b) - set(a))}"


@pytest.mark.skipif(not os.path.exists(SMOKE), reason="smoke run absent (srv only)")
def test_gate_refuses_fills_of_the_list():
    z, cf, cols, syms = _load(SMOKE)
    for ph in (0, 250, 500, 750):
        for sel, _p, _k in SELS_R6:
            g = int((z["F"][:, 0] == cf.index(f"ph{ph}|{sel}-gate0.33")).sum())
            u = int((z["F"][:, 0] == cf.index(f"ph{ph}|{sel}-nogate")).sum())
            assert 0 < g < u, f"{ph} {sel}: gated {g}, ungated {u}"


@pytest.mark.skipif(not (os.path.exists(SMOKE) and os.path.exists(PH250)), reason="phase-250-alone run absent (srv only)")
def test_phase250_alone_equals_phase250_of_the_four_phase_pass():
    z, cf, cols, syms = _load(SMOKE)
    z1, cf1, cols1, syms1 = _load(PH250)
    coins = {"BTRUSDT", "THEUSDT"}                                                  # the coins of the phase-250-alone run
    for sel, _p, _k in SELS_R6:
        for gk in ("gate0.33", "nogate"):
            a = _keys(z["F"][z["F"][:, 0] == cf.index(f"ph250|{sel}-{gk}")], cols, syms, coins)
            b = _keys(z1["F"][z1["F"][:, 0] == cf1.index(f"ph250|{sel}-{gk}")], cols1, syms1, coins)
            assert len(a) > 0 and a == b, f"{sel} {gk}: {len(a)} against {len(b)}"
