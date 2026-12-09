#!/usr/bin/env python3
"""TK-968 P-3 (amendment 11c, Fable T2; amendment 13: critic fix on PS-1297): the TIGHTER stop after a stop-coming fire — a POST-HOC table from the frames, no engine run («post-hoc, не движок»).
For the 12 fire cells of the stop-be family (q1 `stopfires`, label stop, range W / W ∪ W+ × set N / A × q 2 / 5 / 10 %, cells 301…312), per cell and year, over the fired base trades (lot-1
price, no slot knock-ons, fees not re-priced):
  · the stop at entry + X bps above the base entry price (X = 100 / 150; the base stop is 250 bps) from the fire frame on, per base class (stop / small / win) n and the estimated Δ $ per $1 500
    position, two cases:
      - ALREADY BEYOND at the fire: the fire frame's price is already ≥ entry + X → a stop placed through the price fills at the market: the exit is at the FIRE frame price, the loss is the fire's
        adverse bps (> X), Δ = −(fire bps) − (the base gross P&L); counted and printed SEPARATELY;
      - a LATER hit: the fire frame is inside the stop and a later frame (frames come every 250 ms; before the exit) reaches entry + X → the exit is at −X bps (labelled «без проскальзывания»: no
        slippage over the 250 ms frame step), Δ = −X bps − (the base gross P&L) (the stop saves the rest of the loss on a base stop, costs the gain on a base win);
  · the Δ $ is printed per BASE class on SEPARATE lines for every cell · year · rule (X 100, X 150, return): stops saved $ / small-minus $ / wins cut $, each with n, and the total beside;
  · the exit at the entry price when the price RETURNS after the fire (the frame price ≤ the entry price before the exit): n returned per class and the estimated Δ $ = −(base gross P&L) of them.
It goes to the engine (with its own amendment) only if the table is positive in both years.

  python3 tight_stop.py <feature dir> <q dir with q1-fires.pkl> <out md> [--pre-d9 <merge mark>]      (srv; PYTHONPATH = /data/tk968/code/tk955)

`--pre-d9 <merge mark>` = the screening of the pre-D9 pair (critic R3, 09.12): `<feature dir>/frames.npz` MUST exist (the frames are never rebuilt from `<feature dir>/f`, which the D9 merge overwrote
for the 116 k > 1 setups) and must be OLDER than the mark (`/data/tk968/full2/.done-merge`); the fires of `<q dir>/q1-fires.pkl` must come from the same pass (the trade list of the frames equals
`q1["T"]`, and the (symbol, signal) keys equal when the pickle carries them); anything else stops with an error. The output header reads «pre-D9, post-hoc, не движок».
"""
import csv
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib968 as L  # noqa: E402
from cells import W25, W26, T0, ms  # noqa: E402

XS = (100, 150)  # bps above the entry price
MULT, POS = 5.0, 1500.0  # money = engine units × 5; the P-42 position $1 500
SETS2, QS = ("N", "A"), (2, 5, 10)


def base_money(ref="/data/tk951"):
    """(sym, signal epoch ms) -> dict(px, gross $, net $, kind) of the gate reference c5n."""
    out = {}
    for w in W25 + W26:
        b = ms(T0[w])
        for r in csv.DictReader(open(f"{ref}/{'y25' if w in W25 else 'y26'}/{w}/c5n/short-trades.csv")):
            out[(r["sym"], b + int(r["sig_ms"]))] = dict(px=int(r["entry_px_e8"]) / 1e8, gross=float(r["gross"]) * MULT, net=float(r["net"]) * MULT, kind=r["kind"])
    return out


def hit_class(p, px, x):
    """one fired base trade and one stop distance x (bps): p = the frame prices from the fire frame on (finite, time order, before the exit), px = the base entry price (a short: adverse = up).
    ('beyond', fire bps) — the fire frame's price is already ≥ entry + x: the exit is at the FIRE frame price; ('later', x) — the fire frame is inside the stop and a later frame reaches it: the
    exit is at −x (no slippage over the 250 ms frame step); (None, 0.0) — never hit."""
    if not len(p):
        return None, 0.0
    fire = 1e4 * (float(p[0]) / px - 1)
    if fire >= x:
        return "beyond", fire
    if len(p) > 1 and 1e4 * (float(p[1:].max()) / px - 1) >= x:
        return "later", float(x)
    return None, 0.0


def delta_usd(loss_bps, gross):
    """estimated Δ $ per $1 500 position of a hit trade: the stop's loss (bps of the position) replaces the base gross P&L."""
    return -loss_bps / 1e4 * POS - gross


