"""TK-985 stage 1b (a), critic round 20 item 5c: «exit the whole position at the first cluster», trade by trade, on the ENGINE result.

For every trade of `s1b.py abuild` (a dir) with a cluster firing inside the open trade (cluster as defined, first firing: `s1b_life.firings`), the action «close the remainder of every lot at the first trade
after the decision + 4 ms, cancel a pending lot 2» of the arm-3 counterfactual (`ev_cf.counterfactual`, the E8 / E10 / E11 / E12 action) is applied to the engine order log on the stored tick path;
the result is the engine net x 5 (money, 2 500 $ deposit: % = $ / 25) and the engine class. The decision moment = the END of the bar of the detection second.
The ev_cf market fills carry NO 1 bp slippage (PS-1347 section 4, as in every arm-3 row); a column with 1 bp (= 0.01 % of the deposit, position = deposit) off every exit beside.

  python3 s1b_exitfirst.py <a2 dir> <ev_tape root /data/tk985/p3/run> <work dir> <out.md> [--json out.json]

Extraction (`ev_tape.main`) of only the trades with a firing goes to <work dir>; one core, a minute. Everything is DESCRIPTIVE: n = a handful of trades, no event is called an association.
"""
from __future__ import annotations

import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import s1b_life as LF  # noqa: E402

SLIP_PCT = 0.01                       # 1 bp of the position = 0.01 % of the deposit (position = deposit)


def decisions(trades: list) -> list[dict]:
    """one entry per trade with a firing (as defined, first firing): id, line, part, detection second, decision moment (ms, end of the detection bar), seconds after the entry."""
    out = []
    for t in trades:
        fs = LF.firings(t, False)
        if fs:
            s = fs[0]
            out.append(dict(id=t.id, line=t.line, part=t.period, s=int(s), t_ms=int((t.b0 + s + 1) * 1000), rel=int(s - t.ke), day=t.day, clause=LF.clause_at(t, s)))
    return out


def cf_rows(decs: list[dict], work: str) -> list[dict]:
    import ev_cf as C
    import ev_twin as W
    metas = {}
    for ln in open(f"{work}/meta.jsonl", encoding="utf-8"):
        m = json.loads(ln)
        metas[(m["id"], m["line"])] = m
    rows = []
    for d in decs:
        m = metas.get((d["id"], d["line"]))
        if m is None or m.get("n", 0) == 0:
            rows.append(dict(d, ok=False, why="no tape / record"))
            continue
        ctx = W.load_ctx(m, work, None)
        r = C.counterfactual(ctx, "E8", d["t_ms"])
        base_hold, cf_hold = (m["ext"] - m["ent"]) / 1000.0, (r["cf_ext"] - m["ent"]) / 1000.0
        rows.append(dict(d, ok=True, base_pnl=float(m["pnl"]), base_cl=m["cl"], cf_pnl=float(r["cf_pnl"]), cf_cl=r["cf_cl"], changed=int(r["changed"]), cut=int(r["cut"]),
                         dpct=(float(r["cf_pnl"]) - float(m["pnl"])) / 25.0, base_hold=base_hold, cf_hold=cf_hold, recon=C.recon_error(ctx), kind=m["kind"]))
    return rows


