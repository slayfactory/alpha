#!/usr/bin/env python3
"""TK-1125 retune spec v4 (H1): read the outputs of controls_v4.sh (copied to a local directory) and write the small tables of the card.

Glue only (reads TSV, writes TSV / JSON; the computing code is the Rust of alpha-wick). Usage:
    controls_summary.py <controls dir (copy of /data/tk1125/retune-v4/controls)> <out dir (kb/task/TK-1125/retune/v4)>
Writes: controls.tsv (part x block: net $, per 30 days, peak open notional, DD $, positions, Sharpe, share of the three blocks' per-30-day sum),
        fastcmp.tsv (the fastcmp rows of the three blocks), wall.txt, summary.json (the numbers the spec text quotes).
"""
import csv, glob, json, math, os, statistics as st, sys

src, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
BLOCKS = [("Oct", "2026-10"), ("Nov", "2026-11"), ("Dec", "2026-12")]
PARTS = [f"r0-ph{p}" for p in (0, 250, 500, 750)] + [f"W10s10-ph{p}" for p in (0, 250, 500, 750)]

rows = []
for lab in PARTS:
    f = os.path.join(src, f"cal-{lab}", "calmonth.tsv")
    d = {r["key"]: r for r in csv.DictReader(open(f, encoding="utf-8"), delimiter="\t")}
    per30 = {}
    for blk, key in BLOCKS:
        r = d[key]
        per30[blk] = float(r["usd"]) / float(r["days"]) * 30
    tot = sum(per30.values())
    for blk, key in BLOCKS:
        r = d[key]
        rows.append(dict(part=lab, base="R3" if lab.startswith("r0") else "R2", block=blk, days=int(r["days"]),
                         net_usd=float(r["usd"]), per30_usd=per30[blk], peak_usd=float(r["peak_usd"]), dd_usd=float(r["dd_usd"]),
                         positions=int(r["positions"]), sharpe=float(r["sharpe"]), share_pct=100 * per30[blk] / tot))
cols = ["part", "base", "block", "days", "net_usd", "per30_usd", "peak_usd", "dd_usd", "positions", "sharpe", "share_pct"]
with open(os.path.join(out, "controls.tsv"), "w", encoding="utf-8", newline="\n") as fh:
    fh.write("\t".join(cols) + "\n")
    for r in rows:
        fh.write("\t".join(f"{r[c]:.2f}" if isinstance(r[c], float) else str(r[c]) for c in cols) + "\n")

# fastcmp rows
fc_rows, fc_head = [], None
for blk, _ in BLOCKS:
    f = os.path.join(src, blk, "cmp", "fastcmp.tsv")
    ls = open(f, encoding="utf-8").read().splitlines()
    fc_head = ls[0]
    fc_rows += ls[1:]
open(os.path.join(out, "fastcmp.tsv"), "w", encoding="utf-8", newline="\n").write(fc_head + "\n" + "\n".join(fc_rows) + "\n")
fc = [r.split("\t") for r in fc_rows]
fc_parts = len(fc)
fc_equal = sum(1 for r in fc if r[1] == r[2] == r[4] and r[6] == "0" and r[8] == "0" and r[9] == "0" and r[12] == r[13] == r[14])
fc_fills = sum(int(r[1]) for r in fc)
fc_pos = sum(int(r[12]) for r in fc)
fc_max = max(max(float(r[10]), float(r[11]), float(r[15])) for r in fc)

try:
    open(os.path.join(out, "wall.txt"), "w", encoding="utf-8", newline="\n").write(open(os.path.join(src, "logs", "wall.txt"), encoding="utf-8").read())
except OSError:
    pass

S = {}
pm = max(r["peak_usd"] for r in rows)
S["pmax"] = pm
S["pmax_rows"] = [(r["part"], r["block"]) for r in rows if r["peak_usd"] == pm]
S["d0"] = (int(pm) // 1000 + 1) * 1000          # the next multiple of 1 000 $ STRICTLY above the peak
S["peaks"] = {blk: (min(r["peak_usd"] for r in rows if r["block"] == blk), max(r["peak_usd"] for r in rows if r["block"] == blk)) for blk, _ in BLOCKS}
S["peaks_by_base"] = {b: max(r["peak_usd"] for r in rows if r["base"] == b) for b in ("R3", "R2")}
S["net"] = {blk: [round(x, 2) for x in (min(r["net_usd"] for r in rows if r["block"] == blk),
                                         st.median(r["net_usd"] for r in rows if r["block"] == blk),
                                         max(r["net_usd"] for r in rows if r["block"] == blk))] for blk, _ in BLOCKS}
S["per30"] = {blk: [round(x) for x in (min(r["per30_usd"] for r in rows if r["block"] == blk),
                                        st.median(r["per30_usd"] for r in rows if r["block"] == blk),
                                        max(r["per30_usd"] for r in rows if r["block"] == blk))] for blk, _ in BLOCKS}
oc = [r["share_pct"] for r in rows if r["block"] == "Oct"]
S["oct_share"] = [round(st.median(oc), 1), round(min(oc), 1), round(max(oc), 1), round(st.mean(oc), 1)]
worst = {}
for lab in PARTS:
    pr = {r["block"]: r["per30_usd"] for r in rows if r["part"] == lab}
    w = min(pr, key=pr.get)
    worst[w] = worst.get(w, 0) + 1
S["worst_block_count"] = worst
S["r0ph0"] = {r["block"]: dict(net=round(r["net_usd"], 2), per30=round(r["per30_usd"]), peak=r["peak_usd"], dd=round(r["dd_usd"]), pos=r["positions"], sharpe=r["sharpe"])
              for r in rows if r["part"] == "r0-ph0"}
S["positions"] = {blk: [min(r["positions"] for r in rows if r["block"] == blk), max(r["positions"] for r in rows if r["block"] == blk)] for blk, _ in BLOCKS}
S["fastcmp"] = dict(parts=fc_parts, equal=fc_equal, fills=fc_fills, positions=fc_pos, max_abs_usd=fc_max)
json.dump(S, open(os.path.join(out, "summary.json"), "w", encoding="utf-8"), indent=1, ensure_ascii=False)
print(json.dumps(S, indent=1, ensure_ascii=False))
