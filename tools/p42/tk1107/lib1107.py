"""TK-1107 wave 1B: one reader of the stored legs shared by R4 / R6 / R7 (and the gate's leg list).

Inputs (all stored, read-only):
  legs dir   TK-989 `legs/` (legs.csv, anch.csv): 596 trades x 2 sizes (500 / 2500), the legs of the engine line E and the real-tape referee
  trades     TK-984 `trades-p1.jsonl`: the engine p 1 trades of both cells (net on a 500 $ deposit), cell K0N+e / K5N+e, entry day UTC
  cap        TK-984 `cap-p1.csv`: per trade and size 500 .. 250000 the replay line (B) net and the depth of the coin at entry (dep1_usd = bid $ within 1 % of mid)

Line names (TK-989): E = engine fills; E+Delta = our order at zero delay and no impact (Delta = depth part + min(0, top part) + proxy gap, per class x size x era, round 3 item 3);
B = the order-book replay (wrong at the top part).  E+Delta is rebuilt here with the TK-989 code (report989) and checked against the printed levels (`check_levels`).
"""
import json
import os
import sys
from collections import defaultdict

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk989"))
import report989 as R  # noqa: E402
from report989 import CLS, KEY, NMIN, SIZES, YEARS, dev, per_leg  # noqa: E402

MONTHS_N = {"2025": 5, "2026": 11}  # 2025 Aug-Dec, 2026 Jan-Nov (the T window to 30.11)
# Window of every pp a month ÷ 16 of the 1B tables: the TK-984 / TK-989 engine run T, 01.08.2025-30.11.2026 (628 K0N trades: the 615 of the plan's 16 buckets
# to 13.11 + the 11 trades of 14-30.11 + the 2 replacement trades of D1), Aug 2025-Nov 2026 = 16 calendar months.  TK1107_WIN_HI=2026-11-13 reads the plan's 16 buckets
# instead (the 11 late trades and the 2 D1 replacements dropped: 615 K0N trades, the window of base-buckets.md) - the "window check" of summary.md.
WIN_LO, WIN_HI = "2025-08-01", os.environ.get("TK1107_WIN_HI", "2026-11-30")
D1_EXTRAS = {("SOMIUSDT", "2025-09-10"), ("PENGUUSDT", "2025-11-18")}  # replacement trades of D1 (q0.md): in T, not in the 615 of the 16 buckets
CELLS = ("K0N+e", "K5N+e")


def delta_legs(legsdir):
    """legs of the six classes with the TK-989 round-3 Delta (bps, + = the engine price is worse for us than the real fill) and its money d_usd = Delta/1e4 * n_usd."""
    legs, anch = R.load(legsdir)
    var = {c: "a" for c in CLS}
    LB, LE = R.limits(legs)
    a = R.group_errors(anch, legs, var)
    mE, _, _ = R.matched(a, LB, LE, var)
    c = legs[legs.cls.isin(CLS)].copy()
    ae = a[mE & a.cls.isin(CLS).values]
    pl_all = per_leg(ae, np.ones(len(ae), bool), ["E_top", "E_dep"]).merge(legs[KEY + ["era", "cls", "year", "n_usd", "day"]], on=KEY)
    c["gap"] = dev(c.p_e, c.p_last, c.side)
    delta = {}
    for S in SIZES:
        for cl in CLS:
            for e in R.ERAS:
                sel = pl_all[(pl_all["size"] == S) & (pl_all.cls == cl) & (pl_all.era == e)]
                pool = pl_all[(pl_all["size"] == S) & (pl_all.cls == cl)]
                src = sel if len(sel) >= NMIN else (pool if len(pool) >= NMIN else None)
                top = float(src.E_top.mean()) if src is not None else 0.0
                dep = float(src.E_dep.mean()) if src is not None else 0.0
                gg = c[(c["size"] == S) & (c.cls == cl) & (c.era == e) & c.gap.notna()]
                gg = gg if len(gg) >= NMIN else c[(c["size"] == S) & (c.cls == cl) & c.gap.notna()]
                gap = float(gg.gap.mean()) if len(gg) else 0.0
                delta[(cl, S, e)] = (dep + min(0.0, top) + gap, top, dep, gap)
    c["delta"] = [delta[(cl, S, e)][0] for cl, S, e in zip(c.cls, c["size"], c.era)]
    c["d_usd"] = c.delta / 1e4 * c.n_usd
    return c, delta


