#!/usr/bin/env python3
"""TK-1055 step 0 (critic FIX 3 / 4; ONE counted look on STORED rows, before any engine cell): the leave-top-N-out curve of the stored p10k6 / p10h0 against the same-trim affected null (the headline signal read of the task), the
episode count of the top-10 paired trades, how many of them R1 keeps / the far stops 3 / 4 % kill, the base-kind table, the R1 / R2 counts, the 626 vs 615 reconciliation, the model of the stop 3 / 4 % cells on stored prints.
Reads only the stored TK-1053 cells (root with <window>/<cell>) and pass55.json; prints the max entry day of every stored file it opens and STOPS if any row is >= 11.12.2026.

  srv: PYTHONPATH=/data/tk1055/code:/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python step0_55.py <root> <pass55.json> <out dir>
"""
import json
import os
import sys

import numpy as np

import lib as L
import lib53 as Z
import lib55 as Q
import read53 as R53

CELLS = ("x_e25_cn", "p10k6", "p10h0")
SEED = 1055


def pct(a, q):
    return float(np.percentile(a, q))


def main(root, pass_json, out):
    os.makedirs(out, exist_ok=True)
    P = []
    pr = P.append
    scan = Q.raw_scan(root, CELLS)
    pr("# TK-1055 step 0 on stored rows (one counted look; seen data, no engine cell; money in pp of the deposit a month, $ on $500: 1 pp = $5; 16 months, 2025 = 5, 2026 = 11)\n")
    pr("## 0. Isolation: max entry day of every stored file opened (STOP at >= 2026-12-11)\n")
    pr("| cell | rows (all days) | max entry day over the 14 windows | windows with a row after 2026-11-13 |")
    pr("|---|---|---|---|")
    for c in CELLS:
        xs = [x for x in scan if x[0] == c]
        pr(f"| {c} | {sum(x[2] for x in xs)} | {max(x[3] for x in xs)} | {sum(1 for x in xs if x[3] > '2026-11-13')} |")
    raw_b = Q.raw_rows(root, Q.BASE)
    base_all = Z.all_rows(root, Q.BASE)
    base_fc = Z.reading_a(base_all)
    nonfc = [r for r in base_all if not r["fc"]]
    bkey_take = {L.skey(r): r["takes"] for r in raw_b}
    pr("\n## 1. Counts and the 626 vs 615 reconciliation (base cell, rows of the stored TK-1053 root)\n")
    pr(f"Raw rows {len(raw_b)} = owned days {sum(1 for r in raw_b if r['owned'])} + not owned {sum(1 for r in raw_b if not r['owned'])}; owned rows after 13.11.2026 (used-up days 14.11-10.12): {sum(1 for r in raw_b if r['owned'] and r['day'] > '2026-11-13')}; "
       f"pool rows <= 13.11.2026: {len(base_all)}; first-come (reading A): {len(base_fc)}; non-first-come rows: {len(nonfc)} (the 626 - 615 = 11 rows, listed):\n")
    pr("| day | coin | kind | take legs | net $ | window |")
    pr("|---|---|---|---|---|---|")
    for r in sorted(nonfc, key=lambda r: r["ent"]):
        pr(f"| {r['day']} | {r['sym']} | {r['kind']} | {bkey_take.get(L.skey(r), '?')} | {r['pnl'] / 5:+.2f} | {r['w']} |")
    n_tk = {0: 0, 1: 0}
    for r in raw_b:
        n_tk[1 if r["takes"] >= 1 else 0] += 1
    n_fc = {0: sum(1 for r in base_fc if bkey_take[L.skey(r)] == 0), 1: sum(1 for r in base_fc if bkey_take[L.skey(r)] >= 1)}
    pr(f"\nTake legs of the base row: all raw rows 0 / >= 1 = {n_tk[0]} / {n_tk[1]} (the count that fixed R1, TK-1055 draft); first-come <= 13.11.2026 rows 0 / >= 1 = {n_fc[0]} / {n_fc[1]} of {len(base_fc)}. "
       f"R1's threshold >= 1 take leg is a natural binary (a base trade either banked a take or not), fixed from the counts, not tuned.")
    # --- cells
    mo_of = {L.skey(r): r["mo"] for r in base_fc}
    cells = {}
    for c in ("p10k6", "p10h0"):
        al = Z.all_rows(root, c)
        a, lost, ov = Z.reading_apre(al, base_all)
        d = Q.pair_d(a, base_fc)
        cells[c] = dict(all=al, rows=a, d=d, lost=len(lost))
    bmap = {L.skey(r): r for r in base_fc}
    pr("\n## 2. Base-kind table (615 first-come; kind of the BASE row x take legs; n; Σ paired Δ in $ of the stored p10k6 and p10h0 = cell - base)\n")
    pr("| base kind | take legs | n | Σ Δ p10k6 $ | Σ Δ p10h0 $ | p10k6 far stops n |")
    pr("|---|---|---|---|---|---|")
    grp = {}
    cm = {L.skey(r): r for r in cells["p10k6"]["rows"]}
    for r in base_fc:
        k = L.skey(r)
        g = (r["kind"], "0" if bkey_take[k] == 0 else ">= 1")
        o = grp.setdefault(g, dict(n=0, a=0.0, b=0.0, fs=0))
        o["n"] += 1
        o["a"] += cells["p10k6"]["d"][k] * 5
        o["b"] += cells["p10h0"]["d"][k] * 5
        o["fs"] += 1 if (k in cm and Q.is_far_stop(cm[k], r)) else 0
    for g in sorted(grp):
        o = grp[g]
        pr(f"| {g[0]} | {g[1]} | {o['n']} | {o['a']:+.1f} | {o['b']:+.1f} | {o['fs']} |")
    # --- R1 / R2 counts
    r2k6, npause, paused = Q.r2_rows(cells["p10k6"]["rows"], base_fc)
    far_st = [r for r in base_fc if L.skey(r) in cm and Q.is_far_stop(cm[L.skey(r)], r)]
    pr(f"\nR1 / R2 counts (stored p10k6 rows, entries <= 13.11): R1 keeps the far part on {n_fc[1]} of {len(base_fc)} base trades, drops it on {n_fc[0]} (Δ = 0 there). "
       f"R2 (3 far stops in a row, 24 h pause from the third stop's exit): far stops {len(far_st)}, pauses {npause}, paused entries {len(paused)}, of them in 2025-08: {sum(1 for k in paused if mo_of[k] == '2025-08')}, outside 2025-08: {sum(1 for k in paused if mo_of[k] != '2025-08')} "
       f"(the pause counts are counts of keys, no money printed here: R1 / R2 money is read in the result reader).")
    # --- leave-top-N-out
    ns = (0, 5, 10, 20)
    fixed = {}
    for c in ("p10k6", "p10h0"):
        d = cells[c]["d"]
        fixed[c] = [list(k) for k in sorted(d, key=lambda k: -d[k])[:10]]
    drop6 = {tuple(k) for k in fixed["p10k6"]}
    pr("\n## 3. The headline signal read: leave-top-N-out on a FIXED key set against the same-trim null (400 draws, seed %d, trim applied inside each draw)\n" % SEED)
    pr("(a) Paired Δ vs the base (the record; the 615 base keys; A-pre rows). The null here does not exist for a paired-vs-base statistic of a structure that touches every key (see (b) p10h0); the curve is descriptive.\n")
    pr("| cell | N out | pooled pp a month | bootstrap 90 % (7-day blocks, trim inside each resample) | 2025 | 2026 | share of the top-N in the total |")
    pr("|---|---|---|---|---|---|---|")
    curves = {}
    for c in ("p10k6", "p10h0"):
        d = cells[c]["d"]
        keys = list(d)
        t = Q.trim_rows(d, keys, mo_of, ns, drop=drop6)
        curves[c] = t
        bt = Q.boot_trim(d, {k: R53.day_idx(bmap[k]["ent"]) for k in keys}, R53.NDAY, ns)
        bfx = Q.boot_trim({k: v for k, v in d.items() if k not in drop6}, {k: R53.day_idx(bmap[k]["ent"]) for k in keys}, R53.NDAY, (0,))
        for n in ns + ("fixed",):
            v = t[n]
            nm = f"{n}" if n != "fixed" else "p10k6 fixed top-10 keys (F6)"
            b = bt[n] if n != "fixed" else bfx[0]
            pr(f"| {c} | {nm} | {v['pooled']:+.2f} | [{b[0]:+.2f}; {b[2]:+.2f}] | {v['y2025']:+.2f} | {v['y2026']:+.2f} | {100 * v['share']:.0f} % |")
    pr("\n(b) Affected Δ (RULEBOOK §3: cell - its twin on the keys where they differ; p10k6 vs p10h0 = the +6R take; p10h0 vs the base = the far part itself) against the same-trim null of the same count of month-stratified base keys.\n")
    pr("| cell vs twin | affected n (2025 / 2026) | N out | obs pooled | obs 2025 | obs 2026 | null 2025 p50 / p75 / p95 | null 2026 p50 / p75 / p95 |")
    pr("|---|---|---|---|---|---|---|---|")
    nulls = {}
    for c, ctrl_all in (("p10k6", cells["p10h0"]["all"]), ("p10h0", base_all)):
        d, aff = Q.aff_d(cells[c]["all"], ctrl_all, base_fc)
        cnt = {y: sum(1 for k in aff if Q.year_of(mo_of[k]) == y) for y in ("2025", "2026")}
        t = Q.trim_rows(d, aff, mo_of, ns, drop=drop6)
        nl = Q.null_trim(d, aff, base_fc, 400, SEED, ns)
        nulls[c] = (d, aff, t, nl)
        for n in ns + ("fixed",):
            v = t[n]
            nn = ns[2] if n == "fixed" else n
            q25 = [pct(nl[nn]["2025"], x) for x in (50, 75, 95)]
            q26 = [pct(nl[nn]["2026"], x) for x in (50, 75, 95)]
            lab = f"{n}" if n != "fixed" else "p10k6 fixed top-10 keys (null trim 10)"
            pr(f"| {c} vs {'p10h0' if c == 'p10k6' else 'base'} | {len(aff)} ({cnt['2025']} / {cnt['2026']}) | {lab} | {v['pooled']:+.2f} | {v['y2025']:+.2f} | {v['y2026']:+.2f} | "
               + " / ".join(f"{x:+.2f}" for x in q25) + " | " + " / ".join(f"{x:+.2f}" for x in q26) + " |")
    pr(f"\nNull note: for p10k6 vs p10h0 the draws are zero on every untouched key (d = 0 where the +6R touch did not fire), so the null is lenient by construction; for p10h0 vs base the affected set is {len(nulls['p10h0'][1])} of {len(base_fc)} keys, "
       f"so a same-count draw is nearly the whole pool and the null is degenerate. Printed, not hidden.")
    # equality of the N = 0 null with read53.aff_null
    ya, o53, c53 = R53.aff_null(cells["p10k6"]["all"], cells["p10h0"]["all"], base_fc, 400, SEED)
    nl0 = nulls["p10k6"][3][0]
    dmax = max(float(np.max(np.abs(np.array(o53[y]) - np.array(nl0[y])))) for y in ("2025", "2026"))
    pr(f"Gate G1-e: the N = 0 null of `lib55.null_trim` equals `read53.aff_null` draw by draw (seed {SEED}, 400 draws): max |difference| {dmax:.2e} pp; obs 2025 / 2026 by read53 {ya['2025']:+.4f} / {ya['2026']:+.4f}.")
    # --- top-10
    pj = json.load(open(pass_json))
    px = {(y["sym"], y["sig"]): y["x"] for y in pj}
    key_of = {L.skey(r): (r["sym"], r["sig"]) for r in base_fc}
    pr("\n## 4. The 10 best paired trades of the stored p10k6 (the fixed key set), by entry: coin, episode, R1 and the far stops 3 / 4 %\n")
    d6 = cells["p10k6"]["d"]
    top = sorted(d6, key=lambda k: -d6[k])[:10]
    rows_top = [dict(bmap[k], d=d6[k], k=k) for k in top]
    eps = Q.episodes(rows_top)
    ep_of = {}
    for i, e in enumerate(eps):
        for r in e:
            ep_of[r["k"]] = i + 1
    pr("| rank | entry day | coin | paired Δ $ | far kind | base take legs | far MAE % (p10k6 life) | stop 3 % kills | stop 4 % kills | episode |")
    pr("|---|---|---|---|---|---|---|---|---|---|")
    n_take = n_k3 = n_k4 = 0
    for i, r in enumerate(sorted(rows_top, key=lambda r: -r["d"]), 1):
        k = r["k"]
        x = px.get(key_of[k])
        c = cm.get(k)
        kind = "far stop" if (c and Q.is_far_stop(c, r)) else ("far cap" if (c and c["ext"] - c["ent"] >= Z.CAP - 90_000) else "take / pre-empted")
        end6 = x["ap"]["k6s6"][2] if x else None
        k3 = bool(x and x["t_s"]["3"] is not None and (end6 is None or x["t_s"]["3"] < end6)) if x else False
        k4 = bool(x and x["t_s"]["4"] is not None and (end6 is None or x["t_s"]["4"] < end6)) if x else False
        tk = bkey_take[k]
        n_take += 1 if tk >= 1 else 0
        n_k3 += k3
        n_k4 += k4
        pr(f"| {i} | {r['day']} | {r['sym']} | {r['d'] * 5:+.2f} | {kind} | {tk} | {x['mae6']:.1f} | {'yes' if k3 else 'no'} | {'yes' if k4 else 'no'} | {ep_of[k]} |" if x else f"| {i} | {r['day']} | {r['sym']} | {r['d'] * 5:+.2f} | {kind} | {tk} | n/a | n/a | n/a | {ep_of[k]} |")
    coins = {r["sym"] for r in rows_top}
    pr(f"\nEpisodes (entries chained by gaps <= 24 h): **{len(eps)} episodes for 10 trades** ({', '.join(str(len(e)) for e in eps)} trades each); distinct entry days {len({r['day'] for r in rows_top})}; distinct coins {len(coins)}; "
       f"top-10 sum ${sum(r['d'] for r in rows_top) * 5:+.1f} of ${sum(d6.values()) * 5:+.1f} ({100 * sum(r['d'] for r in rows_top) / sum(d6.values()):.0f} %).")
    pr(f"Of the 10: base had >= 1 take leg (R1 keeps) {n_take} / killed by R1 {10 - n_take}; the far stop 3 % ends the far part before its take / pre-emption on {n_k3}; the far stop 4 % on {n_k4}.")
    t10 = sorted(cells["p10h0"]["d"], key=lambda k: -cells["p10h0"]["d"][k])[:10]
    pr(f"Second line, p10h0's own top 10: {len(set(t10) & set(top))} of them are in the p10k6 top 10; p10h0 top-10 share {100 * curves['p10h0'][10]['share']:.0f} %.")
    # --- model of stop 3 / 4 %
    fcs = [(r, px.get(key_of[L.skey(r)])) for r in base_fc]
    fcs = [(r, x) for r, x in fcs if x and x["full"]]
    mo_ = Q.MON
    pr("\n## 5. Model of the far stop 3 / 4 % on stored prints (raw, before fees / funding / engine fills; the 4,5 bps exit cost once; A-pre p10k6, fp 10; MODEL, not the engine)\n")
    pr("| far stop | far stops n (of the full-window first-come) | Δ vs the stop 6 % pooled pp a month | 2025 | 2026 |")
    pr("|---|---|---|---|---|")
    for S in (3, 4, 6):
        ns_ = sum(1 for r, x in fcs if x["ap"][f"k6s{S}"][0] == "stop")
        v = {y: 0.1 * sum(x["ap"][f"k6s{S}"][1] - x["ap"]["k6s6"][1] for r, x in fcs if r["period"] == y) / mo_[y] for y in ("2025", "2026")}
        pooled = 0.1 * sum(x["ap"][f"k6s{S}"][1] - x["ap"]["k6s6"][1] for r, x in fcs) / Q.M
        pr(f"| {S} % | {ns_} | {pooled:+.2f} | {v['2025']:+.2f} | {v['2026']:+.2f} |")
    json.dump(dict(fixed_p10k6=fixed["p10k6"], fixed_p10h0=fixed["p10h0"]), open(f"{out}/fixed_keys55.json", "w"))
    open(f"{out}/step0.md", "w", encoding="utf-8").write("\n".join(P) + "\n")
    print("\n".join(P))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