def check_pre_d9(d, qd, F, T, q1, mark):
    """critic R3: the screening reads the pre-D9 frames file and nothing rebuilt from the overwritten `f/`; fail loudly otherwise."""
    fr = f"{d}/frames.npz"
    if not os.path.exists(fr):
        raise SystemExit(f"R3: {fr} is missing — the frames would be rebuilt from {d}/f, overwritten for the 116 D9 setups; refusing")
    if not os.path.exists(mark):
        raise SystemExit(f"R3: the merge mark {mark} is missing — cannot show that the frames predate the D9 merge")
    if not os.path.getmtime(fr) < os.path.getmtime(mark):
        raise SystemExit(f"R3: {fr} (mtime {os.path.getmtime(fr):.0f}) does not predate the merge mark {mark} ({os.path.getmtime(mark):.0f}) — not a pre-D9 pair")
    if q1["T"] != T:
        raise SystemExit(f"R3: the trade list of the frames differs from q1-fires.pkl in {qd} — not the same pass")
    if "keys" in q1 and [tuple(k) for k in q1["keys"]] != [(F.S[j]["sym"], F.S[j]["t"]) for j in T]:
        raise SystemExit(f"R3: the (symbol, signal) keys of q1-fires.pkl in {qd} differ from the frames' trades — not the same pass")


def cls(b):
    return "stop" if b["kind"] == "stop" else ("win" if b["net"] > 0 else "small")


CLASSES = ("stop", "small", "win")
CLASS_LINE = {"stop": "stops saved $", "small": "small-minus $", "win": "wins cut $"}  # Δ $ of the hit base stops (positive = the loss is cut) / base non-stop losses / base wins (negative = a gain is cut)


def new_tally():
    """per rule (later hit / already beyond at the fire, per X; return) and base class: [n, Δ $]."""
    z = lambda: {c: [0, 0.0] for c in CLASSES}  # noqa: E731
    return dict(later={x: z() for x in XS}, beyond={x: z() for x in XS}, ret=z(), fired=0)


def add_trade(t, k, p, px, gross):
    """one fired base trade of base class k: its frame prices p (fire frame first), entry price px, base gross $ → the tally. A hit goes to 'later' or 'beyond' (hit_class), a return to 'ret'."""
    t["fired"] += 1
    for x in XS:
        kind, loss = hit_class(p, px, x)
        if kind in ("later", "beyond"):
            t[kind][x][k][0] += 1
            t[kind][x][k][1] += delta_usd(loss, gross)
    if 1e4 * (float(p.min()) / px - 1) <= 0:
        t["ret"][k][0] += 1
        t["ret"][k][1] += -gross


def tally_rows(cell, yy, t):
    """the table lines of one cell and year: per rule (X 100, X 150, return) the Δ $ per BASE class on SEPARATE lines (stops saved $ / small-minus $ / wins cut $, each with n) and the total line.
    Columns: later hit n · Δ $ | already beyond at the fire n · Δ $ | all hits n · Δ $ (return: the all column only)."""
    out = []
    fm = lambda v: f"{v[0]} · {v[1]:+.0f}"  # noqa: E731
    for x in XS:
        for c in CLASSES + ("all",):
            if c == "all":
                lt, bd = [sum(t["later"][x][k][0] for k in CLASSES), sum(t["later"][x][k][1] for k in CLASSES)], [sum(t["beyond"][x][k][0] for k in CLASSES), sum(t["beyond"][x][k][1] for k in CLASSES)]
            else:
                lt, bd = t["later"][x][c], t["beyond"][x][c]
            out.append(f"| {cell} | {yy} | {t['fired']} | X {x} | {'**total**' if c == 'all' else CLASS_LINE[c]} | {fm(lt)} | {fm(bd)} | {fm([lt[0] + bd[0], lt[1] + bd[1]])} |")
    for c in CLASSES + ("all",):
        v = [sum(t["ret"][k][0] for k in CLASSES), sum(t["ret"][k][1] for k in CLASSES)] if c == "all" else t["ret"][c]
        out.append(f"| {cell} | {yy} | {t['fired']} | return | {'**total**' if c == 'all' else CLASS_LINE[c]} | — | — | {fm(v)} |")
    return out


