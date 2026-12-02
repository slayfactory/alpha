#!/usr/bin/env python3
"""TK-845 step 4: the build table of the card (markdown) from build/run.txt (labelling), build/counts.json (rows, gate a), featb/steps.log (features), featb/join*.json (join seconds).
Silence rule: rows, no_fill, base_pass rows, gate a and wall seconds only - no label statistic.   python3 build_table.py [root]"""
import json, re, sys
R = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk845"
cnt = json.load(open(f"{R}/build/counts.json"))
lab = {}
for ln in open(f"{R}/build/run.txt"):
    m = re.match(r"(\w+) rc=(\d+) (\d+)s PEAK wall_s=([\d.]+) maxrss_mb=(\d+)", ln)
    if m: lab[m.group(1)] = (float(m.group(4)), int(m.group(5)))
feat = {}
for ln in open(f"{R}/featb/steps.log"):
    m = re.match(r"(\w+) (\w+) rc=(\d+) sec=(\d+) rows=(\d+) days=(\d+) PEAK wall_s=([\d.]+) maxrss_mb=(\d+)", ln)
    if m:
        d = feat.setdefault(m.group(1), [0.0, 0, 0]); d[0] += float(m.group(7)); d[1] = max(d[1], int(m.group(8))); d[2] += int(m.group(3))
jn = {}
for f in ("join_a.json", "join_b.json", "join_c.json"):
    try:
        for w, v in json.load(open(f"{R}/featb/{f}")).items(): jn[w] = v["seconds"]
    except FileNotFoundError: pass
print("| window | rows | no_fill | `base_pass` rows | gate a: R2 trades found / mismatches > 0,01 $ | labelling s (peak RAM GB) | features s (peak RAM GB) | join s |")
print("|---|---|---|---|---|---|---|---|")
tot = [0, 0, 0, 0, 0.0, 0.0, 0.0]
for w, c in cnt.items():
    g = c["gate_a"]; l = lab.get(w, (0, 0)); f = feat.get(w, [0, 0, 0])
    print(f"| {w} | {c['rows']:,} | {c['no_fill']:,} | {c['base_pass_rows']} | {g['r2_trades']} / {g['mismatch_gt_0.01usd']} ({g['verdict']}) | {l[0]:.0f} ({l[1] / 1000:.1f}) | {f[0]:.0f} ({f[1] / 1000:.1f}) | {jn.get(w, 0):.0f} |".replace(",", " "))
    for i, v in enumerate((c["rows"], c["no_fill"], c["base_pass_rows"], g["r2_trades"], l[0], f[0], jn.get(w, 0))): tot[i] += v
print(f"| **10 windows** | **{tot[0]:,}** | **{tot[1]:,}** | **{tot[2]}** | **{tot[3]} / 0** | **{tot[4]:.0f} s = {tot[4] / 60:.1f} min** | **{tot[5]:.0f} s = {tot[5] / 60:.1f} min** | **{tot[6]:.0f} s** |".replace(",", " "))
print(f"\nwall: labelling {tot[4] / 60:.1f} min + features {tot[5] / 60:.1f} min + join {tot[6] / 60:.1f} min + cand_all {sum(c['seconds'] for c in cnt.values()) / 60 if 'seconds' in next(iter(cnt.values())) else 0:.1f} min")
