"""TK-985 vessels row (coordinator 11.12, after critic round 22): LONG-liquidation clusters inside the life of our SHORT trades — the fuel in our direction; ceiling of «exit at the cluster end keeps the open profit».

  python3 s1b_vessels.py <a dir built with long series (s1b.py abuild, cntL / notlL / thrL)> <ev_tape root /data/tk985/p3/run> <work dir> <out.md> [--json out.json]

Cluster = the PS-1354 §5 definition on the LONG side (>= 3 long-liquidation prints in 60 s or the 60-s notional >= the coin's 95th percentile of non-zero minutes of the prior 7 days, `s1b.episodes`;
start = detection second, end = last print + 30 s). Life = entry second <= second < exit second. A = trades with a cluster START inside the life; B = of those, the first cluster whose END is also inside the life
(the exit rule can fire). C = trades with a cluster that STARTED BEFORE the entry and ENDS inside the life (already running at the entry; critic round 23); U = union B + C = the first cluster end in the life (a C end always comes before a B end: a new cluster starts >= 300 s after the previous end). Rule priced = the engine counterfactual of `ev_cf` E8 (close the remainder of every lot at the first trade after the decision + 4 ms, cancel a pending lot 2; decision = the end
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


def running_at_entry(t) -> list[dict]:
    """long-side clusters (readable start) that started BEFORE the entry second and end inside the life (entry second <= end < exit second): the cluster is already running when we enter."""
    LF.prep(t)
    cnt = np.asarray(t.cntL, np.float64)
    notl = np.asarray(t.notlL, np.float64)
    ok = np.asarray(t.ok["L"], bool)
    return [dict(s=int(s), t1=int(t1), e=int(e), end_in_life=True, res60=bool(cnt[e + 1:e + 61].sum() > 0), res120=bool(cnt[e + 1:e + 121].sum() > 0))
            for s, t1, e in episodes(cnt, notl, t.thrL) if s < t.ke <= e < t.xe and ok[s]]


GROUPS = ("B", "C", "U")


def classify(trades: list) -> list[dict]:
    """per trade: A (a cluster starts in life), B (its end is in life too, `fire`), C (a cluster running at the entry ends in life, `fireC`), U = the first end of C and B (`fireU`), `cov` = every life second has its liquidation file."""
    rows = []
    for t in trades:
        cs = clusters_in_life(t)
        fire = next((c for c in cs if c["end_in_life"]), None)
        cr = running_at_entry(t)
        fc = cr[0] if cr else None
        fu = min((c for c in (fc, fire) if c is not None), key=lambda c: c["e"], default=None)
        cov = bool(np.all(np.asarray(t.lok, bool)[t.ke:t.xe]))
        rows.append(dict(t=t, clusters=cs, A=bool(cs), B=fire is not None, fire=fire, C=fc is not None, fireC=fc, U=fu is not None, fireU=fu, cov=cov))
    return rows


def decisions(rows: list[dict], grp: str = "B") -> list[dict]:
    key = {"B": "fire", "C": "fireC", "U": "fireU"}[grp]
    return [dict(id=r["t"].id, line=r["t"].line, part=r["t"].period, s=r[key]["e"], t_ms=int((r["t"].b0 + r[key]["e"] + 1) * 1000), rel=int(r[key]["e"] - r["t"].ke), day=r["t"].day, clause="", grp=grp)
            for r in rows if r[grp]]


def months(part: str) -> float:
    return (DAYS[part] if part in DAYS else sum(DAYS.values())) / MONTH_DAYS


GAP = {"K0N + e": {"2025": 0.80, "2026": 0.82}, "K5N + e": {"2025": 0.13, "2026": 0.01}}      # TK-984 ladder, 2 500 $ flat, ask D: next rung 3 minus the measured (2,20 / 2,18 and 2,87 / 2,99)
GROUP_NAME = {"B": "B: cluster starts in life, its end in life", "C": "C: cluster running at the entry, its end in life", "U": "U = C ∪ B: the first cluster end in life"}


def gap_of(line: str, part: str) -> str:
    y = "2025" if part == "2025" else ("2026" if part.startswith("2026") else None)
    return f"{GAP[line][y]:.2f}" if y else "—"


def render(rows: list[dict], cf: list[dict], md_path: str) -> tuple[str, dict]:
    parts = list(LF.PARTS) + ["all"]
    W = []
    o = W.append
    o("## Vessels row — long-liquidation clusters inside the life of our short trades; exit at the cluster end (coordinator 11.12, critic round 23)\n")
    o("A = a long-liquidation cluster STARTS inside the open trade; B = of those, its END also falls inside the trade (the exit rule can fire); C = a cluster that STARTED BEFORE the entry and ends inside the trade (already running at the entry); U = the first cluster end inside the trade (C before B). Class = the engine's (stops / small minuses / wins as separate lines). «Covered» = every life second of the trade has its liquidation hour file; a missing hour is NO DATA, not «no cluster» (the cluster counts of an uncovered trade are a lower bound).\n")
    o("| part | trades | covered (all life hours present) | A: cluster starts in life | A covered | A: wins · small · stops | B: end in life | B: wins · small · stops | C: running at entry, end in life | C: wins · small · stops | U: first end in life | U: wins · small · stops |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|")
    js = {}

    def cl_count(R):
        return " · ".join(str(sum(1 for r in R if r["t"].cl == c)) for c in ("win", "small", "stop"))
    for p in parts:
        R = [r for r in rows if p == "all" or r["t"].period == p]
        Rc = [r for r in R if r["cov"]]
        Ra, Rb, Rcc, Ru = ([r for r in R if r[k]] for k in ("A", "B", "C", "U"))
        o(f"| {p} | {len(R)} | {len(Rc)} of {len(R)} | {len(Ra)} | {sum(1 for r in Ra if r['cov'])} | {cl_count(Ra)} | {len(Rb)} | {cl_count(Rb)} | {len(Rcc)} | {cl_count(Rcc)} | {len(Ru)} | {cl_count(Ru)} |")
        js[p] = dict(n=len(R), cov=len(Rc), A=len(Ra), B=len(Rb), C=len(Rcc), U=len(Ru))
    o("")
    o("By month (calendar month of the entry): trades · covered · A · B · C · U (U wins / small / stops).\n")
    o("| month | trades | covered | A | B | C | U | U wins / small / stops |")
    o("|---|---|---|---|---|---|---|---|")
    for mo in sorted({r["t"].mo for r in rows}):
        R = [r for r in rows if r["t"].mo == mo]
        Ru = [r for r in R if r["U"]]
        o(f"| {mo} | {len(R)} | {sum(1 for r in R if r['cov'])} | {sum(1 for r in R if r['A'])} | {sum(1 for r in R if r['B'])} | {sum(1 for r in R if r['C'])} | {len(Ru)} | {cl_count(Ru).replace(' · ', ' / ')} |")
    o("")
    ends = [c for r in rows for c in r["clusters"] if c["end_in_life"]]
    endsC = [r["fireC"] for r in rows if r["C"]]
    for nm, E in (("B", ends), ("C", endsC)):
        if E:
            o(f"False end ({nm}): of {len(E)} cluster ends inside a trade, a new long-liquidation print of the coin follows within 60 s in {100 * sum(c['res60'] for c in E) / len(E):.0f} of 100, within 120 s in {100 * sum(c['res120'] for c in E) / len(E):.0f} of 100.\n")
    for grp in GROUPS:
        cg = [r for r in cf if r.get("grp", "B") == grp]
        ok = [r for r in cg if r["ok"]]
        pre = "" if grp == "B" else f"{grp}/"
        o(f"### Exit at the cluster end, group {GROUP_NAME[grp]} — engine counterfactual ({len(ok)} of {len(cg)} trades with tape)\n")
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
                js[f"{pre}{p}/{cl}"] = dict(n=len(R), always=sum(r["dpct"] for r in R), ceiling=sum(pos), n_pos=len(pos))
        o("")
        o(f"### Net in pp a month, group {grp} (position = deposit); per-line gap to the next rung from the TK-984 ladder\n")
        o("Rung (В-271) per line, TK-984 ladder at 2 500 $ flat with the ask-depth cost: K0N + e +2,20 (Aug–Dec 2025) / +2,18 (2026) → next rung 3 = gap 0,80 / 0,82 pp a month; K5N + e +2,87 / +2,99 → gap 0,13 / 0,01 pp a month. The ceiling here is perfect foresight on ENGINE fills with no exit slip and no depth cost (TK-989 open): an upper edge of the idea, not a result.\n")
        o("| line | part | months | always fires: pp a month | ceiling (never errs): pp a month | always − 1 bp: pp a month | gap to the next rung (TK-984), pp a month |")
        o("|---|---|---|---|---|---|---|")
        for line, key, sel in (("K0N + e (all records)", "K0N + e", lambda r: True), ("K5N + e (records of both lines)", "K5N + e", lambda r: r["line"] == "both")):
            for p in parts:
                R = [r for r in ok if (p == "all" or r["part"] == p) and sel(r)]
                if not R:
                    continue
                mm = months(p)
                sd = sum(r["dpct"] for r in R)
                sp = sum(r["dpct"] for r in R if r["dpct"] > 0)
                o(f"| {line} | {p} | {mm:.1f} | {sd / mm:+.2f} | {sp / mm:+.2f} | {(sd - SLIP_PCT * len(R)) / mm:+.2f} | {gap_of(key, p)} |")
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
    decs = [d for g in GROUPS for d in decisions(rows, g)]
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