def main(d, qd, outd, pre_d9_mark=None):
    if pre_d9_mark and not os.path.exists(f"{d}/frames.npz"):  # before Frames() could rebuild anything from f/
        raise SystemExit(f"R3: {d}/frames.npz is missing — the frames would be rebuilt from {d}/f, overwritten for the 116 D9 setups; refusing")
    F = L.Frames(d)
    S, ix = F.S, F.ix
    T = [j for j, r in enumerate(S) if r["ev"] == "trade" and r["src"] == "engine"]
    q1 = pickle.load(open(f"{qd}/q1-fires.pkl", "rb"))
    assert q1["T"] == T, "q1-fires.pkl and the frames come from different passes"
    if pre_d9_mark:
        check_pre_d9(d, qd, F, T, q1, pre_d9_mark)
    Bm = base_money()
    Nn = np.array([float(r["N"]) for r in S])
    Lp = np.array([float(r["L"]) for r in S])
    price = Lp[F.s] * (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[F.s] / 1e4) * (1 + F.X[:, ix["spread_bps"]].astype(float) / 2e4)
    lab = "pre-D9, post-hoc, не движок" if pre_d9_mark else "post-hoc, не движок"
    W = [f"# TK-968 P-3 — the tighter stop after a stop-coming fire (**{lab}**; amendment 11c, Fable T2; fire-price fix of the critic on PS-1297; Δ $ per base class on separate lines)\n",
         "Fired base trades of the 12 stop-be fire cells, lot-1 entry price, no slot knock-ons, fees not re-priced. Frames come every 250 ms. Per X: **later hit** = the fire frame is inside entry + X "
         "bps and a later frame (before the exit) reaches it → exit at −X («без проскальзывания»); **already beyond at the fire** = the fire frame's price is already ≥ entry + X → the exit is at the "
         "FIRE frame price (loss = the fire's adverse bps), counted separately. Δ $ per $1 500 position, estimated: a hit trade's loss − the base gross P&L. Each cell · year · rule has one line per BASE "
         "class: **stops saved $** (the base stops that were hit; positive = the loss is cut), **small-minus $** (base non-stop trades ≤ 0 $), **wins cut $** (base wins that were hit; negative = a gain "
         "is cut), each with n, and the total beside. Return = the frame price ≤ the entry price after the fire, the exit at the entry (≈ 0 gross) − the base gross P&L, same lines.\n",
         "| cell | year | fired | rule | base class line | later hit: n · Δ $ | already beyond at the fire: n · Δ $ | all hits: n · Δ $ |\n|---|---|---|---|---|---|---|---|"]
    tot, totb, totl, nbey, cls_tot = {}, {}, {}, {}, {}
    for ri, rng in enumerate(("W", "WW")):
        for si, st in enumerate(SETS2):
            for qi, q in enumerate(QS):
                c = 301 + ri * 6 + si * 3 + qi
                for yy in ("2025", "2026"):
                    f = q1["stopfires"][("stop", rng, st, q, yy)]
                    t = new_tally()
                    for a, tau in f.items():
                        j = T[a]
                        b = Bm.get((S[j]["sym"], S[j]["t"]))
                        if b is None:
                            continue
                        rr = F.rows(j)
                        rr = rr[(F.tau[rr] >= tau) & (F.tau[rr] + 4 < (S[j]["exit"] or 0)) & ~F.bad[rr]]
                        p = price[rr]
                        p = p[np.isfinite(p)]
                        if not len(p):
                            continue
                        add_trade(t, cls(b), p, b["px"], b["gross"])
                    W += tally_rows(f"{c} {rng} {st} q{q}", yy, t)
                    for x in XS:
                        dl = sum(t["later"][x][k][1] for k in CLASSES)
                        db = sum(t["beyond"][x][k][1] for k in CLASSES)
                        tot[(x, yy)] = tot.get((x, yy), 0.0) + dl + db
                        totl[(x, yy)] = totl.get((x, yy), 0.0) + dl
                        totb[(x, yy)] = totb.get((x, yy), 0.0) + db
                        nbey[(x, yy)] = nbey.get((x, yy), 0) + sum(t["beyond"][x][k][0] for k in CLASSES)
                        for k in CLASSES:
                            v = cls_tot.setdefault((x, yy, k), [0, 0.0])
                            v[0] += t["later"][x][k][0] + t["beyond"][x][k][0]
                            v[1] += t["later"][x][k][1] + t["beyond"][x][k][1]
    W.append("\nΣ of the estimated Δ $ over the 12 cells (a cell counts once per year; the cells overlap, so this is a sign check, not a money line) — total = later hits + already beyond at the fire: "
             + " · ".join(f"X {x} {yy} {tot[(x, yy)]:+.0f} (later {totl[(x, yy)]:+.0f} · beyond at the fire {totb[(x, yy)]:+.0f}, n {nbey[(x, yy)]})" for x in XS for yy in ("2025", "2026")) + "\n")
    W.append("Σ per base class over the 12 cells (n · Δ $, later hits + already beyond at the fire): " + " · ".join(
        f"X {x} {yy}: " + " / ".join(f"{CLASS_LINE[k]} {cls_tot[(x, yy, k)][0]} · {cls_tot[(x, yy, k)][1]:+.0f}" for k in CLASSES) for x in XS for yy in ("2025", "2026")) + "\n")
    open(outd, "w").write("\n".join(W) + "\n")
    print("\n".join(W[:3] + W[-3:]))


if __name__ == "__main__":
    a = sys.argv[1:]
    mark = None
    if "--pre-d9" in a:
        i = a.index("--pre-d9")
        mark = a[i + 1]
        a = a[:i] + a[i + 2:]
    main(*a[:3], pre_d9_mark=mark)
