#!/usr/bin/env python3
"""TK-956 data check (Fable pass 2 FIX 1), exposure: the share of approached K ≥ 3 episodes (walls/episodes.jsonl, step-1 population)
that open after an UNREPAIRED chain gap of the same coin-day (gap + 30 min ≤ t0, no snapshot repair of that gap: its unverified span is the
full 30 min) — the episodes a wrong book (phantom / missing levels) can touch — per year and per month, with the coin-day gap census.

  python3 gapexp.py <store meta.jsonl> <walls episodes.jsonl> <out.json>
"""
import collections
import json
import sys

WARM = 30 * 60_000


def main(meta, eps, out):
    first = {}
    cen = collections.Counter()
    for l in open(meta):
        m = json.loads(l)
        if m.get("status", "ok") != "ok":
            continue
        gs = set(m["cov"]["gaps"])
        un = sorted(a for a, b in m["cov"]["unv"] if a in gs and b - a >= WARM)
        rep = sum(1 for a, b in m["cov"]["unv"] if a in gs and b - a < WARM)
        y = m["day"][:4]
        cen[(y, "coin_days")] += 1
        cen[(y, "with_gap")] += bool(gs)
        cen[(y, "with_unrepaired_gap")] += bool(un)
        cen[(y, "repaired_gaps")] += rep
        if un:
            first[(m["sym"], m["day"])] = un[0] + WARM
    tot = collections.Counter()
    for l in open(eps):
        e = json.loads(l)
        if e.get("dirty"):
            continue
        mo = e["day"][:7]
        f = first.get((e["sym"], e["day"]))
        hit = f is not None and e["t0"] >= f
        for k in (mo[:4], mo):
            tot[(k, "n")] += 1
            tot[(k, "after_gap")] += hit
    res = dict(census={f"{y} {k}": v for (y, k), v in sorted(cen.items())},
               share={k: dict(n=tot[(k, "n")], after_gap=tot[(k, "after_gap")], pct=round(100 * tot[(k, "after_gap")] / tot[(k, "n")], 1))
                      for k in sorted({k for k, _ in tot})})
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps(res["census"]))
    for k, v in res["share"].items():
        print(k, v)


if __name__ == "__main__":
    main(*sys.argv[1:4])
