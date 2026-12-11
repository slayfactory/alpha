#!/usr/bin/env python3
"""TK-991 round 2 (critic items 2 + 3), srv: python3 round2.py <p3 run root> <tape75> <entry_sec.json> <out.md>   (TK985_CODE; TK991_TICKFIX = entry_sec.json so the trades carry the tick-fixed entry bar)

Item 2: the picture BEFORE the entry — K1 / K2 / K3 complete (arm and fire) inside the 1 / 10 / 60 s before the fill (the entry bar holds only the prints at or before the fill): stops · small · wins, «из 100 такие сделки N стопов» against the base 42 of 616.
Item 3: K3 + ONE re-entry R1 (the engine's own entry again on the same level), model-free: R1 filled BEFORE the original exit: engine result of the trade + (R1 fill − fire exit price) − the extra round trip (2 taker legs 3,15 bps + cost c on each of the 2 extra market legs, c = 0 / 1 / 5 bps);
R1 not filled (or dead): the E8 result; filled after the original exit: counted apart, no money (E8 result). The twin (a plain timer exit from the ENTRY, same shape) gets the same R1. Limits: lot 2; the takes and the stop are the original trade's."""
from __future__ import annotations

import collections
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib as K  # noqa: E402
import counts as Cn  # noqa: E402

G = K.G_PRIMARY / 1e4
MONTHS = (153.0 + 317.0) / 30.44
CLS = ["stop", "small", "win"]
FEE_RT = 2 * K.FEE_TAKER                      # the extra round trip: the fire exit (taker) + the re-entry (taker), bps


def f2(x):
    return f"{x:+.2f}".replace(".", ",")


def f1(x):
    return f"{x:.1f}".replace(".", ",")


def before_picture(T, fix, W):
    out = {}
    for kind in ("K1", "K2", "K3"):
        for w in W:
            out[(kind, w)] = collections.Counter()
    for t in T:
        b = fix[t.id].get("before")
        lo, last = t.px["lo"].copy(), t.px["last"].copy()
        lo[t.ke], last[t.ke] = (b[0], b[3]) if b else (np.nan, np.nan)
        for w in W:
            a = t.ke - w
            if a < 0:
                continue
            hits = {"K2": K.stab_return(lo, last, a, t.ke + 1, t.P_cur, G), "K3": K.zone_bounce(lo, last, a, t.ke + 1, t.L, G, p0=a)}
            hits["K1"] = K.stab_return(lo, last, a, t.ke + 1, t.P_prev, G) if t.P_prev is not None else None
            for kind, r in hits.items():
                out[(kind, w)]["n"] += 1 if r else 0
                if r:
                    out[(kind, w)][t.cl] += 1
    return out


def r1_line(t, ctxs, natr, bar, c):
    """fire at `bar` (end of the bar) -> dict(cap, px_bps, r1 filled / before / gain_bps) or None when the fire is not before the original exit."""
    cp = Cn.cap(t, ctxs, bar)
    if cp is None:
        return None
    ent = t.ent_px / 1e8
    hi, lo, fi, la = (t.px[k] for k in ("hi", "lo", "first", "last"))
    r1 = K.reentry_engine(hi, lo, fi, la, bar, t.i0, t.L, t.E, G, natr, Cn.HORIZON)
    d = dict(id=t.id, cl=t.cl, mo=t.mo, base=t.pnl / 25.0, cap=cp["cf"] / 25.0, px_bps=(ent - cp["px"]) / ent * 1e4, filled=bool(r1.get("filled")), dead=bool(r1.get("dead")))
    d["before"] = bool(d["filled"] and (bar + r1["delay"]) < t.xe)
    d["gain_bps"] = d["px_bps"] - (ent - r1["f_raw"]) / ent * 1e4 if d["filled"] else None
    return d


def money(d, c):
    """result − base in % of the deposit for one fired trade under cost c (bps per extra market leg): (no re-entry E8 line, with R1)."""
    no = d["cap"] - d["base"] - 0.01 * c
    if d["before"]:
        wi = 0.01 * (d["gain_bps"] - FEE_RT - 2 * c)
        return no, wi
    return no, no


