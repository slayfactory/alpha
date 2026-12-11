#!/usr/bin/env python3
"""TK-988 reader (prereg § Rows, F8–F13). python read.py <out dir> [--smoke]  → text report on stdout.

Row = entry (M / L / I) × exit set (P plain / W wall-tied) × θ (0.45 / 1) × scope (gap-clean primary / full) × pricing (a primary / b beside).
Format (owner): «из 100: цель / стоп / мелкий минус / мелкий плюс» as n and $ (position 2 500 $, $ = net bps · 0.25). A row is a lead only if net mean > 0 on a AND b, gap-clean AND full.
"""
import glob
import json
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
            r["sym"], r["day"] = f.split("/")[-2], os.path.basename(f)[:10]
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
    return dict(n=n, tgt=int(tgt.sum()), tgt_usd=usd[tgt].sum(), stp=int(stp.sum()), stp_usd=usd[stp].sum(), smin=int(smin.sum()), smin_usd=usd[smin].sum(), cen_usd=usd[cen].sum(),
                spl=int(spl.sum()), spl_usd=usd[spl].sum(), mean=float(net.mean()), sd=float(net.std(ddof=1)) if n > 1 else np.nan,
                mad=float(1.4826 * np.median(np.abs(net - np.median(net)))), win=float((usd > 0).mean()), rr=float(wins.mean() / -loss.mean()) if len(wins) and len(loss) else np.nan,
                stp_row=runs(stp), min_row=runs(usd < 0), sharpe=float(d.mean() / d.std(ddof=1) * np.sqrt(365)) if len(d) > 2 and d.std(ddof=1) > 0 else np.nan,
                rehigh=int(max(gaps)), dd=dd, dd_pct=dd / MARGIN * 100, sum=float(usd.sum()), coins=len(set(c)), clusters=len(set(zip(c, (T.t_g // 900_000).to_numpy()))),
                cap_share=float((k == 5).mean()), x1=int((k == 1).sum()), x2=int((k == 2).sum()), x3=int((k == 3).sum()),
                n_cens=int(cen.sum()), cens_share=cen_share, mean_unc=mean_unc, n_unc=int((~cen).sum()), mean_floor=float(np.nanmean(floor)),
                readable=bool(cen_share <= 0.30), **lens(T, st, k))


def lens(T, st, k):
    """trade length in s (fill → exit mark; for a censored trade → the censoring mark): median all / uncensored / censored / target / stop."""
    tx = T[f"tx{st}"].to_numpy(dtype=float)
    ln = (tx - T.t_fill.to_numpy(dtype=float)) / 1000.0
    f = lambda m: float(np.nanmedian(ln[m])) if m.any() and np.isfinite(ln[m]).any() else np.nan      # noqa: E731
    return dict(len_all=f(np.ones(len(k), bool)), len_unc=f(k != 7), len_cen=f(k == 7), len_tgt=f(k == 6), len_stp=f(k == 4))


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


SMOKE = {("1000000MOGUSDT", "2025-11-01"), ("AIOUSDT", "2026-11-05"), ("BEATUSDT", "2026-07-01")}   # written 10.12 23:31 before Amendment 2, money was displayed → SEEN (critic bound)
MONTHS15 = 15                      # 2025-09 … 2026-11
TRIG_KEYS = ("sym", "day")
THETA = "/data/tk977/out/theta.json"
WALLS = "/data/tk956/walls"
SDIR = "/data/tk977/out/s"
ROW0 = ["/data/tk988/g_te10000.log", "/data/tk988/g_te1000.log"]
UNIVERSE = "/data/tk988/universe.json"      # active coin-days of the 100 coins in the test months (universe.py); the run is a random sample of it
STORE = "/box/alpha/tk956/store"
SC = dict(univ=None, sample=None, scale=1.0)
JOBS = "/data/tk956/jobs3000.csv"           # the TK-956 draw (3 000 coin-days; 2 826 in the 15 test months)
COINS = "/data/tk956/coins.csv"             # the 100 coins (stratum, median_qv_usd, active_days over 2025-08-01 … 2026-11-24)
COINS_ALL = "/data/tk956/coins.csv.all"     # all eligible coins (598 rows; the critic counts ≈ 584 eligible)
ALLCOINS = 5.84                             # critic R1b: 584 eligible coins / 100 sampled (strata = population quartiles of the median quote volume, 25 coins each)
DAYS = "/data/tk956/walls/days.jsonl"       # per coin-day: seconds of the day checked for walls, approached walls (critic review 8, E4)
EXTRACT_S = (53, 166, 248)                  # TK-956 measured: full coin-day 53 s (1 worker, 73 MB raw); ext2 166 s at 100 % CPU, 248 s later (kb/task/TK-956.md)
RAW_MB = (59, 73)                           # raw MB a coin-day (setstore ≈ 59; full coin-day 73)
POS15 = 1500.0                              # V-238: position 1 500 $ (margin 500 $ × leverage 3)
KNAMES = {1: "x1 cancel", 2: "x2 refill", 3: "x3 fall back", 4: "stop", 5: "cap 60 min", 6: "target", 7: "hole (censored)"}


def drop_smoke(R, trig):
    m = [(a, b) in SMOKE for a, b in zip(R.sym, R.day)]
    return R[~np.array(m, bool)].reset_index(drop=True), [t for t in trig if (t.get("sym"), t.get("day")) not in SMOKE]


def exits_line(T, st):
    k = T[f"k{st}"].to_numpy()
    cnt = {n: int((k == c).sum()) for c, n in KNAMES.items()}
    top = max(cnt, key=cnt.get)
    clock = " → CLOCK TRADE (cap is the most frequent exit)" if top == "cap 60 min" and len(k) else ""
    zl = int(T.zl_cut.sum()) if "zl_cut" in T else 0
    return "exits: " + ", ".join(f"{n} {v}" for n, v in cnt.items() if v) + clock + f"; ZL fell < 0.5·S0 with no x1: {zl}"


def boot_sd(T, st, B=1000, seed=7):
    """coin-day block bootstrap of the sd of net bps; returns (lo, hi)."""
    if len(T) < 5:
        return (np.nan, np.nan)
    g = [x[f"net{st}"].to_numpy() for _, x in T.groupby(["sym", "day"])]
    rng = np.random.default_rng(seed)
    v = [np.concatenate([g[i] for i in rng.integers(0, len(g), len(g))]).std(ddof=1) for _ in range(B)]
    return tuple(np.percentile(v, [2.5, 97.5]))


def bucket(T, st, key, B=None):
    """per month / year: n, mean, target / stop / small minus / small plus as n and $, base mean beside."""
    net = T[f"net{st}"].to_numpy()
    k = T[f"k{st}"].to_numpy()
    usd = net * POS / 1e4
    F = pd.DataFrame(dict(key=T[key].to_numpy(), net=net, usd=usd, tgt=k == 6, stp=k == 4, smin=(k != 6) & (k != 4) & (k != 7) & (net < 0), spl=(k != 6) & (k != 4) & (k != 7) & (net >= 0), cen=k == 7))
    g = F.groupby("key")
    out = pd.DataFrame(dict(n=g.size(), mean=g.net.mean(),
                            tgt_n=g.tgt.sum(), tgt_usd=F[F.tgt].groupby("key").usd.sum(), stp_n=g.stp.sum(), stp_usd=F[F.stp].groupby("key").usd.sum(),
                            smin_n=g.smin.sum(), smin_usd=F[F.smin].groupby("key").usd.sum(), spl_n=g.spl.sum(), spl_usd=F[F.spl].groupby("key").usd.sum(),
                            cen_n=g.cen.sum(), cen_usd=F[F.cen].groupby("key").usd.sum())).fillna(0)
    if B is not None and len(B):
        b = B.assign(key=B[key]).groupby("key").netP.agg(["size", "mean"]).rename(columns={"size": "base_n", "mean": "base_mean"})
        out = out.join(b)
    return out.round(1)


def rows_of(R, fam="T10"):
    rows = []
    for kind in ("M", "L", "I"):
        for st in ("W", "P"):
            for th in (1.0, 0.45):
                for clean in (True, False):
                    Ta, pa, sk = trades_of(R, kind, th, st, "a", clean, fam=fam)
                    Tb, pb, _ = trades_of(R, kind, th, st, "b", clean, fam=fam)
                    sa, sb = stats(Ta, st), stats(Tb, st)
                    B = cell_base(R, kind, th, clean, "a", fam)
                    rows.append(dict(kind=kind, st=st, th=th, clean=clean, placed=pa, skipped=sk, sa=sa, sb=sb, Ta=Ta, Tb=Tb, wb=wall_minus_base(Ta, st, B), B=B, fam=fam))
    return rows


def label(r):
    return f"{r['fam']} {r['kind']} {r['st']} θ={r['th']} {'gap-clean' if r['clean'] else 'full     '}"


def fill_rate(r):
    return (r["sa"]["n"] + r["skipped"]) / max(r["placed"], 1) if r["sa"] else 0.0


def trig_counts(trig, th=1.0, T=10_000):
    """first triggers of the owner entry (kind ml, any stream): all / kept by (7a) not dirty / gap-clean, by month."""
    M = pd.DataFrame([m for t in trig for m in t["moments"]])
    if not len(M):
        return None
    x = M[(M.kind == "ml") & (M.w == "any") & (M["T"] == T) & (M.th == th)]
    kept = x[x["cov"] & ~x.dirty]
    return x, kept, kept[kept.clean]


def first_line(rows, trig, title):
    print(f"\n{title}\n(A) не решает. Everything below is «найдено на этих данных» (the cell and the rule were set on the same 100 coins / 2 436 coin-days); a lead for (B), no verdict.")
    c = trig_counts(trig)
    if c:
        x, kept, gc = c
        cl = lambda d: len(set(zip(d.sym, d.t // 900_000)))      # noqa: E731
        print(f"  n: θ = 1 % first triggers of the owner entry {len(x)} (dropped by (7a) {int((~x['cov']).sum())}, dirty {int(x.dirty.sum())}) → kept {len(kept)}, gap-clean {len(gc)}; "
              f"clusters (15 min) kept {cl(kept)} / gap-clean {cl(gc)}; coins {kept.sym.nunique()} / {gc.sym.nunique()}; coin-days {len(set(zip(kept.sym, kept.day)))} / {len(set(zip(gc.sym, gc.day)))}")
        print(f"  THE SAMPLE: {SC['drawn']} coin-days drawn in the 15 test months = {SC['replayed']} replayed + {SC['zeros']} true zero (checked ≥ 90 % of the day, no approached wall) + {SC['unobs']} not observed (left out); counted {SC['sample']} of {SC['univ']} active coin-days of the 100 coins ({SC['sample'] / SC['univ'] * 100:.1f} %; TK-956 random sample): in the universe ≈ {cl(kept) * SC['scale']:.0f} kept clusters in 15 months "
              f"= {cl(kept) * SC['scale'] / MONTHS15:.0f} a month (gap-clean {cl(gc) * SC['scale']:.0f} = {cl(gc) * SC['scale'] / MONTHS15:.0f} a month; scale {SC['scale']:.2f}, simple ratio; critic R1)")
    for kind in ("M", "L", "I"):
        for th in (1.0, 0.45):
            r = [x for x in rows if x["kind"] == kind and x["st"] == "P" and x["th"] == th and x["clean"]]
            if not r or not r[0]["sa"]:
                print(f"  {kind} θ={th}: no trades")
                continue
            r = r[0]
            s = r["sa"]
            lo, hi = boot_sd(r["Ta"], "P")
            fill = fill_rate(r)
            need = (2.8 * s["sd"] / 15) ** 2 / max(fill, 1e-9)
            sel = "  [θ=0.45: selected by data quality]" if th == 0.45 else ""
            print(f"  {kind} θ={th}: placed {r['placed']} filled {s['n'] + r['skipped']} (fill {fill:.2f}; taken {s['n']}, skipped one-at-a-time {r['skipped']}); clusters {s['clusters']} coins {s['coins']}; "
                  f"sd a trade {s['sd']:.0f} bps [{lo:.0f}, {hi:.0f}] (robust {s['mad']:.0f}); size of (B) ≈ {need:.0f} clusters for ±15 bps at 2.8·sd, i.e. (2.8·sd/15)² / fill; "
                  f"+10 / +20 bps = {POS * 10 / 1e4:.2f} / {POS * 20 / 1e4:.2f} $ a trade{sel}")
    print("  Read line 2 (bound, critic review 4): the lead had 1 of 431 events with a trigger (370 walls younger than 10 s); the old first-touch number is void.")


def best_line(rows):
    P = [r for r in rows if r["clean"] and r["sa"]]
    if not P:
        return
    for nm, pool in (("readable (censored ≤ 30 %)", [r for r in P if r["sa"]["readable"]]), ("nominal, any censored share", P)):
        if not pool:
            print(f"  BEST {nm}: none")
            continue
        pool = sorted(pool, key=lambda r: -r["sa"]["mean"])
        b = pool[0]
        s = b["sa"]
        lo, hi = boot(b["Ta"], b["st"])
        print(f"  BEST {nm} of {len(rows) // 2} rows (gap-clean, pricing a), «найдено на этих данных, best of 12»: {label(b)} n {s['n']} mean {s['mean']:+.1f} bps CI [{lo:+.1f}, {hi:+.1f}], "
              f"b-pricing {b['sb']['mean'] if b['sb'] else float('nan'):+.1f}; uncensored only {s['mean_unc']:+.1f}; censored at the stop {s['mean_floor']:+.1f}; censored {s['cens_share']:.2f}"
              f"{'' if s['readable'] else ' — MONEY NOT READABLE (> 30 %)'}")


def row_block(r):
    sa, sb = r["sa"], r["sb"]
    print(f"\n{label(r)}: placed {r['placed']} filled {sa['n'] + r['skipped']} (fill {fill_rate(r):.2f}) taken {sa['n']} (one-at-a-time skipped {r['skipped']}); clusters {sa['clusters']} coins {sa['coins']}"
          + ("  [selected by data quality]" if r["th"] == 0.45 else ""))
    print(f"   цель       {sa['tgt']:4d}  {sa['tgt_usd']:+9.0f} $\n   стоп       {sa['stp']:4d}  {sa['stp_usd']:+9.0f} $\n   мелкий −   {sa['smin']:4d}  {sa['smin_usd']:+9.0f} $\n   мелкий +   {sa['spl']:4d}  {sa['spl_usd']:+9.0f} $\n   дыра / конец дня (censored, закрыто по рынку) {sa['n_cens']:4d}  {sa['cen_usd']:+9.0f} $   [сумма строк = n {sa['n']}]")
    lo, hi = boot(r["Ta"], r["st"])
    print(f"   mean {sa['mean']:+.1f} bps CI [{lo:+.1f}, {hi:+.1f}] | win {sa['win']:.2f} R:R {sa['rr']:.2f} | Sharpe {sa['sharpe']:.1f} | стопов подряд {sa['stp_row']} минусов подряд {sa['min_row']} | "
          f"перехай {sa['rehigh']} д | DD {sa['dd']:.0f} $ ({sa['dd_pct']:.0f} % of 500 $) | wall − base {r['wb'][0]:+.1f} bps (w {r['wb'][1]}, cells dropped {r['wb'][2]})")
    print(f"   {money3(sa)}\n   {exits_line(r['Ta'], r['st'])}")
    B = r["B"]
    bc = f"{float((B.kP == 7).mean()):.2f} (n {len(B)})" if len(B) else "n/a"
    print(f"   trade length, median s: all {sa['len_all']:.0f} | uncensored {sa['len_unc']:.0f} | censored (to the hole) {sa['len_cen']:.0f} | target {sa['len_tgt']:.0f} | stop {sa['len_stp']:.0f}; censored share of the BASE trades (no wall) {bc}")
    if sb:
        print(f"   b-pricing (first book row at / after the arrival): mean {sb['mean']:+.1f} bps n {sb['n']}")
    col = f"net{r['st']}"
    Ta = r["Ta"]
    top = Ta.groupby("sym")[col].sum().nlargest(3).index
    dtop = Ta.groupby("day")[col].sum().nlargest(3).index
    print(f"   top-3 coins out: mean {Ta[~Ta.sym.isin(top)][col].mean():+.1f} bps; top-3 days out: mean {Ta[~Ta.day.isin(dtop)][col].mean():+.1f} bps")


def f9(rows, trig, own):
    print("\n=== F9 money scale (counts; the edge is an assumption, +10 / +20 bps net, 2 500 $ a position) ===")
    for th in (1.0, 0.45):
        c = trig_counts(trig, th)
        if not c:
            continue
        for nm, d in (("kept (full)", c[1]), ("gap-clean", c[2])):
            ncl = len(set(zip(d.sym, d.t // 900_000)))          # one position per coin at a time: the $ rests on 15-min clusters
            m = ncl * SC["scale"] / MONTHS15                      # the universe, not the sample (R1)
            print(f"  θ={th} first triggers {nm}: sample {len(d)} triggers, {ncl} clusters → universe ≈ {ncl * SC['scale']:.0f} clusters in {MONTHS15} months = {m:.1f} a month → on clusters +10 bps {m * POS * 10 / 1e4:.1f} $ a month ({m * POS * 10 / 1e4 / MARGIN * 100:.1f} % of 500 $ margin, {m * POS * 10 / 1e4 / POS * 100:.1f} % of 2 500 $), "
                  f"+20 bps {m * POS * 20 / 1e4:.1f} $ ({m * POS * 20 / 1e4 / MARGIN * 100:.1f} % / {m * POS * 20 / 1e4 / POS * 100:.1f} %)")
    if own is None:
        print("  own units: NOT COMPUTED (own.py pass missing) — deviation")
        return
    print("  own units (episodes approached in the zone x_w ∈ [−100, +5], level age ≥ 5, not dirty, at first_zone; an UPPER BOUND of triggers — the price also has to come within D under the wall):")
    z = own[own.valid & (own.age >= 5) & (own.xw >= -100) & (own.xw <= 5) & ~own.dirty]
    for th in (1.0, 0.45):
        for nm, cond in (("P ≥ 12 500 $ ($ rule)", z.P >= 12500), ("P ≥ 2 500 $, k ≥ 5", (z.P >= 2500) & (z.k >= 5)), ("P ≥ 2 500 $, k ≥ 10", (z.P >= 2500) & (z.k >= 10)), ("P ≥ 2 500 $, k ≥ 20", (z.P >= 2500) & (z.k >= 20))):
            for sc, zz in (("full", z[cond & (z.natr >= th)]), ("gap-clean", z[cond & (z.natr >= th) & z.clean])):
                ncl = len(set(zip(zz.sym, zz.fz // 900_000)))      # 15-min clusters per coin: one position per coin at a time, so the $ rests on clusters, not episodes
                m = ncl * SC["scale"] / MONTHS15
                print(f"   NATR ≥ {th}: {nm:24s} {sc:9s} episodes {len(zz):6d}, clusters {ncl:6d} (universe ≈ {m:6.1f} a month), coins {zz.sym.nunique():3d}, coin-days {len(set(zip(zz.sym, zz.day))):4d}; on clusters at +10 bps {m * POS * 10 / 1e4:7.1f} $ a month ({m * POS * 10 / 1e4 / MARGIN * 100:.0f} % of 500 $), +20 bps {m * POS * 20 / 1e4:7.1f} $ ({m * POS * 20 / 1e4 / MARGIN * 100:.0f} %)")
    c = trig_counts(trig, 1.0)
    zr = z[(z.P >= 12500) & (z.natr >= 1.0)]
    if c and len(zr):
        kc, zc = len(set(zip(c[1].sym, c[1].t // 900_000))), len(set(zip(zr.sym, zr.fz // 900_000)))
        print(f"  measured ratio kept first-trigger clusters / zone clusters for the $ rule at θ = 1: {kc} / {zc} = {kc / zc:.3f} (model, on the assumption the same share holds for own units — not a result)")


def f8(rows, trig, secs):
    print("\n=== F8 (gap-clean base G, on the replayed coin-days only; the same base on the counted coin-days and the K base are in R2b below) size of (B): clusters, coin-days, GB, hours (universe = 100 coins, test months; the vendor-history comparison of the first filing is void) ===")
    for kind in ("M", "L", "I"):
        r = [x for x in rows if x["kind"] == kind and x["st"] == "P" and x["th"] == 1.0 and x["clean"] and x["sa"]]
        if not r:
            continue
        r = r[0]
        sa = r["sa"]
        need_f = (2.8 * sa["sd"] / 15) ** 2                      # filled trades (one per cluster) for a ±15 bps interval at 2.8·sd
        fill = fill_rate(r)
        per_cd = sa["clusters"] / SC["sample"]                    # taken (filled) clusters per sample coin-day
        have = per_cd * SC["univ"]
        cd = need_f / per_cd
        gb = cd * SC.get("mb", np.nan) / 1000
        core_h = cd * secs / 3600
        print(f"  {kind}: need ≈ {need_f:.0f} filled clusters = {need_f / max(fill, 1e-9):.0f} placed (sd {sa['sd']:.0f} bps, fill {fill:.2f}); the universe holds ≈ {have:.0f} taken gap-clean clusters → need {need_f / have * 100:.0f} % of them = ≈ {cd:,.0f} coin-days "
              f"of {SC['univ']:,} (≈ {max(cd - SC['sample'], 0):,.0f} not yet in the TK-956 store); stored `.t956` {SC.get('mb', np.nan):.1f} MB a coin-day (mean of {SC.get('nmb', 0)} sample files) → ≈ {gb:,.0f} GB; "
              f"replay {secs:.1f} core-s a coin-day (trig + run, measured) → ≈ {core_h:,.0f} core-h = {core_h / 2:,.0f} h on 2 cores (download / extraction of the new days not measured here)")


def denominator(trig):
    """Critic review 8 E4: the TK-956 draw in the 15 test months (jobs3000.csv) = replayed + true zeros + not observed.
    true zero = no replayed record, `days.jsonl` row with ≥ 90 % of the day checked and no approached wall; not observed = checked < 90 % of the day (unverified) or never extracted (no row, no store)."""
    rep = set((t["sym"], t["day"]) for t in trig)
    out = dict(drawn=None, replayed=len(rep), zeros=0, unver=0, never=0, zero_days=set(), unobs_days=[])
    if not os.path.exists(JOBS):
        return out
    drawn = [tuple(x.split(",")[:2]) for x in open(JOBS).read().splitlines()[1:]]
    drawn = [k for k in drawn if "2025-09" <= k[1][:7] <= "2026-11"]
    out["drawn"] = len(drawn)
    D = {}
    if os.path.exists(DAYS):
        for l in open(DAYS):
            r = json.loads(l)
            if "sym" in r:
                D[(r["sym"], r["day"])] = r
    for k in drawn:
        if k in rep:
            continue
        r = D.get(k)
        if r is None:
            out["never"] += 1
            out["unobs_days"].append(k)
        elif r["sec_checked"] >= 0.9 * 86400 and r["approached"] == 0:
            out["zeros"] += 1
            out["zero_days"].add(k)
        else:
            out["unver"] += 1
            out["unobs_days"].append(k)
    return out


def r1b_r2b(rows, trig):
    """Critic reviews 6b / 8: R1b (the rate as measured on the counted coin-days, coin-bootstrap, concentration, monthly numbers, 1 500 $ position, active-days reconciliation, the 390 unobserved days),
    R2b + E3 (size of (B): taken per kept cluster [full scope] AND the gap-clean sizing, both on the same denominator), E1 (cost: extraction + download from TK-956 measurements, replay beside)."""
    c = trig_counts(trig, 1.0)
    if not c:
        return
    kept = c[1]
    cl = pd.Series(1, index=pd.MultiIndex.from_tuples(sorted(set(zip(kept.sym, kept.t // 900_000))))).groupby(level=0).sum()
    days = pd.Series([t["sym"] for t in trig]).value_counts()
    dn = denominator(trig)
    zc = pd.Series([k[0] for k in dn["zero_days"]], dtype=object).value_counts()
    coins = days.index
    a = np.array([cl.get(sy, 0) for sy in coins], float)
    d_rep = days.to_numpy().astype(float)
    d = d_rep + np.array([zc.get(sy, 0) for sy in coins], float)              # replayed + true zeros per coin
    rng = np.random.default_rng(11)

    def interval(dd):
        bs = np.array([(a[i].sum() / dd[i].sum() * 100) for i in (rng.integers(0, len(a), len(a)) for _ in range(10000))])
        return np.percentile(bs, [2.5, 97.5])

    r_rep, r_tz = a.sum() / d_rep.sum() * 100, a.sum() / d.sum() * 100
    lo_rep, hi_rep = interval(d_rep)
    lo, hi = interval(d)
    top3 = np.sort(a)[::-1][:3].sum() / a.sum()
    print("\n=== R1b / E4 (critic reviews 6b, 8): the rate as measured ===")
    print(f"  kept first-trigger clusters (15 min) θ = 1 %: {int(a.sum())}; top 3 coins = {top3 * 100:.0f} % ({', '.join(f'{k} {int(v)}' for k, v in cl.sort_values(ascending=False).head(3).items())}); {int((a > 0).sum())} of {len(a)} coins have any")
    if dn["drawn"]:
        st = {}
        if os.path.exists(COINS):
            for x in open(COINS).read().splitlines()[1:]:
                f = x.split(",")
                st[f[0]] = f[1]
        un = pd.Series([st.get(k[0], "?") for k in dn["unobs_days"]]).value_counts().sort_index()
        print(f"  DENOMINATOR (the TK-956 draw, 15 test months): drawn {dn['drawn']} = replayed {dn['replayed']} (≥ 1 approached episode P ≥ 2 500 $) + TRUE ZERO {dn['zeros']} (`days.jsonl`: ≥ 90 % of the day checked, no approached wall) "
              f"+ NOT OBSERVED {dn['unver'] + dn['never']} ({dn['unver']} checked < 90 % of the day, {dn['never']} never extracted: no row, no store); strata of the not observed (0 = least liquid … 3 = most liquid quartile): {dict(un)}")
        print(f"  RATE per 100 coin-days: **{r_tz:.2f}** with the true zeros ({int(a.sum())} / {int(d.sum())}), coin-bootstrap 95 % [{lo:.1f}; {hi:.1f}] (10 000 resamples of the {len(a)} coins, ratio estimator); "
              f"{r_rep:.2f} on the replayed days only [{lo_rep:.1f}; {hi_rep:.1f}]; {a.sum() / dn['drawn'] * 100:.2f} if all {dn['unver'] + dn['never']} not observed days held none. The not observed days are mostly the most liquid coins: the rate is a bound there, not a measurement.")
    else:
        r_tz, lo, hi = r_rep, lo_rep, hi_rep
        print(f"  RATE per 100 replayed coin-days: {r_rep:.2f} [{lo:.1f}; {hi:.1f}] (jobs file not found)")
    U = SC["univ"]
    allcd = None
    if os.path.exists(COINS_ALL) and os.path.exists(COINS):
        act = lambda f: sum(int(x.split(",")[-1]) for x in open(f).read().splitlines() if x.split(",")[-1].isdigit())  # noqa: E731
        allcd, own100 = act(COINS_ALL), act(COINS)
        print(f"  ACTIVE DAYS reconciled: the critic's 39 613 = Σ active_days of the 100 coins in `coins.csv` over the whole window 2025-08-01 … 2026-11-24 ({own100:,}); my {U:,} = the 15 test months 2025-09-01 … 2026-11-24 only (max a coin 450); "
              f"the difference {own100 - U:,} = active coin-days of 2025-08. All {len(open(COINS_ALL).read().splitlines())} eligible coins hold {allcd:,} active days = {allcd / own100:.2f} × the 100 coins (coin factor used: {ALLCOINS})")
    Uall = U * ALLCOINS
    print("  Monthly numbers (kept clusters a month = rate × active coin-days of the test months / 15 months; model: the same rate on the unsampled coins; strata = population quartiles so the pooled rate is the population one):")
    base = U / MONTHS15
    print(f"   100 coins: {base:,.0f} active coin-days a month → {r_tz / 100 * base:.0f} a month [{lo / 100 * base:.0f}; {hi / 100 * base:.0f}] (replayed-only rate {r_rep / 100 * base:.0f}); "
          f"all ≈ 584 eligible coins (× {ALLCOINS}): {r_tz / 100 * base * ALLCOINS:.0f} a month [{lo / 100 * base * ALLCOINS:.0f}; {hi / 100 * base * ALLCOINS:.0f}]")
    print("   $ a month at an assumed net edge (a model, not a result); % of the 500 $ margin / of a 2 500 $ deposit (V-238: percent from the margin):")
    for nm, k in (("100 coins", 1.0), ("all coins", ALLCOINS)):
        m = r_tz / 100 * base * k
        for pos in (POS, POS15):
            e = [m * pos * b_ / 1e4 for b_ in (10, 20)]
            print(f"    {nm:9s} position {pos:,.0f} $: +10 bps = {e[0]:,.0f} $ ({e[0] / MARGIN * 100:.0f} % of margin, {e[0] / 2500 * 100:.0f} % of 2 500 $); +20 bps = {e[1]:,.0f} $ ({e[1] / MARGIN * 100:.0f} % / {e[1] / 2500 * 100:.0f} %)")
    print("\n=== R2b / E3 / E1: size of (B) — two bases, same denominator ===")
    print(f"  Base K (critic R2b): taken trades per KEPT first-trigger cluster (full scope) → kept clusters needed → coin-days at {r_tz:.2f} per 100 (interval [{lo:.1f}; {hi:.1f}]; at the replayed-only {r_rep:.2f} in brackets).")
    print(f"  Base G (gap-clean binds — a lead needs gap-clean AND full): taken gap-clean clusters per counted coin-day = clusters of the gap-clean row / {int(d.sum())}; the filled trades of (B) must be gap-clean.")
    nk = int(a.sum())
    gb = SC.get("mb", np.nan) / 1000
    res = {}
    for kind in ("M", "L", "I"):
        rg = [x for x in rows if x["kind"] == kind and x["st"] == "P" and x["th"] == 1.0 and x["clean"] and x["sa"] and x["fam"] == "T10"]
        rf = [x for x in rows if x["kind"] == kind and x["st"] == "P" and x["th"] == 1.0 and not x["clean"] and x["sa"] and x["fam"] == "T10"]
        if not rg or not rf:
            continue
        sd, mg, mf = rg[0]["sa"]["sd"], rg[0]["sa"]["mean"], rf[0]["sa"]["mean"]
        tpc = rf[0]["sa"]["n"] / nk
        N = (2.8 * sd / 15) ** 2
        kc = N / tpc
        cdK = [kc / (r_ / 100) for r_ in (r_tz, hi, lo)]
        cdK_rep = kc / (r_rep / 100)
        per_g = rg[0]["sa"]["clusters"] / d.sum()
        cdG, cdG_rep = N / per_g, N / (rg[0]["sa"]["clusters"] / d_rep.sum())
        res[kind] = (cdK[0], cdG)
        print(f"  {kind}: sd {sd:.0f} bps (gap-clean P) → {N:.0f} taken trades for ±15 bps (2,8·sd/15)²")
        print(f"     K: taken per kept cluster {tpc:.2f} ({rf[0]['sa']['n']} / {nk}) → {kc:.0f} kept clusters = {cdK[0]:,.0f} coin-days [{cdK_rep:,.0f}] (interval {cdK[1]:,.0f} … {cdK[2]:,.0f})")
        print(f"     G: {rg[0]['sa']['clusters']} taken gap-clean clusters ({per_g * 100:.2f} per 100 coin-days) → {cdG:,.0f} coin-days [{cdG_rep:,.0f}]")
        for nm, cd in (("K", cdK[0]), ("G", cdG)):
            print(f"     {nm}: {cd / U * 100:.0f} % of the {U:,} active coin-days of the 100 coins, {cd / Uall * 100:.1f} % of all ≈ 584 eligible coins ({Uall:,.0f}); "
                  f"stored `.t956` {cd * gb:,.0f} GB at {SC.get('mb', np.nan):.1f} MB; raw download {cd * RAW_MB[0] / 1e6:.2f}–{cd * RAW_MB[1] / 1e6:.2f} TB ({RAW_MB[0]}–{RAW_MB[1]} MB a coin-day); "
                  f"extraction {cd * EXTRACT_S[0] / 3600:,.0f} worker-h at {EXTRACT_S[0]} s … {cd * EXTRACT_S[2] / 3600:,.0f} worker-h at {EXTRACT_S[2]} s (166 s: {cd * EXTRACT_S[1] / 3600:,.0f}); on 4 workers {cd * EXTRACT_S[0] / 3600 / 4:,.0f} … {cd * EXTRACT_S[2] / 3600 / 4:,.0f} h; "
                  f"replay beside: {cd * SC.get('secs', 6.7) / 3600:,.0f} core-h at {SC.get('secs', 6.7):.1f} core-s")
        ne = lambda m: (2.8 * sd / max(abs(m), 1e-9)) ** 2                # noqa: E731
        print(f"     the edge ±15 bps can see: only |edge| ≥ 15 bps; the point estimates gap-clean {mg:+.1f} / full {mf:+.1f} bps are inside it; to resolve {mg:+.1f}: {ne(mg):,.0f} taken ({ne(mg) / N:.1f} × the ±15 size, {ne(mg) / per_g / 1:,.0f} gap-clean-base coin-days); "
              f"to resolve {mf:+.1f} (full): {ne(mf):,.0f} taken ({ne(mf) / N:.0f} ×)")
    print("  Note: sd of the gap-clean primary row; taken = filled (unfilled L / I counted out). Follow a trade through a hole on minute bars (R4b), else the P rows are NR again at any size.")


def year_wb(rows):
    print("\n=== R3: wall − base BY YEAR, and targets per 100 resolved (target + stop; censored and other exits left out), wall against base — gap-clean θ = 1 %, pricing a ===")
    for r in rows:
        if not (r["th"] == 1.0 and r["clean"] and r["sa"] and r["fam"] == "T10"):
            continue
        st, Ta, B = r["st"], r["Ta"], r["B"]
        for y in ("2025", "2026", "all"):
            ty = Ta if y == "all" else Ta[Ta.day.str[:4] == y]
            by = B if y == "all" else B[B.day.str[:4] == y]
            if not len(ty):
                continue
            wb = wall_minus_base(ty, st, by)
            kw = ty[f"k{st}"].to_numpy()
            kb = by.kP.to_numpy() if len(by) else np.array([])
            res = lambda k: (k == 6).sum() / max(((k == 6) | (k == 4)).sum(), 1) * 100       # noqa: E731
            print(f"  {r['kind']} {st} {y:4s}: wall n {len(ty):3d} mean {ty[f'net{st}'].mean():+6.1f} bps | wall − base {wb[0]:+6.1f} bps (w {wb[1]}) | base n {len(by):4d} mean {by.netP.mean() if len(by) else float('nan'):+6.1f} | "
                  f"targets per 100 resolved: wall {res(kw):.0f} (of {int(((kw == 6) | (kw == 4)).sum())}), base {res(kb):.0f} (of {int(((kb == 6) | (kb == 4)).sum())}){' [W row: resolved = target + stop only]' if st == 'W' else ''}")


def f10(R):
    print("\n=== F10 descriptive sub-row: TK-977 walk-forward eat score s at the trigger vs the stored monthly fire threshold θ (join of existing scores, no fit, no verdict) ===")
    TH = json.load(open(THETA))
    S = R[(R.base == 0) & R.th1 & (R.tag == "a")].copy()
    cache = {}

    def score(sym, day, ep, t):
        key = (sym, day)
        if key not in cache:
            try:
                cache[key] = (np.load(f"{WALLS}/{sym}/{day}.npz")["M"], np.load(f"{SDIR}/{sym}/{day}.npz")["s"])
            except Exception:      # noqa: BLE001
                cache[key] = None
        c = cache[key]
        if c is None:
            return np.nan
        M, s = c
        m = np.flatnonzero((M[:, 0] == ep) & (M[:, 1] <= t))
        return float(s[m[np.argmax(M[m, 1])]]) if len(m) else np.nan

    S["score"] = [score(a, b, c, d) for a, b, c, d in zip(S.sym, S.day, S.ep, S.t_g)]
    S["thr"] = [TH.get(m, {}).get("th", np.nan) for m in S.month]
    S["hi"] = S.score >= S.thr
    print(f"  records {len(S)}; with a score frame at / before the trigger {int(S.score.notna().sum())}; no frame yet {int(S.score.isna().sum())}")
    for kind in ("M", "L", "I"):
        for clean in (True, False):
            for st in ("P", "W"):
                x = S[(S.kind == kind) & ((S.clean) if clean else True)]
                fl = x[(x.status == "ok") & x[f"net{st}"].notna()]
                parts = []
                for nm, c in (("s ≥ θ", fl.hi & fl.score.notna()), ("s < θ", ~fl.hi & fl.score.notna()), ("no frame", fl.score.isna())):
                    y = fl[c]
                    pl = x[(x.score >= x.thr) if nm == "s ≥ θ" else ((x.score < x.thr) if nm == "s < θ" else x.score.isna())]
                    parts.append(f"{nm}: placed {len(pl)} filled {len(y)} mean {y[f'net{st}'].mean() if len(y) else float('nan'):+.1f} bps")
                print(f"  {kind} {st} {'gap-clean' if clean else 'full     '}: " + " | ".join(parts))


def f12_L(R):
    print("\n=== F12: L against M on the same moments (θ = 1, gap-clean, pricing a, plain exits P) ===")
    Lr = R[(R.kind == "L") & (R.tag == "a") & (R.base == 0) & R.th1 & R.clean]
    Mr = R[(R.kind == "M") & (R.tag == "a") & (R.base == 0) & R.th1 & R.clean]
    j = Lr.merge(Mr, on=["sym", "day", "ep"], suffixes=("_L", "_M"))
    f = j[(j.status_L == "ok") & j.netP_L.notna()]
    u = j[j.status_L != "ok"]
    um = u[(u.status_M == "ok") & u.netP_M.notna()]
    print(f"  L placed {len(Lr)}: filled {len(f)}, unfilled {int((Lr.status != 'ok').sum())} (statuses {dict(Lr.status.value_counts())})")
    if len(f):
        print(f"  on L-filled moments: L mean {f.netP_L.mean():+.1f} bps, M mean {f.netP_M.mean():+.1f} bps (n {int(f.netP_M.notna().sum())})")
    if len(u):
        ran = int((Lr[(Lr.status != "ok")].ran == True).sum())  # noqa: E712
        print(f"  unfilled {len(u)}: ran to L within 60 min (minute bars) {ran}; M taken on them {len(um)}: target {int((um.kP_M == 6).sum())}, stop {int((um.kP_M == 4).sum())}, mean {um.netP_M.mean() if len(um) else float('nan'):+.1f} bps")


def lead_check(rows, label_):
    print(f"\n=== lead check ({label_}): net mean > 0 on a AND b, gap-clean AND full; money must be readable (censored ≤ 30 %) in every cell ===")
    by = {}
    for r in rows:
        by.setdefault((r["fam"], r["kind"], r["st"], r["th"]), []).append((r["sa"]["mean"] if r["sa"] else np.nan, r["sb"]["mean"] if r["sb"] else np.nan, r["sa"]["readable"] if r["sa"] else False,
                                                                           r["sa"]["cens_share"] if r["sa"] else np.nan))
    for k, v in by.items():
        nominal = all(a > 0 and b > 0 for a, b, _, _ in v if not (np.isnan(a) or np.isnan(b))) and not any(np.isnan(a) for a, b, _, _ in v)
        readable = all(x for _, _, x, _ in v)
        tag = ("LEAD" if readable else "NOMINAL + BUT MONEY NOT READABLE (not a lead)") if nominal else "no"
        print(f"  {k}: {tag}  (clean a,b / full a,b: {[(round(a, 1), round(b, 1)) for a, b, _, _ in v]}; censored shares {[round(c, 2) for _, _, _, c in v]})")


def main():
    out = sys.argv[1]
    R, trig = load(out)
    own = None
    for a in sys.argv[2:]:
        if a.startswith("--own="):
            z = np.load(a[6:])
            own = pd.DataFrame({k: z[k] for k in z.files})
    SC["replayed"] = len(trig)
    _dn = denominator(trig)
    SC["drawn"], SC["zeros"], SC["unobs"] = _dn["drawn"], _dn["zeros"], _dn["unver"] + _dn["never"]
    SC["sample"] = len(trig) + _dn["zeros"]                       # replayed + true zeros (critic review 8 E4)
    SC["univ"] = sum(json.load(open(UNIVERSE)).values()) if os.path.exists(UNIVERSE) else len(trig)
    SC["scale"] = SC["univ"] / SC["sample"]
    secs = []
    for sub in ("trig", "run"):
        secs.append(np.mean([pickle.load(open(f, "rb")).get("secs", 0) for f in glob.glob(f"{out}/{sub}/*/*.pkl")]))
    sz = [os.path.getsize(f"{STORE}/{t['sym']}/{t['day']}.t956") for t in trig[::4] if os.path.exists(f"{STORE}/{t['sym']}/{t['day']}.t956")]
    SC["mb"], SC["nmb"] = (float(np.mean(sz)) / 1e6 if sz else np.nan), len(sz)
    SC["secs"] = float(sum(secs))
    print(f"records {len(R)}; trig coin-days {len(trig)}; smoke coin-days in the run: {sorted(SMOKE)} (money displayed on 10.12 before Amendment 2 → treated as SEEN)")
    fams = ["T10"] + (["T1"] if "--t1" in sys.argv else [])
    print(f"families run: {fams} (rows {12 * len(fams)}; best of {12 * len(fams)} flagged)")
    rows = [r for fam in fams for r in rows_of(R, fam)]
    first_line(rows, trig, "=== FIRST LINE (F13), all coin-days ===")
    best_line(rows)
    Rn, trn = drop_smoke(R, trig)
    rn = rows_of(Rn)
    first_line(rn, trn, "=== FIRST LINE without the 3 smoke coin-days (critic bound) ===")
    best_line(rn)
    print("\n=== rows, best first (gap-clean primary, a; full beside) ===")
    order = sorted([r for r in rows if r["sa"]], key=lambda r: (not r["clean"], -r["sa"]["mean"]))
    for r in order:
        row_block(r)
    for r in rows:
        if not r["sa"]:
            print(f"\n{label(r)}: placed {r['placed']}, no trades")
    lead_check(rows, "all coin-days")
    lead_check(rn, "without smoke")
    print("\n=== by month / by year, six primary rows (θ=1 gap-clean, a; plain P and wall-tied W), base beside ===")
    for r in rows:
        if r["th"] == 1.0 and r["clean"] and r["sa"] and r["fam"] == "T10":
            Ta = r["Ta"].assign(year=r["Ta"].day.str[:4])
            B = r["B"].assign(year=r["B"].day.str[:4]) if len(r["B"]) else r["B"]
            for key in ("year", "month"):
                if key == "month" and len(B):
                    B = B.assign(month=B.day.str[:7])
                print(f"\n{label(r)} by {key}:\n" + bucket(Ta, r["st"], key, B if len(B) else None).to_string())
    year_wb(rows)
    f8(rows, trig, float(sum(secs)))
    r1b_r2b(rows, trig)
    f9(rows, trig, own)
    f10(R)
    f12_L(R)
    print("\n=== statuses of the placed entries (gap-clean, θ=1, pricing a / b) ===")
    S = R[(R.base == 0) & R.th1 & R.clean]
    print(S.groupby(["kind", "tag", "status"]).size().to_string())
    L = S[(S.kind == "L") & (S.tag == "a") & (S.status == "unfilled")]
    nran = int((L.ran == True).sum())  # noqa: E712
    print(f"L unfilled: {len(L)}; ran to L within 60 min: {nran}; partial: {int(L.partial.sum())}")
    I = S[(S.kind == "I") & (S.tag == "b") & (S.status == "ok")]
    ws = I.wall_stands_b.astype(float)
    print(f"I fills priced on the b row: wall stands {int((ws == 1).sum())} / pulled-eaten {int((ws == 0).sum())} (of {len(I)})")
    if "--t1" in sys.argv:
        print("\n=== T = 1 s family, descriptive sub-row: wall age at the trigger < 3 s / 3–10 s / ≥ 10 s (M P θ=1 gap-clean, a) ===")
        Tw, _, _ = trades_of(R, "M", 1.0, "P", "a", True, fam="T1")
        if len(Tw):
            b = pd.cut(Tw.wage / 1000, [-1, 3, 10, 1e9], labels=["<3 s", "3–10 s", "≥10 s"], right=False)
            print(Tw.groupby(b, observed=True).netP.agg(["size", "mean"]).round(1).to_string())
    print("\n=== row-0 table (TK-977 E events with the wall = the geometry of (A); copy of the gate logs) ===")
    for f in ROW0:
        if os.path.exists(f):
            print(f"  {f}:\n" + "".join("    " + x[:150] + "\n" for x in open(f).read().splitlines() if "stored x60" not in x))


if __name__ == "__main__":
    main()
