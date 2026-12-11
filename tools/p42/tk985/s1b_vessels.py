"""TK-985 vessels row (coordinator 11.12, after critic round 22): LONG-liquidation clusters inside the life of our SHORT trades — the fuel in our direction; ceiling of «exit at the cluster end keeps the open profit».

  python3 s1b_vessels.py <a dir built with long series (s1b.py abuild, cntL / notlL / thrL)> <ev_tape root /data/tk985/p3/run> <work dir> <out.md> [--json out.json]

Cluster = the PS-1354 §5 definition on the LONG side (>= 3 long-liquidation prints in 60 s or the 60-s notional >= the coin's 95th percentile of non-zero minutes of the prior 7 days, `s1b.episodes`;
start = detection second, end = last print + 30 s). Life = entry second <= second < exit second. A = trades with a cluster START inside the life; B = of those, the first cluster whose END is also inside the life
(the exit rule can fire). Rule priced = the engine counterfactual of `ev_cf` E8 (close the remainder of every lot at the first trade after the decision + 4 ms, cancel a pending lot 2; decision = the end
of the bar of the end second), on the stored order log and tick path: the open profit is kept (or the open loss taken) at the cluster end. Money = engine net x 5 on 2 500 $; % = $ / 25 (position = deposit).
pp a month = sum of Delta % / months of the part (2025 = 153 days; 2026 to 13.04 03:32 = 103,1; from = 213,9). K0N + e = all records; K5N + e = the records of both lines. DESCRIPTION: the ceiling is
the sum of the positive deltas (a rule that never errs), «always fires» is the sum of all deltas; nothing here is a test and no event is called an association.
"""
from __future__ import annotations

import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import s1b_life as LF  # noqa: E402
from s1b import episodes  # noqa: E402

MONTH_DAYS = 30.44
DAYS = {"2025": 153.0, "2026<=13.04": 103.15, "2026>=14.04": 213.85}
SLIP_PCT = 0.01


def clusters_in_life(t) -> list[dict]:
    """long-side clusters (readable) whose start lies inside the open trade: start, last print, end, end_in_life, a new print within 60 / 120 s after the end."""
    LF.prep(t)
    cnt = np.asarray(t.cntL, np.float64)
    notl = np.asarray(t.notlL, np.float64)
    ok = np.asarray(t.ok["L"], bool)
    out = []
    for s, t1, e in episodes(cnt, notl, t.thrL):
        if t.ke <= s < t.xe and ok[s]:
            out.append(dict(s=int(s), t1=int(t1), e=int(e), end_in_life=bool(e < t.xe), res60=bool(cnt[e + 1:e + 61].sum() > 0), res120=bool(cnt[e + 1:e + 121].sum() > 0)))
    return out


def classify(trades: list) -> list[dict]:
    rows = []
    for t in trades:
        cs = clusters_in_life(t)
        fire = next((c for c in cs if c["end_in_life"]), None)
        rows.append(dict(t=t, clusters=cs, A=bool(cs), B=fire is not None, fire=fire))
    return rows


def decisions(rows: list[dict]) -> list[dict]:
    return [dict(id=r["t"].id, line=r["t"].line, part=r["t"].period, s=r["fire"]["e"], t_ms=int((r["t"].b0 + r["fire"]["e"] + 1) * 1000), rel=int(r["fire"]["e"] - r["t"].ke), day=r["t"].day, clause="")
            for r in rows if r["B"]]


def months(part: str) -> float:
    return (DAYS[part] if part in DAYS else sum(DAYS.values())) / MONTH_DAYS


