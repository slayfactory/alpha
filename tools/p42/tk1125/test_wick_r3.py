#!/usr/bin/env python3
"""TK-1125 R3 tests (numba + the stored month, run on srv). The kernel `gen_r3` against the E1 base and its own invariants:
 1. the control cell (no gate, no cap, no re-entry) is the E1 base fill by fill (key coin, entry ms, rung, side; net equal to 0.01 bps) on three coins;
 2. a cap of k holds: no coin ever has more than k same-side positions open at one instant (every cap cell);
 3. the gate holds: every fill of a gate cell has approach share >= the threshold or an undefined share (R60 <= 0);
 4. a re-entry fill follows a CENTRE exit of the same rung (how 0), at or after that exit (the next print: the same ms is possible); every cell without re-entry has nth == 0 only;
 5. the cells list: 22 distinct names.
Skipped when the srv data files are absent (the PC)."""
import os
import sys

import numpy as np
import pandas as pd
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

RUN = os.environ.get("R3_TEST_RUN", "/data/tk1125/wick-r3-smoke/run-smoke.npz")
REF = os.environ.get("R3_TEST_REF", "/data/tk1125/r3-ref/fills-base.csv.gz")
pytestmark = pytest.mark.skipif(not (os.path.exists(RUN) and os.path.exists(REF)), reason="srv data files absent")


@pytest.fixture(scope="module")
def run():
    import wick_r3_agg as a
    F, W, cells, cl = a.load_run(RUN)
    return F, W, cells, cl, a


def test_cells_list():
    import wick_r3 as r3
    names = [r3.cell_name(c) for c in r3.default_cells()]
    assert len(names) == 22 and len(set(names)) == 22


def test_control_is_the_e1_base(run):
    F, W, cells, cl, a = run
    x = F[F.cfg == cells.index("nogate-capnone-reoff")]
    bf = pd.read_csv(REF)
    bf = bf[bf.coin.isin(set(x.sym))]
    A = {(r.sym, int(r.t_in), int(r.rung), int(r.sd)): r.net for r in x.itertuples()}
    B = {(r.coin, int(r.t_in), int(r.rung), int(r.side)): r.net_bps for r in bf.itertuples()}
    assert set(A) == set(B)
    assert max(abs(A[k] - B[k]) for k in A) < 0.01
    assert (x.nth == 0).all()


def test_cap_holds(run):
    F, W, cells, cl, a = run
    for i, nm in enumerate(cells):
        if "-capnone" in nm:
            continue
        k = int(nm.split("-cap")[1].split("-")[0])
        for sym, g in F[F.cfg == i].groupby("sym"):
            assert a.max_same_side(g) <= k, (nm, sym)


def test_gate_holds(run):
    F, W, cells, cl, a = run
    for i, nm in enumerate(cells):
        x = F[F.cfg == i]
        if nm.startswith("gate"):
            th = float(nm.split("-")[0][4:])
            s = x.share.to_numpy()
            assert not (s < th).any(), nm
        else:
            assert len(x) > 0


def test_reentry_follows_a_centre_exit(run):
    F, W, cells, cl, a = run
    for i, nm in enumerate(cells):
        x = F[F.cfg == i]
        if nm.endswith("reoff") or "reoff-" in nm:
            assert (x.nth == 0).all(), nm
            continue
        for (sym, D, rung, sd), g in x.groupby(["sym", "D", "rung", "sd"]):
            g = g.sort_values("t_in")
            if len(g) < 2:
                continue
            tin, tout, how = g.t_in.to_numpy(), g.t_out.to_numpy(), g.how.to_numpy()
            assert (tin[1:] >= tout[:-1]).all(), (nm, sym)                # the next fill of the rung enters at the next print after the previous exit (the same ms is possible)
            assert (how[:-1] == 0).all(), (nm, sym)                        # and the previous exit was the centre exit
            assert list(g.nth.to_numpy().astype(int)) == list(range(len(g))), (nm, sym)