def load_trades(path):
    """{(sym, sig): dict(day, kind, net500, cells, vessel)}, window 2025-08-01 .. 2026-11-30; vessel = stop / small / win from the trade itself."""
    tr = {}
    for ln in open(path, encoding="utf-8"):
        t = json.loads(ln)
        if not (WIN_LO <= t["day"] <= WIN_HI):
            continue
        if WIN_HI < "2026-11-30" and (t["sym"], t["day"]) in D1_EXTRAS:
            continue
        key = (t["sym"], t["sig"])
        if key not in tr:
            tr[key] = dict(day=t["day"], kind=t["kind"], net500=t["net"], ent=t["ent"], ext=t["ext"], cells=set())
        tr[key]["cells"].add(t["cell"])
    for v in tr.values():
        v["vessel"] = "stop" if v["kind"] == "stop" else ("small" if v["net500"] < 0 else "win")
        v["mo"] = v["day"][:7]
        v["yr"] = v["day"][:4]
    return tr


def trade_lines(tr, c):
    """per trade and size: E $ (engine, linear in size), E+Delta $ (E + the sum of the leg Deltas), and the Delta by leg class."""
    byk = defaultdict(lambda: defaultdict(float))
    for r in c.itertuples():
        byk[(r.sym, int(r.sig), int(r.size))][r.cls] += r.d_usd
    rows = []
    covered = {(r[0], r[1]) for r in c[["sym", "sig"]].drop_duplicates().itertuples(index=False)}
    for key, t in tr.items():
        for S in SIZES:
            parts = byk.get((key[0], key[1], S), {})
            d = sum(parts.values())
            row = dict(sym=key[0], sig=key[1], size=S, day=t["day"], mo=t["mo"], yr=t["yr"], kind=t["kind"], vessel=t["vessel"], covered=key in covered,
                       E=t["net500"] * S / 500, D=d, cells=t["cells"])
            for cl in CLS:
                row["D_" + cl] = parts.get(cl, 0.0)
            rows.append(row)
    d = pd.DataFrame(rows)
    d["ED"] = d.E + d.D
    return d


def cell_view(d, cell, S):
    return d[(d["size"] == S) & d.cells.map(lambda x: cell in x)]


def month_index(yr):
    return [f"{yr}-{m:02d}" for m in (range(8, 13) if yr == "2025" else range(1, 12))]


def level_pp(g, col, S, yr):
    """Sigma of the money column over the year / (S x months in the window) x 100 = the TK-989 `% a month` of the year (pp)."""
    return g[g.yr == yr][col].sum() / (S * MONTHS_N[yr]) * 100


def check_levels(d):
    """the printed TK-989 levels: K0N+e 500 E 3.26 / 3.25, E+Delta 2.55 / 2.38; K5N+e 500 E 3.85 / 3.90, E+Delta 3.20 / 3.17; 2500: E+Delta 1.22 / 1.35 and 2.04 / 2.33."""
    out = []
    for cell in CELLS:
        for S in SIZES:
            g = cell_view(d, cell, S)
            out.append((cell, S, [(yr, round(level_pp(g, "E", S, yr), 2), round(level_pp(g, "ED", S, yr), 2)) for yr in ("2025", "2026")]))
    return out


def sum_wo_best(values, n=10, best="high"):
    """Sigma of `values` without its n best changed trades (best = the n largest if 'high'): the v2 plan's «without its 10 best changed trades»."""
    v = sorted(values, reverse=(best == "high"))
    return float(sum(v[n:]))


def pooled16(g_by_year, S):
    """(Sigma 2025 + Sigma 2026) / (S x 16) x 100: pp a month over the 16 calendar months of the window load_trades read
    (default: the engine run T to 30.11, 628 K0N trades; with TK1107_WIN_HI=2026-11-13 the plan's 16 buckets, 615 trades)."""
    return sum(g_by_year.values()) / (S * 16) * 100