def render(rows: list[dict], md_path: str) -> tuple[str, dict]:
    md = []
    o = md.append
    o("## (a) stage 1b — «exit the whole position at the first cluster», trade by trade, engine result (critic round 20 item 5c)\n")
    o("Engine order log of each trade through `ev_cf.counterfactual` (action: close the remainder of every lot at the first trade after the decision + 4 ms, cancel a pending lot 2; the decision = the END of the bar of the "
      "detection second; the cluster as defined, first firing inside the open trade). Result = engine net × 5 in $; % = $ ÷ 25 of the 2 500 $ deposit; class = the engine's. ev_cf market fills carry no 1 bp slippage "
      f"(PS-1347 §4); the column «Δ − 1 bp» takes {SLIP_PCT} % of the deposit off = the FLOOR of the slip of a market exit (the real slip of a thin coin is larger; the order-book depth cost is not in the column). Funding scaled by the hold. n = a handful of trades: description, no association.\n")
    o("| part | trade | day | detection, s after entry | clause | base class · $ | exit-at-first class · $ | Δ $ | Δ % of deposit | Δ − 1 bp (floor of the slip), % | hold s: base → cf | recon err $ |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        if not r["ok"]:
            o(f"| {r['part']} | {r['id']} | {r['day']} | {r['rel']} | {r['clause']} | — ({r['why']}) |||||||")
            continue
        o(f"| {r['part']} | {r['id']} | {r['day']} | {r['rel']} | {r['clause']} | {r['base_cl']} · {r['base_pnl']:+.1f} | {r['cf_cl']} · {r['cf_pnl']:+.1f} | {r['cf_pnl'] - r['base_pnl']:+.1f} | "
          f"{r['dpct']:+.2f} | {r['dpct'] - SLIP_PCT:+.2f} | {r['base_hold']:.0f} → {r['cf_hold']:.0f} | {r['recon']:.1e} |")
    o("")
    o("Sums per part, % of the deposit (Δ = exit-at-first minus the engine; stops, small losses and wins of the ENGINE as separate lines; «without the best» = the part's sum with its single best trade removed):\n")
    o("| part | trades | engine: stops n · Δ % | small n · Δ % | wins n · Δ % | all: Σ base % → Σ cf % · Σ Δ % | Σ Δ − 1 bp (floor of the slip) % | Σ Δ % without the best trade |")
    o("|---|---|---|---|---|---|---|---|")
    parts = list(LF.PARTS) + ["all"]
    js = {}
    for p in parts:
        R = [r for r in rows if r["ok"] and (p == "all" or r["part"] == p)]

        def cell(cl):
            x = [r for r in R if r["base_cl"] == cl]
            return f"{len(x)} · {sum(r['dpct'] for r in x):+.2f}"
        sd = sum(r["dpct"] for r in R)
        best = max((r["dpct"] for r in R), default=0.0)
        wo = (sd - best) if R else 0.0
        o(f"| {p} | {len(R)} | {cell('stop')} | {cell('small')} | {cell('win')} | {sum(r['base_pnl'] for r in R) / 25:+.2f} → {sum(r['cf_pnl'] for r in R) / 25:+.2f} · {sd:+.2f} | {sd - SLIP_PCT * len(R):+.2f} | {wo:+.2f} |")
        js[p] = dict(n=len(R), sum_dpct=sd, sum_dpct_slip=sd - SLIP_PCT * len(R), without_best=wo, base=sum(r["base_pnl"] for r in R) / 25, cf=sum(r["cf_pnl"] for r in R) / 25)
    o("")
    ok = [r for r in rows if r["ok"]]
    cnt = lambda key: {c: sum(1 for r in ok if r[key] == c) for c in ("stop", "small", "win", "evstop")}   # noqa: E731
    b, c_ = cnt("base_cl"), cnt("cf_cl")
    o(f"Outcome count of the {len(ok)} trades (engine class → exit at the first cluster): stops {b['stop']} → {c_['stop']}, small {b['small']} → {c_['small']}, wins {b['win']} → {c_['win']}"
      + (f", evstop {b['evstop']} → {c_['evstop']}" if b["evstop"] or c_["evstop"] else "") + ".\n")
    nbad = sum(1 for r in rows if not r["ok"])
    o(f"Rows without tape / record: {nbad}. A trade where the exit at detection would be the engine's own exit (changed = 0) counts Δ 0.")
    txt = "\n".join(md) + "\n"
    open(md_path, "w", encoding="utf-8").write(txt)
    return txt, js


def main(a_dir: str, root: str, work: str, out_md: str, out_json: str | None):
    import ev_tape as T
    trades = LF.load_trades(a_dir)
    decs = decisions(trades)
    os.makedirs(work, exist_ok=True)
    T.main([root, work, "--keys", ",".join(sorted({d["id"] for d in decs}))])
    rows = cf_rows(decs, work)
    txt, js = render(rows, out_md)
    if out_json:
        json.dump(dict(parts=js, rows=rows), open(out_json, "w"), indent=1, default=str)
    print(txt)


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], a[3], a[4], a[a.index("--json") + 1] if "--json" in a else None)