def main(root, tape, fixp, out):
    fix = json.load(open(fixp, encoding="utf-8"))
    T = K.load_trades(root, tape)
    natrs = {t.id: t.natr() for t in T}
    ctxs = Cn.Ctxs(tape)
    W = []
    o = W.append
    o("### P. Item 2 — the picture BEFORE the entry: K1 / K2 / K3 complete (arm and fire) inside the last 1 / 10 / 60 s before the fill (entry bar = prints at or before the fill); of 100 such trades N are stops, base 6,8 (42 of 616)\n")
    bp = before_picture(T, fix, (1, 10, 60))
    o("| kind | window | trades with the picture | stops · small · wins | of 100 such trades: stops / small / wins | share of the 616 |")
    o("|---|---|---|---|---|---|")
    for (kind, w), c in sorted(bp.items()):
        n = c["n"]
        o(f"| {kind} | {w} s | {n} | {c['stop']}·{c['small']}·{c['win']} | {f1(100 * c['stop'] / n) if n else '—'} / {f1(100 * c['small'] / n) if n else '—'} / {f1(100 * c['win'] / n) if n else '—'} | {f1(100 * n / len(T))} of 100 |")
    o(f"\nBase: stops {f1(100 * sum(1 for t in T if t.cl == 'stop') / len(T))} of 100, smalls {f1(100 * sum(1 for t in T if t.cl == 'small') / len(T))}, wins {f1(100 * sum(1 for t in T if t.cl == 'win') / len(T))}. 9 cells (3 kinds × 3 windows), an entry-side description, no money.\n")
    # item 3
    res = Cn.run_point(T, ctxs, natrs, "fix5", ("bps", 5.0))
    tmap = {t.id: t for t in T}
    sc = []
    for r in res["rows"]["K3"]:
        t = tmap[r["id"]]
        d = r1_line(t, ctxs, natrs[t.id], t.ke + r["fire"], 0)
        if d:
            sc.append(d)
    e_star, r_star = res["twin_par"]["K3"]
    tw = []
    for t in T:
        f = Cn.twin_fire(t, e_star, r_star)
        if f is None:
            continue
        d = r1_line(t, ctxs, natrs[t.id], f[1], 0)
        if d:
            tw.append(d)
    o("### Q. Item 3 — K3 + ONE re-entry R1 (the engine's own entry again on the same level), model-free, K0N + e, primary g 5 bps; twin beside\n")
    o(f"Rule: R1 fills BEFORE the original exit: result = engine result of the trade + (R1 fill − fire exit price) − extra round trip ({f2(FEE_RT)[1:]} bps fees + 2 × cost c on the two extra market legs); R1 not filled / dead: the E8 result (− c); R1 fills after the original exit: counted apart, E8 result, no R1 money. The headline column is c = 1 bp (the engine's market fills carry a 1-bp slip); c = 0 is not an engine line. Limits with their direction: (a) R1 re-sells the WHOLE position at E, the engine's lot 2 has its own lower line — the gain is flattered, bound = half of Σ gain (printed below); the takes and the stop are the original trade's; (b) R1 has no phase-1 signal and no coin filter, so the fills are an upper bound (TK-773: `zn` gave 0 re-entries on 5 stops) and the engine line lies between the without-re-entry and the with-R1 line; no slip on the re-entry beyond c; the fire exit is E8 at the bar close + 4 ms. Money % of the deposit, pp a month = Σ ÷ {f1(MONTHS)}.\n")
    for nm, S in (("K3 scenario", sc), ("twin (plain timer exit from the entry, same R1)", tw)):
        o(f"**{nm}** — fires {len(S)}: R1 filled before the exit {sum(1 for d in S if d['before'])}, filled after the exit (apart) {sum(1 for d in S if d['filled'] and not d['before'])}, not filled {sum(1 for d in S if not d['filled'] and not d['dead'])}, level dead {sum(1 for d in S if d['dead'])}\n")
        o("| vessel | fires | R1 before / after / none | Δ Σ % without re-entry (c = 0) | Δ Σ % with R1 c = 0 | c = 1 | c = 5 | R1 gain bps (median, before only) |")
        o("|---|---|---|---|---|---|---|---|")
        for cl in CLS + ["all"]:
            X = [d for d in S if cl == "all" or d["cl"] == cl]
            g = [d["gain_bps"] for d in X if d["before"]]
            o(f"| {cl} | {len(X)} | {sum(1 for d in X if d['before'])} / {sum(1 for d in X if d['filled'] and not d['before'])} / {sum(1 for d in X if not d['filled'])} | {f2(sum(money(d, 0)[0] for d in X))} | {f2(sum(money(d, 0)[1] for d in X))} | {f2(sum(money(d, 1)[1] for d in X))} | {f2(sum(money(d, 5)[1] for d in X))} | {f1(float(np.median(g))) if g else '—'} |")
        o("")
        sg = sum(0.01 * d["gain_bps"] for d in S if d["before"]) / MONTHS
        o(f"R1 gain term Σ (R1 fill − fire exit) = {f2(sg)} pp a month, half = {f2(sg / 2)} (the bound of limit a).\n")
        o(f"pp a month (all fires): without re-entry {f2(sum(money(d, 0)[0] for d in S) / MONTHS)} · with R1 c 0 / 1 / 5 bps: {f2(sum(money(d, 0)[1] for d in S) / MONTHS)} / {f2(sum(money(d, 1)[1] for d in S) / MONTHS)} / {f2(sum(money(d, 5)[1] for d in S) / MONTHS)}.\n")
    o("Per month, K3 scenario (c = 1 bp): fires · Δ Σ % without re-entry · Δ Σ % with R1\n")
    o("| month | fires | without | with R1 |")
    o("|---|---|---|---|")
    for mo in sorted({d["mo"] for d in sc}):
        X = [d for d in sc if d["mo"] == mo]
        o(f"| {mo} | {len(X)} | {f2(sum(money(d, 1)[0] for d in X))} | {f2(sum(money(d, 1)[1] for d in X))} |")
    o("")
    json.dump(dict(sc=sc, tw=tw), open(out.replace(".md", ".json"), "w"))
    open(out, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
