#!/usr/bin/env python3
"""Column-wise comparison of two book files by (cell, part, block): counts of differing rows per column; byte-equal except for the named float-sum columns, which are compared at 1e-12 relative."""
import sys, collections, math
FLT = {"net_bps_fill", "netted_net", "end_net"}
def load(p):
    d, hdr = {}, None
    for ln in open(p, encoding="utf-8"):
        if ln.startswith("#"): continue
        f = ln.rstrip("\n").split("\t")
        if f[0] == "cell": hdr = f; continue
        d[(f[0], f[1], f[2])] = f
    return hdr, d
h1, a = load(sys.argv[1]); h2, b = load(sys.argv[2])
assert h1 == h2, "headers differ"
ex, ulp, bad = collections.Counter(), collections.Counter(), collections.Counter()
worst = 0.0
missing = [k for k in a if k not in b]
for k in a:
    if k not in b: continue
    for i, (x, y) in enumerate(zip(a[k], b[k])):
        if x == y: continue
        c = h1[i]
        try:
            fx, fy = float(x), float(y)
        except ValueError:
            bad[c] += 1; continue
        rel = abs(fx - fy) / max(abs(fx), abs(fy), 1e-300)
        if c in FLT and (rel <= 1e-12 or abs(fx - fy) <= 1e-9):
            ulp[c] += 1; worst = max(worst, rel)
        else:
            bad[c] += 1
print(f"{sys.argv[1]} vs {sys.argv[2]}: rows {len(a)}, missing {len(missing)}, byte-equal-rows {sum(1 for k in a if k in b and a[k]==b[k])}, ulp-only differences {dict(ulp)} (worst rel {worst:.2e}), REAL differences {dict(bad)}")
sys.exit(1 if bad or missing else 0)
