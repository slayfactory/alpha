#!/usr/bin/env python3
"""TK-960: owner key metrics (08.12) per year and month for a list of cells; level-paired mechanism vs a base cell.
  python3 table.py <out md> <base root:cell> <root:cell[:label]>…"""
import collections, sys
import lib as L

OUT, BASE, CELLS = sys.argv[1], sys.argv[2], sys.argv[3:]


def get(spec):
    p = spec.split(":")
    return L.load_cell(p[0], p[1]), (p[2] if len(p) > 2 else p[1])


HDR = "| variant | n | max d | Sharpe | WR % | st× | −× | minuses | stops n · $ | small n · $ | wins n · $ | R:R | Σ $ | dd $ |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"


def row(lab, m):
    return (f"| {lab} | {m['n']} | {m['gap']:.0f} | {m['sh']:.2f} | {m['wr']:.0f} | {m['ss']} | {m['ms']} | {m['mn']} | {m['sn']} · {m['st']:+.0f} | "
            f"{m['smn']} · {m['sm']:+.0f} | {m['wn']} · {m['w']:+.0f} | {m['rr']:.2f} | {m['tot']:+.0f} | {m['dd']:.0f} |\n")


def keyed(rows, y):
    out, seen = {}, collections.Counter()
    for r in rows:
        if r["y"] != y:
            continue
        k0 = (r["w"], r["sym"], r["level"])
        out[k0 + (seen[k0],)] = r
        seen[k0] += 1
    return out


def cc(rs):
    c = {x: [0, 0.0] for x in ("stop", "small", "win")}
    for r in rs:
        c[r["cl"]][0] += 1
        c[r["cl"]][1] += r["pnl"]
    return " · ".join(f"{x} {c[x][0]} · {c[x][1]:+.0f}" for x in c)


base, blab = get(BASE)
sets = [(blab, base)] + [tuple(reversed(get(s))) for s in CELLS]
o = ["# TK-960 — key metrics per year and month\n"]
for y in ("2025", "2026"):
    ms = [(lab, L.metrics(rows, y)) for lab, rows in sets]
    o.append(f"\n## {y}\n\n" + HDR + "".join(row(lab, m) for lab, m in ms))
    o.append("\n| month | " + " | ".join(lab for lab, _ in ms) + " |\n|---|" + "---|" * len(ms) + "\n")
    for k in ms[0][1]["mon"]:
        o.append(f"| {k:02d} | " + " | ".join(f"{m['mon'][k]['gap']:.0f} d · WR {m['mon'][k]['wr']:.0f} · Sh {m['mon'][k]['sh']:.1f} · st {m['mon'][k]['sn']}·{m['mon'][k]['st']:+.0f} · sm {m['mon'][k]['smn']}·{m['mon'][k]['sm']:+.0f} · Σ {m['mon'][k]['tot']:+.0f}"
                                             for _, m in ms) + " |\n")
    o.append(f"\n### paired by level vs {blab}, {y}\n\n| variant | same levels · Δ $ | removed (only base) | added (only variant) | removed stops vs expected |\n|---|---|---|---|---|\n")
    b = keyed(base, y)
    rate = sum(1 for r in b.values() if r["cl"] == "stop") / max(1, len(b))
    for lab, rows in sets[1:]:
        v = keyed(rows, y)
        both = [k for k in b if k in v]
        rem = [b[k] for k in b if k not in v]
        add = [v[k] for k in v if k not in b]
        ds = sum(v[k]["pnl"] - b[k]["pnl"] for k in both)
        o.append(f"| {lab} | {len(both)} · {ds:+.0f} | {len(rem)}: {cc(rem)} | {len(add)}: {cc(add)} | {sum(1 for r in rem if r['cl'] == 'stop')} vs {len(rem) * rate:.1f} |\n")
open(OUT, "w").write("".join(o))
print("written", OUT)
