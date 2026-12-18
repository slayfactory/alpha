"""Tests of wick_r1_page.py (TK-1125 R1, the event-clock overlay of the trades-app layer wk-r1) on the synthetic tape of test_wick_r1.py: the knots of the centre stay within 2 eps of the centre at every print and keep the placement
prints exactly; the stored integers decode (as lib/bars.ts decodeCentre / lib/bands.ts decodePlacements do) to the stored centre and the stored level of the fill; a wrong centre / level is counted as not equal; the exporter treats r1 as an
event layer. numpy + numba only. Run: python -m pytest -q test_wick_r1_page.py"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_r1_page as pg
import wick_trades_export as w
from test_wick_r1 import LAD, TICK, places, tape

PRE, POST, Q = 300_000, 120_000, 32
TICK_E8 = int(round(TICK * 1e8))


def window():
    t, p = tape()
    i0 = int(np.searchsorted(t, t[0] + 2300_000))
    c, sg, npl, pl = places(t, p, i0, len(t), hold=pg.HOLD_MS, tau=pg.TAU_MS)
    assert npl > 0
    pl_i, _ja, pl_te, _mn, _mx, pl_lvl, pl_cen, pl_sig, pl_unit = pl
    W = dict(t=t, c=c, tick=TICK, fl=1.0, nr=len(LAD), lad=LAD.copy(), lat=4.0, npl=int(npl), pl_i=pl_i[:npl].copy(), tp=t[pl_i[:npl]].copy(), te=pl_te[:npl].copy(), lvl=pl_lvl[:npl].copy(), cen=pl_cen[:npl].copy(),
             sig=pl_sig[:npl].copy(), unit=pl_unit[:npl].copy())
    return W


def a_fill(W, k=0, key=None, dt=300.0):
    """A fill of placement k on a placed rung: entry dt ms after the order is effective, exit 20 s later."""
    nr = W["nr"]
    if key is None:
        key = next(q for q in range(2 * nr) if W["lvl"][k, q] == W["lvl"][k, q])
    sd = 1 if key < nr else -1
    return dict(sd=float(sd), t_in=float(W["tp"][k] + W["lat"] + dt), t_out=float(W["tp"][k] + W["lat"] + dt + 20_000), centre=float(W["cen"][k]), level=float(W["lvl"][k, key]), mult=float(W["lad"][key % nr])), key


def test_thin_knots_bound_and_forced():
    rng = np.random.default_rng(5)
    n = 5000
    t = np.cumsum(rng.integers(1, 40, n)).astype(np.float64)
    c = 100.0 + np.cumsum(rng.normal(0, 0.0004, n))
    eps = 0.002
    force = np.zeros(n, np.bool_)
    force[[10, 777, 3333]] = True
    k = pg.thin_knots(c, 0, n, eps, force)
    assert k[0] == 0 and k[-1] == n - 1 and (np.diff(k) > 0).all() and force[[10, 777, 3333]].all() and np.isin([10, 777, 3333], k).all()
    err = np.abs(np.interp(t, t[k], c[k]) - c)
    assert err.max() <= 2 * eps + 1e-12
    assert len(k) < n / 3                                           # it thins: a random walk of 0.0004 a print against eps 0.002
    ka = pg.thin_knots(c, 100, 900, eps, force[100:900])
    assert ka[0] == 100 and ka[-1] == 899


def test_fill_overlay_encodes_the_stored_centre_and_level():
    W = window()
    f, key = a_fill(W)
    ctr, bd, chk = pg.fill_overlay(W, f, TICK_E8, PRE, POST, Q)
    assert chk["found"] == chk["cen_exact"] == chk["cen_page"] == chk["lvl_exact"] == chk["lvl_page"] == chk["lvl_near"] == 1
    tt, v = pg.decode_ctr(ctr)                                      # lib/bars.ts decodeCentre
    u = ctr["u"]
    i = int(np.flatnonzero(tt == W["tp"][0])[0])
    assert abs(v[i] - f["centre"]) <= u / 2 * (1 + 1e-9) + 1e-9 * abs(f["centre"])
    pt, L = pg.decode_band(bd)                                      # lib/bands.ts decodePlacements
    assert pt[bd["fp"]] == W["tp"][0] and abs(L[bd["fp"], key] - f["level"]) <= 1e-6 * TICK
    assert bd["k"] == "P" and bd["fs"] == (1 if f["sd"] > 0 else -1) and bd["fm"] == f["mult"] and bd["n"] == len(pt) and chk["n_pl"] == bd["n"]
    assert (np.diff(pt) >= pg.HOLD_MS).all()                        # the next decision is not before the placement + H
    # the knots follow the centre of the engine at every print of the window to 2 eps + the quantum
    a = int(np.searchsorted(W["t"], f["t_in"] - PRE, "left"))
    b = int(np.searchsorted(W["t"], f["t_out"] + POST, "right"))
    err = np.abs(np.interp(W["t"][a:b], tt, v) - W["c"][a:b])
    assert err.max() <= 2 * pg.THIN_FRAC * TICK + u / 2 + 1e-12
    assert chk["n_knots"] == len(tt) < (b - a) / 3
    assert tt[0] == W["t"][a] and tt[-1] == W["t"][b - 1]


def test_other_placements_and_a_sell_rung():
    W = window()
    nr = W["nr"]
    for k in range(W["npl"]):
        for key in (q for q in range(2 * nr) if W["lvl"][k, q] == W["lvl"][k, q]):
            f, _ = a_fill(W, k, key)
            ctr, bd, chk = pg.fill_overlay(W, f, TICK_E8, PRE, POST, Q)
            assert chk["found"] == chk["cen_page"] == chk["lvl_page"] == 1, (k, key)


def test_wrong_centre_or_level_is_not_equal():
    W = window()
    f, key = a_fill(W)
    _c, _b, chk = pg.fill_overlay(W, dict(f, centre=f["centre"] * (1 + 1e-6)), TICK_E8, PRE, POST, Q)
    assert chk["found"] == 1 and chk["cen_exact"] == 0 and chk["cen_page"] == 0 and chk["lvl_page"] == 1
    _c, _b, chk = pg.fill_overlay(W, dict(f, level=f["level"] + TICK), TICK_E8, PRE, POST, Q)
    assert chk["lvl_exact"] == 0 and chk["lvl_page"] == 0 and chk["lvl_near"] == 1 and chk["cen_page"] == 1
    _c, _b, chk = pg.fill_overlay(W, dict(f, t_in=f["t_in"] + 20_000, t_out=f["t_out"] + 20_000), TICK_E8, PRE, POST, Q)     # 20 s later: no order, or another ladder with another centre
    assert chk["found"] == 0 or (chk["cen_exact"] == 0 and chk["lvl_exact"] == 0)
    _c, _b, chk = pg.fill_overlay(W, dict(f, t_in=float(W["t"][-1]) + 600_000, t_out=float(W["t"][-1]) + 700_000), TICK_E8, PRE, POST, Q)     # after the tape
    assert chk["found"] == 0 and _c is None
    _c, _b, chk = pg.fill_overlay(W, dict(f, mult=3.0), TICK_E8, PRE, POST, Q)                                                 # not a rung of the ladder
    assert chk["found"] == 0


def test_exporter_treats_r1_as_an_event_layer():
    assert "r1" in w.EVENT_LAYERS and "r1" in w.LAYERS
    bs = w.band_spec_of("r1", dict(rungs=dict(kind="burst", fam="V", mult=[0.5, 1.0]), gate=dict(w=1, k=1.5)))
    assert bs["kind"] == "P" and bs["mult"] == [0.5, 1.0]
    assert w.band_spec_of("e2", dict(rungs=dict(kind="burst", fam="V", mult=[0.5]), gate=dict(w=1, k=1.5)))["kind"] == "V"       # the other layers stay on the grid
    assert w.CTR_Q == Q and w.BK_PRE_MS == PRE and w.BK_POST_MS == POST
