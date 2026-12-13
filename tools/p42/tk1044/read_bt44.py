#!/usr/bin/env python3
"""TK-1044 R3: the reading of the engine passes (protocol PS-1386 sections 6.3, 7.1, 8, 10 G4, 12, 16): the BT cells against the comparator without `e2`, the null of 2000 random same-count sets of BT0's trades,
the two-line decomposition, BT0 / BT-D / BTg1, the fill gap, the money line against the traded base `x_e25_cn`, and the engine confirm of the skips (`xk`) beside the post-hoc reading.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1024/code:/data/tk1044/code /data/tk592/venv/bin/python -I read_bt44.py bt <bt run root> <bt_rows.csv> <rows.csv> <out dir> [draws]
       ... read_bt44.py xk <xk run root> <sets.json> <rows.csv> <out dir>
`lib.rows` (tools/p42/tk1024/lib.py): first-come trades, entries <= 13.11.2026 by entry day, pnl = net x 5 in $ at $500 -> % of the deposit = pnl / 25.
"""
import csv
import json
import os
import sys

import numpy as np

sys.path[:0] = ["/data/tk1024/code", "/data/tk985/code-s1b-a3", "/data/tk1044/code", os.path.dirname(os.path.abspath(__file__))]
import lib as L  # noqa: E402
import robust44 as RB  # noqa: E402
import affected as AFF  # noqa: E402

M_ALL, M25, M26 = 16.0, 5.0, 11.0
SEED = 1044


def tl(rows):
    """robust44 trade list of engine rows (p = % of the deposit)."""
    return dict(mo=np.array([r["mo"] for r in rows]), ext=np.array([r["ext"] for r in rows]), p=np.array([r["pnl"] / 25.0 for r in rows]),
                stop=np.array([r["kind"] == "stop" for r in rows]), sym=np.array([r["sym"] for r in rows]))


def pp(rows, per=None):
    x = [r for r in rows if per is None or (r["mo"] < "2026") == (per == "2025")]
    return sum(r["pnl"] for r in x) / 25.0 / (M_ALL if per is None else M25 if per == "2025" else M26)


def key(r):
    return (r["sym"], r["sig"])


def base_rows(path):
    R = [r for r in csv.DictReader(open(path)) if r["cell"] == "K0N" and r["fc"] == "1" and r["day"] <= "2026-11-13"]
    return {(r["sym"], int(r["sig"])): r for r in R}


def null_bt(bt0, skipped_by_month, rng, D):
    """D random same-count month-stratified sets of BT0's trades at the monthly counts of the skipped setups: Σ % pooled / 2025 / 2026."""
    out = np.zeros((D, 3))
    note = []
    mo = np.array([r["mo"] for r in bt0])
    p = np.array([r["pnl"] / 25.0 for r in bt0])
    for m, cnt in sorted(skipped_by_month.items()):
        ix = np.flatnonzero(mo == m)
        c = min(cnt, len(ix))
        if c < cnt:
            note.append(f"{m}: count {cnt} > BT0 trades {len(ix)}")
        if c == 0:
            continue
        sel = ix[np.argpartition(rng.random((D, len(ix))), c - 1, axis=1)[:, :c]] if c < len(ix) else np.tile(ix, (D, 1))
        s = p[sel].sum(1)
        out[:, 0] += s
        out[:, 1 if m < "2026" else 2] += s
    return out, note


def fmt(x):
    return f"{x:+.2f}"


