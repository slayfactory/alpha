#!/usr/bin/env python3
"""TK-960: mechanism of a lever — K0 (c0) vs a variant cell, trades paired by (window, coin, level id, n-th trade on the level).
  python3 why.py <b1 root> <out md> <cell>…
Rows: same signal in both (class transition c0 → variant, Δ $), only in c0 (removed), only in the variant (added); per year, months."""
import collections, sys
import lib as L

root, OUT, cells = sys.argv[1], sys.argv[2], sys.argv[3:]
base = L.load_cell(root, "c0")
o = ["# TK-960 — lever mechanism, K0 vs variant, paired by level\n"]
for cell in cells:
    var = L.load_cell(root, cell)
    for y in ("2025", "2026"):
        def keyed(rows):
            out, seen = {}, collections.Counter()
            for r in rows:
                if r["y"] != y:
                    continue
                k0 = (r["w"], r["sym"], r["level"])
                out[k0 + (seen[k0],)] = r
                seen[k0] += 1
            return out
        b, v = keyed(base), keyed(var)
        both = [k for k in b if k in v]
        tr = collections.Counter()
        td = collections.defaultdict(float)
        for k in both:
            tr[(b[k]["cl"], v[k]["cl"])] += 1
            td[(b[k]["cl"], v[k]["cl"])] += v[k]["pnl"] - b[k]["pnl"]
        rem = [b[k] for k in b if k not in v]
        add = [v[k] for k in v if k not in b]

        def cc(rs):
            c = {x: [0, 0.0] for x in ("stop", "small", "win")}
            for r in rs:
                c[r["cl"]][0] += 1
                c[r["cl"]][1] += r["pnl"]
            return " · ".join(f"{x} {c[x][0]} · {c[x][1]:+.0f}" for x in c) + f" · Σ {sum(r['pnl'] for r in rs):+.0f}"
        o.append(f"\n## {cell} {y}\n\nSame signal in both: {len(both)}; Δ $ on them {sum(td.values()):+.0f}. Removed (only K0): {len(rem)} — {cc(rem)}. "
                 f"Added (only {cell}): {len(add)} — {cc(add)}.\n\n| K0 class → {cell} class | n | Δ $ |\n|---|---|---|\n")
        for k in sorted(tr):
            o.append(f"| {k[0]} → {k[1]} | {tr[k]} | {td[k]:+.0f} |\n")
        # months: Δ split
        o.append(f"\n| month | Δ same-signal $ | removed n · $ | added n · $ | stops K0 → var | small K0 → var |\n|---|---|---|---|---|---|\n")
        for m in range(1, 13):
            mm = f"{y}-{m:02d}"
            ds = sum(v[k]["pnl"] - b[k]["pnl"] for k in both if b[k]["day"][:7] == mm)
            rm = [r for r in rem if r["day"][:7] == mm]
            ad = [r for r in add if r["day"][:7] == mm]
            sb = sum(1 for r in b.values() if r["day"][:7] == mm and r["cl"] == "stop")
            sv = sum(1 for r in v.values() if r["day"][:7] == mm and r["cl"] == "stop")
            mb = sum(1 for r in b.values() if r["day"][:7] == mm and r["cl"] == "small")
            mv = sum(1 for r in v.values() if r["day"][:7] == mm and r["cl"] == "small")
            if sb + sv + mb + mv == 0:
                continue
            o.append(f"| {m:02d} | {ds:+.0f} | {len(rm)} · {sum(r['pnl'] for r in rm):+.0f} | {len(ad)} · {sum(r['pnl'] for r in ad):+.0f} | {sb} → {sv} | {mb} → {mv} |\n")
open(OUT, "w").write("".join(o))
print("written", OUT)
