#!/usr/bin/env python3
"""TK-1125 T1 raw-tape read, the coin cut (glue; the money comes from `alpha-wick exittape` rows and the stored `exitt1-coins.tsv`).

usage: exittape_coins.py ROWS.tsv EXITT1.csv COINS.tsv OUTDIR
writes OUTDIR/exittape-coincut.tsv (per part and margin: the change as cached, read on the tape, and each without BOB, without QUSDT, without both,
the same cut on the cached side), OUTDIR/exittape-coincut.md (month sums over the 8 choices and the model z per choice with and without the two coins).
The tape change of a coin = its cached change (exitt1-coins.tsv) + the sum of `delta_usd` of its group rows in that (part, margin).
The model z keeps the R1' draws as stored (they still contain the two coins): a model, not a re-run.
"""
import csv
import sys
from collections import defaultdict

BOB, Q = "1000000BOBUSDT", "QUSDT"


def load(path, delim):
    with open(path, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter=delim))


def main(rows_path, csv_path, coins_path, out):
    rows = [r for r in load(rows_path, "\t") if r["groups"] != "ctrl"]
    t1 = {(r["part"], r["m"]): r for r in load(csv_path, ",")}
    cached = defaultdict(float)  # (part, m, coin) -> cached change
    for r in load(coins_path, "\t"):
        cached[(r["part"], r["m"], r["coin"])] += float(r["change_usd"])
    delta = defaultdict(float)
    for r in rows:
        delta[(r["part"], r["m"], r["sym"])] += float(r["delta_usd"])
    # sanity: coin changes add up to the part change
    worst = 0.0
    for (p, m), r in t1.items():
        s = sum(v for (pp, mm, _), v in cached.items() if (pp, mm) == (p, m))
        worst = max(worst, abs(s - float(r["change_usd"])))
    cut = {}
    with open(f"{out}/exittape-coincut.tsv", "w", encoding="utf-8") as f:
        f.write("part\tm\tcached\ttape\ttape_wo_BOB\ttape_wo_QUSDT\ttape_wo_both\tcached_wo_BOB\tcached_wo_QUSDT\tcached_wo_both\tBOB_cached\tBOB_tape\tQUSDT_cached\tQUSDT_tape\n")
        for (p, m), r in sorted(t1.items()):
            c = float(r["change_usd"])
            d = sum(v for (pp, mm, _), v in delta.items() if (pp, mm) == (p, m))
            tape = c + d
            bc, qc = cached.get((p, m, BOB), 0.0), cached.get((p, m, Q), 0.0)
            bt, qt = bc + delta.get((p, m, BOB), 0.0), qc + delta.get((p, m, Q), 0.0)
            cut[(p, m)] = dict(cached=c, tape=tape, tape_b=tape - bt, tape_q=tape - qt, tape_bq=tape - bt - qt,
                               c_b=c - bc, c_q=c - qc, c_bq=c - bc - qc, bc=bc, bt=bt, qc=qc, qt=qt)
            v = cut[(p, m)]
            f.write(f"{p}\t{m}\t{c:+.2f}\t{tape:+.2f}\t{v['tape_b']:+.2f}\t{v['tape_q']:+.2f}\t{v['tape_bq']:+.2f}\t{v['c_b']:+.2f}\t{v['c_q']:+.2f}\t{v['c_bq']:+.2f}\t{bc:+.2f}\t{bt:+.2f}\t{qc:+.2f}\t{qt:+.2f}\n")
    md = [f"max |sum of the coin changes − the part change| over all (part, margin): {worst:.4f} `$`", ""]
    md.append("| month | m | cached | tape | tape without BOB | tape without QUSDT | tape without both | cached without both | BOB cached → tape | QUSDT cached → tape |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for mon in "AB":
        for m in ("0", "5", "10"):
            ks = [k for k in cut if k[0][0] == mon and k[1] == m]
            g = lambda key: sum(cut[k][key] for k in ks)
            md.append(f"| {mon} | {m} | {g('cached'):+.2f} | {g('tape'):+.2f} | {g('tape_b'):+.2f} | {g('tape_q'):+.2f} | {g('tape_bq'):+.2f} | {g('c_bq'):+.2f} | {g('bc'):+.2f} → {g('bt'):+.2f} | {g('qc'):+.2f} → {g('qt'):+.2f} |")
    md.append("")
    # per part and margin: positive counts (tape / tape without both)
    md.append("| month | m | parts with a positive change: cached / tape / tape without both (of 8) |")
    md.append("|---|---|---|")
    for mon in "AB":
        for m in ("0", "5", "10"):
            ks = [k for k in cut if k[0][0] == mon and k[1] == m]
            md.append(f"| {mon} | {m} | {sum(cut[k]['cached'] > 0 for k in ks)} / {sum(cut[k]['tape'] > 0 for k in ks)} / {sum(cut[k]['tape_bq'] > 0 for k in ks)} |")
    md.append("")
    # model z per choice: pooled over A and B, sd recovered from the stored z; R1' mean as stored
    choices = sorted({p.split("-", 1)[1] for p, _ in cut})
    md.append("| choice | m | z cached (bar) | z tape | z tape without both | above the bar: cached / tape / tape without both | both months positive: tape / tape without both |")
    md.append("|---|---|---|---|---|---|---|")
    zrows = []
    for ch in choices:
        for m in ("0", "5", "10"):
            ra, rb = t1[("A-" + ch, m)], t1[("B-" + ch, m)]
            z0, bar = float(ra["z"]), float(ra["bar"])
            mean = float(ra["r1p_mean"]) + float(rb["r1p_mean"])
            pc = cut[("A-" + ch, m)]["cached"] + cut[("B-" + ch, m)]["cached"]
            sd = (pc - mean) / z0 if z0 else float("nan")
            zt = (cut[("A-" + ch, m)]["tape"] + cut[("B-" + ch, m)]["tape"] - mean) / sd
            zw = (cut[("A-" + ch, m)]["tape_bq"] + cut[("B-" + ch, m)]["tape_bq"] - mean) / sd
            pt = all(cut[(x + "-" + ch, m)]["tape"] > 0 for x in "AB")
            pw = all(cut[(x + "-" + ch, m)]["tape_bq"] > 0 for x in "AB")
            zrows.append((ch, m, z0, bar, zt, zw, pt, pw))
            md.append(f"| {ch} | {m} | {z0:.2f} ({bar:.2f}) | {zt:.2f} | {zw:.2f} | {z0 > bar} / {zt > bar} / {zw > bar} | {pt} / {pw} |")
    md.append("")
    md.append(f"choices above the bar (of 24 choice × margin rows): cached {sum(z[2] > z[3] for z in zrows)}, tape {sum(z[4] > z[3] for z in zrows)}, tape without BOB and QUSDT {sum(z[5] > z[3] for z in zrows)}")
    with open(f"{out}/exittape-coincut.md", "w", encoding="utf-8") as f:
        f.write("\n".join(md) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
