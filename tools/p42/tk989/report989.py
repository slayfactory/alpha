#!/usr/bin/env python3
"""TK-989 tables T1-T6 and the verdict labels of prereg § 6 / § 9 from the leg pass (`legs989.py`) outputs.

  python3 report989.py <legsdir> <trades-p1.jsonl> <cap-p1.csv>             > report.txt     (the real read)
  python3 report989.py --plant <dir_l0> <dir_l05> <dir_l1>                   > plant.txt      (G-plant: planted truth through the same pipeline)

Sign: dev(x, ref) = side * (x - ref) / ref * 1e4 bps, side = +1 buy (exit) / -1 sell (entry); + = x worse for us. An error = rule price - real price,
so a + error means the rule is too pessimistic and the real fill is better by that much. pp a month = mean error / 1e4 * sum N / (S * months) * 100.
Groups: prereg § 2 anchored real takers; matched sets of § 9 (L_B = p95 of the book age A - tb per class x era, L_E = p95 of a_E per class).
"""
import csv
import json
import os
import sys
from collections import defaultdict

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lib989 as L  # noqa: E402

PX = 1e8
CLS = ("e1", "e2", "e12", "rt", "trail", "stop")
SIZES = (500, 2500)
YEARS = (("2025", "2025 Aug-Dec", 5), ("2026", "2026 Jan-Nov", 11))
ERAS = ("100ms", "50ms", "step", "25ms")
KEY = ["sym", "sig", "size", "ms"]
NMIN = 30
TAKER_BPS, MAKER_BPS = 3.5 * 0.9, 1.4 * 0.9


def dev(x, ref, side):
    return side * (x - ref) / ref * 1e4


def load(d):
    legs = pd.read_csv(f"{d}/legs.csv")
    anch = pd.read_csv(f"{d}/anch.csv")
    legs["year"] = legs.day.str[:4]
    anch["year"] = anch.day.str[:4]
    legs["side"] = np.where(legs.kind == "buy", 1.0, -1.0)
    anch["side"] = np.where(anch.kind == "buy", 1.0, -1.0)
    legs["tick_bps"] = legs.tick_e8 / legs.p_e * 1e4
    return legs, anch


def limits(legs):
    """staleness limits of § 9.1-2 from the legs themselves: L_B per class x era (p95 of A - tb), L_E per class (p95 of a_E)."""
    c = legs[legs.cls.isin(CLS)]
    LB = {k: float(np.nanpercentile(g.age, 95)) for k, g in c.groupby(["cls", "era"]) if len(g)}
    LE = {k: float(np.nanpercentile(g.a_e.dropna(), 95)) for k, g in c.groupby("cls") if g.a_e.notna().any()}
    return LB, LE


def g1(legs):
    """G1: the share of legs where the engine price p_e = (a) the last same-side print <= A, (b) the first print > A, (c) either, to one tick."""
    c = legs[legs.cls.isin(CLS)].copy()
    tk = np.maximum(c.tick_e8, 1)
    c["a"] = (c.p_e - c.p_last).abs() <= tk
    c["b"] = (c.p_e - c.p_r0).abs() <= tk
    c["c"] = c.a | c.b
    out, var = [], {}
    for cl, g in c.groupby("cls"):
        sa, sb, sc = g.a.mean(), g.b.mean(), g.c.mean()
        var[cl] = "b" if sb > sa else "a"
        out.append(f"  {cl}: n {len(g)} · (a) last print ≤ A {100 * sa:.0f} % · (b) first print > A {100 * sb:.0f} % · (c) either {100 * sc:.0f} % → E-rule variant ({var[cl]})"
                   + ("; < 90 %: «engine price is not a print rule»" if sc < 0.9 else ""))
    return var, out


