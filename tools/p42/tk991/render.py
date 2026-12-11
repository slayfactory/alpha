#!/usr/bin/env python3
"""TK-991: render the tables of counts.json (python3 render.py count.json out.md). Money % of the 2 500 $ deposit (position = deposit); pp a month = sum / months (15,44)."""
from __future__ import annotations

import collections
import json
import sys

import numpy as np

DAYS = {"2025": 153.0, "2026": 317.0}
MONTHS = sum(DAYS.values()) / 30.44
POINTS = ["fix5", "fix0", "fix10", "fix20", "natr0", "natr0.1", "natr0.25", "natr0.5"]
PNAME = {"fix5": "g 5 bps (primary)", "fix0": "g 0 bps", "fix10": "g 10 bps", "fix20": "g 20 bps", "natr0": "g 0 NATR", "natr0.1": "g 0,1 NATR", "natr0.25": "g 0,25 NATR", "natr0.5": "g 0,5 NATR"}
KINDS = ["K1", "K2", "K3", "ANY"]
CLS = ["stop", "small", "win"]
LS = [("K0N + e (all 616)", lambda r: True), ("K5N + e (528 `both`)", lambda r: r["line"] == "both")]


def f2(x):
    return f"{x:+.2f}".replace(".", ",")


def f1(x):
    return f"{x:.1f}".replace(".", ",")


def aggr(rows, sel):
    o = {}
    for cl in CLS + ["all"]:
        R = [r for r in rows if sel(r) and (cl == "all" or r["cl"] == cl)]
        o[cl] = dict(n=len(R), base=sum(r["base"] for r in R), cap=sum(r["cap"] for r in R), d=sum(r["d"] for r in R), pos=sum(r["d"] for r in R if r["d"] > 0), npos=sum(1 for r in R if r["d"] > 0),
                     worst=min([r["d"] for r in R] or [0.0]))
    return o


