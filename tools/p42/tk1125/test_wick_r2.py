"""Tests of the TK-1125 R2 kernels on synthetic tapes (both clocks): every new argument off = the base fill by fill (`wick_e1_kernel.gen_candidates`, `wick_r1_kernel.place_pass` / `machines_r1`); the floor in %, the depth gate in V and the approach share gate
obey their definitions (a plain re-count of the sliding windows); the shares written to the fill row are the plain ones. Run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_r2.py"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst as wb
import wick_h6 as h6
import wick_e1_kernel as ek
import wick_r1_kernel as rk
import wick_r2_kernel as k2
from coin_fit import STEP, grid_filter

wb.WINDOWS_S = (5, 10, 20, 30, 60, 120)
T0 = 1.79e12
TICK = 0.01
LAT = 4.0
LAD = np.array([0.5, 1.0, 2.0, 4.0])
SHP = ((5, 30), (10, 60), (20, 120))


def tape(seed=3, calm_s=2400, bursts=2):
    """10 prints a second of a flat price, then `bursts` fast drops of 1.2 (a 1-s range far above sigma) that return within a minute (the same shape as the R1 tests)."""
    rng = np.random.default_rng(seed)
    t, p = [], []
    tt = T0
    for _ in range(calm_s * 10):
        tt += int(rng.integers(50, 150))
        t.append(tt)
        p.append(100.0 + round(float(rng.normal(0, 0.004)) / TICK) * TICK)
    for b in range(bursts):
        for k in range(30):
            tt += 50
            t.append(tt)
            p.append(round(100.0 - 1.2 * (k + 1) / 30, 2))
        for k in range(600):
            tt += 100
            t.append(tt)
            p.append(round(98.8 + 1.2 * (k + 1) / 600 + float(rng.normal(0, 0.003)), 2))
        for k in range(300 if b + 1 < bursts else 400):
            tt += int(rng.integers(50, 150)) if b + 1 < bursts else 100
            t.append(tt)
            p.append(100.0 + round(float(rng.normal(0, 0.004)) / TICK) * TICK if b + 1 < bursts else 100.0)
    return np.array(t, dtype=np.float64), np.array(p, dtype=np.float64)


# ---------------------------------------------------------------- the event clock
def cs(t, p, tau=5_000.0):
    return rk.centre_sigma(t, p, tau, rk.CLIP, rk.SIG_WIN, rk.SIG_WARM, rk.SIG_FLOOR)


def alloc(cap, nr):
    return (np.zeros(cap, np.int64), np.zeros(cap, np.int64), np.zeros(cap), np.zeros(cap), np.zeros(cap), np.zeros((cap, 2 * nr)), np.zeros(cap), np.zeros(cap), np.zeros(cap), np.zeros((cap, 3)))


def place2(t, p, i0, i1, hold=1000.0, leg=10_000.0, dfloor=0.0, fpct=0.0, dmaxv=0.0, shp=-1, shth=0.0, tau=5_000.0, cap=500):
    c, sg = cs(t, p, tau)
    pl = alloc(cap, len(LAD))
    stat = np.zeros(1)
    sel = np.ones(i1 - i0, np.int8)
    npl = k2.place_pass_r2(t, p, c, sg, i0, i1, sel, hold, LAT, rk.GATE_K, LAD, TICK, dfloor, fpct, dmaxv, shp, shth, rk.RANGE_WIN, leg, k2.SHW, *pl, stat)
    return c, sg, npl, pl, stat


def test_event_off_equals_r1():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    i1 = len(t)
    for leg in (10_000.0, 30_000.0):
        for dfloor in (0.0, 1.0):
            c, sg = cs(t, p)
            nr = len(LAD)
            pa = alloc(500, nr)
            a = rk.place_pass(t, p, c, sg, i0, i1, np.ones(i1 - i0, np.int8), 1000.0, LAT, rk.GATE_K, LAD, TICK, dfloor, rk.RANGE_WIN, leg, *pa[:9])
            c2, sg2, b, pb, stat = place2(t, p, i0, i1, leg=leg, dfloor=dfloor)
            assert a == b and a > 0
            for x, y in zip(pa[:9], pb[:9]):
                assert np.array_equal(x[:a], y[:b], equal_nan=True)
            # the fills
            nrej1, nrej2 = np.zeros(2, np.int64), np.zeros(2, np.int64)
            o1, o2 = np.zeros((40, 20)), np.zeros((40, 23))
            lg = (np.zeros((2, rk.KMAX)), np.zeros((2, rk.KMAX)), np.zeros(2, np.int64))
            n1 = rk.machines_r1(t, p, c, 5000.0, i0, i1, a, *pa[:9], 1000.0, nr, TICK, LAT, 600_000.0, 0, *lg, o1, 0, nrej1)
            n2 = k2.machines_r2(t, p, c, 5000.0, i0, i1, b, *pb, 1000.0, nr, TICK, LAT, 600_000.0, 0, *lg, o2, 0, nrej2)
            assert n1 == n2
            assert np.array_equal(o1[:n1], o2[:n2, :20], equal_nan=True)
            assert int(stat[0]) == int(np.isfinite(pb[5][:b]).sum())


def test_event_floor_and_depth_gate():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    i1 = len(t)
    c, sg, n0, p0, _ = place2(t, p, i0, i1)
    nr = len(LAD)
    cnt0 = int(np.isfinite(p0[5][:n0]).sum())
    for fpct in (0.001, 0.003, 0.01):
        c, sg, n, pl, stat = place2(t, p, i0, i1, fpct=fpct)
        for k in range(n):
            for key in range(2 * nr):
                L = pl[5][k, key]
                if L == L:
                    sd = 1.0 if key < nr else -1.0
                    assert sd * (pl[6][k] - L) >= fpct * pl[6][k] - 1e-12
        assert int(stat[0]) <= cnt0 or n != n0
    for dmaxv in (1.0, 2.0, 3.0):
        c, sg, n, pl, stat = place2(t, p, i0, i1, dmaxv=dmaxv)
        for k in range(n):
            for key in range(2 * nr):
                L = pl[5][k, key]
                if L == L:
                    sd = 1.0 if key < nr else -1.0
                    assert sd * (pl[6][k] - L) <= dmaxv * pl[8][k] + 1e-12


def plain_share(t, p, j, ws, wl):
    a = (t > t[j] - ws * 1000.0) & (t <= t[j])
    b = (t > t[j] - wl * 1000.0) & (t <= t[j])
    return (p[a].max() - p[a].min()) / (p[b].max() - p[b].min())


def test_event_share_gate_and_row():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    i1 = len(t)
    c, sg, n0, p0, _ = place2(t, p, i0, i1)
    assert n0 > 0
    for k in range(n0):                                            # the shares of a placement are the plain ones
        j = int(p0[0][k])
        for q, (ws, wl) in enumerate(SHP):
            assert abs(p0[9][k, q] - plain_share(t, p, j, ws, wl)) < 1e-9
    for q, (ws, wl) in enumerate(SHP):
        for th in (0.2, 0.6, 0.95):
            c, sg, n, pl, stat = place2(t, p, i0, i1, shp=q, shth=th)
            for k in range(n):
                assert plain_share(t, p, int(pl[0][k]), ws, wl) >= th - 1e-12
                assert pl[9][k, q] >= th - 1e-12
    # a gate nobody passes places nothing; a gate everybody passes (th 0) is the base
    c, sg, n, pl, stat = place2(t, p, i0, i1, shp=1, shth=1.01)
    assert n == 0
    c, sg, n, pl, stat = place2(t, p, i0, i1, shp=1, shth=0.0)
    assert n == n0


def test_event_fill_rows_carry_shares():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    i1 = len(t)
    c, sg, n, pl, stat = place2(t, p, i0, i1, fpct=0.001)
    nrej = np.zeros(2, np.int64)
    out = np.zeros((40, 23))
    lg = (np.zeros((2, rk.KMAX)), np.zeros((2, rk.KMAX)), np.zeros(2, np.int64))
    m = k2.machines_r2(t, p, c, 5000.0, i0, i1, n, *pl, 1000.0, len(LAD), TICK, LAT, 600_000.0, 0, *lg, out, 0, nrej)
    assert m > 0
    for r in out[:m]:
        j = int(np.searchsorted(t, r[13]))
        assert t[j] == r[13]
        for q, (ws, wl) in enumerate(SHP):
            assert abs(r[20 + q] - plain_share(t, p, j, ws, wl)) < 1e-9


# ---------------------------------------------------------------- the grid
def grid_window(t, p, W=10):
    w0 = (int(t[0]) // STEP) * STEP
    ns = (int(t[-1]) - w0) // STEP + 1
    y, c, sg = grid_filter(t, p, w0, ns)
    ns1 = len(c)
    sel = np.ones(ns1, np.int8)
    r1, r10 = wo.move_ranges(t, p, w0, ns1)
    feats = wb.burst_features(t, p, w0, ns1, y, c)
    act = wo.gate_mask(sel, r1, sg, 1.5)
    lb, lu = wb.rung_arrays(dict(h6.S13, W=W), feats, y, c, sg)
    send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, ns1)
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    i1 = len(t)
    return dict(t=t, p=p, i0=i0, i1=i1, w0=w0, y=y, c=c, sg=sg, lb=np.ascontiguousarray(lb), lu=np.ascontiguousarray(lu), act=act, send=send, smin=smin, smax=smax, feats=feats)


def run_grid(g, dfloor, gs, dmaxv=0.0, act=None):
    led = (np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64))
    cand = np.zeros((256, len(k2.CAND_COLS)))
    nrej = np.zeros(2, np.int64)
    a = g["act"] if act is None else act
    nc = k2.gen_candidates_r2(g["t"], g["p"], g["i0"], g["i1"], g["w0"], g["y"], g["c"], gs, g["lb"], g["lu"], dfloor, dmaxv, a, g["send"], g["smin"], g["smax"], LAD, TICK, LAT, *led, cand, nrej)
    return cand[:nc].copy()


def test_grid_off_equals_e1():
    t, p = tape(bursts=2)
    g = grid_window(t, p)
    for dfloor in (0.0, 1.5):
        led = (np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64))
        cand = np.zeros((64, 14))
        nrej = np.zeros(2, np.int64)
        nc = ek.gen_candidates(g["t"], g["p"], g["i0"], g["i1"], g["w0"], g["y"], g["c"], g["sg"], g["lb"], g["lu"], dfloor, g["act"], g["send"], g["smin"], g["smax"], LAD, TICK, LAT, 0.25, 600_000.0, *led, cand, nrej)
        mine = run_grid(g, dfloor, g["sg"])
        assert nc > 0 and len(mine) == nc
        assert np.array_equal(cand[:nc], mine[:, :14], equal_nan=True)


def test_grid_floor_pct_and_depth_gate():
    t, p = tape(bursts=2)
    g = grid_window(t, p)
    base = run_grid(g, 0.0, g["sg"])
    assert len(base) > 0
    for fl in (0.05, 0.2):
        gs = np.ascontiguousarray(fl / 100.0 * g["c"])
        r = run_grid(g, 1.0, gs)
        d = r[:, 1] * (r[:, 6] - r[:, 4])
        assert (d >= fl / 100.0 * r[:, 6] - 1e-9).all()
    for dm in (1.0, 2.0, 3.0):
        r = run_grid(g, 0.0, g["sg"], dmaxv=dm)
        d = r[:, 1] * (r[:, 6] - r[:, 4])
        assert (d <= dm * r[:, 8] + 1e-9).all() and len(r) <= len(base)


def test_grid_share_mask_is_causal_and_gates():
    t, p = tape(bursts=2)
    g = grid_window(t, p)
    base = run_grid(g, 0.0, g["sg"])
    f = g["feats"]
    Rb = f[60][2]
    sh = np.where(Rb > 0, f[10][2] / np.where(Rb > 0, Rb, 1.0), np.nan)
    for th in (0.2, 0.6):
        act = np.where(sh >= th, g["act"], 0).astype(g["act"].dtype)
        r = run_grid(g, 0.0, g["sg"], act=act)
        sec = r[:, 10].astype(int)
        assert (sh[sec] >= th - 1e-12).all() and len(r) <= len(base)
