#!/usr/bin/env python3
"""TK-988 plant test (prereg Gates 1, critic C1): synthetic stores of known fate through the SAME code (`drv.process` = price_entries / entry_fill / run_trades),
every fill price, time, exit kind and net compared with a hand computation in plain arithmetic. Prints `plant: n checks, m mismatches`.

Scenarios (long, ask wall c = k340, L = 13.50, NATR 1 % → N = 13.5 ticks, tick 0.01, px[k] = 10 + 0.01 k):
  S1 wall eaten, price runs to the target: M / I / L fills and net; L pricing b unfilled (the queue is read on the later row, prints counted from it)
  S2 wall pulled (x1) at +5 s, bids fall at +10 s: W exits x1 at the bid walk, P exits by the hard stop; L unfilled, not «ran»
  S3 price falls away at +8 s: stop for both sets (tie order: stop first)
  S4 straight run, no sells at our price: L unfilled + «ran»; M to the target
  S5 wall refilled to 300 coins a level at +3 s: x2; P set reaches the 60-min cap
  S6 wall consumed at +2 s, bids back under the wall at +4 s: x3
  S7 the ask drops onto our price on the first row after the arrival: L pricing b is a taker fill at the ask (crossed), M pricing b prices the new row
  S8 (Amendment 2, 7b) a hole opens at +20 s: the trade is censored — kind 7 on the last grid time before the hole, taker exit on the pre-hole book, floor = stop; a target print inside the hole is not seen
  S9 the same at the end of the store day (no hole span)
  S10 (Amendment 2, 7a) covered_win: [t − 10 s, t + 65 s] against spans / store day edges
  S4 / S2 `ran` comes from the minute bars (m + 1 … m + 60)
"""
import os
import sys
import types

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import drv  # noqa: E402
from sim import INF  # noqa: E402

T = 100_000
TICK = 0.01
NK = 600
PX = 10.0 + TICK * np.arange(NK)
P = lambda k: 10.0 + 0.01 * k  # noqa: E731
S_ = dict(tick=TICK, k0=1000, kmin=0, d0=0, t_hi=86_400_000, bad=[], cut=INF)
L_, NAT = 13.50, 1.0
N_ = NAT / 100 * L_
WALL_K = [338, 339, 340, 341, 342]
S0 = sum(190 * P(k) for k in WALL_K)


def store(rows, prints):
    """rows: (t, 'a' | 'b', k, q) ; prints: (t, k, qty, sell)."""
    rows = sorted(rows, key=lambda r: r[0])
    prints = sorted(prints, key=lambda r: r[0])
    n = len(rows)
    rs = np.zeros(n + 1, bool)
    rs[0] = True
    tk = np.array([p[1] for p in prints], np.int64)
    A = dict(bt=np.array([r[0] for r in rows], np.int64), bk=np.array([r[2] for r in rows], np.int64), bq=np.array([r[3] for r in rows], np.float64),
             bbid=np.array([r[1] == "b" for r in rows], np.bool_), rs=rs, at=np.array([500], np.int64), alo=np.array([0], np.int64),
             ahi=np.array([NK - 1], np.int64), px=PX, koff=1e6, tr_t=np.array([p[0] for p in prints], np.int64), tr_k=tk,
             tr_q=np.array([p[2] for p in prints], np.float64), tr_sell=np.array([p[3] for p in prints], np.bool_), tr_p=PX[tk] if len(tk) else np.zeros(0))
    return A


def base_rows():
    r = [(1000, "b", 330, 50.0)] + [(1000, "b", k, 500.0) for k in range(320, 330)]
    r += [(1000, "a", 335, 100.0), (1000, "a", 336, 200.0), (1000, "a", 337, 100.0)] + [(1000, "a", k, 190.0) for k in WALL_K]
    r += [(1000, "a", k, 200.0) for k in range(343, 351)]
    return r


def run_up(t, extra_bid=343):
    """asks 330..343 eaten, price now at 343 / 344."""
    return [(t, "a", k, 0.0) for k in range(330, 344)] + [(t, "b", extra_bid, 500.0), (t, "a", 344, 200.0)]


