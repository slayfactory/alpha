"""TK-1125 P7b tables stage: the reading rule of `wick_p7b_agg.read_rules` on hand-built tables, and the stage end to end on a stored P7 run (one phase, 20 null draws).

Run on srv (numpy + pandas):  /data/tk592/venv/bin/python -m pytest -q test_wick_p7b.py
The end-to-end test needs the stored P7 run (P7B_TEST_P7, default /data/tk1125/wick-p7), P1's (P7B_TEST_P1, /data/tk1125/wick-p1r2) and a root with e1-exit-grid/base-per-coin.csv (P7B_TEST_ROOT, /data/tk1125/p7b-root); it is skipped when one is missing.
"""
import os
import subprocess
import sys

import numpy as np
import pandas as pd
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
os.environ.setdefault("P7_PHASES", "0,250,500,750")
import wick_p7b_agg as A

P7R = os.environ.get("P7B_TEST_P7", "/data/tk1125/wick-p7")
P1R = os.environ.get("P7B_TEST_P1", "/data/tk1125/wick-p1r2")
ROOT = os.environ.get("P7B_TEST_ROOT", "/data/tk1125/p7b-root")
CELL = "live-gate0.33-cap2-reoff"


def tables(dd, ddm, fills, money, same=False, p5_hit=True, p95_hit=False):
    """SUM and NL for one cell and the control L1 over the four phases; the cell's episode null has p5 above / below the observed number."""
    S, N = [], []
    for i, ph in enumerate(A.PH):
        for key, d_, m_, f_, mo, sm in ((A.L0, 40.0, 50.0, 2000, 110.0, False), (A.L1, 14.0, 20.0, 1400, 100.0, True), (CELL, dd[i], ddm[i], fills[i], money[i], same)):
            S.append(dict(phase_ms=ph, cell=key, fills=f_, same_fills_as_L1=sm, dd_max=d_, dd_coin="PTBUSDT", dd_mtm_max=m_, money_pct_L1_same_phase=mo))
        for ref in (A.L1, A.L0):
            for excl in (A.UAI, "PTBUSDT"):
                for mode in ("episode", "fill"):
                    for stat, obs, p5, p95 in (("episodes < -2 % ex-UAI", 10.0, 12.0 if p5_hit else 5.0, 20.0), ("ten worst episodes, loss pp ex-UAI", 30.0, 35.0 if p5_hit else 20.0, 50.0),
                                               ("book dd % of book capital", 5.0, 6.0, 9.0), ("ex-UAI money $", 120.0 if p95_hit else 80.0, 60.0, 100.0)):
                        N.append(dict(phase_ms=ph, cell=CELL, ref=ref, excl=excl, mode=mode, q=0.2, stat=stat, obs=obs, p5=p5, p50=p5 + 1, p95=p95))
    return pd.DataFrame(S), pd.DataFrame(N)


def read(S, N):
    return A.read_rules(S, N, [A.L0, A.L1, CELL]).set_index("cell").loc[CELL]


def test_cuts_the_tail_when_below_l1_and_lower_than_the_null_at_four_of_four():
    S, N = tables([10, 11, 12, 10], [15, 16, 17, 15], [900] * 4, [95] * 4)
    r = read(S, N)
    assert r.reading == "CUTS THE TAIL"
    assert r.lower_L1_episode_UAI == "4 of 4" and r.lower_L1_episode_worst == "4 of 4"
    assert r.money_ge_90_all_phases == "yes"


def test_below_the_tail_but_not_lower_than_a_random_refusal():
    S, N = tables([10, 11, 12, 10], [15, 16, 17, 15], [900] * 4, [60] * 4, p5_hit=False)
    r = read(S, N)
    assert r.reading == "BELOW R0'S TAIL, not LOWER than a random refusal"
    assert r.money_ge_90_all_phases == "no"


def test_equal_to_l1_and_only_adds_money():
    S, N = tables([14] * 4, [20] * 4, [1400] * 4, [100] * 4, same=True)
    assert read(S, N).reading == "EQUAL TO L1 (the cell never binds)"
    S, N = tables([15, 16, 17, 18], [21] * 4, [1300] * 4, [130] * 4, p5_hit=False, p95_hit=True)
    assert read(S, N).reading == "ONLY ADDS MONEY"


def test_more_fills_than_l1_has_no_null():
    S, N = tables([14, 14, 14, 14.5], [20] * 4, [1500] * 4, [130] * 4)
    N = N[N.ref != A.L1].copy()
    r = read(S, N)
    assert r.reading.startswith("no null (more fills than L1)")


@pytest.mark.skipif(not (os.path.exists(f"{P7R}/run-grid-p7-ph0.npz") and os.path.exists(f"{P1R}/run-ph0.npz") and os.path.exists(f"{ROOT}/e1-exit-grid/base-per-coin.csv")), reason="stored P7 / P1 runs not here")
def test_the_stage_runs_end_to_end_on_a_stored_run(tmp_path):
    env = dict(os.environ, P7_PHASES="0", P1_NDRAW="20")
    p = subprocess.run([sys.executable, os.path.join(HERE, "wick_p7b_agg.py"), P7R, P1R, ROOT, str(tmp_path)], env=env, capture_output=True, text=True, timeout=1200)
    assert p.returncode == 0, p.stderr[-2000:]
    chk = pd.read_csv(tmp_path / "control-check.csv")
    assert chk.equal_fill_by_fill.all() and len(chk) == 2
    summ = pd.read_csv(tmp_path / "summary-phase-cell.csv")
    assert {A.L0, A.L1} <= set(summ.cell)
    assert (summ.dd_max > 0).all() and np.isfinite(summ.dd_mtm_max).all()
    for f in ("tables.md", "per-coin-tables.md", "reading-by-cell.csv", "null-phase-cell.csv", "episodes.csv.gz", "fills-by-phase-cell.csv.gz"):
        assert (tmp_path / f).stat().st_size > 0