def group_errors(anch, legs, var):
    """per group: the rule errors (total / top / depth, bps, + = rule worse) and the staleness ages; adds leg columns."""
    a = anch.merge(legs[KEY + ["a_e", "p_b", "tick_bps"]], on=KEY, how="left")
    s = a.side
    a["real_depth"] = dev(a.vwap, a.top, s)
    a["E_a_tot"] = dev(a.e_a, a.vwap, s)
    a["E_a_top"] = dev(a.e_a, a.top, s)
    a["E_b_tot"] = dev(a.top, a.vwap, s)
    a["E_b_top"] = 0.0
    for nm, v, tp in (("B", a.b_vwap, a.b_top), ("Bp", a.bp_vwap, a.bp_top)):
        a[nm + "_tot"] = dev(v, a.vwap, s)
        a[nm + "_top"] = dev(tp, a.top, s)
    a["E_tot"] = np.where(a.cls.map(var) == "b", a.E_b_tot, a.E_a_tot)
    a["E_top"] = np.where(a.cls.map(var) == "b", a.E_b_top, a.E_a_top)
    for r in ("E", "B", "Bp"):
        a[r + "_dep"] = a[r + "_tot"] - a[r + "_top"]
    a["e_age"] = a.t - a.e_a_t
    return a


def matched(a, LB, LE, var):
    """§ 9: masks of the matched sets. mB: t >= A, book readable (not exhausted), t - tb <= L_B(class x era); mE: the preceding row <= L_E old (variant a) / all (b);
    mC = mB & mE (E against B). E alone: mE on both sides of A."""
    lb = np.array([LB.get((c, e), np.inf) for c, e in zip(a.cls, a.era)])
    le = np.array([LE.get(c, np.inf) for c in a.cls])
    isb = a.cls.map(var).values == "b"
    mE = isb | (a.e_age.values <= le)
    mB = (a.dt.values >= 0) & a.b_vwap.notna().values & (a.b_exh.fillna(0).values == 0) & (a.t_tb.values <= lb)
    mBp = (a.dt.values >= 0) & a.bp_vwap.notna().values & (a.bp_exh.fillna(0).values == 0) & (a.t_tb.values <= lb)
    return mE, mB, mBp


def per_leg(a, mask, cols):
    s = a[mask]
    if s.empty:
        return pd.DataFrame(columns=KEY + cols)
    return s.groupby(KEY)[cols].mean().reset_index()


def stat(day, x, boot=True):
    x = np.asarray(x, dtype=float)
    n = len(x)
    if n == 0:
        return None
    if not boot or len(np.unique(day)) < 2:
        return n, float(x.mean()), float("nan"), float("nan")
    m, lo, hi = L.day_boot(day, x, np.ones(n), fn=lambda s, c: s / c if c else np.nan)
    return n, m, lo, hi


def label(lo, hi, th):
    if not (lo == lo and hi == hi):
        return "?"
    return "confirmed" if (lo >= -th and hi <= th) else ("excluded" if (lo > th or hi < -th) else "undecided")


def fmt(st, th=None):
    if st is None:
        return "-"
    n, m, lo, hi = st
    return f"n {n} {m:+.2f} [{lo:+.2f},{hi:+.2f}]" + (f" {label(lo, hi, th)}" if th is not None else "")


def pp(mean_bps, sumN, S, months):
    return mean_bps / 1e4 * sumN / (S * months) * 100


