#!/usr/bin/env python3
"""TK-1125 E1 kernel tests (numba, run on srv): `walk_rule` with every parameter 0 is `wick_k8_kernel.exit_k8` with no take and no stop (= `exit_trade3`) on random paths; a stop and a take of the rule equal the K8 ones; the new exits obey their definitions."""
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_e1_kernel as ek
from wick_k8_kernel import exit_k8
from coin_fit import MK, TK, STEP

TICK = 0.01


def tape(seed, n=4000):
    rng = np.random.default_rng(seed)
    t = np.cumsum(rng.integers(1, 400, n)).astype(np.float64) + 1_000_000.0
    p = 100.0 + np.cumsum(rng.choice([-1, 0, 1], n, p=[0.35, 0.3, 0.35])) * TICK
    ns = int((t[-1] - t[0]) // STEP) + 5
    w0 = (int(t[0]) // STEP) * STEP
    gc = np.array([100.0 + 0.0 * k for k in range(ns)]) + np.cumsum(rng.normal(0, 0.003, ns))
    gc = np.round(gc / TICK) * TICK
    return t, p, gc, float(w0)


def entry(t, p, rng, sd):
    ie = int(rng.integers(50, len(t) - 600))
    ep = p[ie] + sd * 3 * TICK
    return ie, ep


@pytest.mark.parametrize("seed", range(12))
@pytest.mark.parametrize("sd", [1.0, -1.0])
def test_base_equals_k8(seed, sd):
    t, p, gc, w0 = tape(seed)
    rng = np.random.default_rng(100 + seed)
    for _ in range(30):
        ie, ep = entry(t, p, rng, sd)
        c = ep + sd * float(rng.integers(2, 40)) * TICK
        tgt = c
        dist = sd * (c - ep)
        a = ek.walk_rule(t, p, len(t), ie, ep, sd, TICK, 4.0, gc, w0, ep, tgt, dist, 0.05, np.zeros(ek.NP))
        b = exit_k8(t, p, len(t), ie, ep, tgt, sd, MK, TICK, 4.0, 1e15, 1, 1.0, ep, gc, w0, 1, 0.0, 0.0)
        assert a[0] == b[0] and a[2] == b[2] and abs(a[1] - b[1]) < 1e-12 and abs(a[3] - b[3]) < 1e-9 and abs(a[4] - b[4]) < 1e-9 and abs(a[5] - b[5]) < 1e-9


@pytest.mark.parametrize("seed", range(6))
def test_stop_and_take_equal_k8(seed):
    t, p, gc, w0 = tape(seed)
    rng = np.random.default_rng(7 + seed)
    for sd in (1.0, -1.0):
        for _ in range(30):
            ie, ep = entry(t, p, rng, sd)
            c = ep + sd * float(rng.integers(3, 40)) * TICK
            dist = sd * (c - ep)
            rp = np.zeros(ek.NP)
            rp[0] = 0.5
            a = ek.walk_rule(t, p, len(t), ie, ep, sd, TICK, 4.0, gc, w0, ep, c, dist, 0.05, rp)
            b = exit_k8(t, p, len(t), ie, ep, c, sd, MK, TICK, 4.0, 1e15, 1, 1.0, ep, gc, w0, 1, 0.0, 0.5 * dist)
            assert a[0] == b[0] and a[2] == b[2] and abs(a[3] - b[3]) < 1e-9
            rp = np.zeros(ek.NP)
            rp[1], rp[2] = 1.0, 0.5
            a = ek.walk_rule(t, p, len(t), ie, ep, sd, TICK, 4.0, gc, w0, ep, c, dist, 0.05, rp)
            b = exit_k8(t, p, len(t), ie, ep, c, sd, MK, TICK, 4.0, 1e15, 1, 1.0, ep, gc, w0, 1, 0.5 * dist, 0.0)
            assert a[0] == b[0] and a[2] == b[2] and abs(a[3] - b[3]) < 1e-9


def test_no_rule_exits_later_than_base():
    for seed in range(6):
        t, p, gc, w0 = tape(seed)
        rng = np.random.default_rng(seed)
        for sd in (1.0, -1.0):
            for _ in range(20):
                ie, ep = entry(t, p, rng, sd)
                c = ep + sd * float(rng.integers(3, 40)) * TICK
                dist = sd * (c - ep)
                base = ek.walk_rule(t, p, len(t), ie, ep, sd, TICK, 4.0, gc, w0, ep, c, dist, 0.05, np.zeros(ek.NP))
                for rp in ([0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0.25, 0.5, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 2, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0.5, 1, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0, 0.25, 0], [0, 0, 0, 0, 0, 0, 0, 0, 0, 1.0]):
                    r = ek.walk_rule(t, p, len(t), ie, ep, sd, TICK, 4.0, gc, w0, ep, c, dist, 0.05, np.array(rp, dtype=np.float64))
                    assert r[0] <= base[0]


def test_trailing_take_follows_the_worst_price():
    """A long: the price falls 10 ticks then bounces 4 ticks: the trailing take (i) at k x V = 3 ticks fills on the bounce (maker, worst + 3 ticks), long before the centre."""
    n = 60
    t = 1_000_000.0 + np.arange(n) * 100.0
    p = np.concatenate([np.full(5, 100.0), 100.0 - TICK * np.arange(1, 11), 100.0 - 10 * TICK + TICK * np.arange(1, 6), np.full(n - 20, 100.0 - 5 * TICK)])
    gc = np.full(200, 100.0 + 50 * TICK)
    rp = np.zeros(ek.NP)
    rp[5] = 3.0
    r = ek.walk_rule(t, p, n, 2, 100.0, 1.0, TICK, 4.0, gc, 1_000_000.0, 100.0, 100.0 + 50 * TICK, 50 * TICK, TICK, rp)
    assert r[2] == 10 and abs(r[1] - (100.0 - 10 * TICK + 3 * TICK)) < 1e-9


def test_cut_halves_and_keeps_the_rest():
    n = 400
    t = 1_000_000.0 + np.arange(n) * 100.0
    p = np.concatenate([np.full(5, 100.0), 100.0 - TICK * np.arange(1, 21), np.full(n - 25, 100.0 + 60 * TICK)])
    gc = np.full(400, 100.0 + 50 * TICK)
    rp = np.zeros(ek.NP)
    rp[9] = 0.2
    r = ek.walk_rule(t, p, n, 2, 100.0, 1.0, TICK, 4.0, gc, 1_000_000.0, 100.0, 100.0 + 50 * TICK, 50 * TICK, TICK, rp)
    b = ek.walk_rule(t, p, n, 2, 100.0, 1.0, TICK, 4.0, gc, 1_000_000.0, 100.0, 100.0 + 50 * TICK, 50 * TICK, TICK, np.zeros(ek.NP))
    assert r[6] == 1.0 and b[6] == 0.0 and r[3] < b[3]
