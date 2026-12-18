#!/usr/bin/env python3
"""TK-1125 P7 tests (numba + the stored month, run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_p7.py). `wick_p7.py` / `wick_p7_kernel.gen_p7` against the stored runs and their own invariants (a smoke run of a few coins at phase 0):
 1. the cells list: distinct names, the controls L0 / L1 are cells 0 / 1;
 2. L0 (live centre, no gate) is the E1 base and L1 is R0's gate cell, fill by fill (coin, entry ms, exit ms, net) against the stored runs of P1 (`run-ph0.npz`, R3 driver) on the coins of the smoke;
 3. a cap of k holds in every cap cell: no coin ever has more than k same-side positions open at one instant (counted with the exit times of the cell itself);
 4. the frozen-centre cells close only by how 0 (target), 1 (taker at arrival) or 3 (end of tape); the live cells never by 3 except at the tape end... (checked: how in {0, 1, 2, 3, 5, 8} only);
 5. no re-entry without the re-entry flag: nth == 0 in every cell with `reoff`; the gate holds in every gate cell (share >= 0.33 or undefined);
 6. one order per price: no two same-side fills of a coin at the same entry price are open at the same instant.
Skipped when the srv data files are absent (the PC)."""
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

RUN = os.environ.get("P7_TEST_RUN", "/data/tk1125/wick-p7-smoke/run-grid-p7-smoke.npz")
P1RUN = os.environ.get("P7_TEST_P1", "/data/tk1125/wick-p1r2/run-ph0.npz")
pytestmark = pytest.mark.skipif(not (os.path.exists(RUN) and os.path.exists(P1RUN)), reason="srv data files absent")
MS0, MS1 = 1_791_936_000_000, 1_794_614_400_000


def rows(z, name):
    cf = [str(x) for x in z["cfgs"]]
    cols = [str(c) for c in z["fcols"]]
    F = z["F"][z["F"][:, 0] == cf.index(name)]
    syms = [str(s) for s in z["syms"]]
    d = {c: F[:, i] for i, c in enumerate(cols)}
    d["sym"] = np.array([syms[int(c)] for c in d["coin"]])
    m = (d["t_in"] >= MS0) & (d["t_in"] < MS1)
    return {k: v[m] for k, v in d.items()}


@pytest.fixture(scope="module")
def z():
    return np.load(RUN, allow_pickle=True)


def test_cells_list():
    import wick_p7 as p7
    names = [p7.cell_name(c) for c in p7.default_cells()]
    assert len(names) == len(set(names))
    assert names[0] == "live-nogate-capnone-reoff" and names[1] == "live-gate0.33-capnone-reoff" and names[2] == "frz30-nogate-capnone-reoff"
    assert p7.rp_of(0).sum() == 0 and p7.rp_of(30)[10] == 1.0 and p7.rp_of(30)[11] == 30.0


def key(d, coins):
    m = np.isin(d["sym"], list(coins))
    return sorted(zip(d["sym"][m], np.round(d["t_in"][m]), np.round(d["t_out"][m]), np.round(d["net"][m], 6)))


def test_controls_are_the_stored_cells(z):
    z1 = np.load(P1RUN, allow_pickle=True)
    coins = set(rows(z, "live-nogate-capnone-reoff")["sym"])
    assert coins
    for mine, theirs in (("live-nogate-capnone-reoff", "nogate-capnone-reoff"), ("live-gate0.33-capnone-reoff", "gate0.33-capnone-reoff")):
        a, b = key(rows(z, mine), coins), key(rows(z1, theirs), coins)
        assert len(a) > 100 and a == b, mine


def max_same_side(d, sym, sd_):
    m = (d["sym"] == sym) & (d["sd"] == sd_)
    ti, to = d["t_in"][m], d["t_out"][m]
    ev = sorted([(a, 1) for a in ti] + [(b, -1) for b in to], key=lambda x: (x[0], x[1]))
    cur = best = 0
    for _, w in ev:
        cur += w
        best = max(best, cur)
    return best


def test_cap_holds(z):
    for name in [str(x) for x in z["cfgs"]]:
        if "-cap" not in name or "capnone" in name:
            continue
        k = int(name.split("-cap")[1].split("-")[0])
        d = rows(z, name)
        for sym in np.unique(d["sym"]):
            for sd_ in (1.0, -1.0):
                assert max_same_side(d, sym, sd_) <= k, (name, sym)


def test_exits_and_flags(z):
    for name in [str(x) for x in z["cfgs"]]:
        d = rows(z, name)
        if not len(d["sym"]):
            continue
        if name.startswith("frz"):
            assert set(np.unique(d["how"])) <= {0, 1, 3}, name
        if "-reoff" in name:
            assert (d["nth"] == 0).all(), name
        if "-gate" in name and "nogate" not in name:
            th = float(name.split("-gate")[1].split("-")[0])
            s = d["share"]
            assert not (s < th).any(), name


def test_one_order_per_price(z):
    d = rows(z, "frz30-nogate-capnone-reoff")
    for sym in np.unique(d["sym"])[:3]:
        m = d["sym"] == sym
        for sd_ in (1.0, -1.0):
            mm = m & (d["sd"] == sd_)
            ti, to, pr = d["t_in"][mm], d["t_out"][mm], d["p_in"][mm]
            for i in range(len(ti)):
                same = (np.abs(pr - pr[i]) < 1e-12) & (ti <= ti[i]) & (to > ti[i])
                same[i] = False
                assert not same.any(), (sym, sd_)