# ----------------------------------------------------------------------------------------------------------------------------------------------- plant
def plant(dirs):
    print("TK-989 G-plant: planted truth through the pipeline (S = 500; every leg's public tape replaced by a row at A - 200 ms at the engine price and a group of N $ at A + 10 ms)")
    ok_all = True
    for lam, d in zip((0.0, 0.5, 1.0), dirs):
        legs, anch = load(d)
        var = {c: "a" for c in CLS}  # the planted E reference row is the «last print before»
        LB, _ = limits(legs)
        LE = {}  # plant amendment: the planted E reference row is 210 ms old at the group by construction (> any p95 of the planted a_E = 200); the E staleness filter is non-binding here and is unit-tested apart
        a = group_errors(anch, legs, var)
        a = a[a.cls.isin(CLS)].reset_index(drop=True)
        mE, mB, mBp = matched(a, LB, LE, var)
        a["gap"] = dev(a.b_vwap, a.e_a, a.side)  # book walk vs the planted engine price
        th = max(2.0, float(legs.tick_bps.median()))
        res = {}
        for nm, mask, col in (("E", mE & mB, "E_tot"), ("B", mB & mE, "B_tot"), ("Bp", mBp & mE, "Bp_tot")):
            pl = per_leg(a, mask, [col, "gap"]).merge(legs[KEY + ["day"]], on=KEY)
            sel = pl[pl.gap.abs() > 2 * th] if lam == 0.5 else pl
            st = stat(sel.day.values, sel[col].values)
            res[nm] = (st, label(st[2], st[3], th) if st else "?", len(pl))
        eps = 0.5
        if lam == 0.0:
            ok = res["E"][0] is not None and abs(res["E"][0][1]) <= eps and res["E"][1] == "confirmed" and res["B"][1] == "excluded"
        elif lam == 1.0:
            ok = res["B"][0] is not None and abs(res["B"][0][1]) <= eps and res["B"][1] == "confirmed" and res["E"][1] == "excluded"
        else:
            ok = res["E"][1] == "excluded" and res["B"][1] == "excluded"
        ok_all &= bool(ok)
        print(f"  λ = {lam}: groups {len(a)}, legs {legs.shape[0]}, θ {th:.1f} bps; err_E {fmt(res['E'][0], th)}; err_B {fmt(res['B'][0], th)}; err_B' {fmt(res['Bp'][0], th)}; planted legs read {res['E'][2]} → {'PASS' if ok else 'FAIL'}")
    print("G-PLANT: " + ("PASS" if ok_all else "FAIL — the check is blind, no read"))
    sys.exit(0 if ok_all else 3)


# ----------------------------------------------------------------------------------------------------------------------------------------------- lines
def metrics(tr):
    """key metrics of В-264 for a list of (ext ms, pnl $, kind); equity = cumulative $, perihigh in days."""
    tr = sorted(tr)
    if not tr:
        return "no trades"
    pn = np.array([x[1] for x in tr])
    win, lose = pn[pn > 0], pn[pn <= 0]
    kinds = [x[2] for x in tr]
    eq = np.cumsum(pn)
    best, last_new, mx = -1e18, tr[0][0], 0.0
    for (ms, _, _), e in zip(tr, eq):
        if e > best:
            mx = max(mx, (ms - last_new) / 86_400_000)
            best, last_new = e, ms
    mx = max(mx, (tr[-1][0] - last_new) / 86_400_000)

    def run(flags):
        r = m = 0
        for f in flags:
            r = r + 1 if f else 0
            m = max(m, r)
        return m
    mo = defaultdict(float)
    for ms, p, _ in tr:
        mo[pd.Timestamp(ms, unit="ms").strftime("%Y-%m")] += p
    mv = np.array(list(mo.values()))
    sh = mv.mean() / mv.std() * np.sqrt(12) if len(mv) > 2 and mv.std() > 0 else float("nan")
    rr = (win.mean() / -lose.mean()) if len(win) and len(lose) and lose.mean() < 0 else float("nan")
    return (f"n {len(pn)} · WR {100 * len(win) / len(pn):.0f} % · stops {sum(k == 'stop' for k in kinds)} (max in a row {run([k == 'stop' for k in kinds])}) · "
            f"minuses {len(lose)} (max in a row {run(pn <= 0)}) · R:R {rr:.2f} · monthly Sharpe {sh:.1f} · max days to a new high {mx:.0f}")


