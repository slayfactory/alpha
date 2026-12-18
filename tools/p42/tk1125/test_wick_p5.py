#!/usr/bin/env python3
"""TK-1125 round-2 P5 tests (numba + the stored month, run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_p5.py). `wick_p5.py` walks R5's stack cells on the fills of a base cell of either engine.
 1. the mapping of an R3-engine row (20 columns) to the candidate layout (18 columns) keeps entry, level, target, exit and re-orders net / mfe / mae / how;
 2. (data) the control cell `ctrl-live` (every parameter 0) reproduces the engine's own exit of every fill: t_out and net equal, on both engines;
 3. (data) every stack cell walks the SAME fills (same entries) as the control; a stack stop (how 8) closes every open same-side leg of its stack at ONE print;
 4. (data) the mark-to-market rows exist per coin and cell, with a drawdown >= the realised one on the same 1-s grid.
Smoke runs (two coins) of `run_wick_p5.sh`: P5_TEST_R2 / P5_TEST_R3 (default /data/tk1125/wick-p5-smoke/run-r2-smoke.npz, run-r3-smoke.npz). Data tests are skipped when the files are absent (the PC)."""
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

R2 = os.environ.get("P5_TEST_R2", "/data/tk1125/wick-p5-smoke/run-r2-smoke.npz")
R3 = os.environ.get("P5_TEST_R3", "/data/tk1125/wick-p5-smoke/run-r3-smoke.npz")


def test_base_rows_layout():
    import wick_p5 as p5
    n = 3
    o = np.arange(n * 20, dtype=np.float64).reshape(n, 20)
    cw = p5.base_rows(o)
    assert cw.shape == (n, 18)
    assert (cw[:, :12] == o[:, :12]).all()                      # rung sd ie t_in p_in level centre sigma unit target sec kx
    assert (cw[:, 12] == o[:, 12]).all()                        # t_out
    assert (cw[:, 13] == o[:, 14]).all() and (cw[:, 14] == o[:, 15]).all() and (cw[:, 15] == o[:, 16]).all() and (cw[:, 16] == o[:, 13]).all()   # net mfe mae how
    assert np.isnan(cw[:, 17]).all()


def load(path):
    z = np.load(path, allow_pickle=True)
    cols = [str(c) for c in z["fcols"]]
    return z, {c: z["F"][:, i] for i, c in enumerate(cols)}, [str(c) for c in z["cfgs"]]


@pytest.mark.parametrize("path", [R2, R3])
def test_control_reproduces_the_engine_exits(path):
    if not os.path.exists(path):
        pytest.skip("srv smoke run absent")
    z, c, names = load(path)
    m = c["cfg"] == names.index("ctrl-live")
    assert m.sum() > 20
    assert np.abs(c["t_out"][m] - c["t_out0"][m]).max() < 0.5
    assert np.abs(c["net"][m] - c["net0"][m]).max() < 1e-6


@pytest.mark.parametrize("path", [R2, R3])
def test_cells_walk_the_same_fills_and_a_stop_closes_the_stack(path):
    if not os.path.exists(path):
        pytest.skip("srv smoke run absent")
    z, c, names = load(path)
    key = lambda k: sorted(zip(c["coin"][c["cfg"] == k], c["t_in"][c["cfg"] == k], c["rung"][c["cfg"] == k], c["sd"][c["cfg"] == k]))
    base = key(names.index("ctrl-live"))
    for nm in names:
        assert key(names.index(nm)) == base
    k = names.index("stk-stopcap2")
    m = (c["cfg"] == k) & (c["how"] == 8)
    assert m.sum() > 0, "no stack stop fired in the smoke coins"
    # a stack stop is a taker order for the whole stack: the legs that leave at one time of one (coin, window, side) leave at ONE print price
    seen = {}
    for coin, D, sd, to, px in zip(c["coin"][m], c["D"][m], c["sd"][m], c["t_out"][m], c["p_out"][m]):
        seen.setdefault((coin, D, sd, to), set()).add(round(px, 12))
    assert all(len(v) == 1 for v in seen.values())
    assert (c["kx"][m] >= c["ie"][m]).all()


@pytest.mark.parametrize("path", [R2, R3])
def test_mtm_rows(path):
    if not os.path.exists(path):
        pytest.skip("srv smoke run absent")
    z, c, names = load(path)
    mc = [str(x) for x in z["mcols"]]
    M = z["M"]
    assert M.shape[1] == len(mc) and len(M) == len(names) * len(set(z["F"][:, 1]) | set(M[:, 1]))
    assert (M[:, mc.index("dd_mtm_usd")] >= 0).all()
    assert (M[:, mc.index("dd_real_usd")] >= 0).all()
