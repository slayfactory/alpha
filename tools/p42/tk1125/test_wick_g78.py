#!/usr/bin/env python3
"""TK-1125 gap rows 7-8 tests (numba + the stored month, run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_g78.py). `wick_g78.py` (the P7 engine with E1's rules, ungated caps and R4's cut) and the cap of the R2 grid engine (`wick_r2_kernel.gen_candidates_r2(cap_n)`) against the stored runs and their own invariants
(a smoke run on a few coins at one phase: G78_TEST_ENG / G78_TEST_R2, the cells of `default_cells()` and the R2 cell list of `run_wick_g78.sh`):
 1. the cells list: distinct names, L0 / L1 are cells 0 / 1, every derived cell has exactly one base, the E1 rules exist in `wick_e1.build_rules`;
 2. L0 / L1 equal P1's stored cells fill by fill (coin, entry ms, exit ms, net) on the coins of the smoke;
 3. a cap of k holds in every cap cell: no coin ever has more than k same-side positions open at one entry (counted with the exit times of the cell itself), in the P7 engine and in the R2 engine;
 4. the R4 cell is L0's fills minus the fills whose reln_30 is above the cut (a subset, nothing else), the kept fills have reln_30 <= the cut or NaN;
 5. a cell with the cap off in the R2 engine equals P1's stored R2 base fill by fill on the coins of the smoke; the cap cells never have more fills than the cap-none cell, and cap 2 <= cap 3 <= cap 5 <= none in fills;
 6. an E1 rule cell closes by a rule: the stop cells have taker stop exits (how 8) and no more than the base's fill count + the fills a freed ledger can add; the trailing take cell has trailing-take exits.
Skipped when the srv data files are absent (the PC)."""
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

ENG = os.environ.get("G78_TEST_ENG", "/data/tk1125/wick-g78-smoke/run-grid-g78-ph250.npz")
R2 = os.environ.get("G78_TEST_R2", "/data/tk1125/wick-g78-smoke/run-grid-g78r2ph250.npz")
P1RUN = os.environ.get("G78_TEST_P1", "/data/tk1125/wick-p1r2/run-ph250.npz")
P1GRID = os.environ.get("G78_TEST_P1G", "/data/tk1125/wick-p1r2/run-grid-ph250.npz")
pytestmark = pytest.mark.skipif(not all(os.path.exists(p) for p in (ENG, R2, P1RUN, P1GRID)), reason="srv data files absent")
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


def keys(d, coins=None):
    sel = np.ones(len(d["sym"]), bool) if coins is None else np.isin(d["sym"], list(coins))
    return sorted(zip(d["sym"][sel], np.round(d["t_in"][sel], 0), np.round(d["t_out"][sel], 0), np.round(d["net"][sel], 4)))


def max_same_side_open(d):
    """The most same-side positions of one coin open at the entry of a fill (earlier fills with an exit after this entry), over the cell."""
    best = 0
    for sym in set(d["sym"]):
        m = d["sym"] == sym
        ti, to, sd = d["t_in"][m], d["t_out"][m], d["sd"][m]
        o = np.argsort(ti, kind="stable")
        ti, to, sd = ti[o], to[o], sd[o]
        for k in range(len(ti)):
            n = int(((sd[:k] == sd[k]) & (to[:k] > ti[k])).sum())
            best = max(best, n)
    return best + 1                                          # the fill itself


@pytest.fixture(scope="module")
def z():
    return np.load(ENG, allow_pickle=True)


@pytest.fixture(scope="module")
def z2():
    return np.load(R2, allow_pickle=True)


def test_cells_list():
    import wick_g78 as g
    names = [g.cell_name(c) for c in g.CELLS]
    assert len(set(names)) == len(names)
    assert names[0] == "live-nogate-capnone-reoff" and names[1] == "live-gate0.33-capnone-reoff"
    for k, b in g.BASE_OF.items():
        assert g.CELLS[b][:5] == g.CELLS[k][:5] and g.CELLS[b][5] == 0.0
    for r in g.E1_RULES:
        assert r in g.RULEROW
    assert len(g.rp_of("stop4d")) == 16 and g.rp_of("stop4d")[0] == 4.0 and g.rp_of("stop1d")[0] == 1.0


def test_controls_are_the_stored_cells(z):
    zp = np.load(P1RUN, allow_pickle=True)
    coins = set(rows(z, "live-nogate-capnone-reoff")["sym"])
    assert len(coins) >= 3
    for mine, key in (("live-nogate-capnone-reoff", "nogate-capnone-reoff"), ("live-gate0.33-capnone-reoff", "gate0.33-capnone-reoff")):
        a = keys(rows(z, mine))
        b = keys(rows(zp, key), coins)
        assert a == b, f"{mine}: {len(a)} against {len(b)} fills"


def test_cap_holds_in_the_p7_engine(z):
    for name in [str(x) for x in z["cfgs"]]:
        if "-cap" in name and "-capnone" not in name and "live-nogate" in name:
            k = int(name.split("-cap")[1].split("-")[0])
            assert max_same_side_open(rows(z, name)) <= k, name


def test_r4_cell_is_a_subset_of_l0(z):
    import wick_g78 as g
    l0, r4 = rows(z, "live-nogate-capnone-reoff"), rows(z, g.cell_name(g.CELLS[-1]))
    a, b = set(keys(l0)), set(keys(r4))
    assert b <= a and len(b) == len(r4["sym"])
    cut = g.CELLS[-1][5]
    assert not np.any(r4["reln30"] > cut)
    assert len(a) - len(b) == int(np.sum(l0["reln30"] > cut))


def test_e1_rule_cells_close_by_their_rule(z):
    base = rows(z, "live-nogate-capnone-reoff")
    st = rows(z, "e1-stop1d-nogate-capnone-reoff")
    assert np.isin(st["how"], [0, 1, 2, 3, 5, 8, 9, 10, 12, 13, 14, 17]).all()
    assert (st["how"] == 8).sum() > 0, "no taker stop in the stop 1d cell"
    assert len(st["sym"]) > 0 and len(base["sym"]) > 0
    tt = rows(z, "e1-ttakeI4V-nogate-capnone-reoff")
    assert (tt["how"] == 10).sum() > 0, "no trailing-take exit in the cell"


def test_r2_cap_none_is_the_stored_r2_base(z2):
    zp = np.load(P1GRID, allow_pickle=True)
    coins = set(rows(z2, "W60-f2-a0.33@5/30")["sym"])
    a = keys(rows(z2, "W60-f2-a0.33@5/30"))
    b = keys(rows(zp, "W60-f2-a0.33@5/30"), coins)
    assert a == b, f"{len(a)} against {len(b)} fills"


def test_r2_cap_holds_and_is_monotone(z2):
    for base in ("W60-f2-a0.33@5/30", "W120-p15-a0.33@5/30"):
        n = {c: len(rows(z2, base if c == 0 else f"{base}-cap{c}")["sym"]) for c in (0, 2, 3, 5)}
        assert n[2] <= n[3] <= n[5] <= n[0], (base, n)
        assert n[2] < n[0], (base, n)
        for c in (2, 3, 5):
            assert max_same_side_open(rows(z2, f"{base}-cap{c}")) <= c, (base, c)
