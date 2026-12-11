#!/usr/bin/env python3
"""TK-988 reader (prereg § Rows, F8–F13). python read.py <out dir> [--smoke]  → text report on stdout.

Row = entry (M / L / I) × exit set (P plain / W wall-tied) × θ (0.45 / 1) × scope (gap-clean primary / full) × pricing (a primary / b beside).
Format (owner): «из 100: цель / стоп / мелкий минус / мелкий плюс» as n and $ (position 2 500 $, $ = net bps · 0.25). A row is a lead only if net mean > 0 on a AND b, gap-clean AND full.
"""
import glob
import os
import pickle
import sys

import numpy as np
import pandas as pd

POS = 2500.0
MARGIN = 500.0
CAP = 3_600_000


def load(out):
    rec, trig = [], []
    for f in sorted(glob.glob(f"{out}/run/*/*.pkl")):
        r = pickle.load(open(f, "rb"))
        if "recs" in r:
            rec += r["recs"]
    for f in sorted(glob.glob(f"{out}/trig/*/*.pkl")):
        r = pickle.load(open(f, "rb"))
        if "jobs" in r:
            trig.append(r)
    R = pd.DataFrame(rec)
    R["month"] = R.day.str[:7]
    return R, trig


def one_at_a_time(T, st):
    """a moment inside the previous taken trade of the same coin is skipped; returns (kept, n skipped)."""
    keep, last = [], {}
    for i, r in zip(T.index, T.itertuples()):
        tx = getattr(r, f"tx{st}")
        end = tx if tx is not None and not (isinstance(tx, float) and np.isnan(tx)) else r.t_fill + CAP
        if r.t_g >= last.get(r.sym, -1):
            keep.append(i)
            last[r.sym] = end
    return T.loc[keep], len(T) - len(keep)


FL = {"T10": {1.0: "th1", 0.45: "th0"}, "T1": {1.0: "s1", 0.45: "s0"}}     # T = 10 s as filed; T = 1 s family (Amendment 2, only with --t1)


def trades_of(R, kind, th, st, tag, clean, base=0, fam="T10"):
    S = R[(R.kind == kind) & (R.tag == tag) & (R.base == base) & R[FL[fam][th]]]
    if clean:
        S = S[S.clean]
    placed = len(S)
    T = S[(S.status == "ok") & S[f"net{st}"].notna()].sort_values("t_fill")
    T, skipped = one_at_a_time(T, st)
    return T, placed, skipped


def runs(x):
    best = cur = 0
    for v in x:
        cur = cur + 1 if v else 0
        best = max(best, cur)
    return best