def main(src, out):
    D = json.load(open(src))
    meta = D["trade_meta"]
    P = D["points"]
    W = []
    o = W.append
    nall = {name: {cl: sum(1 for m in meta.values() if m["cl"] == cl and sel({"line": m["line"]})) for cl in CLS} for name, sel in LS}
    gm = D["geom"]
    HEAD = (f"Geometry (every table): the SHORT entry sits a median {f1(gm['e_bps'][2])} bps ABOVE the level L (5–95 % {f1(gm['e_bps'][0])}–{f1(gm['e_bps'][4])}); zone edge L + 10 bps; the previous pivot P_prev sits a median "
            f"{f1(-gm['pprev_bps'][1])} bps below L; so a typical fire (price back across a line at or under L) is BELOW the entry price = a scratch exit with a small gross plus, not a stop. "
            f"Entry groups: above the zone {D['grp'].get('above', 0)}, inside the zone {D['grp'].get('inside', 0)}, below L {D['grp'].get('below', 0)}; P_cur below L: {gm['pcur_below']}. "
            f"Money = engine net × 5 on 2 500 $ (% of the deposit, position = deposit); pp a month = Σ ÷ {f1(MONTHS)} months; a fire counts only if its decision is before the original exit (E8 changes the trade).")
    o(HEAD + "\n")
    GATE = bool(D["gate"]["within_25pct"])
    NA = "n/a (gate failed)"
    o(f"Base gate of the first-passage model on the ORIGINAL entries: engine {D['gate']['engine']} · model {D['gate']['model']} · outcomes {D['gate']['outcomes']} · within ±25 % per class: **{GATE}**."
      + ("" if GATE else " The gate FAILED: the re-entry model reproduces the engine's class counts only roughly, so its money (Σ %, pp a month) is NOT printed in I2 / J / K; counts and win rates only.") + "\n")
    xt = D["gate"].get("xtab", {})
    if xt:
        o("Gate cross-tab, engine exit kind > model outcome (trades): " + " · ".join(f"{k} {v}" for k, v in sorted(xt.items())) + ". Engine class > model class: " + " · ".join(f"{k} {v}" for k, v in sorted(D["gate"].get("conf", {}).items())) + ".\n")

    # ── A: primary, per kind × class, both lines
    for name, sel in LS:
        o(f"### A. Primary guard g = 5 bps (tick floor) — {name}\n")
        o("| kind | class | trades | show it before their exit | engine final Σ % | at the capitulation Σ % | Δ Σ % | Δ pp a month | ceiling (Σ Δ>0) pp a month | worst Δ % |")
        o("|---|---|---|---|---|---|---|---|---|---|")
        tw = P["fix5"].get("twin", {})
        for kind in KINDS:
            rows = P["fix5"]["rows"][kind]
            a = aggr(rows, sel)
            for cl in CLS:
                x = a[cl]
                o(f"| {kind} | {cl} | {nall[name][cl]} | {x['n']} | {f2(x['base'])} | {f2(x['cap'])} | {f2(x['d'])} | {f2(x['d'] / MONTHS)} | {f2(x['pos'] / MONTHS)} | {f2(x['worst'])} |")
            x = a["all"]
            ta = aggr(tw.get(kind, []), sel)["all"]
            nf = x["n"]
            nst = a["stop"]["n"]
            o(f"| **{kind}** | **all** | {sum(nall[name].values())} | {nf} | {f2(x['base'])} | {f2(x['cap'])} | **{f2(x['d'])}** | **{f2(x['d'] / MONTHS)}** | {f2(x['pos'] / MONTHS)} | twin {f2(ta['d'] / MONTHS)} · diff **{f2((x['d'] - ta['d']) / MONTHS)}** · «из 100 firings {f1(100 * nst / nf) if nf else '—'} on stops, base 6,8» |")
        o("")
    # ── B: side table
    for name, sel in LS:
        o(f"### B. Side table — guard points × kinds, {name}: fires (stops · small · wins) | Δ pp a month: scenario · twin · difference | of 100 firings on stop trades (base 6,8 = 42 stops of 616 trades)\n")
        o("| guard | " + " | ".join(KINDS) + " |")
        o("|---|" + "---|" * len(KINDS))
        for p in POINTS:
            cells = []
            for kind in KINDS:
                a = aggr(P[p]["rows"][kind], sel)
                ta = aggr(P[p].get("twin", {}).get(kind, []), sel)["all"]
                nf = a["all"]["n"]
                cells.append(f"{a['stop']['n']}·{a['small']['n']}·{a['win']['n']} | {f2(a['all']['d'] / MONTHS)} · {f2(ta['d'] / MONTHS)} · {f2((a['all']['d'] - ta['d']) / MONTHS)} | {f1(100 * a['stop']['n'] / nf) if nf else '—'}")
            o(f"| {PNAME[p]} | " + " | ".join(c.replace(" | ", " ⟂ ") for c in cells) + " |")
        o("")
    # ── best first (primary-guard Δ, both lines) with trials
    o("### B2. Best first — Δ pp a month (scenario), twin difference, trials\n")
    cells = []
    for p in POINTS:
        for kind in KINDS:
            for name, sel in LS:
                a = aggr(P[p]["rows"][kind], sel)["all"]
                ta = aggr(P[p].get("twin", {}).get(kind, []), sel)["all"]
                cells.append((a["d"] / MONTHS, (a["d"] - ta["d"]) / MONTHS, p, kind, name, a["n"]))
    cells.sort(reverse=True)
    o(f"Best of {len(cells)} cells (4 kinds × 8 guard points × 2 lines, no re-entry; × 2 re-entry lines = {2 * len(cells)} more); a cell found as the best on these data is «found on these data».\n")
    o("| rank | guard | kind | line | fires | Δ pp a month | minus twin pp a month |")
    o("|---|---|---|---|---|---|---|")
    for i, c in enumerate(cells[:6]):
        o(f"| {i + 1} | {PNAME[c[2]]} | {c[3]} | {c[4]} | {c[5]} | {f2(c[0])} | {f2(c[1])} |")
    o("")
    # ── C: fire price vs entry
    o("### C. Fire price against the entry (bps, + = below the entry = a gain on the short), primary guard, K0N + e\n")
    o("| kind | fires | median | 5–95 % | share fires ABOVE the entry (a loss) | share after a take fill |")
    o("|---|---|---|---|---|---|")
    for kind in KINDS:
        R = P["fix5"]["rows"][kind]
        if not R:
            continue
        v = np.array([r["px_bps"] for r in R])
        o(f"| {kind} | {len(R)} | {f1(np.median(v))} | {f1(np.percentile(v, 5))} … {f1(np.percentile(v, 95))} | {f1(100 * np.mean(v < 0))} of 100 | {f1(100 * np.mean([r['after_take'] for r in R]))} of 100 |")
    o("")
    # ── D: entry groups
    o("### D. Entry groups (above the zone / inside the zone / below L) — K3 and ANY lines, primary guard, K0N + e\n")
    o("| kind | group | trades | show it | stops · small · wins showing | Δ Σ % | Δ pp a month |")
    o("|---|---|---|---|---|---|---|")
    for kind in ("K3", "ANY", "K1", "K2"):
        for g in ("above", "inside", "below"):
            R = [r for r in P["fix5"]["rows"][kind] if r["grp"] == g]
            n_g = sum(1 for m in meta.values() if m["grp"] == g)
            c = collections.Counter(r["cl"] for r in R)
            o(f"| {kind} | {g} | {n_g} | {len(R)} | {c['stop']}·{c['small']}·{c['win']} | {f2(sum(r['d'] for r in R))} | {f2(sum(r['d'] for r in R) / MONTHS)} |")
    o("")
    # ── E: chatter
    o("### E. Chatter — stab-and-return cycles per trade (entry → original exit), delay stab → return, tick floor\n")
    o("| guard | kind | trades with 0 / 1 / 2 / ≥ 3 cycles (of 616) | «из 100 trades N with ≥ 2» | delay of the first cycle ≤ 10 s / ≤ 60 s / ≤ 10 min / later (of 100 fires) | trades with tick > g |")
    o("|---|---|---|---|---|---|")
    for p in POINTS:
        for kind in ("K1", "K2", "K3"):
            ch = {int(k): v for k, v in P[p]["chat"].get(kind, {}).items()}
            n0 = D["n"] - sum(ch.values())
            R = P[p]["rows"][kind]
            dl = np.array([r["delay"] for r in R]) if R else np.array([])
            dd = [f1(100 * np.mean(dl <= 10)), f1(100 * np.mean(dl <= 60)), f1(100 * np.mean(dl <= 600)), f1(100 * np.mean(dl > 600))] if len(dl) else ["—"] * 4
            o(f"| {PNAME[p]} | {kind} | {n0} / {ch.get(1, 0)} / {ch.get(2, 0)} / {ch.get(3, 0)} | {f1(100 * (ch.get(2, 0) + ch.get(3, 0)) / D['n'])} | {' / '.join(dd)} | {P[p]['tick_gt']} |")
    o("")
    # ── F: costs
    o("### F. Exit cost per market leg 0 / 1 / 5 bps (position = deposit: 1 bp = 0,01 % of the deposit), Δ pp a month, K0N + e, primary guard; extra round trip on its own line\n")
    o("| kind | fires | Δ at 0 bp | at 1 bp | at 5 bps | R2 «другой вход» re-entries filled · extra round-trip fee pp a month (taker in + out ≈ 6,3 bps) |")
    o("|---|---|---|---|---|---|")
    for kind in KINDS:
        R = P["fix5"]["rows"][kind]
        n = len(R)
        d = sum(r["d"] for r in R)
        nf = sum(1 for r in R if r["r2"].get("filled"))
        o(f"| {kind} | {n} | {f2(d / MONTHS)} | {f2((d - 0.01 * n) / MONTHS)} | {f2((d - 0.05 * n) / MONTHS)} | {nf} · {f2(-nf * 0.063 / MONTHS)} |")
    o("")
    # ── per month, primary ANY
    o("### G. Per month — primary guard, ANY, K0N + e: fires stops/small/wins · Δ %\n")
    o("| month | trades | fires stops / small / wins | Δ stops % | Δ small % | Δ wins % | Δ all % |")
    o("|---|---|---|---|---|---|---|")
    mos = sorted({m["day"][:7] for m in meta.values()})
    for mo in mos:
        R = [r for r in P["fix5"]["rows"]["ANY"] if r["mo"] == mo]
        nt = sum(1 for m in meta.values() if m["day"][:7] == mo)
        c = {cl: [r for r in R if r["cl"] == cl] for cl in CLS}
        o(f"| {mo} | {nt} | {len(c['stop'])} / {len(c['small'])} / {len(c['win'])} | {f2(sum(r['d'] for r in c['stop']))} | {f2(sum(r['d'] for r in c['small']))} | {f2(sum(r['d'] for r in c['win']))} | {f2(sum(r['d'] for r in R))} |")
    o("")
    # ── H: residual stops
    fired = {r["id"] for r in P["fix5"]["rows"]["ANY"]}
    S = D["stops"]
    res_ = [s for s in S if s["id"] not in fired]
    o(f"### H. Stops with NO kind fired before the stop (primary guard): {len(res_)} of {len(S)} · Σ {f2(sum(s['pnl'] for s in res_))} % of the deposit · {f2(sum(s['pnl'] for s in res_) / MONTHS)} pp a month (the part that keeps the price stop)\n")
    o("| month | residual stops n · Σ % | all stops n · Σ % |")
    o("|---|---|---|")
    for mo in mos:
        a = [s for s in res_ if s["mo"] == mo]
        b = [s for s in S if s["mo"] == mo]
        if b:
            o(f"| {mo} | {len(a)} · {f2(sum(s['pnl'] for s in a))} | {len(b)} · {f2(sum(s['pnl'] for s in b))} |")
    o("")
    o("The 42 stop trades (one line each): entry above L bps · hold s · deepest low below L bps before the stop · return exit armed (stab of L × (1 − 5 bps) seen) · first fire s after entry K1/K2/K3 · stop %.\n")
    o("| trade | day | line | entry grp / bps | hold s | depth bps | armed | fires K1 / K2 / K3 | stop % |")
    o("|---|---|---|---|---|---|---|---|---|")
    for s in sorted(S, key=lambda x: x["day"]):
        fz = s["fires"]
        o(f"| {s['id']} | {s['day']} | {s['line']} | {s['grp']} {s['e_bps']} | {s['hold']} | {s['depth_bps']} | {'yes' if s['armed'] else 'no'} | {fz.get('K1', '—')} / {fz.get('K2', '—')} / {fz.get('K3', '—')} | {s['pnl']} |")
    o("")
    # ── I: rt comparison + post-exit read
    RT = [r for r in D["rt"] if r["kind"] == "rt"]
    o(f"### I. Engine return exit `rt` ({len(RT)} trades) against K1 / K2 (primary guard): fire BEFORE / same second / never before the rt fill\n")
    o("| scenario | before the rt | same second | never before | trades with P_cur below L (apart) before / same / never |")
    o("|---|---|---|---|---|")
    for k in ("k1", "k2", "k3"):
        def cat(r):
            f = r[k]
            return "never" if f is None else ("before" if f < r["xe"] else ("same" if f == r["xe"] else "never"))
        c = collections.Counter(cat(r) for r in RT)
        cb = collections.Counter(cat(r) for r in RT if r["pcur_below"])
        o(f"| {k.upper()} | {c['before']} | {c['same']} | {c['never']} | {cb['before']} / {cb['same']} / {cb['never']} |")
    o("")
    o("### I2. After the plain return exit (the engine's own `rt`): ONE re-entry, model (R2 = second confirmed break, any alive; R1 = the engine's own entry again — only if the level was never stabbed)\n")
    o("| line | exits | R2 filled | R2 take / return / stop / time | R2 Σ result % | R2 из 100: win | R1 filled | R1 Σ result % | R1 dead (level stabbed) |")
    o("|---|---|---|---|---|---|---|---|---|")
    for name, sel in LS:
        X = [r for r in RT if sel(r)]
        f2_ = [r for r in X if r["r2"]["filled"]]
        f1_ = [r for r in X if r["r1"]["filled"]]
        oc = collections.Counter(r["r2"]["outcome"] for r in f2_)
        o(f"| {name} | {len(X)} | {len(f2_)} | {oc['take']} / {oc['return']} / {oc['stop']} / {oc['time']} | {f2(sum(r['r2']['r_pct'] for r in f2_)) if GATE else NA} | {f1(100 * np.mean([r['r2']['cls'] == 'win' for r in f2_])) if f2_ else '—'} | {len(f1_)} | {f2(sum(r['r1']['r_pct'] for r in f1_)) if GATE else NA} | {sum(1 for r in X if r['r1'].get('dead'))} |")
    o("")
    # ── J: re-entry lines after the capitulation
    o("### J. ONE re-entry after the capitulation (primary guard), K0N + e: R1 = engine's own entry on the same level (K3 fires only, level alive); R2 = «другой вход» second confirmed break ('сетап кололся' for K1/K2)\n")
    o("| kind | fires | R1 filled · Σ % · из 100 win · outcomes take/return/stop/time | R2 filled · Σ % · из 100 win · outcomes | Δ cap + R2 pp a month | Δ cap + R1 pp a month (K3/ANY only; never summed with R2) |")
    o("|---|---|---|---|---|---|")
    for kind in KINDS:
        R = P["fix5"]["rows"][kind]
        n = len(R)
        x1 = [r for r in R if r.get("r1", {}).get("filled")]
        x2 = [r for r in R if r["r2"].get("filled")]

        def st(x, key):
            if not x:
                return "0"
            oc = collections.Counter(r[key]["outcome"] for r in x)
            return f"{len(x)} · {f2(sum(r[key]['r_pct'] for r in x)) if GATE else 'n/a'} · {f1(100 * np.mean([r[key]['cls'] == 'win' for r in x]))} · {oc['take']}/{oc['return']}/{oc['stop']}/{oc['time']}"
        dcap = sum(r["d"] for r in R)
        o(f"| {kind} | {n} | {st(x1, 'r1')} | {st(x2, 'r2')} | {f2((dcap + sum(r['r2']['r_pct'] for r in x2)) / MONTHS) if GATE else NA} | {(f2((dcap + sum(r['r1']['r_pct'] for r in x1)) / MONTHS) if GATE else NA) if kind in ('K3', 'ANY') else '—'} |")
    o("")
    # ── K: fat 70
    FAT = D["fat"]
    rt_by = {r["id"]: r for r in D["rt"]}
    o(f"### K. The TK-990 fat breakouts we traded ({len(FAT)} of the 616; MFE ≥ 670 bps within 60 min of the confirmed break = HINDSIGHT bound), trade by trade — engine exit · scenario fires (s after entry) · after the exit R2 (second break) / R1\n")
    o("| trade | day | engine kind · class · hold s · % | far move bps (bound) | K1 / K2 / K3 fire s | R2 after exit: delay s · result % · outcome | R1 (engine entry again) |")
    o("|---|---|---|---|---|---|---|")
    for tid, fv in sorted(FAT.items(), key=lambda kv: -kv[1]["mfe60"]):
        m, r = meta[tid], rt_by[tid]
        r2 = r["r2"]
        s2 = f"{r2['delay']} · {f2(r2['r_pct']) if GATE else 'n/a'} · {r2['outcome']}" if r2["filled"] else "not filled"
        r1 = r["r1"]
        s1 = f"{r1['delay']} · {f2(r1['r_pct']) if GATE else 'n/a'} · {r1['outcome']}" if r1["filled"] else ("dead" if r1.get("dead") else "not filled")
        o(f"| {tid} | {m['day']} | {m['kind']} · {m['cl']} · {m['hold']} · {f2(m['pnl'])} | {int(fv['mfe60'])} | {r['k1'] if r['k1'] is not None else '—'} / {r['k2'] if r['k2'] is not None else '—'} / {r['k3'] if r['k3'] is not None else '—'} | {s2} | {s1} |")
    o("")
    fr = [rt_by[t] for t in FAT]
    f2f = [r for r in fr if r["r2"]["filled"]]
    o(f"Fat set summary: R2 filled {len(f2f)} of {len(fr)}; R2 Σ {(f2(sum(r['r2']['r_pct'] for r in f2f)) + ' % (' + f2(sum(r['r2']['r_pct'] for r in f2f) / MONTHS) + ' pp a month') if GATE else NA}, selected on the outcome = hindsight set, NOT a rate); the same R2 on ALL rt exits is table I2.\n")

    # ── L: the 33 trades with P_cur below L (apart)
    pc = {tid for tid, m in meta.items() if m["pcur_below"]}
    o(f"### L. The {len(pc)} trades with P_cur BELOW L (the current pivot is the lower one; K2 then sits below L), primary guard, K0N + e\n")
    o("| kind | trades | classes (stop · small · win) | fires on them | Δ Σ % | Δ pp a month |")
    o("|---|---|---|---|---|---|")
    cc = collections.Counter(meta[t]["cl"] for t in pc)
    for kind in KINDS:
        R = [r for r in P["fix5"]["rows"][kind] if r["id"] in pc]
        o(f"| {kind} | {len(pc)} | {cc['stop']}·{cc['small']}·{cc['win']} | {len(R)} | {f2(sum(r['d'] for r in R))} | {f2(sum(r['d'] for r in R) / MONTHS)} |")
    o("")
    # ── M: what the price DID — the 42 stops
    def pic(pa):
        if pa is None:
            return "—"
        if pa["vs_edge"] > 0:
            return "A never entered the zone"
        if pa["vs_L"] > 0:
            return "B entered the zone, L not touched"
        if pa["vs_L"] > -5.0:
            return "C touched L inside the 5 bps band"
        return "D stabbed L beyond the guard"
    def tt(x):
        return "—" if x is None else str(x)
    S2 = [s_ for s_ in S if s_.get("path")]
    o(f"### M. What the price DID before each stop ({len(S2)} of {len(S)} stops with a path; bps from the lowest 1-s low in the entry second after the fill … the bar before the stop fill; + = the low stayed ABOVE the line, − = below)\n")
    o("Pictures: A the low never reached the zone edge L × 1,001 · B reached the zone, never touched L · C touched L but stayed inside the 5 bps band · D stabbed L beyond the guard (the only picture K1 / K2 / the engine return exit can use).\n")
    o("| trade | day | entry grp / bps | hold s | low vs zone edge | vs L | vs P_cur | vs P_prev | MFE bps (at s) | first zone s | rise low → stop bps | picture | K3 fire s |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for s_ in sorted(S2, key=lambda x: x["day"]):
        pa = s_["path"]
        vp = "—" if pa["vs_prev"] is None else f1(pa["vs_prev"])
        o(f"| {s_['id']} | {s_['day']} | {s_['grp']} {s_['e_bps']} | {s_['hold']} | {f1(pa['vs_edge'])} | {f1(pa['vs_L'])} | {f1(pa['vs_cur'])} | {vp} | {f1(pa['mfe'])} ({pa['t_mfe']}) | {tt(pa['t_zone'])} | {f1(pa['rise_after'])} | {pic(pa)} | {s_['fires'].get('K3', '—')} |")
    o("")
    pcs = collections.Counter(pic(s_["path"]) for s_ in S2)
    o("Stops by picture: " + " · ".join(f"{k} {v}" for k, v in sorted(pcs.items())) + f". Median MFE {f1(float(np.median([s_['path']['mfe'] for s_ in S2])))} bps, median closest approach to L {f1(float(np.median([s_['path']['vs_L'] for s_ in S2])))} bps (+ = above), median hold {int(np.median([s_['hold'] for s_ in S2]))} s.\n")
    # ── N: the same read by class — is the pivot picture a property of the stop trades?
    o("### N. The same picture by class — all 616 (path from the prints strictly after the fill (tick fix) to the original exit), primary guard\n")
    o("| class | trades | A / B / C / D | armed (picture D) by 60 s / 300 s / 900 s / ever, of 100 | median MFE bps | median hold s | median closest approach vs L bps |")
    o("|---|---|---|---|---|---|---|")
    for cl in CLS:
        X = [m["path"] for m in meta.values() if m["cl"] == cl and m.get("path")]
        if not X:
            continue
        c = collections.Counter(pic(x)[0] for x in X)
        ta = np.array([x["t_arm"] if x["t_arm"] is not None else 10 ** 9 for x in X])
        o(f"| {cl} | {len(X)} | {c['A']} / {c['B']} / {c['C']} / {c['D']} | {f1(100 * np.mean(ta <= 60))} / {f1(100 * np.mean(ta <= 300))} / {f1(100 * np.mean(ta <= 900))} / {f1(100 * np.mean(ta < 10 ** 9))} | {f1(float(np.median([x['mfe'] for x in X])))} | {int(np.median([x['hold'] for x in X]))} | {f1(float(np.median([x['vs_L'] for x in X])))} |")
    o("")
    open(out, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
