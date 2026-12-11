#!/usr/bin/env python3
"""TK-990 critic round 4 (items 1-6) from the stored outputs (paths-*.jsonl); minute closes from the minute store, ticks only for the re-entry bound row.
  python3 round4.py <out dir>   -> round4.json (+ compact print)"""
import collections
import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from tk990 import bars as BR       # noqa: E402
from tk990 import classify as C    # noqa: E402
from tk990 import features as F    # noqa: E402
from tk990 import tape as TP       # noqa: E402

TB, TN, TK = 670.0, 12.0, 590.0
MONTHS = 16.46
OUT = {}


def pct(a, b):
    lo, hi = F.wilson(a, b)
    return f"{a}/{b} = {a / max(1, b) * 100:.1f} [{lo * 100:.0f}-{hi * 100:.0f}]"


def hit(col, y, mask=None):
    ok = ~np.isnan(col) if mask is None else (~np.isnan(col)) & mask
    w, wo = ok & (col == 1), ok & (col == 0)
    return int(y[w].sum()), int(w.sum()), int(y[wo].sum()), int(wo.sum())


def main(d):
    rs = [json.loads(l) for f in sorted(glob.glob(f"{d}/paths-*.jsonl")) for l in open(f)]
    R = [r for r in rs if r.get("block") == "T" and not r.get("unread") and not r.get("cut")]
    B = sorted((r for r in R if r.get("tc") is not None and r.get("mfe_b")), key=lambda r: r["sig"])
    y = np.array([float(r["mfe_b"]["60"] >= TB) for r in B]); yn = np.array([float(r["mfe_b_natr"]["60"] >= TN) for r in B])
    po = np.array([r["po"] for r in B])
    X, med = F.matrix(B, F.EF, F.BINARY)
    names = [k for k, _, _ in F.EF]
    Bk = [r for r in B if r.get("k")]
    idx = {id(r): i for i, r in enumerate(B)}
    kk = np.array([idx[id(r)] for r in Bk])
    Xk, medk = F.matrix(Bk, F.KF, F.KBIN)
    yk = np.array([float(r["k"]["k_mfe"] >= TK) for r in Bk])
    base = y.mean() * 100
    print(f"base fat per 100 confirmed: {base:.1f} ({int(y.sum())}/{len(y)}); P_L {y[~po].mean() * 100:.1f} ({int(y[~po].sum())}/{int((~po).sum())})")
    col = {k: X[:, names.index(k)] for k in names}
    colk = {k: Xk[:, j] for j, (k, _, _) in enumerate(F.KF)}
    # 1 + 2a: hit rate in the owner's form, pooled and P_L alone
    print("ITEM 1/2a: of 100 breaks WITH the mark: fat N; WITHOUT: M  [pooled | P_L alone]")
    for k in ("E3", "E4", "E10", "E12"):
        a = hit(col[k], y); b = hit(col[k], y, ~po)
        print(f" {k}: with {pct(a[0], a[1])}; without {pct(a[2], a[3])} | P_L with {pct(b[0], b[1])}; without {pct(b[2], b[3])}")
        OUT[k] = dict(pooled=a, pl=b)
    kp = np.array([not Bk[i]["po"] for i in range(len(Bk))])
    for k in ("K2",):
        a = hit(colk[k], yk); b = hit(colk[k], yk, kp)
        print(f" {k}: with {pct(a[0], a[1])}; without {pct(a[2], a[3])} | P_L with {pct(b[0], b[1])}; without {pct(b[2], b[3])}")
        OUT[k] = dict(pooled=a, pl=b)
    # 2b NATR label for E10, K2; E12 scale-free
    print("ITEM 2b: NATR label (12 NATR) hit rates:")
    for k in ("E3", "E4", "E10", "E12"):
        a = hit(col[k], yn)
        print(f" {k}: with {pct(a[0], a[1])}; without {pct(a[2], a[3])}")
    kn = np.array([r["k"]["k_mfe"] / (r["natr_pct"] * 100) for r in Bk]); thr_kn = float(np.percentile(kn, 90))
    ykn = (kn >= thr_kn).astype(float)
    a = hit(colk["K2"], ykn)
    print(f" K2 (continuation fat in NATR, P90 = {thr_kn:.1f} NATR): with {pct(a[0], a[1])}; without {pct(a[2], a[3])}")
    e12n = np.array([np.nan if r["e_mv15m_bps"] is None else r["e_mv15m_bps"] / (r["natr_pct"] * 100) for r in B]); m12 = np.nanmedian(e12n)
    c12 = np.where(np.isnan(e12n), np.nan, (e12n >= m12).astype(float))
    for lab, yy in (("bps label", y), ("NATR label", yn)):
        a = hit(c12, yy)
        print(f" E12 in NATR units (cut {m12:.2f} NATR) {lab}: with {pct(a[0], a[1])}; without {pct(a[2], a[3])}")
    # 2c strata
    print("ITEM 2c: K2 inside E3 = 1 / 0; E3 inside K2 = 1 / 0; K2 inside E4 = 1 / 0 (fat_K label for K2 rows)")
    e3k, e4k = col["E3"][kk], col["E4"][kk]
    for nm, strat, name2 in (("E3", e3k, "K2"), ("E4", e4k, "K2")):
        for s in (1.0, 0.0):
            m = strat == s
            a = hit(colk["K2"], yk, m)
            print(f" K2 inside {nm}={int(s)}: with {pct(a[0], a[1])}; without {pct(a[2], a[3])}")
    for s in (1.0, 0.0):
        m = colk["K2"] == s
        a = hit(e3k, yk, m)
        print(f" E3 inside K2={int(s)}: with {pct(a[0], a[1])}; without {pct(a[2], a[3])}")
    print(f" corr(E3,E4)={np.corrcoef(np.nan_to_num(col['E3']), np.nan_to_num(col['E4']))[0, 1]:.2f}  corr(K2,E3)={np.corrcoef(np.nan_to_num(colk['K2']), np.nan_to_num(e3k))[0, 1]:.2f}  corr(K2,E4)={np.corrcoef(np.nan_to_num(colk['K2']), np.nan_to_num(e4k))[0, 1]:.2f}")
    # 3 traded fat: exits
    print("ITEM 3: fat traded, per line (fc=1):")
    for line in ("K0N", "K5N"):
        tr = [(r, r["money"][line]) for r in B if r["mfe_b"]["60"] >= TB and line in r["money"] and r["money"][line]["fc"] == 1]
        hold = sorted(m["hold"] / 1000 for _, m in tr)
        pre = sum(1 for r, m in tr if m["ext"] < r["tc"] - 0) if False else sum(1 for r, m in tr if (m["te"] + m["hold"]) < r["tc"])
        prefar = sum(1 for r, m in tr if r.get("t_far") and (m["te"] + m["hold"]) < r["t_far"])
        hasfar = sum(1 for r, m in tr if r.get("t_far"))
        print(f" {line} n={len(tr)} kinds={dict(collections.Counter(m['kind'] for _, m in tr))} hold median {hold[len(hold) // 2]:.0f}s, <=10s {sum(1 for h in hold if h <= 10)}/{len(hold)}, closed before break {pre}, closed before far {prefar} of {hasfar} with far")
        for o, f in (("win", lambda m: m["cl"] == "win"), ("small", lambda m: m["cl"] == "small"), ("stop", lambda m: m["cl"] == "stop")):
            z = [m for _, m in tr if f(m)]
            print(f"   {o}: n={len(z)} mean net {np.mean([m['net_bps'] for m in z]) if z else 0:+.0f} bps, mean hold {np.mean([m['hold'] / 1000 for m in z]) if z else 0:.0f}s, pp a month {sum(m['pnl'] for m in z) / 2500 / MONTHS * 100:+.2f}")
    # re-entry row
    store = TP.Store()
    print("ITEM 3 row: re-entry after the return exit (traded K0N, class C+, closed before far):")
    rows = []
    for r in B:
        m = r["money"].get("K0N")
        if not m or m["fc"] != 1 or r["cls"] != "C" or "C+" not in r["sub"] or not r.get("t_far") or r.get("t_fail") is None:
            continue
        if m["te"] + m["hold"] >= r["t_far"]:
            continue
        T, P, V, Bm, okd = store.span(r["sym"], r["t_fail"], r["t_fail"] + 3 * 3600_000)
        if not len(T) or not all(okd.values()):
            continue
        g = C.depth_bps(P, float(r["L"]))
        k2 = np.flatnonzero(g >= r["c_bps"])
        if not len(k2):
            continue
        i2 = int(k2[0]); t2 = int(T[i2]); iz = int(np.searchsorted(T, t2 + 3600_000, "right"))
        gain = float((P[i2] - P[i2:iz].min()) / P[i2] * 1e4)
        rows.append((gain, m["notional"], int(t2 < r["t_far"])))
    gs = sorted(x[0] for x in rows)
    ceil = sum(n * g_ / 1e4 for g_, n, _ in rows) / 2500 / MONTHS * 100
    print(f" n={len(rows)} median gain {gs[len(gs) // 2]:.0f} bps, hindsight re-entry ceiling {ceil:.2f} pp a month (one re-entry, no fees / fill model)")
    OUT["reentry"] = dict(n=len(rows), pp=round(ceil, 2))
    # 4 far-take without sit-through
    print("ITEM 4: perfect classifier + far take 670 (pp a month):")
    for line in ("K0N", "K5N"):
        tr = [(r, r["money"][line]) for r in B if r["mfe_b"]["60"] >= TB and line in r["money"] and r["money"][line]["fc"] == 1]
        def pp(sel):
            return sum(m["notional"] * ((m["Pe"] - r["L"] * (1 - TB / 1e4)) / m["Pe"] * 1e4 - m["gross_bps"]) / 1e4 for r, m in sel) / 2500 / MONTHS * 100
        sit = [(r, m) for r, m in tr if (r["mae_pre"]["60"] or 0) >= 250]
        ns = [(r, m) for r, m in tr if (r["mae_pre"]["60"] or 0) < 250]
        nsb = [(r, m) for r, m in ns if (m["te"] + m["hold"]) >= r["tc"]]
        print(f" {line}: all {len(tr)} {pp(tr):+.1f}; without sit-through >=250 bps ({len(sit)}) -> {len(ns)} {pp(ns):+.1f}; of those closed AFTER the break {len(nsb)} {pp(nsb):+.1f} (closed before the break: {len(ns) - len(nsb)})")
        OUT["far_" + line] = dict(all=round(pp(tr), 1), no_sit=round(pp(ns), 1), after_break=round(pp(nsb), 1))
    # 5 wick check
    bars = BR.Bars()
    mc = {}
    for r in B:
        m0 = r["tc"] // 60000
        x = bars.span(r["sym"], m0, m0 + 61)
        ok = x[0] > 0
        g = (float(r["L"]) - x[3][ok]) / float(r["L"]) * 1e4
        mc[r["id"]] = float(g.max()) if len(g) else None
    json.dump(mc, open(f"{d}/mincl.json", "w"))
    fatc = [r for r in B if (mc[r["id"]] or -1e9) >= TB]
    both = sum(1 for r in fatc if r["mfe_b"]["60"] >= TB)
    print(f"ITEM 5: fat by 1-min closes (g of the close, minutes from tc, 60 min) >= 670: {len(fatc)} (tick-fat {int(y.sum())}, in both {both}); close-depth quantiles of tick-fat: " + str(np.percentile([mc[r['id']] for r in B if r['mfe_b']['60'] >= TB and mc[r['id']] is not None], [10, 25, 50, 75]).round(0).tolist()))
    top = sorted(B, key=lambda r: -r["mfe_b"]["60"])[:30]
    print(" top-30 with close depth < 670: " + str(sum(1 for r in top if (mc[r['id']] or 0) < TB)) + " of 30; first 8 (tick / close bps): " + ", ".join(f"{r['sym'][:6]} {r['mfe_b']['60']:.0f}/{(mc[r['id']] or 0):.0f}" for r in top[:8]))
    # 6 takes-from
    print("ITEM 6: waiting for the confirmed break (entry at +c instead of the entry gap) costs, K0N fc=1:")
    tr = [r for r in B if "K0N" in r["money"] and r["money"]["K0N"]["fc"] == 1] + [r for r in R if r.get("tc") is None and "K0N" in r["money"] and r["money"]["K0N"]["fc"] == 1]
    nd = [r for r in tr if r["cls"] != "D"]
    gaps = sorted(r["e_gap_e_bps"] for r in nd)
    cost = sum(r["money"]["K0N"]["notional"] * (r["e_gap_e_bps"] + r["c_bps"]) / 1e4 for r in nd) / 2500 / MONTHS * 100
    print(f" non-D trades n={len(nd)}, median entry gap {gaps[len(gaps) // 2]:.0f} bps, median c {sorted(r['c_bps'] for r in nd)[len(nd) // 2]:.0f} bps; cost (gap + c) on all of them = {cost:.2f} pp a month vs the D stop line {2.22} pp")
    OUT["takes_from"] = dict(n=len(nd), pp=round(cost, 2))
    json.dump(OUT, open(f"{d}/round4.json", "w"), indent=1, default=str)


if __name__ == "__main__":
    main(sys.argv[1])