def stats(T, st):
    n = len(T)
    if not n:
        return None
    net = T[f"net{st}"].to_numpy()
    k = T[f"k{st}"].to_numpy()
    usd = net * POS / 1e4
    tgt, stp, cen = k == 6, k == 4, k == 7      # kind 7 = censored at a hole / the end of the store day (Amendment 2, 7b)
    smin, spl = (~tgt) & (~stp) & (~cen) & (net < 0), (~tgt) & (~stp) & (~cen) & (net >= 0)
    floor = T[f"nets{st}"].to_numpy()
    mean_unc = float(net[~cen].mean()) if (~cen).any() else np.nan
    cen_share = float(cen.mean())
    day = (T.t_fill // 86_400_000).to_numpy()
    d = pd.Series(usd).groupby(day).sum()
    cum = np.cumsum(d.to_numpy())
    peak = np.maximum.accumulate(np.r_[0.0, cum])[1:]
    dd = float((peak - cum).max()) if len(cum) else 0.0
    hi = np.flatnonzero(cum >= peak - 1e-12)
    dd_idx = d.index.to_numpy()
    gaps = np.diff(np.r_[dd_idx[0], dd_idx[hi], dd_idx[-1]])
    wins, loss = usd[usd > 0], usd[usd < 0]
    c = T.sym.to_numpy()
    return dict(n=n, tgt=int(tgt.sum()), tgt_usd=usd[tgt].sum(), stp=int(stp.sum()), stp_usd=usd[stp].sum(), smin=int(smin.sum()), smin_usd=usd[smin].sum(),
                spl=int(spl.sum()), spl_usd=usd[spl].sum(), mean=float(net.mean()), sd=float(net.std(ddof=1)) if n > 1 else np.nan,
                mad=float(1.4826 * np.median(np.abs(net - np.median(net)))), win=float((usd > 0).mean()), rr=float(wins.mean() / -loss.mean()) if len(wins) and len(loss) else np.nan,
                stp_row=runs(stp), min_row=runs(usd < 0), sharpe=float(d.mean() / d.std(ddof=1) * np.sqrt(365)) if len(d) > 2 and d.std(ddof=1) > 0 else np.nan,
                rehigh=int(max(gaps)), dd=dd, dd_pct=dd / MARGIN * 100, sum=float(usd.sum()), coins=len(set(c)), clusters=len(set(zip(c, (T.t_g // 900_000).to_numpy()))),
                cap_share=float((k == 5).mean()), x1=int((k == 1).sum()), x2=int((k == 2).sum()), x3=int((k == 3).sum()),
                n_cens=int(cen.sum()), cens_share=cen_share, mean_unc=mean_unc, n_unc=int((~cen).sum()), mean_floor=float(np.nanmean(floor)),
                readable=bool(cen_share <= 0.30))


def boot(T, st, B=2000, seed=5):
    """day-block (coin-day) bootstrap interval of the mean net bps."""
    if len(T) < 5:
        return (np.nan, np.nan)
    g = T.groupby(["sym", "day"])[f"net{st}"].agg(["sum", "count"])
    s, c = g["sum"].to_numpy(), g["count"].to_numpy()
    rng = np.random.default_rng(seed)
    m = [s[i].sum() / c[i].sum() for i in (rng.integers(0, len(s), len(s)) for _ in range(B))]
    return tuple(np.percentile(m, [2.5, 97.5]))


def fmt(s):
    return (f"n {s['n']:4d} | цель {s['tgt']:3d} {s['tgt_usd']:+8.0f}$ | стоп {s['stp']:3d} {s['stp_usd']:+8.0f}$ | мал.− {s['smin']:3d} {s['smin_usd']:+7.0f}$ | мал.+ {s['spl']:3d} {s['spl_usd']:+7.0f}$ | "
            f"mean {s['mean']:+6.1f} bps | win {s['win']:.2f} R:R {s['rr']:.2f} | стопов подряд {s['stp_row']} минусов подряд {s['min_row']} | Sharpe {s['sharpe']:.1f} | "
            f"перехай {s['rehigh']} д | DD {s['dd']:.0f}$ ({s['dd_pct']:.0f}%) | cap {s['cap_share']:.2f} x1/2/3 {s['x1']}/{s['x2']}/{s['x3']}")


def money3(s):
    """Amendment 2: every money row three ways — censored at the mark (main) / uncensored only / censored at the stop (floor); above 30 of 100 censored the money is not readable."""
    tag = "" if s["readable"] else "  ** MONEY NOT READABLE (censored > 30 %): fill rate and counts only **"
    return (f"money 3 ways (mean net bps): mark {s['mean']:+.1f} | uncensored only {s['mean_unc']:+.1f} (n {s['n_unc']}) | censored at the stop {s['mean_floor']:+.1f}; "
            f"censored {s['n_cens']} ({s['cens_share']:.2f}){tag}")


def cell_base(R, kind, th, clean, tag, fam="T10"):
    B, _, _ = trades_of(R, "M" if kind == "I" else kind, th, "P", tag, clean, base=1, fam=fam)
    return B


def wall_minus_base(Tw, st, B):
    """Σ over coin × band cells of w · (wall mean − base mean) / Σ w (cells without base trades dropped)."""
    if not len(Tw) or not len(B):
        return np.nan, 0, 0
    wm = Tw.groupby(["sym", "band"])[f"net{st}"].agg(["mean", "count"])
    bm = B.groupby(["sym", "band"])["netP"].mean()
    j = wm.join(bm.rename("b"), how="inner")
    dropped = len(wm) - len(j)
    if not len(j):
        return np.nan, 0, dropped
    return float((j["count"] * (j["mean"] - j["b"])).sum() / j["count"].sum()), int(j["count"].sum()), dropped


def main():
    out = sys.argv[1]
    R, trig = load(out)
    jobs_w = {}
    print(f"records {len(R)}; trig coin-days {len(trig)}")
    rows = []
    fams = ["T10"] + (["T1"] if "--t1" in sys.argv else [])
    print(f"families run: {fams} (rows {12 * len(fams)}; best of {12 * len(fams)} flagged)")
    for fam in fams:
        for kind in ("M", "L", "I"):
            for st in ("W", "P"):
                for th in (1.0, 0.45):
                    for clean in (True, False):
                        Ta, pa, sk = trades_of(R, kind, th, st, "a", clean, fam=fam)
                        Tb, pb, _ = trades_of(R, kind, th, st, "b", clean, fam=fam)
                        sa, sb = stats(Ta, st), stats(Tb, st)
                        B = cell_base(R, kind, th, clean, "a", fam)
                        wb = wall_minus_base(Ta, st, B)
                        rows.append((kind, st, th, clean, pa, sk, sa, sb, Ta, wb, B, fam))
    # F13 first line
    print("\n(A) не решает. Все числа — «найдено на этих данных»; 58 касаний / строки ниже — след для (B), не вердикт.")
    for kind in ("M", "L", "I"):
        for th in (1.0, 0.45):
            r = [x for x in rows if x[0] == kind and x[1] == "P" and x[2] == th and x[3] and x[11] == "T10"]
            if r and r[0][6]:
                s = r[0][6]
                fill = s["n"] / max(r[0][4], 1)
                sd = s["sd"]
                need = (2.8 * sd / 15) ** 2 / max(fill, 1e-9)
                print(f"  {kind} θ={th}: placed {r[0][4]} filled {s['n']} ({fill:.2f}) clusters {s['clusters']} coins {s['coins']} sd {sd:.0f} bps (robust {s['mad']:.0f}) "
                      f"→ (B): ≈ {need:.0f} clusters of 960 in the vendor history; +10 / +20 bps edge = {POS * 10 / 1e4:.2f} / {POS * 20 / 1e4:.2f} $ a trade")
    print("\n=== rows (scope: gap-clean primary / full beside; pricing a primary, b beside) ===")
    for kind, st, th, clean, pa, sk, sa, sb, Ta, wb, B, fam in rows:
        tag = f"{fam} {kind} {st} θ={th} {'gap-clean' if clean else 'full     '}"
        if not sa:
            print(f"{tag}: placed {pa}, no trades")
            continue
        lo, hi = boot(Ta, st)
        print(f"{tag}: placed {pa} filled {sa['n']} skipped(1-at-a-time) {sk}\n   a: {fmt(sa)}\n   {money3(sa)}\n   95% CI mean [{lo:+.1f}, {hi:+.1f}] bps (coin-day blocks); wall−base {wb[0]:+.1f} bps (w {wb[1]}, cells dropped {wb[2]})")
        if sb:
            print(f"   b: mean {sb['mean']:+.1f} bps n {sb['n']}")
        top = Ta.groupby("sym")[f"net{st}"].sum().nlargest(3).index
        print(f"   top-3 coins out mean {Ta[~Ta.sym.isin(top)][f'net{st}'].mean():+.1f} bps")
    print("\n=== lead check (net mean > 0 on a AND b, gap-clean AND full) ===")
    by = {}
    for kind, st, th, clean, pa, sk, sa, sb, Ta, wb, B, fam in rows:
        by.setdefault((fam, kind, st, th), []).append((sa["mean"] if sa else np.nan, sb["mean"] if sb else np.nan))
    for k, v in by.items():
        ok = all(a > 0 and b > 0 for a, b in v if not (np.isnan(a) or np.isnan(b))) and not any(np.isnan(a) for a, b in v)
        print(f"  {k}: {'LEAD' if ok else 'no'}  (clean a,b / full a,b: {[(round(a, 1), round(b, 1)) for a, b in v]})")
    print("\n=== statuses of the placed entries (gap-clean, θ=1, pricing a / b) ===")
    S = R[(R.base == 0) & R.th1 & R.clean]
    print(S.groupby(["kind", "tag", "status"]).size().to_string())
    L = S[(S.kind == "L") & (S.tag == "a") & (S.status == "unfilled")]
    print(f"L unfilled: {len(L)}; ran to L within 60 min: {int(L.ran.sum())}; partial: {int(L.partial.sum())}")
    I = S[(S.kind == "I") & (S.tag == "b") & (S.status == "ok")]
    print(f"I fills priced on the b row: wall stands {int(I.wall_stands_b.sum())} / pulled-eaten {int((~I.wall_stands_b).sum())}")
    if "--t1" in sys.argv:
        print("\n=== T = 1 s family, descriptive sub-row: wall age at the trigger < 3 s / 3–10 s / ≥ 10 s (M P θ=1 gap-clean, a) ===")
        Tw, _, _ = trades_of(R, "M", 1.0, "P", "a", True, fam="T1")
        if len(Tw):
            b = pd.cut(Tw.wage / 1000, [-1, 3, 10, 1e9], labels=["<3 s", "3–10 s", "≥10 s"], right=False)
            print(Tw.groupby(b, observed=True).netP.agg(["size", "mean"]).round(1).to_string())
    print("\n=== by month (M P θ=1 gap-clean, a): n, mean bps, $ ===")
    Tm, _, _ = trades_of(R, "M", 1.0, "P", "a", True)
    if len(Tm):
        g = Tm.groupby("month").agg(n=("netP", "size"), mean=("netP", "mean"))
        g["usd"] = Tm.groupby("month").netP.sum() * POS / 1e4
        print(g.round(1).to_string())


if __name__ == "__main__":
    main()
