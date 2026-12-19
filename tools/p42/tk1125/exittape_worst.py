#!/usr/bin/env python3
"""TK-1125 T1 raw-tape read, the worst-mark split (glue, no run; every number is in `exittape-rows.tsv`, `exitt1.csv`, `exitt1-coins.tsv`).

usage: exittape_worst.py ROWS.tsv EXITT1.csv COINS.tsv OUTDIR
writes OUTDIR/worst-split.tsv (per part = month + choice, per margin: the tape gain over the base, without the positions whose worst mark on the tape is
beyond their own notional (lots x 500 `$`), without their coins, without QUSDT), OUTDIR/worst-positions.tsv (one line per unique position beyond its notional),
OUTDIR/worst-split.md (the month tables, per choice).
The gain of one position over the base = corrected_usd - walker_usd (T1 on the tape minus the base's own close of the same lots); control rows (no group) are
unchanged by the tape read. The coin cut of a coin = its cached change (exitt1-coins.tsv) + the sum of `delta_usd` of its group rows (as exittape_coins.py).
"""
import csv
import sys
from collections import defaultdict

POS = 500.0
Q = "QUSDT"


def load(path, delim):
    with open(path, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter=delim))


def pos_key(r):
    return (r["part"][0], r["sym"], r["side"], r["t_close"], r["avg_in"], r["n_open"])