def fall(t):
    return [(t, "b", k, 0.0) for k in range(321, 331)]


def job(kind, **kw):
    j = dict(sym="PLANT", day="2026-01-01", ep=1, kind=kind, d=1, th0=True, th1=True, s0=False, s1=False, wage=20_000, entered=True, clean=True, t_g=T, band=1, natr=NAT, L=L_, S0=S0, bd=0,
             x=-30.0, c=340, side=1, wall=True, t_end_ep=INF, t_cancel_ep=INF, t_reach=INF)
    j.update(kw)
    return j


# ---- hand arithmetic
def entry_walk(asks, amt=2500.0):
    got = qty = 0.0
    for p, q in asks:
        take = min(q, (amt - got) / p)
        got += take * p
        qty += take
        if got >= amt - 1e-12:
            break
    return got / qty, qty


def sell_walk(bids, qty):
    got, left = 0.0, qty
    for p, q in bids:
        t = min(q, left)
        got += t * p
        left -= t
        if left <= 1e-12:
            break
    return got / qty


M_AVG, M_QTY = entry_walk([(P(335), 100.0), (P(336), 200.0)])
BIDS0 = [(P(330), 50.0), (P(329), 500.0), (P(328), 500.0)]
STOP_PX = M_AVG - N_
TGT = P(364)
chk = []


def ck(name, got, exp, tol=1e-9):
    ok = (got == exp) if not isinstance(exp, float) else (got is not None and abs(got - exp) <= tol * max(1.0, abs(exp)))
    chk.append((name, ok, got, exp))


def rec(recs, kind, tag, base=0):
    r = [x for x in recs if x["kind"] == kind and x["tag"] == tag and x["base"] == base]
    assert len(r) == 1, (kind, tag, len(r))
    return r[0]


def net(px_in, px_out, fin, fout, d=1):
    return d * (px_out / px_in - 1) * 1e4 - fin - fout


def go(rows, prints, jobs, S=None, ran_bar=False):
    h = np.full(300, 13.0)
    if ran_bar:
        h[3] = 13.60          # minute 3 is inside m + 1 … m + 60 of t_g = 100 s (minute 1)
    lv = types.SimpleNamespace(m0=0, n=300, h=h, l=np.full(300, 13.0))
    D = types.SimpleNamespace(A=store(rows, prints), S=S or S_, lv=lv)
    return drv.process(D, jobs)