def read(args):
    d, trades, capcsv = args
    legs, anch = load(d)
    var, g1lines = g1(legs)
    LB, LE = limits(legs)
    a = group_errors(anch, legs, var)
    mE, mB, mBp = matched(a, LB, LE, var)
    out = []
    P = out.append
    P("TK-989 question 1 — which fill line is true. Counts first; sign: + = rule price worse for us than the real fill of the same N $ (real is better by that much).")
    P(f"θ = max(2 bps, median tick bps of the cell); L_B (p95 of book age A − tb, ms) per class × era: " + "; ".join(f"{c}/{e} {v:.0f}" for (c, e), v in sorted(LB.items())))
    P("L_E (p95 of a_E, ms) per class: " + "; ".join(f"{c} {v:.0f}" for c, v in sorted(LE.items())))
    P("\nG1 engine price vs a print rule (legs, both sizes):")
    out.extend(g1lines)
    # T1
    P("\nT1 legs and coverage (legs with ≥ 1 anchored group · all legs; anchored groups ≥ N · ≥ 1250 $):")
    c = legs[legs.cls.isin(CLS)]
    for S in SIZES:
        for yr, nm, mo in YEARS:
            row = []
            for cl in CLS:
                g = c[(c["size"] == S) & (c.year == yr) & (c.cls == cl)]
                ag = a[(a["size"] == S) & (a.year == yr) & (a.cls == cl)]
                row.append(f"{cl} {int((g.n_grp > 0).sum())}/{len(g)} gr {len(ag)} (≥1250 $ {int((ag.G >= 1250).sum())})")
            P(f"  S {S} · {nm}: " + " · ".join(row))
    P("  legs by era (all classes, S 500): " + " · ".join(f"{e} {int(((c['size'] == 500) & (c.era == e)).sum())}" for e in ERAS))
    thin = {r: float(c[f"p_{r}"].isna().mean()) for r in ("r1", "r2", "r3")}
    dis = float(((c.p_r1 - c.p_r1v).abs() > np.maximum(c.tick_e8, 1)).sum() / max(1, c.p_r1v.notna().sum()))
    P(f"  thin shares R1 {100 * thin['r1']:.0f} % · R2 {100 * thin['r2']:.0f} % · R3 {100 * thin['r3']:.0f} % (hot-leg subset, later takers; not read); vendor-vs-public R1 disagreement {100 * dis:.0f} % of legs with a vendor R1")
    P("  why: how many legs the referee can see (§ 2); legs without an anchored group are not read and not extrapolated.")
    # T2 / verdicts
    verd = {}
    P("\nT2 anchored errors (mean over legs of the leg's matched-group mean, bps; day-block 90 % CI; label vs θ). Parts: total | top | depth. Rule E = variant per class (G1).")
    for S in SIZES:
        for cl in CLS:
            for yr, nm, months in YEARS:
                base = c[(c["size"] == S) & (c.year == yr) & (c.cls == cl)]
                if base.empty:
                    continue
                th = max(2.0, float(base.tick_bps.median()))
                sumN_all = float(base.n_usd.sum())
                aa = a[(a["size"] == S) & (a.year == yr) & (a.cls == cl)]
                if aa.empty:
                    continue
                mEs, mBs, mBps = mE[aa.index.values], mB[aa.index.values], mBp[aa.index.values]
                P(f"  [S {S} · {cl} · {nm}] legs {len(base)} · θ {th:.1f} bps")
                for rule, mask, tag in (("E", mEs & mBs, "E on common set"), ("E", mEs, "E on own set"), ("B", mBs & mEs, "B on common set"), ("Bp", mBps & mEs, "B' on common set")):
                    if not mask.any():
                        continue
                    sub = aa[mask]
                    pl = per_leg(sub, np.ones(len(sub), bool), [f"{rule}_tot", f"{rule}_top", f"{rule}_dep"]).merge(legs[KEY + ["day", "n_usd"]], on=KEY)
                    sts = [stat(pl.day.values, pl[f"{rule}_{p}"].values) for p in ("tot", "top", "dep")]
                    ok = len(pl) >= NMIN
                    sumN_an = float(pl.n_usd.sum())
                    lab = label(sts[0][2], sts[0][3], th) if ok and sts[0] else "no verdict (n < 30)"
                    verd[(S, cl, yr, tag)] = (lab, sts[0], th, len(pl))
                    ppa = pp(sts[0][1], sumN_an, S, months)
                    ppx = pp(sts[0][1], sumN_all, S, months)
                    P(f"    {tag}: total {fmt(sts[0])} | top {fmt(sts[1])} | depth {fmt(sts[2])} → {lab}; pp a month anchored {ppa:+.2f} · extrapolated to all legs of the class {ppx:+.2f} (if the unread legs carry the same error)")
    P("  why: the anchored rows are orders that really filled at their own instant; the rule closest to them (confirmed within θ, the other excluded) is the true fill line for that class × size × year; call needs the same label in both years.")
    # T2s: POST-HOC SUPPLEMENT (not in the prereg, not a verdict): G1 found the engine price is not a print rule, so the E-RULE above is a proxy; here the engine's OWN leg price p_e
    # is scored against the real first-N-$ VWAP of takers within +-50 ms of A (no staleness filter: p_e is what the engine filled at, A is its own arrival).
    P("\nT2s post-hoc supplement (label: not in the prereg, no verdict, read next to T2): engine leg price p_E vs the real VWAP_N of anchored groups within ±50 ms of A, mean bps (+ = engine worse), day-block 90 % CI:")
    a["pE_tot"] = dev(a.p_e, a.vwap, a.side)
    a["pE_top"] = dev(a.p_e, a.top, a.side)
    near = a[(a.dt.abs() <= 50) & a.cls.isin(CLS)]
    for S in SIZES:
        for cl in CLS:
            row = []
            for yr, nm, months in YEARS:
                g = near[(near["size"] == S) & (near.year == yr) & (near.cls == cl)]
                pl = per_leg(g, np.ones(len(g), bool), ["pE_tot", "pE_top"]).merge(legs[KEY + ["day"]], on=KEY)
                if len(pl) < 5:
                    row.append(f"{yr}: n {len(pl)}")
                    continue
                st, st_top = stat(pl.day.values, pl.pE_tot.values), stat(pl.day.values, pl.pE_top.values)
                row.append(f"{yr}: {fmt(st)} (top {st_top[1]:+.2f})" + ("" if len(pl) >= NMIN else " [n<30]"))
            P(f"  {cl} S {S}: " + " | ".join(row))
    # curves by staleness
    P("\nCurve: B-rule error by book age t − tb (all groups t ≥ A, label «book staler than the line, not read» above L_B) and E-rule by the age of the preceding row, mean bps (n groups):")
    for nm, col, age, bk in (("B", "B_tot", "t_tb", L.AGE_B), ("E", "E_tot", "e_age", L.AGE_E)):
        row = []
        for lo, hi, name in bk:
            s = a[(a[age] > lo - (1 if lo == 0 else 0)) & (a[age] <= hi)] if nm == "E" else a[(a.dt >= 0) & (a[age] > lo - (1 if lo == 0 else 0)) & (a[age] <= hi)]
            s = s[s.cls.isin(CLS)]
            row.append(f"{name} {s[col].mean():+.1f} ({len(s)})" if len(s) else f"{name} - (0)")
        P(f"  {nm}: " + " · ".join(row))
    P("  by tick bucket (groups): " + " · ".join(f"{b}: E {a[a.tick_bps.map(L.tick_bucket) == b].E_tot.mean():+.1f} B {a[(a.dt >= 0) & (a.tick_bps.map(L.tick_bucket) == b)].B_tot.mean():+.1f}" for b in ("<1", "1-5", ">5") if (a.tick_bps.map(L.tick_bucket) == b).any()))
    # T3
    P("\nT3 top and depth: share of groups with the rule top within 1 tick of the real top (matched common set t ≥ A), and the real depth vs the rule walk depth (mean bps):")
    cm = a[(mE & mB) & a.cls.isin(CLS).values]
    if len(cm):
        tk = np.maximum(cm.tick_e8, 1)
        P(f"  groups {len(cm)}: E top {100 * ((cm.e_a - cm.top).abs() <= tk).mean():.0f} % · B top {100 * ((cm.b_top - cm.top).abs() <= tk).mean():.0f} % · B' top {100 * ((cm.bp_top - cm.top).abs() <= tk).mean():.0f} %; real depth {cm.real_depth.mean():+.2f} bps · B walk depth {(cm.B_tot - cm.B_top + cm.real_depth).mean():+.2f} bps · B' {(cm.Bp_tot - cm.Bp_top + cm.real_depth).mean():+.2f} bps")
    P("  why: separates the stale-ask artifact (top part) from the depth cost (depth part) of the replay.")
    # T4
    P("\nT4 of 100 legs, anchored referee only, common set t ≥ A (E vs B / B' closer by > 1 bp; ties):")
    for cl in CLS:
        for S in SIZES:
            for ln, col in (("B", "B_tot"), ("Bp", "Bp_tot")):
                mk = (mE & (mB if ln == "B" else mBp)) & ((a.cls == cl) & (a["size"] == S)).values
                if not mk.any():
                    continue
                pl = per_leg(a, mk, ["E_tot", col])
                if len(pl) < 5:
                    continue
                cl_ = L.closer(pl.E_tot.values, pl[col].values)
                n = len(pl)
                P(f"  {cl} S {S} vs {ln}: legs {n} → engine closer {100 * (cl_ == 'E').mean():.0f} · book closer {100 * (cl_ == 'B').mean():.0f} · tie {100 * (cl_ == 'T').mean():.0f} (of 100)")
    # T5
    ctrl = pd.read_csv(f"{d}/ctrl.csv")
    P("\nT5 control (generic latency drift, hot-subset moments with R1; descriptive): dev(last same-side print ≤ M, R1(M)) bps:")
    ctrl = ctrl[ctrl.p_r1.notna() & ctrl.p_last.notna()]
    ctrl["dv"] = dev(ctrl.p_last, ctrl.p_r1, np.where(ctrl.side == "exit", 1.0, -1.0))
    for side in ("exit", "entry"):
        s = ctrl[ctrl.side == side]
        if len(s):
            P(f"  {side}: moments {len(s)} · mean {s.dv.mean():+.2f} · p50 {s.dv.median():+.2f} · p90 {s.dv.quantile(0.9):+.2f}")
    # T6 lines
    P("\nT6 lines — month % per cell × S × year (fixed size, day-block 90 % CI): E engine · P TK-984 primary · B book line · B' (B + window double-count) · T real top after A + measured depth · E-corr (E + matched anchored E error).")
    cell_of, tr = defaultdict(set), {}
    for ln in open(trades):
        t = json.loads(ln)
        key = (t["sym"], t["sig"])
        cell_of[key].add(t["cell"])
        tr[key] = t
    capr = {(r["sym"], int(r["sig"]), int(r["size"])): float(r["net"]) for r in csv.DictReader(open(capcsv)) if r["status"] == "ok" and r["size"]}
    # per-class x size depth part (mean real depth of anchored groups >= N) and E-corr per class x size x era
    ag = a[a.cls.isin(CLS)]
    depth = {}
    for (cl, S), g in ag.groupby(["cls", "size"]):
        ok = all(len(g[g.year == yr]) >= NMIN for yr, _, _ in YEARS)
        depth[(cl, S)] = float(g.real_depth.mean()) if ok else 0.0
        P(f"  real depth (mean bps of the anchored sweeps) {cl} S {S}: {depth[(cl, S)]:+.2f}" + ("" if ok else " [< 30 groups a year: «depth not checkable on the tape» — depth part 0, no rung call from this cell]"))
    ecorr = {}
    for (cl, S, e), g in ag[mE[ag.index.values] & mB[ag.index.values]].groupby(["cls", "size", "era"]):
        pl = per_leg(g, np.ones(len(g), bool), ["E_tot"])
        ecorr[(cl, S, e)] = float(pl.E_tot.mean()) if len(pl) >= 5 else 0.0
    dT, dEc, dBp = defaultdict(float), defaultdict(float), defaultdict(float)
    notional, covered = defaultdict(float), defaultdict(float)
    for r in legs[legs.cls.isin(CLS)].itertuples():
        k = (r.sym, int(r.sig), int(r.size))
        side, qty = r.side, r.n_usd * PX / r.p_e
        notional[(r.cls, r.size)] += r.n_usd
        if r.g == r.g and r.g <= 50 and r.p_r0 == r.p_r0:
            pt = r.p_r0 * (1 + side * depth.get((r.cls, r.size), 0.0) / 1e4)
            dT[k] += -side * qty * (pt - r.p_e) / PX
            covered[(r.cls, r.size)] += r.n_usd
        dEc[k] += ecorr.get((r.cls, r.size, r.era), 0.0) / 1e4 * r.n_usd
        if r.p_bpu == r.p_bpu and r.p_bu == r.p_bu:
            dBp[k] += -side * qty * (r.p_bpu - r.p_bu) / PX
    rows = defaultdict(lambda: defaultdict(list))  # (cell, S, yr) -> line -> [(day, ext, kind, vessel, $)]
    lines = ("E", "P", "B", "Bp", "T", "Ec")
    for key, t in tr.items():
        mo = t["day"][:7]
        yr = t["day"][:4]
        if t["day"] < "2025-08-01" or t["day"] > "2026-11-30":
            continue
        for S in SIZES:
            k = S / 500
            r_ = capr.get((key[0], key[1], S))
            c5 = capr.get((key[0], key[1], 500))
            e = t["net"] * k
            b = r_ if r_ is not None else e
            p = e + (r_ - k * c5) if (r_ is not None and c5 is not None) else e
            kk = (key[0], key[1], S)
            v = {"E": e, "P": p, "B": b, "Bp": b + (dBp[kk] if r_ is not None else 0.0), "T": e + dT[kk], "Ec": e + dEc[kk]}
            for cell in cell_of[key]:
                for ln_, val in v.items():
                    rows[(cell, S, yr)][ln_].append((t["day"], t["ext"], t["kind"], "stop" if t["kind"] == "stop" else ("small" if t["net"] <= 0 else "win"), val, mo))
    lvl = {}
    for cell in ("K0N+e", "K5N+e"):
        for S in SIZES:
            for yr, nm, months in YEARS:
                rr = rows[(cell, S, yr)]
                if not rr["E"]:
                    continue
                days = np.array([x[0] for x in rr["E"]])
                cells_txt = []
                for ln_ in lines:
                    vals = np.array([x[4] for x in rr[ln_]])
                    m, lo, hi = L.day_boot(days, vals, fn=lambda s: s / (S * months) * 100)
                    lvl[(cell, S, yr, ln_)] = (m, lo, hi)
                    cells_txt.append(f"{ln_} {m:+.2f} [{lo:+.2f},{hi:+.2f}]")
                P(f"  [{cell} · S {S} · {nm}] trades {len(rr['E'])}: " + " · ".join(cells_txt))
                for ln_ in ("E", "B", "T"):
                    vs = rr[ln_]
                    stops = [x[4] for x in vs if x[3] == "stop"]
                    smalls = [x[4] for x in vs if x[3] == "small"]
                    bym = lambda ves: " ".join(f"{m[2:]}:{sum(x[4] for x in vs if x[3] == ves and x[5] == m):+.0f}" for m in sorted({x[5] for x in vs}))  # noqa: E731
                    P(f"      {ln_}: stops {len(stops)} · {sum(stops):+.0f} $ [{bym('stop')}]; small losses {len(smalls)} · {sum(smalls):+.0f} $ [{bym('small')}]; " + metrics([(x[1], x[4], x[2]) for x in vs]))
    P("  T-line coverage (share of notional priced at R0 with g ≤ 50 ms; the rest stays at E): " + " · ".join(f"{cl} S {S} {100 * covered[(cl, S)] / max(1.0, notional[(cl, S)]):.0f} %" for (cl, S) in sorted(notional)))
    P("  why: the lines are the rulers a rung is called on (В-271 rungs, floor of the month %); the true line lies between T / E-corr and E (or on B where B is confirmed).")
    # quote
    P("\nQUOTE (§ 6): a line is quoted only if confirmed for the classes that carry ≥ 80 % of the B − E gap; else the interval [min(T, E-corr), E]; rung called only if the lower end ≥ the rung in both years.")
    gapd = defaultdict(float)
    for r in legs[legs.cls.isin(CLS)].itertuples():
        if r.p_b == r.p_b:
            gapd[(r.cls, r.size)] += abs(-r.side * (r.n_usd * PX / r.p_e) * (r.p_b - r.p_e) / PX)
    for S in SIZES:
        tot = sum(v for (cl, s_), v in gapd.items() if s_ == S) or 1.0
        top = sorted(((v / tot, cl) for (cl, s_), v in gapd.items() if s_ == S), reverse=True)
        cum, carry = 0.0, []
        for sh, cl in top:
            carry.append(cl)
            cum += sh
            if cum >= 0.8:
                break
        P(f"  S {S}: B − E gap by class {', '.join(f'{cl} {100 * sh:.0f} %' for sh, cl in top)}; carrying ≥ 80 %: {carry}")
        for cell in ("K0N+e", "K5N+e"):
            parts = []
            for yr, nm, _ in YEARS:
                e = lvl.get((cell, S, yr, "E"))
                if e is None:
                    continue
                lo_end = min(e[0], lvl[(cell, S, yr, "T")][0], lvl[(cell, S, yr, "Ec")][0])
                parts.append(f"{nm}: E {e[0]:+.2f} · lower end {lo_end:+.2f} · B {lvl[(cell, S, yr, 'B')][0]:+.2f} · rung E {int(e[0] // 1)} / lower {int(lo_end // 1)} / B {int(lvl[(cell, S, yr, 'B')][0] // 1)}")
            P(f"    {cell}: " + " || ".join(parts))
        # which rule is confirmed for the carrying classes (both years)
        for rule_tag in ("E on common set", "B on common set"):
            labs = [[verd.get((S, cl, yr, rule_tag), ("-",))[0] for yr, _, _ in YEARS] for cl in carry]
            P(f"    {rule_tag}: " + "; ".join(f"{cl} {l[0]} / {l[1]}" for cl, l in zip(carry, labs)))
    # stops: leg list, no CI
    P("\nStop legs (n < 30 a year: pooled over years, leg list, no CI): coin, date, A, p_E, p_B, real top / VWAP_N of the nearest group, book age")
    st = legs[legs.cls == "stop"]
    for r in st.itertuples():
        g = a[(a.sym == r.sym) & (a.sig == r.sig) & (a["size"] == r.size) & (a.ms == r.ms)]
        gtxt = f"real top {g.top.iloc[0] / PX:.6g} vwap {g.vwap.iloc[0] / PX:.6g} at dt {int(g.dt.iloc[0])}" if len(g) else "no anchored group"
        P(f"  {r.sym} {r.day} A {r.ms} S {r.size} p_E {r.p_e / PX:.6g} p_B {r.p_b / PX:.6g} age {r.age} · {gtxt}")
    # MDE
    P("\nMDE (SD and day clusters of the sample; 90 % CI half-width ≈ 1.645 SE, MDE ≈ 2.5 SE) per class × S, bps and pp a month over the 16 months:")
    for S in SIZES:
        for cl in CLS:
            aa = a[(a.cls == cl) & (a["size"] == S)]
            mk = (mE & mB)[aa.index.values]
            pl = per_leg(aa, mk, ["E_tot"]).merge(legs[KEY + ["day", "n_usd"]], on=KEY)
            if len(pl) < 10:
                continue
            nd = max(1, pl.day.nunique())
            se = float(pl.E_tot.std() / np.sqrt(nd)) if nd > 1 else float("nan")
            P(f"  {cl} S {S}: legs {len(pl)} · days {nd} · SD {pl.E_tot.std():.2f} bps · MDE {2.5 * se:.2f} bps ≈ {pp(2.5 * se, float(legs[(legs.cls == cl) & (legs['size'] == S)].n_usd.sum()), S, 16):+.2f} pp a month")
    print("\n".join(out))


if __name__ == "__main__":
    if sys.argv[1] == "--plant":
        plant(sys.argv[2:5])
    else:
        read(sys.argv[1:4])
