#!/usr/bin/env python3
"""TK-1024 FIX 2 (critic of the result, 12.12): the affected-setups Δ against the same-count month-stratified null (RULEBOOK §3 :40; PS-1373 §7; 400 draws), no engine.

Definition (the same as the TK-971 L9 null: «the same action on a same-count month-stratified random set of trades»): for a cell against its base (same line, same year)
  affected setups = the setups whose outcome differs (`affected.affected`: presence, exit time or pnl);  Δ = Σ (cell − base) over them, in pp a month of the year;
  null draw = the same number of setups per month (month of the base entry, else of the cell entry) drawn WITHOUT replacement from ALL setups of that month (base ∪ cell), and Δ_draw = Σ of the same per-setup (cell − base) over the draw;
  400 draws, seed fixed; p50 / p95 of Δ_draw; P = share of draws ≥ Δ.
What it sees: whether the Δ of the touched setups stands out from what a random set of the same size and months would carry of the same per-setup Δ vector. A cell that touches almost every setup has a null
close to its own Δ (Δ − p50 ≈ 0); a cell that touches few has a small null. It is a dumb-rule column, not a test of the thesis; ranks nothing, cuts nothing (В-282).
Power note: a sparse lever (a stop alone touches 16–30 setups of 250–370) has a null near 0, so «> p95» is almost automatic for Δ > 0; a dense lever (the ladder touches 120–220 setups) has a null that carries about half of its own Δ with a wide p95, so «> p95» is hard. Read both ends with that in mind.
RULEBOOK §4 «кандидат» (per line): Δ > p95 in one year and Δ > p50 in the other.

  srv: PYTHONPATH=/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python null.py <out.md>
"""
import os
import sys

import numpy as np

import affected as A
import lib as L

NEW, OLD = "/data/tk1024/run", "/data/tk985/p3/run"
DRAWS = 400
MCODE = L.MCODE


def root_of(cell):
    return NEW if os.path.isdir(f"{NEW}/n1/{cell}") else OLD


def get(cell):
    return L.rows(root_of(cell), cell)


def per_setup(c, b, per):
    """{key: (month, Δ % of the deposit)} over every setup of base ∪ cell in the period; affected = Δ != 0 or a different exit."""
    cs, bs = {L.skey(r): r for r in L.sel(c, per)}, {L.skey(r): r for r in L.sel(b, per)}
    sig = lambda r: None if r is None else (r["ext"], round(r["pnl"], 6))  # noqa: E731
    out, aff = {}, []
    for k in sorted(set(cs) | set(bs)):                      # sorted: the draw must not depend on the hash order of the set (reproducible)
        x, y = bs.get(k), cs.get(k)
        d = ((y["pnl"] if y else 0.0) - (x["pnl"] if x else 0.0)) / 25.0
        out[k] = ((x or y)["mo"], d)
        if sig(x) != sig(y):
            aff.append(k)
    return out, aff


def null_read(c, b, per, seed):
    ps, aff = per_setup(c, b, per)
    pool, cnt = {}, {}
    for k, (mo, d) in ps.items():
        pool.setdefault(mo, []).append(k)
    for k in aff:
        cnt[ps[k][0]] = cnt.get(ps[k][0], 0) + 1
    rng = np.random.default_rng(seed)
    nd, short = [], 0
    for _ in range(DRAWS):
        dr, sh = A.stratified_draw(rng, pool, cnt)
        short += 1 if sh else 0
        nd.append(sum(ps[k][1] for k in dr))
    nd = np.asarray(nd) / L.MONTHS[per]
    d = sum(ps[k][1] for k in aff) / L.MONTHS[per]
    return dict(n=len(aff), d=d, p50=float(np.percentile(nd, 50)), p95=float(np.percentile(nd, 95)), P=float((nd >= d - 1e-12).mean()), short=short)


def main():
    out = sys.argv[1]
    base = {ln: get(L.BASE[ln]) for ln in L.LINES}
    cells = [("far take alone (2,5; ×2)", 2.5, 2), ("stop 10 % alone (×1)", 10, 1), ("stop 6 % alone (×1)", 6, 1), ("stop 4 % alone (×1)", 4, 1)]
    for s in (4, 5, 6, 8, 10):
        for m in (2, 3, 4):
            if os.path.isdir(f"{NEW}/n1/{L.name('K0N', s, m)}"):
                cells.append((f"both S {s}; ×{m}", s, m))
    o = ["# TK-1024 — the affected-setups null column (FIX 2 of the result critic; same-count month-stratified, 400 draws; pp a month; no engine)\n",
         "Definition and what it sees: `tools/p42/tk1024/null.py` header. Δ = Σ (cell − base) over the affected setups of the year / months of the year; p50 / p95 of the same sum over a same-count month-stratified random set of setups of base ∪ cell. «> p95» / «> p50» as the RULEBOOK §4 «кандидат» reading (> p95 in one year and > p50 in the other).\n",
         "| cell | line | year | affected n | Δ | null p50 | null p95 | P(null ≥ Δ) | Δ − p50 | > p95 | > p50 | short draws |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    res = {}
    for lab, s, m in cells:
        for ln in L.LINES:
            c = get(L.name(ln, s, m))
            for per in L.PER:
                r = null_read(c, base[ln], per, 5000 + int(s * 10) + int(m * 100))
                res[(lab, ln, per)] = r
                o.append(f"| {lab} | {ln} | {per} | {r['n']} | {r['d']:+.2f} | {r['p50']:+.2f} | {r['p95']:+.2f} | {r['P']:.3f} | {r['d'] - r['p50']:+.2f} | {'yes' if r['d'] > r['p95'] else 'no'} | {'yes' if r['d'] > r['p50'] else 'no'} | {r['short']} |")
    o.append("\n**Reading by the §4 rule (per line, descriptive; «candidate» = > p95 in one year and > p50 in the other):**\n")
    o.append("| cell | K0N | K5N |\n|---|---|---|")
    for lab, s, m in cells:
        row = []
        for ln in L.LINES:
            a, b_ = res[(lab, ln, "2025")], res[(lab, ln, "2026")]
            cand = (a["d"] > a["p95"] and b_["d"] > b_["p50"]) or (b_["d"] > b_["p95"] and a["d"] > a["p50"])
            row.append(f"{'candidate by the null' if cand else 'below the candidate bar'} ({'p95' if a['d'] > a['p95'] else 'p50' if a['d'] > a['p50'] else '–'} 2025 · {'p95' if b_['d'] > b_['p95'] else 'p50' if b_['d'] > b_['p50'] else '–'} 2026)")
        o.append(f"| {lab} | {row[0]} | {row[1]} |")
    open(out, "w", encoding="utf-8").write("\n".join(o) + "\n")
    print("\n".join(o[-(len(cells) + 4):]))


if __name__ == "__main__":
    main()