def main():
    # ---- S1
    rows = base_rows() + [(T + 1001, "b", 330, 50.0), (T + 2001, "b", 330, 50.0)] + run_up(T + 20_000)
    prints = [(T + 1000, 330, 100.0, True), (T + 2000, 330, 140.0, True), (T + 30_000, 366, 10.0, False)]
    rs = go(rows, prints, [job("M"), job("I"), job("L")])
    for kd in ("M", "I"):
        for tag in ("a", "b"):
            r = rec(rs, kd, tag)
            ck(f"S1 {kd}{tag} fill px", r["px"], M_AVG)
            for st in ("P", "W"):
                ck(f"S1 {kd}{tag} {st} target", r[f"k{st}"], 6)
                ck(f"S1 {kd}{tag} {st} net", r[f"net{st}"], net(M_AVG, TGT, 3.5, 1.4))
                ck(f"S1 {kd}{tag} {st} t", r[f"tx{st}"], T + 30_000)
    ck("S1 I b wall stands", rec(rs, "I", "b")["wall_stands_b"], True)
    r = rec(rs, "L", "a")
    qL = 2500.0 / P(330)
    ck("S1 La fill px", r["px"], P(330))
    ck("S1 La t_fill", r["t_fill"], T + 2000)
    ck("S1 La taker", r["taker"], False)
    ck("S1 La net", r["netP"], net(P(330), TGT, 1.4, 1.4))
    r = rec(rs, "L", "b")
    ck("S1 Lb unfilled (queue read on the later row, prints counted from it)", r["status"], "unfilled")
    ck("S1 Lb partial", r["partial"], True)
    assert qL + 50 > 140
    # ---- S2 (wall pulled at +5 s, bids fall at +10 s)
    rows = base_rows() + [(T + 5000, "a", k, 0.0) for k in WALL_K] + fall(T + 10_000)
    rs = go(rows, [], [job("M", t_end_ep=T + 5000, t_cancel_ep=T + 5000), job("L", t_end_ep=T + 5000, t_cancel_ep=T + 5000)])
    r = rec(rs, "M", "a")
    ck("S2 W x1 kind", r["kW"], 1)
    ck("S2 W x1 t", r["txW"], T + 5000)
    ck("S2 W x1 net", r["netW"], net(M_AVG, sell_walk(BIDS0, M_QTY), 3.5, 3.5))
    ck("S2 P stop kind", r["kP"], 4)
    ck("S2 P stop t (a row at +10 s is seen from the grid point +10.1 s: rows t < t_g)", r["txP"], T + 10_100)
    ck("S2 P stop net", r["netP"], net(M_AVG, P(320), 3.5, 3.5))
    ck("S2 stop price rule", STOP_PX > P(320) > STOP_PX - 0.1, True)
    r = rec(rs, "L", "a")
    ck("S2 L unfilled", r["status"], "unfilled")
    ck("S2 L not ran", r["ran"], False)
    # ---- S3 (stop with the wall standing)
    rows = base_rows() + fall(T + 8000)
    rs = go(rows, [], [job("M")])
    r = rec(rs, "M", "a")
    for st in ("P", "W"):
        ck(f"S3 {st} stop kind (tie: stop first)", r[f"k{st}"], 4)
        ck(f"S3 {st} stop t", r[f"tx{st}"], T + 8100)
        ck(f"S3 {st} stop net", r[f"net{st}"], net(M_AVG, P(320), 3.5, 3.5))
    # ---- S4 (straight run, L never filled, ran)
    rows = base_rows() + run_up(T + 20_000)
    prints = [(T + 25_000, 352, 10.0, False), (T + 40_000, 366, 10.0, False)]
    rs = go(rows, prints, [job("M", t_reach=T + 20_000), job("L", t_reach=T + 20_000)], ran_bar=True)
    r = rec(rs, "L", "a")
    ck("S4 L unfilled", r["status"], "unfilled")
    ck("S4 L ran", r["ran"], True)
    r = rec(rs, "M", "a")
    ck("S4 M target", r["kP"], 6)
    ck("S4 M net", r["netP"], net(M_AVG, TGT, 3.5, 1.4))
    # ---- S5 (refill → x2, P to the cap)
    rows = base_rows() + [(T + 3000, "a", k, 300.0) for k in WALL_K]
    rs = go(rows, [], [job("M")])
    r = rec(rs, "M", "a")
    ck("S5 W x2 kind", r["kW"], 2)
    ck("S5 W x2 t", r["txW"], T + 3100)
    ck("S5 W x2 net", r["netW"], net(M_AVG, sell_walk(BIDS0, M_QTY), 3.5, 3.5))
    ck("S5 P cap kind", r["kP"], 5)
    ck("S5 P cap t", r["txP"], T + 3_600_100)
    # ---- S6 (consumed, back under)
    rows = base_rows() + [(T + 2000, "a", k, 0.0) for k in range(335, 343)] + [(T + 2000, "b", 342, 500.0), (T + 4000, "b", 342, 0.0)]
    rs = go(rows, [], [job("M")])
    r = rec(rs, "M", "a")
    ck("S6 W x3 kind", r["kW"], 3)
    ck("S6 W x3 t", r["txW"], T + 4100)
    ck("S6 W x3 net", r["netW"], net(M_AVG, sell_walk(BIDS0, M_QTY), 3.5, 3.5))
    # ---- S7 (C1: the ask drops onto our price on the first row after the arrival)
    rows = base_rows() + [(T + 10, "b", 330, 0.0), (T + 10, "a", 330, 400.0)] + [(T + 20_000, "a", k, 0.0) for k in range(330, 344)] + [(T + 20_000, "b", 343, 500.0),
                                                                                                                                     (T + 20_000, "a", 344, 200.0)]
    prints = [(T + 30_000, 366, 10.0, False)]
    rs = go(rows, prints, [job("M"), job("L")])
    r = rec(rs, "L", "b")
    ck("S7 Lb crossed", r["crossed"], True)
    ck("S7 Lb taker fill at the ask", r["px"], P(330))
    ck("S7 Lb taker", r["taker"], True)
    ck("S7 Lb t_fill", r["t_fill"], T + 11)
    ck("S7 Lb net", r["netP"], net(P(330), TGT, 3.5, 1.4))
    ck("S7 La rests (no crossing at the arrival)", rec(rs, "L", "a")["status"], "unfilled")
    r = rec(rs, "M", "b")
    ck("S7 Mb prices the new row", r["px"], P(330))
    ck("S7 Ma prices the arrival", rec(rs, "M", "a")["px"], M_AVG)
    # ---- S8 (7b: a hole opens at T + 120 s; the target print at +130 s lies inside it)
    t_hole = T + 120_000
    t_c = T + 100 * ((t_hole - 4 - 1 - T) // 100)
    rows = base_rows() + [(T + 50, "b", 329, 500.0)] + run_up(T + 125_000)     # the T + 50 row has the same size: pricing b sees the same book
    prints = [(T + 130_000, 366, 10.0, False)]
    rs = go(rows, prints, [job("M")], S=dict(S_, bad=[(t_hole, t_hole + 10_000)]))
    r = rec(rs, "M", "a")
    for st in ("P", "W"):
        ck(f"S8 {st} censored kind", r[f"k{st}"], 7)
        ck(f"S8 {st} censored t (last grid time before the hole)", r[f"tx{st}"], t_c)
        ck(f"S8 {st} censored net (taker out on the pre-hole book)", r[f"net{st}"], net(M_AVG, sell_walk(BIDS0, M_QTY), 3.5, 3.5))
        ck(f"S8 {st} floor = stop", r[f"nets{st}"], -N_ / M_AVG * 1e4 - 3.5 - 3.5)
    # ---- S9 (the store day ends at T + 200 s)
    t_c = T + 100 * ((T + 200_000 - 4 - 1 - T) // 100)
    rs = go(base_rows(), [], [job("M")], S=dict(S_, t_hi=T + 200_000))
    r = rec(rs, "M", "a")
    ck("S9 P end of day kind", r["kP"], 7)
    ck("S9 P end of day t", r["txP"], t_c)
    # ---- S10 (7a window)
    t = 500_000
    cw = lambda bad, **kw: bool(drv.covered_win(np.array([t]), dict(S_, bad=bad, **kw))[0])  # noqa: E731
    ck("S10 clear", cw([]), True)
    ck("S10 span starts at t + 65 s", cw([(t + 65_000, t + 70_000)]), False)
    ck("S10 span starts after t + 65 s", cw([(t + 65_001, t + 70_000)]), True)
    ck("S10 span ends at t − 10 s", cw([(t - 20_000, t - 10_000)]), False)
    ck("S10 span ends before t − 10 s", cw([(t - 20_000, t - 10_001)]), True)
    ck("S10 span inside", cw([(t + 1000, t + 2000)]), False)
    ck("S10 store day ends inside the window", cw([], t_hi=t + 64_999), False)
    ck("S10 store day ends at t + 65 s", cw([], t_hi=t + 65_000), True)
    ck("S10 store day starts inside the window", cw([], d0=t - 9_999), False)
    ck("S10 t_hole_after: first span after t", drv.t_hole_after(dict(S_, bad=[(900, 950), (700, 800)]), 600), 700)
    ck("S10 t_hole_after: none → end of the day", drv.t_hole_after(S_, 600), 86_400_000)
    bad = [c for c in chk if not c[1]]
    for name, ok, got, exp in bad:
        print("MISMATCH", name, "got", got, "expected", exp)
    print(f"plant: {len(chk)} checks, {len(bad)} mismatches")
    return len(bad)


if __name__ == "__main__":
    sys.exit(1 if main() else 0)