def cmd_bt(root, btr, rows_csv, out, D):
    rng = np.random.default_rng(SEED)
    cells = {c: L.rows(root, c) for c in ("x_e25_cn", "cmp_e20", "bt0", "bt1", "bt2", "btd1", "btg1") if os.path.isdir(f"{root}/m02/{c}")}
    if os.path.isdir(f"{root}/m02/btd2"):
        cells["btd2"] = L.rows(root, "btd2")
    B = base_rows(rows_csv)
    R = {r["id"]: r for r in csv.DictReader(open(btr))}
    rows = list(R.values())
    ids_fire1 = {(r["sym"], int(r["sig"])) for r in rows if r["fire"] == "1"}
    ids_fire2 = {(r["sym"], int(r["sig"])) for r in rows if r["fire"] == "1" and r["hang_ok"] == "1"}
    allk = {(r["sym"], int(r["sig"])): r for r in rows}
    s = []
    w = s.append
    w("# TK-1044 R3: BT passes (engine; seen only; position = deposit, no leverage; % of the deposit; pp a month = Σ / 16, 2025 / 5, 2026 / 11; fee Bybit VIP 3 maker 1,4 / taker 3,5 bps, delay 4 ms)\n")
    # R1 prints (before any join in the protocol; here from the row file and the stored base)
    w("## Fire counts and the gate's victims (R1 print)\n\n| year | setups | BT1 fires | BT2 fires | BT1 rows with t + 4 ms ≥ the stored base exit (what the TK-951 anchor gate would drop; upper bound) |\n|---|---|---|---|---|")
    for y in ("2025", "2026"):
        xs = [r for r in rows if r["mo"][:4] == y]
        vic = sum(1 for r in xs if r["fire"] == "1" and int(r["t1"]) + 4 >= int(B[(r["sym"], int(r["sig"]))]["ext"]))
        w(f"| {y} | {len(xs)} | {sum(1 for r in xs if r['fire'] == '1')} | {sum(1 for r in xs if r['fire'] == '1' and r['hang_ok'] == '1')} | {vic} |")
    # engine counters xe[no_row, before_entry, after_anchor_exit, no_print, entered] (meta.json of each window; sums over the windows that own each year; the windows' T0 prefix days are inside the counts)
    W25 = ("y08", "y09", "y10", "y11", "y12")
    w("\n## Engine counters `xe` per pass and year (G4; [no row, before entry, after anchor exit, no print, entered]; raw window sums)\n\n| cell | 2025 | 2026 |\n|---|---|---|")
    for c in ("bt0", "bt1", "bt2", "btd1", "btg1", "btd2"):
        if c not in cells:
            continue
        acc = {"2025": np.zeros(5, int), "2026": np.zeros(5, int)}
        for wd in sorted(os.listdir(root)):
            mp = f"{root}/{wd}/{c}/meta.json"
            if os.path.exists(mp):
                acc["2025" if wd in W25 else "2026"] += np.array(json.load(open(mp))["short"]["xe_[no_row,before_entry,after_anchor_exit,no_print,entered]"])
        w(f"| {c} | {acc['2025'].tolist()} | {acc['2026'].tolist()} |")
    # counts per cell
    w("\n## Cells (engine, first-come trades, entries ≤ 13.11.2026)\n\n| cell | trades | NET pp a month | 2025 pp | 2026 pp | перехай days | DD % ($) | WR % | monthly Sharpe | stops n · % | small minuses n · % | wins n · % | max stops / minuses in a row |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    summ = {}
    for c, rr in cells.items():
        sm = RB.summary(tl(rr))
        summ[c] = sm
        w(f"| {c} | {sm['n']} | {sm['pp']:+.2f} | {pp(rr, '2025'):+.2f} | {pp(rr, '2026'):+.2f} | {sm['gap']} | {sm['dd']:.2f} (${sm['dd_usd']:.1f}) | {sm['wr']:.1f} | {sm['sharpe']:.2f} | {sm['n_stop']} · {sm['s_stop']:+.2f} | {sm['n_small']} · {sm['s_small']:+.2f} | {sm['n_win']} · {sm['s_win']:+.2f} | {sm['max_stops_row']} / {sm['max_minus_row']} |")
    cx = {key(r): r for r in cells["x_e25_cn"]}
    g0 = sum(1 for k, r in B.items() if k in cx and cx[k]["ent"] == int(r["ent"]) and cx[k]["ext"] == int(r["ext"]) and abs(cx[k]["pnl"] / 25.0 - float(r["pct"])) < 1e-6)
    w(f"\nG0 (the traded base): the engine control `x_e25_cn` of this pass reproduces the stored rows row by row (sig, ent, ext, pct to 1e-6): {g0} of {len(B)} rows; engine first-come trades {len(cx)}.\n")
    cmpr, b0 = cells["cmp_e20"], cells["bt0"]
    w(f"\nG4: BT0 enters {len(b0)} first-come trades (the base line without `e2`: {len(cmpr)}; the traded base: {len(cells['x_e25_cn'])}); setups with a BT0 trade: {len({key(r) for r in b0} & set(allk))} of {len(allk)}.\n")
    # BT null + decomposition
    resj = {}
    for nm, fire, cell in (("BT1", ids_fire1, "bt1"), ("BT2", ids_fire2, "bt2")):
        if cell not in cells:
            continue
        bt = cells[cell]
        sk_m = {}
        for k, r in allk.items():
            if k not in fire:
                sk_m[r["mo"]] = sk_m.get(r["mo"], 0) + 1
        nul, note = null_bt(b0, sk_m, rng, D)
        d_style = [pp(b0, None) - pp(cmpr, None), pp(b0, "2025") - pp(cmpr, "2025"), pp(b0, "2026") - pp(cmpr, "2026")]
        nul_d = np.column_stack([d_style[0] - nul[:, 0] / M_ALL, d_style[1] - nul[:, 1] / M25, d_style[2] - nul[:, 2] / M26])
        obs = [pp(bt, None) - pp(cmpr, None), pp(bt, "2025") - pp(cmpr, "2025"), pp(bt, "2026") - pp(cmpr, "2026")]
        q = [np.percentile(nul_d[:, j], [5, 50, 95]) for j in range(3)]
        # decomposition against BT0 (paired by setup)
        b0m, btm = {key(r): r for r in b0}, {key(r): r for r in bt}
        skip_part = -sum(b0m[k]["pnl"] / 25.0 for k in b0m if k in allk and k not in fire)
        kept = [(btm[k]["pnl"] / 25.0 if k in btm else 0.0) - (b0m[k]["pnl"] / 25.0 if k in b0m else 0.0) for k in set(btm) | set(b0m) if k in fire or k not in allk]
        kept_part = sum(kept)
        # day-block CI of the kept part (paired, by exit day of the BT trade; 7-day blocks)
        d = np.zeros(RB.NDAY)
        for k in set(btm) | set(b0m):
            if k in fire or k not in allk:
                r = btm.get(k) or b0m.get(k)
                j = RB.day_idx(r["ext"])
                if 0 <= j < RB.NDAY:
                    d[j] += (btm[k]["pnl"] / 25.0 if k in btm else 0.0) - (b0m[k]["pnl"] / 25.0 if k in b0m else 0.0)
        lo, hi = AFF.boot_ci(d, np.random.default_rng(SEED), 7, 2000, (2.5, 97.5))
        gaps = [float(r["gap_bps"]) / 100.0 for r in rows if r["fire"] == "1" and r["gap_bps"] != "" and (nm == "BT1" or r["hang_ok"] == "1")]
        gap_pp = sum(gaps) / M_ALL
        p_one = (1 + int((nul_d[:, 0] >= obs[0] - 1e-12).sum())) / (D + 1)
        n_fire = [sum(1 for r in rows if r["fire"] == "1" and r["mo"][:4] == y and (nm == "BT1" or r["hang_ok"] == "1")) for y in ("2025", "2026")]
        above = obs[0] > q[0][2]
        cand = (obs[1] > 0 and obs[2] > 0 and ((obs[1] > q[1][2] and obs[2] > q[2][1]) or (obs[2] > q[2][2] and obs[1] > q[1][1])))
        if min(n_fire) < 20:
            lab = f"мало сделок (fires 2025 {n_fire[0]}, 2026 {n_fire[1]})"
        elif cand:
            lab = "кандидат"
        elif above:
            lab = "partial"
        else:
            lab = f"not distinguishable (sees ≥ {q[0][2] - q[0][1]:.2f} pp a month)"
        fill = "fill-sensitive" if (obs[0] - q[0][1]) <= 2 * gap_pp else "not fill-sensitive"          # the rule as written: Δobs − null p50 not larger than twice the SIGNED Σ gap
        resj[nm] = dict(obs=obs, q=[x.tolist() for x in q], label=lab, fill=fill, p_one=p_one, skip=skip_part, kept=kept_part, gap_pp=gap_pp, n_fire=n_fire, note=note, style=d_style)
        w(f"## {nm} against the comparator without `e2` (Δ = NET({nm}) − NET(comparator), pp a month)\n")
        w(f"- Δobs pooled **{obs[0]:+.2f}** (2025 {obs[1]:+.2f}, 2026 {obs[2]:+.2f}); the BT null (BT0 − comparator − Σ of a random same-count set of BT0's trades, {D} draws) pooled p5 / p50 / p95 {q[0][0]:+.2f} / {q[0][1]:+.2f} / {q[0][2]:+.2f}; 2025 {q[1][1]:+.2f} / {q[1][2]:+.2f}; 2026 {q[2][1]:+.2f} / {q[2][2]:+.2f}.")
        w(f"- Decomposition of Δ(BT − BT0): skipped part [− Σ % of BT0's trades on the {len(allk) - len(fire)} setups with no fire] {skip_part / M_ALL:+.2f} + kept part [Σ (BT − BT0) paired, {len(fire)} setups] {kept_part / M_ALL:+.2f} (7-day block 95 % CI {lo / M_ALL:+.2f} … {hi / M_ALL:+.2f}); the entry-style part Δ(BT0 − comparator) {d_style[0]:+.2f}.")
        w(f"- Fill gap: Σ over the {len(gaps)} fired rows of (stale last-before fill − `fill_next` fill) = {gap_pp:+.2f} pp a month (the gain the stale rule would have given): **{fill}**; P(null ≥ Δobs) {p_one:.3f}.")
        w(f"- Label (seen only — rows read 4×, no unseen day): **{lab}** · {fill}." + (f" Null notes: {'; '.join(note)}" if note else "") + "\n")
    # BT-D, BTg1
    if "btd1" in cells:
        w(f"BT-D1 (delays permuted inside the month, no burst condition): NET {summ['btd1']['pp']:+.2f} pp a month; BT1 − BT-D1 = {pp(cells['bt1'], None) - pp(cells['btd1'], None):+.2f} (2025 {pp(cells['bt1'], '2025') - pp(cells['btd1'], '2025'):+.2f}, 2026 {pp(cells['bt1'], '2026') - pp(cells['btd1'], '2026'):+.2f}) = the part owed to the burst timing and not to waiting at all (control, no label).")
    if "btg1" in cells:
        w(f"BTg1 (the gated TK-951 form, info): NET {summ['btg1']['pp']:+.2f}, trades {len(cells['btg1'])}; BT1 − BTg1 = {pp(cells['bt1'], None) - pp(cells['btg1'], None):+.2f} pp a month (is the burst worth it on the setups our limit already paid out on).")
    w(f"BT0 (market entry AT the base entry): NET {summ['bt0']['pp']:+.2f}; the comparator (base without `e2`) {summ['cmp_e20']['pp']:+.2f}; the traded base {summ['x_e25_cn']['pp']:+.2f}.\n")
    # paired decomposition by money component (gross, fees, entry price) of the entry-style and waiting steps
    w("## Paired decomposition by money component (matched setups; Σ % of the deposit over the matched trades and pp a month; entry price gap for a SHORT: positive = a higher sell = better for us)\n\n| pair (A − B) | matched | Σ Δ NET % | Σ Δ gross % | Σ Δ fees % | Σ Δ funding % | mean entry-price gap bps | pp a month |\n|---|---|---|---|---|---|---|---|")
    for a_, b_ in (("bt0", "cmp_e20"), ("bt1", "bt0"), ("bt1", "btd1"), ("btg1", "bt1"), ("cmp_e20", "x_e25_cn")):
        if a_ not in cells or b_ not in cells:
            continue
        am, bm = {key(r): r for r in cells[a_]}, {key(r): r for r in cells[b_]}
        ks = set(am) & set(bm)
        g = lambda f: sum(am[k][f] - bm[k][f] for k in ks) / 25.0
        gap = np.mean([(am[k]["ent_px"] - bm[k]["ent_px"]) / bm[k]["ent_px"] * 1e4 for k in ks]) if ks else float("nan")
        w(f"| {a_} − {b_} | {len(ks)} | {g('pnl'):+.2f} | {g('gross'):+.2f} | {g('fees'):+.2f} | {g('fund'):+.2f} | {gap:+.2f} | {g('pnl') / M_ALL:+.2f} |")
    w("")
    # money line against the traded base
    w("## Money line against the traded base `x_e25_cn` (descriptive, no label, not a trial)\n\n| cell | pp a month | Δ vs the traded base pp | перехай | DD % | monthly Sharpe | months ≥ 0 | worst month |\n|---|---|---|---|---|---|---|---|")
    bp = summ["x_e25_cn"]["pp"]
    for c in ("x_e25_cn", "cmp_e20", "bt0", "bt1", "bt2", "btg1"):
        if c in cells:
            sm = summ[c]
            w(f"| {c} | {sm['pp']:+.2f} | {sm['pp'] - bp:+.2f} | {sm['gap']} | {sm['dd']:.2f} | {sm['sharpe']:.2f} | {sm['nonneg']} of 16 | {sm['worst']:+.1f} |")
    w("")
    base_tr = tl(cells["x_e25_cn"])
    cols = {"base": base_tr, "cmp_e20": tl(cmpr), "bt0": tl(b0), "bt1": tl(cells["bt1"]), "bt2": tl(cells["bt2"])}
    txt, _ = RB.md_block(cols, RB.monthly(base_tr))
    w("## В-299 robustness block (entry month; exit-day axis for перехай / DD)\n\n" + txt)
    for nm in ("bt1", "bt2"):
        w(RB.md_monthly(nm, cols[nm], base_tr))
    open(f"{out}/r3_bt.md", "w", encoding="utf-8", newline="\n").write("\n".join(s) + "\n")
    json.dump(resj, open(f"{out}/r3_bt.json", "w"), default=float)
    print("\n".join(s[:8]))
    print("written", f"{out}/r3_bt.md")


def cmd_xk(root, sets_json, rows_csv, out):
    """engine confirm of the skips: per xk cell the engine trades against the control `x_e25_cn`: affected Δ (knock-on trades included) beside the post-hoc Δ of the stored rows."""
    J = json.load(open(sets_json))
    B = base_rows(rows_csv)
    ctl = L.rows(root, "x_e25_cn")
    s = ["# TK-1044 G4: engine confirm of the skips (`xk`) beside the post-hoc reading (seen only)\n", "| cell | set n | engine trades | non-affected trades byte-equal | engine Δ pp a month (knock-on included) | post-hoc Δ pp a month | trades that differ |\n|---|---|---|---|---|---|---|"]
    names = [d for d in sorted(os.listdir(f"{root}/m02")) if d.startswith("xk_")]
    cm = {key(r): r for r in ctl}
    for d in names:
        c = d[3:]
        e = L.rows(root, d)
        em = {key(r): r for r in e}
        sk = {(i.rsplit("_", 1)[0], int(i.rsplit("_", 1)[1])) for i in J["sets"].get(c, [])}
        post = -sum(float(B[k]["pct"]) for k in sk) / M_ALL if sk else float("nan")
        skipped = sk
        same = sum(1 for k in em if k in cm and em[k]["ext"] == cm[k]["ext"] and abs(em[k]["pnl"] - cm[k]["pnl"]) < 1e-9)
        diff = len(set(em) ^ set(cm)) + sum(1 for k in em if k in cm and (em[k]["ext"] != cm[k]["ext"] or abs(em[k]["pnl"] - cm[k]["pnl"]) >= 1e-9))
        s.append(f"| {c} | {len(skipped)} | {len(e)} | {same} | {pp(e, None) - pp(ctl, None):+.2f} | {post:+.2f} | {diff} |")
    cols = {"base": tl(ctl)}
    s.append("\n## Engine lines of the skips (first-come trades; knock-on trades included; the money line of the realistic skip)\n\n| cell | trades | NET pp a month | 2025 pp | 2026 pp | перехай days | DD % | WR % | monthly Sharpe | stops n · % | small minuses n · % | wins n · % | months ≥ 0 | worst month |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for nm, rr in [("x_e25_cn", ctl)] + [(d, L.rows(root, d)) for d in names]:
        sm = RB.summary(tl(rr))
        if nm != "x_e25_cn":
            cols[nm] = tl(rr)
        s.append(f"| {nm} | {sm['n']} | {sm['pp']:+.2f} | {pp(rr, '2025'):+.2f} | {pp(rr, '2026'):+.2f} | {sm['gap']} | {sm['dd']:.2f} | {sm['wr']:.1f} | {sm['sharpe']:.2f} | {sm['n_stop']} · {sm['s_stop']:+.2f} | {sm['n_small']} · {sm['s_small']:+.2f} | {sm['n_win']} · {sm['s_win']:+.2f} | {sm['nonneg']} of 16 | {sm['worst']:+.1f} |")
    txt, _ = RB.md_block(cols, RB.monthly(cols["base"]))
    s.append("\n## В-299 robustness block of the engine skips\n\n" + txt)
    for nm in ("xk_C4", "xk_C2"):
        if nm in cols:
            s.append(RB.md_monthly(nm, cols[nm], cols["base"]))
    open(f"{out}/g4_xk.md", "w", encoding="utf-8", newline="\n").write("\n".join(s) + "\n")
    print("\n".join(s))


if __name__ == "__main__":
    a = sys.argv
    if a[1] == "bt":
        cmd_bt(a[2], a[3], a[4], a[5], int(a[6]) if len(a) > 6 else 2000)
    else:
        cmd_xk(a[2], a[3], a[4], a[5])
