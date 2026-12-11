#!/usr/bin/env python3
"""TK-992 step 2 (defs-v3 + v4): second-break entry on the stabbed stratum, barrier model on ticks + mirror twin + G2 gate on the original first entries.
Run on srv: python3 second_break.py [--selftest]   Output /data/tk992/out/second_break.json + stdout."""
import csv, datetime as dt, json, os, sys, collections
import numpy as np
sys.path.insert(0, "/data/tk990/code/tools/p42")
FEE = 6.3          # bps a round trip (taker 3,5 x 2, minus 10 % refund)
SLIP = 1.0         # bps a market leg (engine)
W = 3_600_000


def first_pass(P, sign, stop, ret, take):
    """sign -1 short (stop / return above, take below), +1 long (mirror). Returns (kind, idx) of the first barrier hit on the print array."""
    if sign < 0:
        hs, hr, ht = P >= stop, P >= ret, P <= take
    else:
        hs, hr, ht = P <= stop, P <= ret, P >= take
    n = len(P)
    i = [int(np.argmax(h)) if h.any() else n for h in (hs, hr, ht)]
    j = min(i)
    if j == n:
        return "none", n - 1
    if i[0] == j or (i[1] == j and hs[j]):
        return "stop", j
    return ("return", j) if i[1] == j else ("take", j)


def bps_net(sign, p0, kind, pexit, natr):
    """net bps of one re-entry: gross of the leg + fees + slips; take = LOWER bound 0,5 NATR (half at take 1, rest at breakeven), G3."""
    if kind == "take":
        g = 0.5 * natr * 1e4
        return g - FEE - 2 * SLIP
    g = sign * (pexit - p0) / p0 * 1e4            # short (sign -1): a fall (pexit < p0) is a gain; long mirrored
    return g - FEE - 2 * SLIP


def run_case(T, P, ext, ref_trig, sign, natr, ret_line, X=None):
    """trigger = first print beyond ref_trig (below for short, above for long) after ext within W; fill = first print >= trig + 4 ms, price x (1 -/+ 1 bp)."""
    m = (T > ext) & (T <= ext + W)
    t, p = T[m], P[m].astype(np.float64)
    if len(p) == 0:
        return None
    hit = (p < ref_trig) if sign < 0 else (p > ref_trig)
    if not hit.any():
        return dict(kind="notrig")
    k = int(np.argmax(hit))
    f = np.searchsorted(t, t[k] + 4, "left")
    if f >= len(p):
        return dict(kind="nofill")
    p0 = p[f] * (1 + sign * 1e-4)
    end = np.searchsorted(t, t[f] + W, "right")
    pp = p[f + 1:end] if f + 1 < end else p[f:f + 1]
    stop = p0 * (1 - sign * 0.025)
    kind, j = first_pass(pp, sign, stop, ret_line, p0 * (1 + sign * natr))
    pe = pp[j] * (1 - sign * 1e-4) if kind in ("stop", "return") else pp[j]
    net = bps_net(sign, p0, kind, pe, natr)
    return dict(kind=kind, p0=p0, pe=pe, net=net, trig_ms=int(t[k]), hold=int(t[min(f + 1 + j, len(t) - 1)] - t[f]), cool=bool(t[k] - ext < 300_000))


def selftest():
    P = np.array([100, 99.9, 100.2, 98.0, 103.0])
    assert first_pass(np.array([100., 100.3, 100.6, 99.0]), -1, 102.5, 100.5, 99.0) == ("return", 2)
    assert first_pass(np.array([100., 99.0, 103.0]), -1, 102.5, 100.5, 99.0) == ("take", 1)
    assert first_pass(np.array([100., 103.0, 99.0]), -1, 102.5, 100.5, 99.0) == ("stop", 1)
    assert first_pass(np.array([100., 100.4, 99.5]), -1, 102.5, 100.5, 99.0)[0] == "none"
    assert first_pass(np.array([100., 101.0, 99.0]), +1, 97.5, 99.8, 101.0) == ("take", 1)
    assert bps_net(-1, 100.0, "return", 100.5, 0.005) < 0 and bps_net(-1, 100.0, "return", 99.0, 0.005) > 0 and bps_net(+1, 100.0, "return", 99.5, 0.005) < 0
    print("selftest ok")


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        selftest(); sys.exit(0)
    print("main not written yet: see kb/task/TK-992.md Step 2 handoff")
