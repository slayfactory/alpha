#!/usr/bin/env python3
"""TK-989 critic round 3 (8 items) from the stored legs.csv / anch.csv + g1ms.csv (tape at ms A) + cause.csv (raw book at tb). No new leg pass.

  python3 round3_989.py <legsdir> <trades-p1.jsonl> <cap-p1.csv> <g1ms.csv> <cause.csv> > round3.txt
"""
import csv
import json
import sys
from collections import defaultdict

import numpy as np
import pandas as pd

import report989 as R
from report989 import CLS, KEY, NMIN, PX, SIZES, YEARS, L, dev, fmt, label, per_leg, pp, stat

SLIP = 1e-4  # params.rs:995 slip_bps = 1 (the cells x_e25_cn / k5n_e25 do not change it: checked on the data, section R1)


def main(legsdir, trades, capcsv, g1ms, cause):
    legs, anch = R.load(legsdir)
    var = {c: "a" for c in CLS}
    LB, LE = R.limits(legs)
    a = R.group_errors(anch, legs, var)
    mE, mB, mBp = R.matched(a, LB, LE, var)
    c = legs[legs.cls.isin(CLS)].copy()
    out, P = [], None
    P = out.append
    P("TK-989 round 3 (critic 8 items). Sign: + = the price is worse for us than the reference. pp a month = bps / 1e4 * sum N / (S * months) * 100.")

    # ---------------------------------------------------------------------------------------------------------------- item 6 scale
    P("\nSCALE (item 6): 1 bp on every market leg of a cell = pp a month (sum of N of all legs / (S x months)); θ = 2 bps = twice that.")
    scale = {}
    for S in SIZES:
        for yr, nm, months in YEARS:
            g = c[(c["size"] == S) & (c.year == yr)]
            scale[(S, yr)] = pp(1.0, float(g.n_usd.sum()), S, months)
        P(f"  S {S}: " + " · ".join(f"{nm}: 1 bp = {scale[(S, yr)]:.3f} pp (θ 2 bps = {2 * scale[(S, yr)]:.2f} pp)" for yr, nm, _ in YEARS) + " (both cells pooled legs of the 596 trades; one cell holds ≈ 60–65 % of them)")

    # ---------------------------------------------------------------------------------------------------------------- item 1 G1 with slip and ms rule
    P("\nR1 G1 redone with OUR code (item 1). Engine rule: ENTRY src/breakout/tick/entry.rs:548–570 `old_entry` = the first same-side trade with ms ≥ signal + lat_ms (4), price × (1 ∓ slip_bps 1 bp) `with_slip`;")
    P("   EXIT src/breakout/tick/sim.rs:466–481 (xp = 1) = the order arrives at due = trigger + lat_exit_ms, fill at due at `last_x` = the last exit-side trade with time ≤ due, then sim.rs:674 price ∓ slip_bps. A = the fill ms.")
    g1 = pd.read_csv(g1ms)
    g1 = g1.merge(c[c["size"] == 500][KEY + ["side", "year", "tick_e8"]].rename(columns={"tick_e8": "tk"}), left_on=["sym", "sig", "ms"], right_on=["sym", "sig", "ms"], how="inner")
    g1["pu"] = np.where(g1.kind == "buy", g1.p_e / (1 + SLIP), g1.p_e / (1 - SLIP))  # the print the engine used before its slip
    tk = np.maximum(g1.tk, 1)
    g1["s_last"] = (g1.pu - g1.p_last_A).abs() <= tk
    g1["s_first"] = (g1.pu - g1.p_first_A).abs() <= tk
    g1["s_any"] = (g1.pu >= g1.p_any_min - tk) & (g1.pu <= g1.p_any_max + tk)
    g1["raw_last"] = (g1.p_e - g1.p_last_A).abs() <= tk  # the old G1 test (no slip)
    g1["slip_bps"] = np.where(g1.kind == "buy", 1.0, -1.0) * (g1.p_e - g1.p_last_A) / g1.p_last_A * 1e4
    for cl, g in g1.groupby("cls"):
        P(f"  {cl}: n {len(g)} · old test (no slip, last ≤ A) {100 * g.raw_last.mean():.0f} % · slip-corrected: last ≤ A {100 * g.s_last.mean():.0f} % · first print of ms A {100 * g.s_first.mean():.0f} % · any print of ms A (band) {100 * g.s_any.mean():.0f} % · "
          f"legs with ≥ 2 prints at ms A {100 * (g.n_at_A >= 2).mean():.0f} % · measured slip dev(p_E, last ≤ A) median {g.slip_bps.median():+.2f} bps")
    P("  rule found: engine price = a same-side print of ms A × (1 ∓ 1 bp); «engine price is not a print rule» is withdrawn where the slip-corrected share is ≥ 90 %.")

    # proxy gap
    P("\nR1b proxy gap = dev(p_E, last same-side print ≤ A), bps (engine error = E-rule error + this gap); per class × S × year, day-block 90 % CI:")
    c["gap"] = dev(c.p_e, c.p_last, c.side)
    gapt = {}
    for S in SIZES:
        for cl in CLS:
            row = []
            for yr, nm, _ in YEARS:
                g = c[(c["size"] == S) & (c.year == yr) & (c.cls == cl) & c.gap.notna()]
                st = stat(g.day.values, g.gap.values) if len(g) >= 5 else None
                row.append(f"{yr}: {fmt(st)}")
            P(f"  {cl} S {S}: " + " | ".join(row))

    # ---------------------------------------------------------------------------------------------------------------- item 2 T2s split
    P("\nR2 T2s split (item 2): engine leg price p_E vs the real VWAP_N of anchored groups within ±50 ms of A; groups whose first row is strictly AFTER ms A are read, groups at or before A are «not available to our order» (they include the trigger sweep itself and takers before it).")
    a["pE_tot"] = dev(a.p_e, a.vwap, a.side)
    for lab, mask in (("AFTER A (dt > 0), READ", (a.dt > 0) & (a.dt <= 50)), ("at or before A (dt ≤ 0), NOT AVAILABLE TO OUR ORDER", (a.dt <= 0) & (a.dt >= -50))):
        P(f"  {lab}:")
        near = a[mask & a.cls.isin(CLS)]
        for S in SIZES:
            for cl in CLS:
                row = []
                for yr, nm, _ in YEARS:
                    g = near[(near["size"] == S) & (near.year == yr) & (near.cls == cl)]
                    pl = per_leg(g, np.ones(len(g), bool), ["pE_tot"]).merge(legs[KEY + ["day"]], on=KEY)
                    st = stat(pl.day.values, pl.pE_tot.values) if len(pl) >= 5 else None
                    row.append(f"{yr}: {fmt(st)}" + ("" if st is None or st[0] >= NMIN else " [n<30]"))
                P(f"    {cl} S {S}: " + " | ".join(row))

    # ---------------------------------------------------------------------------------------------------------------- item 4 replay on its own set
    P("\nR4 replay on ITS OWN matched set (item 4; groups t ≥ A, book readable, t − tb ≤ L_B, no E filter): B / B' total | top | depth, bps (day-block 90 % CI), label vs θ, n legs:")
    for S in SIZES:
        for cl in CLS:
            for yr, nm, months in YEARS:
                base = c[(c["size"] == S) & (c.year == yr) & (c.cls == cl)]
                aa = a[(a["size"] == S) & (a.year == yr) & (a.cls == cl)]
                if base.empty or aa.empty:
                    continue
                th = max(2.0, float(base.tick_bps.median()))
                for rule, msk in (("B", mB), ("Bp", mBp)):
                    m = msk[aa.index.values]
                    if not m.any():
                        continue
                    pl = per_leg(aa[m], np.ones(int(m.sum()), bool), [f"{rule}_tot", f"{rule}_top", f"{rule}_dep"]).merge(legs[KEY + ["day"]], on=KEY)
                    sts = [stat(pl.day.values, pl[f"{rule}_{p}"].values) for p in ("tot", "top", "dep")]
                    lab = label(sts[0][2], sts[0][3], th) if len(pl) >= NMIN and sts[0] else "no verdict (n < 30)"
                    P(f"  {cl} S {S} {nm} {rule}: total {fmt(sts[0])} | top {fmt(sts[1])} | depth {fmt(sts[2])} → {lab}")

    # ---------------------------------------------------------------------------------------------------------------- item 5 cause
    P("\nR5 cause of the replay error (item 5), groups t ≥ A, readable book, t − tb ≤ L_B, no E filter; bps, + = replay worse. dev(B top, last same-side print before t) | B error (print removal ON) | B error RAW book at tb (removal OFF) | raw top vs last print | share exhausted (B / raw):")
    cz = pd.read_csv(cause).drop_duplicates(KEY + ["t"])
    a2 = a.merge(cz, left_on=KEY + ["t"], right_on=KEY + ["t"], how="left")
    a2["raw_tot"] = dev(a2.raw_vwap, a2.vwap, a2.side)
    a2["raw_top_dev"] = dev(a2.raw_top, a2.e_a, a2.side)
    a2["b_top_dev"] = dev(a2.b_top, a2.e_a, a2.side)
    msk = mB & (a2.dt.values >= 0)
    for cl in CLS:
        for S in SIZES:
            g = a2[msk & ((a2.cls == cl) & (a2["size"] == S)).values]
            if len(g) < 10:
                continue
            gall = a2[(a2.dt >= 0) & (a2.cls == cl) & (a2["size"] == S)]
            P(f"  {cl} S {S}: groups {len(g)} · B top vs last print {g.b_top_dev.mean():+.1f} | B err {g.B_tot.mean():+.1f} | RAW err {g.raw_tot.mean():+.1f} | raw top vs last print {g.raw_top_dev.mean():+.1f} | exhausted B {100 * g.b_exh.fillna(0).mean():.0f} % / raw {100 * g.raw_exh.fillna(0).mean():.0f} % (all groups t ≥ A: B {100 * gall.b_exh.fillna(0).mean():.0f} %) · raw depth ≈ {g.raw_depth_usd.median():.0f} $ vs N {g.n_usd.median():.0f} $")
    P("  by book age (rt + trail + stop, S 500, t ≥ A, ≤ L_B off): " + " · ".join(
        f"{nm_} B {s.B_tot.mean():+.1f} raw {s.raw_tot.mean():+.1f} (n {len(s)})" for nm_, s in (
            (name, a2[(a2.dt >= 0) & a2.cls.isin(["rt", "trail", "stop"]) & (a2["size"] == 500) & (a2.t_tb > lo - (1 if lo == 0 else 0)) & (a2.t_tb <= hi)]) for lo, hi, name in L.AGE_B)))

    # ---------------------------------------------------------------------------------------------------------------- item 3 lower end
    P("\nR3 lower end (item 3): Δ(class, S, era) = depth part + min(0, top part) of the matched E-rule (the real taker's cheap moment is not given to our order) + the proxy gap R1b; the line = E + Δ at pp a month.")
    ae = a[mE & a.cls.isin(CLS).values]
    pl_all = per_leg(ae, np.ones(len(ae), bool), ["E_top", "E_dep"]).merge(legs[KEY + ["era", "cls", "year", "n_usd", "day"]], on=KEY)
    delta = {}
    parts = {}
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
                delta[(cl, S, e)] = dep + min(0.0, top) + gap
                parts[(cl, S, e)] = (top, dep, gap, None if src is None else len(src), "era" if src is sel else ("pooled" if src is not None else "none"))
    for S in SIZES:
        for cl in CLS:
            row = []
            for e in R.ERAS:
                if (cl, S, e) in parts and (c[(c["size"] == S) & (c.cls == cl) & (c.era == e)].shape[0] > 0):
                    t_, d_, g_, n_, how = parts[(cl, S, e)]
                    row.append(f"{e}: top {t_:+.1f} depth {d_:+.1f} gap {g_:+.1f} → Δ {delta[(cl, S, e)]:+.1f} ({how}, n {n_})")
            P(f"  {cl} S {S}: " + " | ".join(row))
    cell_of, tr = defaultdict(set), {}
    for ln in open(trades):
        t = json.loads(ln)
        key = (t["sym"], t["sig"])
        cell_of[key].add(t["cell"])
        tr[key] = t
    dlow = defaultdict(float)
    for r in c.itertuples():
        dlow[(r.sym, int(r.sig), int(r.size))] += (-delta[(r.cls, r.size, r.era)]) / 1e4 * r.n_usd  # + Δ = engine worse than truth = the line is BETTER by Δ ⇒ sign below
    rows = defaultdict(lambda: defaultdict(list))
    for key, t in tr.items():
        if t["day"] < "2025-08-01" or t["day"] > "2026-11-30":
            continue
        yr = t["day"][:4]
        for S in SIZES:
            e = t["net"] * S / 500
            low = e - dlow[(key[0], key[1], S)]  # dlow holds −Δ$: E + Δ$ (Δ > 0 → engine pessimistic → true line above E)
            for cell in cell_of[key]:
                rows[(cell, S, yr)]["E"].append((t["day"], e))
                rows[(cell, S, yr)]["Low"].append((t["day"], low))
    P("\nR3b levels, % a month, fixed size, day-block 90 % CI (the rung is called on the MEAN; the CI is shown beside it — item 6): E · E+Δ (lower end) · gap to the next rung of E · rung of E / of E+Δ")
    lvl = {}
    for cell in ("K0N+e", "K5N+e"):
        for S in SIZES:
            for yr, nm, months in YEARS:
                rr = rows[(cell, S, yr)]
                if not rr["E"]:
                    continue
                days = np.array([x[0] for x in rr["E"]])
                res = {}
                for ln_ in ("E", "Low"):
                    vals = np.array([x[1] for x in rr[ln_]])
                    res[ln_] = L.day_boot(days, vals, fn=lambda s: s / (S * months) * 100)
                lvl[(cell, S, yr)] = res
                em, lm = res["E"][0], res["Low"][0]
                P(f"  [{cell} · S {S} · {nm}] E {em:+.2f} [{res['E'][1]:+.2f},{res['E'][2]:+.2f}] · E+Δ {lm:+.2f} [{res['Low'][1]:+.2f},{res['Low'][2]:+.2f}] · E+Δ − E {lm - em:+.2f} pp · next rung of E +{int(em) + 1 - em:.2f} pp · rung E {int(em // 1)} / E+Δ {int(lm // 1)} · «lower bound» {'holds (E+Δ ≥ E)' if lm >= em else 'does NOT hold (E+Δ < E)'}")

    # ---------------------------------------------------------------------------------------------------------------- item 7
    P("\nR7 real fills that would decide a rung (item 7): n legs = (1.96 SD / gap)², gap in bps a leg = pp gap / (pp per 1 bp); SD of the engine error per leg from the matched E-rule (T2).")
    sd = {}
    for S in SIZES:
        pl = pl_all[pl_all["size"] == S]
        sd[S] = float((pl.E_top + pl.E_dep).std()) if len(pl) > 10 else float("nan")
    for cell, yr, S in (("K0N+e", "2025", 2500), ("K0N+e", "2026", 2500), ("K5N+e", "2025", 500), ("K5N+e", "2026", 500)):
        res = lvl.get((cell, S, yr))
        if not res:
            continue
        em = res["E"][0]
        gap_pp = int(em) + 1 - em
        gb = gap_pp / scale[(S, yr)]
        n = (1.96 * sd[S] / gb) ** 2 if gb > 0 else float("nan")
        P(f"  {cell} S {S} {yr}: gap to next rung {gap_pp:.2f} pp = {gb:.1f} bps a leg on every market leg of the cell; SD {sd[S]:.1f} bps → n ≈ {n:.0f} legs" + (" — reachable" if n < 300 else " — NOT reachable by a pilot of real fills"))
    print("\n".join(out))


if __name__ == "__main__":
    main(*sys.argv[1:6])
