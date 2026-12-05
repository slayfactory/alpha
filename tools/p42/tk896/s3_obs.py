#!/usr/bin/env python3
"""TK-896 step 3: descriptive observations AFTER s2 (PS-1177 §6 yardsticks + causes, п. 43). Nothing here edits the scheme.
  python3 s3_obs.py <out dir with selected.txt>
(a) the 19 stops row by row with score / size; (b) ΔΣ by level and by side (boost vs debuff); (c) boost-only and debuff-only lines; (d) stop enrichment of the warning levels; (e) the A1 bottom level (n = 13) row by row."""
import sys

import numpy as np

import lib896 as X

R, C = X.R, X.C
R.SEED = 896
OUT = sys.argv[1]
SEL = open(f"{OUT}/selected.txt").read().strip().split(",")
P = print
rows = X.load()
for r in rows:
    r["score"] = X.score(r, SEL)
    r["size"] = X.size_of(r["score"])
base = R.mk(rows)
fl = lambda r: "+".join(n for n in SEL if r["f_" + n]) or "-"  # noqa: E731

P("## (a) The 19 stops (K5N pnl at ×1; raw size)\n\n| sym | day | half | score | signs fired | size | pnl ×1 | pnl sized (raw) |\n|---|---|---|---|---|---|---|---|")
for r in sorted([r for r in rows if r["kind"] == "stop"], key=lambda r: r["ent"]):
    P(f"| {r['sym']} | {r['day']} | {r['half']} | {r['score']:+d} | {fl(r)} | ×{r['size']} | {r['pnl']:+.1f} | {r['pnl'] * r['size']:+.1f} |")
st = [r for r in rows if r["kind"] == "stop"]
P(f"\nStops Σ at ×1 {sum(r['pnl'] for r in st):+.1f} → raw {sum(r['pnl'] * r['size'] for r in st):+.1f}; stops in levels ≥ +1: {sum(r['score'] >= 1 for r in st)} · 0: {sum(r['score'] == 0 for r in st)} · −1: {sum(r['score'] == -1 for r in st)} · ≤ −2: {sum(r['score'] <= -2 for r in st)}.")

P("\n## (b) ΔΣ of the raw score by level and by side (vs K5N)\n\n| half | ≥ +1 (×1,5) | 0 | −1 (×0,75) | ≤ −2 (×0,5) | boost side | debuff side | total |\n|---|---|---|---|---|---|---|---|")
for h in ("A1", "A2", "ALL"):
    rs = R.pick(base, h)
    d = {k: sum(r["pnl"] * (r["size"] - 1) for r in rs if fn(r["score"])) for k, fn in (("p", lambda s: s >= 1), ("z", lambda s: s == 0), ("m1", lambda s: s == -1), ("m2", lambda s: s <= -2))}
    P(f"| {h} | {d['p']:+.1f} | {d['z']:+.1f} | {d['m1']:+.1f} | {d['m2']:+.1f} | {d['p']:+.1f} | {d['m1'] + d['m2']:+.1f} | {sum(d.values()):+.1f} |")

P("\n## (c) Boost-only and debuff-only lines (observation, raw, same signs; the owner's question «if there are boosts, are debuffs needed?»)\n\n| line | Σ | Sharpe | dd $ | dd A1 / A2 | ΔΣ A1 / A2 | stops n·Σ | worst loss | mean size A1 / A2 |\n|---|---|---|---|---|---|---|---|---|")
for nm, fn in (("K5N", lambda r: 1.0), ("boost only (≥ +1 ×1,5, else ×1)", lambda r: 1.5 if r["score"] >= 1 else 1.0), ("debuff only (−1 ×0,75, ≤ −2 ×0,5, else ×1)", lambda r: 1.0 if r["score"] >= 0 else (0.75 if r["score"] == -1 else 0.5)),
               ("boost + debuff = SCORE raw", lambda r: r["size"])):
    rs = X.with_size(rows, fn)
    s = R.st(rs, "ALL")
    P(f"| {nm} | {s['tot']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} | {R.st(rs, 'A1')['dd']:.1f} / {R.st(rs, 'A2')['dd']:.1f} | {R.tot(rs, 'A1') - R.tot(base, 'A1'):+.1f} / {R.tot(rs, 'A2') - R.tot(base, 'A2'):+.1f} | {s['ns']}·{s['ss']:+.1f} | {min(r['pnl'] for r in rs):+.1f} | "
      f"{np.mean([r['fac'] for r in R.pick(rs, 'A1')]):.2f} / {np.mean([r['fac'] for r in R.pick(rs, 'A2')]):.2f} |")

P("\n## (d) Stop enrichment of the warning levels (score ≤ −1)\n\n| half | trades in level | share of trades | stops in level of all stops | enrichment | P(X ≥ k) | stop share in level vs rest |\n|---|---|---|---|---|---|---|")
for h in ("A1", "A2", "ALL"):
    rs = R.pick(base, h)
    N, K = len(rs), sum(r["kind"] == "stop" for r in rs)
    for lab, fn in (("≤ −1", lambda s: s <= -1), ("≤ −2", lambda s: s <= -2)):
        x = [r for r in rs if fn(r["score"])]
        k = sum(r["kind"] == "stop" for r in x)
        rest = [r for r in rs if not fn(r["score"])]
        kr = sum(r["kind"] == "stop" for r in rest)
        P(f"| {h} {lab} | {len(x)} | {len(x) / N * 100:.1f} % | {k} of {K} | {(k / K) / (len(x) / N) if K else float('nan'):.2f}× | {R.hyper_sf(k, N, K, len(x)):.3f} | {k / len(x) * 100:.1f} % vs {kr / len(rest) * 100:.1f} % |")

P("\n## (e) A1 bottom level (score ≤ −2), row by row\n\n| sym | day | score | signs | kind | pnl ×1 |\n|---|---|---|---|---|---|")
for r in sorted([r for r in rows if r["half"] == "A1" and r["score"] <= -2], key=lambda r: r["ent"]):
    P(f"| {r['sym']} | {r['day']} | {r['score']:+d} | {fl(r)} | {r['kind']} | {r['pnl']:+.1f} |")
P("\n## (f) Signs: mean $/trade of the flagged set vs the rest at ×1 — all halves (descriptive, after the decision)\n\n| sign | half | set n | set mean | rest mean | set stops | rest stops |\n|---|---|---|---|---|---|---|")
for nm in SEL:
    for h in ("A1", "A2"):
        rs = R.pick(base, h)
        s = [r for r in rs if r["f_" + nm]]
        o = [r for r in rs if not r["f_" + nm]]
        P(f"| {nm} | {h} | {len(s)} | {np.mean([r['pnl'] for r in s]):+.2f} | {np.mean([r['pnl'] for r in o]):+.2f} | {sum(r['kind'] == 'stop' for r in s)} | {sum(r['kind'] == 'stop' for r in o)} |")