def main(rows_path, csv_path, coins_path, out):
    rows = load(rows_path, "\t")
    t1 = {(r["part"], r["m"]): r for r in load(csv_path, ",")}
    cached = defaultdict(float)  # (part, m, coin) -> cached change
    for r in load(coins_path, "\t"):
        cached[(r["part"], r["m"], r["coin"])] += float(r["change_usd"])
    delta = defaultdict(float)  # group rows only: tape - cache
    gain = defaultdict(float)  # (part, m, coin) -> sum of (corrected - walker) of rows in the groups
    for r in rows:
        if r["groups"] != "ctrl":
            delta[(r["part"], r["m"], r["sym"])] += float(r["delta_usd"])
    mae = {}
    for r in rows:
        mae[id(r)] = float(r["real_mae_usd"]) if r["real_mae_usd"] != "NA" else 0.0
    # S: rows whose worst mark on the tape is beyond their own notional (group rows and control rows), and the critic's group-only subset
    S = [r for r in rows if mae[id(r)] < -float(r["n_open"]) * POS]
    Sg = [r for r in S if r["groups"] != "ctrl"]
    s_coin = sorted({(r["part"][0], r["sym"]) for r in S})
    contrib = lambda r: float(r["corrected_usd"]) - float(r["walker_usd"])
    s_pos = defaultdict(float)
    s_grp = defaultdict(float)
    for r in S:
        s_pos[(r["part"], r["m"])] += contrib(r)
    for r in Sg:
        s_grp[(r["part"], r["m"])] += contrib(r)
    coin_set = defaultdict(set)
    for mon, sym in s_coin:
        coin_set[mon].add(sym)

    def tape_coin(p, m, c):
        return cached.get((p, m, c), 0.0) + delta.get((p, m, c), 0.0)

    res = {}
    with open(f"{out}/worst-split.tsv", "w", encoding="utf-8") as f:
        f.write("part\tm\tcached_gain\ttape_gain\ttape_wo_positions\ttape_wo_group_positions\ttape_wo_coins\ttape_wo_QUSDT\tn_rows_beyond\tr1p_mean\tr1p_sd_model\n")
        for (p, m), r in sorted(t1.items()):
            c = float(r["change_usd"])
            tape = c + sum(v for (pp, mm, _), v in delta.items() if (pp, mm) == (p, m))
            n_beyond = sum(1 for x in S if x["part"] == p and x["m"] == m)
            wo_pos = tape - s_pos.get((p, m), 0.0)
            wo_grp = tape - s_grp.get((p, m), 0.0)
            wo_coin = tape - sum(tape_coin(p, m, s) for s in coin_set.get(p[0], ()))
            wo_q = tape - tape_coin(p, m, Q)
            mean = float(r["r1p_mean"])
            sd = (float(r["r1p_p95"]) - float(r["r1p_p5"])) / 3.29
            res[(p, m)] = dict(c=c, tape=tape, wp=wo_pos, wg=wo_grp, wc=wo_coin, wq=wo_q, n=n_beyond, mean=mean, sd=sd)
            f.write(f"{p}\t{m}\t{c:+.2f}\t{tape:+.2f}\t{wo_pos:+.2f}\t{wo_grp:+.2f}\t{wo_coin:+.2f}\t{wo_q:+.2f}\t{n_beyond}\t{mean:+.2f}\t{sd:.1f}\n")
    # unique positions beyond the notional
    uni = defaultdict(list)
    for r in S:
        uni[pos_key(r)].append(r)
    with open(f"{out}/worst-positions.tsv", "w", encoding="utf-8") as f:
        f.write("month\tsym\tside\tlots\tnotional_usd\tavg_in\tt_close\tgroups\tparts\tmargins\tkind\treal_t_end\tto_fill_min\tworst_mark_usd\tworst_pct_of_notional\tfloor\n")
        for k, rs in sorted(uni.items(), key=lambda kv: (kv[0][1], int(kv[0][3]))):
            worst = min(rs, key=lambda r: mae[id(r)])
            lots = int(k[5])
            tc, te = int(k[3]), worst["real_t_end"]
            hold = (int(te) - tc) / 60000.0 if te != "NA" else float("nan")
            g = sorted({x for r in rs for x in r["groups"].split("+")})
            f.write("\t".join([
                k[0], k[1], "long" if float(k[2]) > 0 else "short", str(lots), f"{lots * POS:.0f}", k[4], k[3], "+".join(g),
                str(len({r["part"] for r in rs})), ",".join(sorted({r["m"] for r in rs}, key=int)), worst["kind"], te,
                f"{hold:.1f}", f"{mae[id(worst)]:.2f}", f"{100.0 * mae[id(worst)] / (lots * POS):.0f}", worst["floor"],
            ]) + "\n")
    md = []
    for mon in "AB":
        md.append(f"**{mon}: tape gain over the base per choice, `$` (8 choices; positions beyond their notional: {len([1 for k in uni if k[0] == mon])} unique)**\n")
        md.append("| choice | m | tape gain | without the positions beyond their notional | without their coins | without QUSDT | rows beyond |")
        md.append("|---|---|---|---|---|---|---|")
        for (p, m), v in sorted(res.items(), key=lambda kv: (kv[0][0], int(kv[0][1]), kv[0][0])):
            if p[0] != mon:
                continue
            md.append(f"| {p.split('-', 1)[1]} | {m} | {v['tape']:+.0f} | {v['wp']:+.0f} | {v['wc']:+.0f} | {v['wq']:+.0f} | {v['n']} |")
        md.append("")
    md.append("**Per choice, mean of the 8 choices (`$`; the sd is a model: (p95 - p5) / 3.29 of the stored R1' draws, mean of the 8)**\n")
    md.append("| month | m | base's own gain model: cached | tape gain | without positions beyond their notional | without their coins | without QUSDT | R1' mean | tape - R1' mean | R1' sd | choices > 0: tape / wo positions / wo coins / wo QUSDT |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for mon in "AB":
        for m in ("0", "5", "10"):
            ks = [k for k in res if k[0][0] == mon and k[1] == m]
            n = len(ks)
            a = lambda key: sum(res[k][key] for k in ks) / n
            cnt = lambda key: sum(res[k][key] > 0 for k in ks)
            md.append(f"| {mon} | {m} | {a('c'):+.0f} | {a('tape'):+.0f} | {a('wp'):+.0f} | {a('wc'):+.0f} | {a('wq'):+.0f} | {a('mean'):+.0f} | {a('tape') - a('mean'):+.0f} | {a('sd'):.0f} | {cnt('tape')} / {cnt('wp')} / {cnt('wc')} / {cnt('wq')} of {n} |")
    md.append("")
    md.append("| month | m | 8-choice sum: tape | wo positions | wo coins | wo QUSDT | rows beyond (group rows, control rows) | critic's group-only carried leg: all -> beyond rows -> the rest |")
    md.append("|---|---|---|---|---|---|---|---|")
    for mon in "AB":
        for m in ("0", "5", "10"):
            ks = [k for k in res if k[0][0] == mon and k[1] == m]
            sm = lambda key: sum(res[k][key] for k in ks)
            ng = sum(1 for r in Sg if r["part"][0] == mon and r["m"] == m)
            nc = sum(1 for r in S if r["part"][0] == mon and r["m"] == m) - ng
            allc = sum(contrib(r) for r in rows if r["groups"] != "ctrl" and r["part"][0] == mon and r["m"] == m)
            sg = sum(contrib(r) for r in Sg if r["part"][0] == mon and r["m"] == m)
            md.append(f"| {mon} | {m} | {sm('tape'):+.0f} | {sm('wp'):+.0f} | {sm('wc'):+.0f} | {sm('wq'):+.0f} | {ng}, {nc} | {allc:+.0f} -> {sg:+.0f} -> {allc - sg:+.0f} |")
    with open(f"{out}/worst-split.md", "w", encoding="utf-8") as f:
        f.write("\n".join(md) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
