#!/usr/bin/env python3
"""TK-1024 step 2 (stored rows, no engine): the lead in the ONE reader, the 7-day-block 90 % intervals, the bar (what the check sees), the year gap, Nov 2025 out, top 5 out.

  python3 lead.py [stored root = /data/tk985/p3/run]  ->  stdout      (srv; see lib.py for the path)
"""
import sys

import numpy as np

import lib as L

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk985/p3/run"
CELLS = [("base (2,5 %; ×1)", 2.5, 1), ("far take alone (2,5 %; ×2)", 2.5, 2), ("stop 10 % alone (×1)", 10, 1), ("both (10 %; ×2)", 10, 2), ("stop 4 % alone", 4, 1), ("both (4 %; ×2)", 4, 2)]


def get(s, m):
    return {ln: L.rows(ROOT, L.name(ln, s, m)) for ln in L.LINES}


def main():
    base = get(2.5, 1)
    print("# TK-1024 step 2 — the lead in the one reader (stored cells; % of the deposit; K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026)\n")
    print("| cell | level pp a month | Δ vs base pp a month | 90 % interval (7-day block) of Δ per period | Δ 16 months (90 % interval) | Δ without top 5 setups | Δ without Nov 2025 (2025 only) |")
    print("|---|---|---|---|---|---|---|")
    rng = np.random.default_rng(7)
    out = {}
    for label, s, m in CELLS:
        c = get(s, m)
        lev = [L.pp(c[ln], p) for ln, p in L.PERIODS]
        dl = L.delta_list(c, base)
        iv = [L.interval(c[ln], base[ln], p) for ln, p in L.PERIODS]
        t5 = [L.top_out(c[ln], base[ln], p) for ln, p in L.PERIODS]
        s16 = []
        for ln in L.LINES:
            d25 = L.R.daily_sum(L.sel(c[ln], "2025"), "2025") - L.R.daily_sum(L.sel(base[ln], "2025"), "2025")
            d26 = L.R.daily_sum(L.sel(c[ln], "2026"), "2026") - L.R.daily_sum(L.sel(base[ln], "2026"), "2026")
            sm = (L._draws(d25, rng) + L._draws(d26, rng)) / 16.0
            pt = (d25.sum() + d26.sum()) / 16.0
            s16.append((pt, float(np.percentile(sm, 5)), float(np.percentile(sm, 95))))
        nov = []
        for ln in L.LINES:
            cs = sum(r["pnl"] for r in L.sel(c[ln], "2025") if r["mo"] != "2025-11") - sum(r["pnl"] for r in L.sel(base[ln], "2025") if r["mo"] != "2025-11")
            nov.append(cs / 25.0 / 4.0)
        out[label] = (dl, iv, s16)
        print(f"| {label} | {' · '.join(L.fmt(x) for x in lev)} | {' · '.join(L.fmt(x) for x in dl)} | "
              f"{' '.join('[' + L.fmt(a) + '; ' + L.fmt(b) + ']' for a, b in iv)} | "
              f"K0N {L.fmt(s16[0][0])} [{L.fmt(s16[0][1])}; {L.fmt(s16[0][2])}] · K5N {L.fmt(s16[1][0])} [{L.fmt(s16[1][1])}; {L.fmt(s16[1][2])}] | "
              f"{' · '.join(L.fmt(x) for x in t5)} | K0N {L.fmt(nov[0])} · K5N {L.fmt(nov[1])} |")
    print("\n## Year gap Δ2025 − Δ2026 (pp a month), 90 % interval, 2025 and 2026 resampled independently (7-day blocks)\n")
    print("| cell | K0N gap [interval] | K5N gap [interval] | covers 0 |")
    print("|---|---|---|---|")
    for label, s, m in CELLS[1:]:
        c = get(s, m)
        g = []
        for ln in L.LINES:
            a = L.pp(c[ln], "2025") - L.pp(base[ln], "2025") - (L.pp(c[ln], "2026") - L.pp(base[ln], "2026"))
            lo, hi = L.gap_interval(c[ln], base[ln], c[ln], base[ln])
            g.append((a, lo, hi))
        cov = ["yes" if lo <= 0 <= hi else "no" for _, lo, hi in g]
        print(f"| {label} | {L.fmt(g[0][0])} [{L.fmt(g[0][1])}; {L.fmt(g[0][2])}] | {L.fmt(g[1][0])} [{L.fmt(g[1][1])}; {L.fmt(g[1][2])}] | K0N {cov[0]}, K5N {cov[1]} |")
    print("\n## The bar (what the 7-day block sees): half-width of the 90 % interval of Δ for the lead pair, pp a month\n")
    for label, s, m in CELLS[1:4]:
        dl, iv, s16 = out[label]
        print(f"- {label}: per period ±{' / '.join(f'{(b - a) / 2:.2f}' for a, b in iv)}; 16 months ±{(s16[0][2] - s16[0][1]) / 2:.2f} (K0N) / ±{(s16[1][2] - s16[1][1]) / 2:.2f} (K5N)")
    # old reader beside (single-day resampling, TK-999 `interval`)
    print("\n## Beside: TK-999 reader intervals (single-day resampling, 90 %) for 'both (10 %; ×2)' per period\n")
    c = get(10, 2)
    old = []
    for ln, p in L.PERIODS:
        a, b = L.R.interval(L.R.daily_sum(L.sel(c[ln], p), p), L.R.daily_sum(L.sel(base[ln], p), p), p)
        old.append(f"[{L.fmt(a)}; {L.fmt(b)}]")
    print(" ".join(old))


if __name__ == "__main__":
    main()
