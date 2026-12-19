#!/usr/bin/env python3
"""TK-1125 T1 raw-tape read, tables only (glue; every number is computed by `alpha-wick exittape`, the money change comes from `exitt1.csv`).

usage: exittape_tables.py ROWS.tsv EXITT1.csv OUTDIR
writes OUTDIR/exittape-positions.tsv (one line per unique position of the three groups), OUTDIR/exittape-sums.tsv (per part and margin:
the cached change, the change with the listed positions read on the tape, the change without them), OUTDIR/exittape-z.tsv (the critic's model z
per choice), OUTDIR/exittape-tables.md (the markdown pieces of README 6.8). Rows with groups `ctrl` are the control (no group): reported, not summed.
"""
import csv
import sys
from collections import defaultdict
from datetime import datetime, timezone


def load(path):
    with open(path, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def pos_key(r):
    return (r["part"][0], r["sym"], r["side"], r["t_close"], r["avg_in"], r["n_open"])


def when(ms):
    return "-" if ms in ("NA", "", None) else datetime.fromtimestamp(int(ms) / 1000, tz=timezone.utc).strftime("%m-%d %H:%M")


def main(rows_path, csv_path, out):
    rows = load(rows_path)
    grp = [r for r in rows if r["groups"] != "ctrl"]
    ctrl = [r for r in rows if r["groups"] == "ctrl"]
    with open(csv_path, encoding="utf-8") as f:
        t1 = {(r["part"], r["m"]): r for r in csv.DictReader(f)}
    s = defaultdict(lambda: {"n": 0, "corr": 0.0, "wo": 0.0, "cache": 0.0, "kinds": defaultdict(int)})
    for r in grp:
        v = s[(r["part"], r["m"])]
        v["n"] += 1
        v["corr"] += float(r["delta_usd"])
        v["wo"] += float(r["delta_without_usd"])
        v["cache"] += float(r["cache_usd"])
        v["kinds"][r["kind"]] += 1
    changes = {}
    with open(f"{out}/exittape-sums.tsv", "w", encoding="utf-8") as f:
        f.write("part\tm\trows\tchange_cached\tchange_tape\tchange_without\tsum_cache_usd\tkinds\n")
        for (part, m), r in sorted(t1.items()):
            v = s.get((part, m))
            ch = float(r["change_usd"])
            corr = v["corr"] if v else 0.0
            wo = v["wo"] if v else 0.0
            changes[(part, m)] = (ch, ch + corr, ch + wo)
            kinds = ",".join(f"{a}:{b}" for a, b in sorted(v["kinds"].items())) if v else ""
            f.write(f"{part}\t{m}\t{v['n'] if v else 0}\t{ch:+.2f}\t{ch + corr:+.2f}\t{ch + wo:+.2f}\t{(v['cache'] if v else 0):+.2f}\t{kinds}\n")
    # critic's model z: pooled over the two months of a choice, R1' draws as stored (mean per part), sd recovered from the stored z
    parts = sorted({k[0] for k in t1})
    choices = sorted({p.split("-", 1)[1] for p in parts})
    zrows = []
    for ch in choices:
        for m in ("0", "5", "10"):
            ra, rb = t1[("A-" + ch, m)], t1[("B-" + ch, m)]
            z0, bar = float(ra["z"]), float(ra["bar"])
            mean = float(ra["r1p_mean"]) + float(rb["r1p_mean"])
            pooled = [changes[("A-" + ch, m)][i] + changes[("B-" + ch, m)][i] for i in range(3)]
            sd = (pooled[0] - mean) / z0 if z0 else float("nan")
            z = [(x - mean) / sd for x in pooled]
            pos_both = [all(changes[(p + "-" + ch, m)][i] > 0 for p in ("A", "B")) for i in range(3)]
            zrows.append((ch, m, z, bar, pooled, pos_both))
    with open(f"{out}/exittape-z.tsv", "w", encoding="utf-8") as f:
        f.write("choice\tm\tz_cached\tz_tape\tz_without\tbar\tpooled_cached\tpooled_tape\tpooled_without\tboth_months_positive_cached\ttape\twithout\n")
        for ch, m, z, bar, pooled, pb in zrows:
            f.write(f"{ch}\t{m}\t{z[0]:.2f}\t{z[1]:.2f}\t{z[2]:.2f}\t{bar:.2f}\t{pooled[0]:+.2f}\t{pooled[1]:+.2f}\t{pooled[2]:+.2f}\t{pb[0]}\t{pb[1]}\t{pb[2]}\n")
    # unique positions of the groups
    uni = {}
    for r in grp:
        uni.setdefault(pos_key(r), []).append(r)
    cols = "month sym side lots avg_in t_close groups parts margins floor cache_reached cache_t_end cache_gap_h cache_usd raw_t_floor floor_in real_kind real_t_end real_price real_usd mark_t mark_p mark_usd mae_usd max_gap_h missing_days".split()
    with open(f"{out}/exittape-positions.tsv", "w", encoding="utf-8") as f:
        f.write("\t".join(cols) + "\n")
        for k, rs in sorted(uni.items(), key=lambda kv: (kv[0][0], kv[0][1], int(kv[0][3]))):
            m0 = sorted(rs, key=lambda r: (int(r["m"]), r["part"]))[0]
            g = sorted({x for r in rs for x in r["groups"].split("+")})
            f.write("\t".join([
                k[0], k[1], "long" if float(k[2]) > 0 else "short", k[5], k[4], k[3], "+".join(g),
                str(len({r["part"] for r in rs})), ",".join(sorted({r["m"] for r in rs}, key=int)),
                m0["floor"], m0["cache_reached"], m0["cache_t_end"], m0["cache_gap_h"], m0["cache_usd"],
                m0["raw_t_floor"], m0["floor_in"], m0["kind"], m0["real_t_end"], m0["real_price"], m0["real_usd"],
                m0["mark_t"], m0["mark_p"], m0["mark_usd"], m0["real_mae_usd"], m0["max_gap_h"], m0["missing_days"],
            ]) + "\n")
    md = []
    md.append("| month | m | rows in the groups | unique positions | open in the cache | centre-lifted | gap exits | read: a fill before the month end | read: open at the month end | rows with a missing day file |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for mon in "AB":
        for m in ("0", "5", "10"):
            rs = [r for r in grp if r["part"][0] == mon and r["m"] == m]
            u = {pos_key(r) for r in rs}
            md.append("| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |".format(
                mon, m, len(rs), len(u), sum("open" in r["groups"] for r in rs), sum("centre" in r["groups"] for r in rs),
                sum("gap" in r["groups"] for r in rs), sum(r["kind"] == "exit" for r in rs), sum(r["kind"] == "open" for r in rs),
                sum(int(r["missing_days"]) > 0 for r in rs)))
    md.append("")
    md.append("| month | m | change as cached `$` | change, the listed positions read on the tape `$` | change without the listed positions `$` |")
    md.append("|---|---|---|---|---|")
    for mon in "AB":
        for m in ("0", "5", "10"):
            c = [sum(v[i] for (p, mm), v in changes.items() if p[0] == mon and mm == m) for i in range(3)]
            md.append(f"| {mon} | {m} | {c[0]:+.2f} | {c[1]:+.2f} | {c[2]:+.2f} |")
    md.append("")
    md.append("| choice | m | z cached (bar) | z tape | z without | above the bar: cached / tape / without |")
    md.append("|---|---|---|---|---|---|")
    for ch, m, z, bar, pooled, pb in zrows:
        md.append(f"| {ch} | {m} | {z[0]:.2f} ({bar:.2f}) | {z[1]:.2f} | {z[2]:.2f} | {z[0] > bar} / {z[1] > bar} / {z[2] > bar} |")
    md.append("")
    nd = sum(1 for r in ctrl if abs(float(r["delta_usd"])) > 0.5)
    md.append(f"control rows (no group): {len(ctrl)}; the raw walk differs from the cache by more than 0.5 `$` in {nd}; Σ change {sum(float(r['delta_usd']) for r in ctrl):+.2f} `$`")
    with open(f"{out}/exittape-tables.md", "w", encoding="utf-8") as f:
        f.write("\n".join(md) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:4])