def render(rows: list[dict], cf: list[dict], md_path: str) -> tuple[str, dict]:
    parts = list(LF.PARTS) + ["all"]
    W = []
    o = W.append
    o("## Vessels row — long-liquidation clusters inside the life of our short trades; exit at the cluster end (coordinator 11.12)\n")
    o("A = a long-liquidation cluster STARTS inside the open trade; B = of those, its END also falls inside the trade (the exit rule can fire). Class = the engine's (stops / small minuses / wins as separate lines).\n")
    o("| part | trades | A: cluster starts in life | A: wins · small · stops | B: end in life | B: wins · small · stops |")
    o("|---|---|---|---|---|---|")
    js = {}

    def cl_count(R, key):
        return " · ".join(str(sum(1 for r in R if r["t"].cl == c)) for c in ("win", "small", "stop"))
    for p in parts:
        R = [r for r in rows if p == "all" or r["t"].period == p]
        Ra, Rb = [r for r in R if r["A"]], [r for r in R if r["B"]]
        o(f"| {p} | {len(R)} | {len(Ra)} | {cl_count(Ra, 'A')} | {len(Rb)} | {cl_count(Rb, 'B')} |")
        js[p] = dict(n=len(R), A=len(Ra), B=len(Rb))
    o("")
    o("By month (calendar month of the entry): trades · A · B (B wins / small / stops).\n")
    o("| month | trades | A | B | B wins / small / stops |")
    o("|---|---|---|---|---|")
    for mo in sorted({r["t"].mo for r in rows}):
        R = [r for r in rows if r["t"].mo == mo]
        Rb = [r for r in R if r["B"]]
        o(f"| {mo} | {len(R)} | {sum(1 for r in R if r['A'])} | {len(Rb)} | {cl_count(Rb, 'B')} |".replace(" · ", " / "))
    o("")
    ends = [c for r in rows for c in r["clusters"] if c["end_in_life"]]
    if ends:
        o(f"False end: of {len(ends)} cluster ends inside a trade, a new long-liquidation print of the coin follows within 60 s in {100 * sum(c['res60'] for c in ends) / len(ends):.0f} of 100, within 120 s in {100 * sum(c['res120'] for c in ends) / len(ends):.0f} of 100.\n")
    ok = [r for r in cf if r["ok"]]
    o(f"### Exit at the first cluster end — engine counterfactual ({len(ok)} of {len(cf)} trades with tape)\n")
    o("Per class of the ENGINE result; Δ = exit-at-end minus the engine, % of the deposit; «ceiling» = Σ of the positive Δ (a rule that never errs); «always» = Σ Δ of all firings; − 1 bp = the floor of the slip of a market exit.\n")
    o("| part | class | n | Σ engine % | Σ exit-at-end % | Σ Δ % (always) | of which Δ > 0: n · Σ % (ceiling) | Σ Δ − 1 bp % | worst Δ % |")
    o("|---|---|---|---|---|---|---|---|---|")
    for p in parts:
        for cl in ("stop", "small", "win", "all"):
            R = [r for r in ok if (p == "all" or r["part"] == p) and (cl == "all" or r["base_cl"] == cl)]
            if not R:
                continue
            pos = [r["dpct"] for r in R if r["dpct"] > 0]
            o(f"| {p} | {cl} | {len(R)} | {sum(r['base_pnl'] for r in R) / 25:+.2f} | {sum(r['cf_pnl'] for r in R) / 25:+.2f} | {sum(r['dpct'] for r in R):+.2f} | {len(pos)} · {sum(pos):+.2f} | {sum(r['dpct'] for r in R) - SLIP_PCT * len(R):+.2f} | {min(r['dpct'] for r in R):+.2f} |")
            js[f"{p}/{cl}"] = dict(n=len(R), always=sum(r["dpct"] for r in R), ceiling=sum(pos), n_pos=len(pos))
    o("")
    o("### Net in pp a month (position = deposit; the rung is 0,7–1,8 pp a month)\n")
    o("| line | part | months | always fires: pp a month | ceiling (never errs): pp a month | always − 1 bp: pp a month |")
    o("|---|---|---|---|---|---|")
    for line, sel in (("K0N + e (all records)", lambda r: True), ("K5N + e (records of both lines)", lambda r: r["line"] == "both")):
        for p in parts:
            R = [r for r in ok if (p == "all" or r["part"] == p) and sel(r)]
            if not R:
                continue
            mm = months(p) if p != "all" else (DAYS["2025"] + DAYS["2026<=13.04"] + DAYS["2026>=14.04"]) / MONTH_DAYS
            sd = sum(r["dpct"] for r in R)
            sp = sum(r["dpct"] for r in R if r["dpct"] > 0)
            o(f"| {line} | {p} | {mm:.1f} | {sd / mm:+.2f} | {sp / mm:+.2f} | {(sd - SLIP_PCT * len(R)) / mm:+.2f} |")
    o("")
    nb = sum(1 for r in cf if not r["ok"])
    o(f"Rows without tape / record: {nb}. A trade where the exit at the end is the engine's own exit counts Δ 0.")
    txt = "\n".join(W) + "\n"
    open(md_path, "w", encoding="utf-8").write(txt)
    return txt, js


def main(a_dir: str, root: str, work: str, out_md: str, out_json: str | None):
    import ev_tape as T
    import s1b_exitfirst as X
    trades = LF.load_trades(a_dir)
    if not hasattr(trades[0], "cntL"):
        raise SystemExit("the a dir has no long-liquidation series (rebuild with the current s1b.py abuild)")
    rows = classify(trades)
    decs = decisions(rows)
    os.makedirs(work, exist_ok=True)
    T.main([root, work, "--keys", ",".join(sorted({d["id"] for d in decs}))])
    cf = X.cf_rows(decs, work)
    for r in cf:
        r["line"] = r.get("line")
    txt, js = render(rows, cf, out_md)
    if out_json:
        json.dump(dict(parts=js, rows=[{k: v for k, v in r.items()} for r in cf]), open(out_json, "w"), indent=1, default=str)
    print(txt)


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], a[3], a[4], a[a.index("--json") + 1] if "--json" in a else None)
