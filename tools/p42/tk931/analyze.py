"""TK-931 H15 liquidations dissection by PS-1201. Run on srv:
venv/bin/python analyze.py /data/tk906/trades.csv /data/tk931 <out_dir>
Inputs under /data/tk931: coverage.csv, plan0.csv.sample, liq/all/*.parquet, liq/coin/{liq,kline}-*.parquet.
Outputs: tables.md, trades_liq.csv, coverage.md."""
import glob, math, os, sys
import numpy as np, pandas as pd

TR, ROOT, OUT = sys.argv[1:4]
os.makedirs(OUT, exist_ok=True)
H, MIN, DAY = 3_600_000, 60_000, 86_400_000
X = 0.6  # trades.csv pnl = engine net × 5 (2 500 $ position, TK-906); × 0,6 → 1 500 $ position (п. 42)
P26 = pd.Timestamp("2026-01-01").value // 10**6
CELLS = [("K0", "c0"), ("K5N", "c5n"), ("K0N", "cn")]
rng = np.random.default_rng(931)
md = []
p = md.append


def hour_ms(s):
    return (pd.to_datetime(s, format="%Y-%m-%d %H") - pd.Timestamp("1970-01-01")) // pd.Timedelta(milliseconds=1)


# ---------- coverage ----------
cov = pd.read_csv(f"{ROOT}/coverage.csv")
cov["ms"] = hour_ms(cov.hour)
_tr, _lq = cov.trades.astype(float), cov.liquidations.astype(float)
# an hour counts only if CHD published it AND its liquidation stream looks alive (liq files ≥ 10 % of trades files);
# 23.04.2026 18 → 24.04 16 has no liquidation files at all, a few other hours are far below normal
present = set(cov.ms[(_tr > 0) & (_lq >= 0.1 * _tr)].astype(np.int64))
n_suspect = int(((_tr > 0) & (_lq < 0.1 * _tr)).sum())
first = int(cov.ms[(cov.trades.astype(float) > 0) & (cov.liquidations.astype(float) > 0)].min())

# ---------- liquidations ----------
la = pd.concat([pd.read_parquet(f) for f in sorted(glob.glob(f"{ROOT}/liq/all/*.parquet"))], ignore_index=True)
la["src"] = "all"
lc_files = sorted(glob.glob(f"{ROOT}/liq/coin/liq-*.parquet"))
lc = pd.concat([pd.read_parquet(f) for f in lc_files], ignore_index=True) if lc_files else la.iloc[:0]
lc["src"] = "coin"
liq = pd.concat([la, lc], ignore_index=True)
liq = liq[liq.sym.str.endswith("USDT")]
liq = liq.drop_duplicates(["sym", "side", "trade_time", "qty", "avg_px", "recv_ms"])
all_hours = {hour_ms(os.path.basename(f)[:-8].replace("_", " ")) for f in glob.glob(f"{ROOT}/liq/all/*.parquet")}
log = pd.read_csv(f"{ROOT}/liq/log.csv", header=None, names=["hour", "what", "st", "n"])
ok_all = {hour_ms(h) for h in log.hour[(log.what == "*") & (log.st == "ok")]}
ok_coin = {(hour_ms(h), w.split(":")[0]) for h, w, s in zip(log.hour, log.what, log.st)
           if w != "*" and w.endswith(":liquidations") and s in ("ok", "absent")}
kl_files = sorted(glob.glob(f"{ROOT}/liq/coin/kline-*.parquet"))
kl = (pd.concat([pd.read_parquet(f) for f in kl_files], ignore_index=True).drop_duplicates(["sym", "start"], keep="last")
      if kl_files else pd.DataFrame({"sym": [], "start": [], "qv": [], "close": []}))


def index(df, tcol):
    d = {}
    for (s, sd), g in df.groupby(["sym", "side"]):
        g = g.sort_values(tcol)
        d[(s, sd)] = (g[tcol].to_numpy(np.int64), np.concatenate([[0.0], np.cumsum(g.notional.to_numpy())]))
    return d


def wsum(idx, key, a, b):
    """notional with time in (a, b]"""
    if key not in idx:
        return 0.0
    t, c = idx[key]
    return float(c[np.searchsorted(t, b, "right")] - c[np.searchsorted(t, a, "right")])


coin_recv = index(liq, "recv_ms")
coin_trade = index(liq, "trade_time")
mk = liq[liq.src == "all"].copy()
mk["sym"] = "*"
mk_recv = index(mk, "recv_ms")
mk_trade = index(mk, "trade_time")
kl_idx = {s: (g.sort_values("start").start.to_numpy(np.int64), np.concatenate([[0.0], np.cumsum(g.sort_values("start").qv.to_numpy())]))
          for s, g in kl.groupby("sym")}


def turnover(sym, t):
    """$ turnover of 1-min klines starting in [t-60 min, t-1 min]"""
    if sym not in kl_idx:
        return np.nan
    st, c = kl_idx[sym]
    i, j = np.searchsorted(st, t - 60 * MIN, "left"), np.searchsorted(st, t - MIN, "right")
    return float(c[j] - c[i]) * 60.0 / (j - i) if j - i >= 30 else np.nan


def hours_of(a, b):
    return range(a // H, b // H + 1)


def coin_ok(sym, a, b):
    return all(h * H in present and (h * H in ok_all or (h * H, sym) in ok_coin) for h in hours_of(a, b))


def mk_ok(a, b):
    return all(h * H in present and h * H in ok_all for h in hours_of(a, b))


# ---------- trades + features ----------
tr = pd.read_csv(TR)
tr = tr[tr.cell.isin([c for _, c in CELLS]) & (tr.sig_abs - 60 * MIN >= first)].copy()
tr["usd"] = tr.pnl * X
tr["period"] = np.where(tr.ent >= P26, "2026", "2025H2")
u = tr.drop_duplicates(["sym", "sig_abs"])[["sym", "sig_abs", "ent", "ext", "qv60"]].copy()
rows = []
for r in u.itertuples():
    s, t = r.sym, r.sig_abs
    f = {"sym": s, "sig_abs": t}
    f["coin_ok"] = coin_ok(s, t - 60 * MIN, max(t, r.ext))
    f["mk_ok"] = mk_ok(t - 60 * MIN, max(t, r.ext))
    for w in (5, 15, 60):
        f[f"cL{w}"] = wsum(coin_recv, (s, "SELL"), t - w * MIN, t)
        f[f"cS{w}"] = wsum(coin_recv, (s, "BUY"), t - w * MIN, t)
    for w in (15, 60):
        f[f"mL{w}"] = wsum(mk_recv, ("*", "SELL"), t - w * MIN, t)
        f[f"mS{w}"] = wsum(mk_recv, ("*", "BUY"), t - w * MIN, t)
    f["turn60_kl"] = turnover(s, t)
    f["cL_in"] = wsum(coin_trade, (s, "SELL"), r.ent - 1, r.ext)
    f["cS_in"] = wsum(coin_trade, (s, "BUY"), r.ent - 1, r.ext)
    f["mL_in"] = wsum(mk_trade, ("*", "SELL"), r.ent - 1, r.ext)
    f["mS_in"] = wsum(mk_trade, ("*", "BUY"), r.ent - 1, r.ext)
    rows.append(f)
F = pd.DataFrame(rows)
u = u.merge(F, on=["sym", "sig_abs"])
# deviation from PS-1201 (before any C-LI / C-SI outcome was seen): the denominator is the CHD 1-min kline $ turnover
# for signals AND controls (controls have no qv60; CHD kline turnover is ≈ 3 % of qv60 in level, rank corr ≈ 0,88)
u["cLI"] = u.cL60 / u.turn60_kl
u["cSI"] = u.cS60 / u.turn60_kl

# coin controls (signal - 1 d, - 7 d)
ctl = []
for r in u.itertuples():
    for lag in (DAY, 7 * DAY):
        t = r.sig_abs - lag
        if not coin_ok(r.sym, t - 60 * MIN, t):
            continue
        tv = turnover(r.sym, t)
        c = {"lag": lag // DAY, "sym": r.sym, "turn": tv}
        for w in (15, 60):
            c[f"cL{w}"] = wsum(coin_recv, (r.sym, "SELL"), t - w * MIN, t)
            c[f"cS{w}"] = wsum(coin_recv, (r.sym, "BUY"), t - w * MIN, t)
        ctl.append(c)
C = pd.DataFrame(ctl)
C["cLI"] = C.cL60 / C.turn
C["cSI"] = C.cS60 / C.turn
thrLI = float(np.nanquantile(C.cLI, 0.9))
thrSI = float(np.nanquantile(C.cSI, 0.9))

# market base-rate sample
samp = [hour_ms(x) for x in open(f"{ROOT}/plan0.csv.sample").read().split("\n") if x.strip()]
S = []
for h in samp:
    if not mk_ok(h, h + H - 1):
        continue
    t = h + H - 1
    S.append({w: (wsum(mk_recv, ("*", "SELL"), t - w * MIN, t), wsum(mk_recv, ("*", "BUY"), t - w * MIN, t)) for w in (15, 60)})
thr = {}
for w in (15, 60):
    thr[("mL", w)] = float(np.quantile([s[w][0] for s in S], 0.8))
    thr[("mS", w)] = float(np.quantile([s[w][1] for s in S], 0.8))

SPLITS = {
    "C-L5": lambda d: d.cL5 > 0, "C-L15": lambda d: d.cL15 > 0, "C-L60": lambda d: d.cL60 > 0,
    "C-S5": lambda d: d.cS5 > 0, "C-S15": lambda d: d.cS15 > 0, "C-S60": lambda d: d.cS60 > 0,
    "C-LI": lambda d: (d.cLI >= thrLI) if thrLI > 0 else (d.cLI > 0),
    "C-SI": lambda d: (d.cSI >= thrSI) if thrSI > 0 else (d.cSI > 0),
    "M-L15": lambda d: d.mL15 >= thr[("mL", 15)], "M-L60": lambda d: d.mL60 >= thr[("mL", 60)],
    "M-S15": lambda d: d.mS15 >= thr[("mS", 15)], "M-S60": lambda d: d.mS60 >= thr[("mS", 60)],
}
FEATS = ["cL5", "cL15", "cL60", "cS5", "cS15", "cS60", "cLI", "cSI", "mL15", "mL60", "mS15", "mS60",
         "turn60_kl", "cL_in", "cS_in", "mL_in", "mS_in", "coin_ok", "mk_ok"]
T = tr.merge(u[["sym", "sig_abs"] + FEATS], on=["sym", "sig_abs"], how="left")
for k, fn in SPLITS.items():
    T[k] = fn(T).astype(bool)
T["line"] = np.where(T.kind == "stop", "stop", np.where(T.usd > 0, "win", "minus"))
T.to_csv(f"{OUT}/trades_liq.csv", index=False,
         columns=["year", "cell", "period", "sym", "sig_abs", "ent", "ext", "day", "kind", "line", "usd", "qv60"] + FEATS + list(SPLITS))


# ---------- statistics ----------
def valid(d, k):
    """trades on which split k is defined: coin window covered; market window for M-*; CHD kline turnover for C-LI / C-SI
    (CHD stopped publishing klines in Aug 2026 → those splits cover signals to mid-Aug 2026 only)"""
    m = d.coin_ok.astype(bool)
    if k.startswith("M"):
        m &= d.mk_ok.astype(bool)
    if k in ("C-LI", "C-SI"):
        m &= d.turn60_kl.notna()
    return m


def daily(d, lo, hi):
    days = pd.date_range(lo, hi, freq="D").strftime("%Y-%m-%d")
    g = d.groupby("day")
    out = pd.DataFrame(index=days)
    out["all"] = g.usd.sum()
    out["nall"] = g.size()
    out["fl"] = d[d.flag].groupby("day").usd.sum()
    out["nfl"] = d[d.flag].groupby("day").size()
    return out.fillna(0.0)


def D_of(a):
    n, nf = a[:, 1].sum(), a[:, 3].sum()
    return a[:, 2].sum() - (nf / n) * a[:, 0].sum() if n else 0.0


def boot(dd, nb=10_000):
    a = dd[["all", "nall", "fl", "nfl"]].to_numpy()
    n = len(a); b = max(1, math.ceil(n ** (1 / 3)))
    nblk = math.ceil(n / b)
    st = rng.integers(0, n - b + 1, size=(nb, nblk))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]).reshape(nb, -1)[:, :n]
    s = a[idx]  # nb x n x 4
    tot, ntot, fl, nfl = s[..., 0].sum(1), s[..., 1].sum(1), s[..., 2].sum(1), s[..., 3].sum(1)
    D = fl - np.where(ntot > 0, nfl / np.maximum(ntot, 1), 0) * tot
    return D


def hyper_p(N, K, n, k):
    """P(X >= k) and P(X <= k), X ~ Hypergeom(N, K, n)"""
    def pmf(x):
        return math.comb(K, x) * math.comb(N - K, n - x) / math.comb(N, n)
    lo, hi = max(0, n - (N - K)), min(n, K)
    up = sum(pmf(x) for x in range(k, hi + 1))
    dn = sum(pmf(x) for x in range(lo, k + 1))
    return up, dn


def curve_stats(day_usd):
    eq = np.cumsum(day_usd)
    peak = np.maximum.accumulate(np.concatenate([[0], eq]))[1:]
    dd = float((peak - eq).max())
    sd = day_usd.std(ddof=1)
    sh = float(day_usd.mean() / sd * math.sqrt(365)) if sd > 0 else float("nan")
    # longest days between new highs
    hi, last, longest = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-9:
            longest = max(longest, i - last); hi, last = v, i
    longest = max(longest, len(eq) - 1 - last)
    return float(eq[-1]), sh, dd, longest


PER = {"2025H2": (pd.Timestamp(first, unit="ms").strftime("%Y-%m-%d"), "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}


def lines(d):
    o = {}
    for ln in ("stop", "minus", "win"):
        x = d[d.line == ln]
        o[ln] = (len(x), x.usd.sum())
    return o


def fm(v):
    return f"{v:+,.1f}".replace(",", " ")


p(f"# TK-931 tables (PS-1201) — generated by tools/p42/tk931/analyze.py\n")
p(f"Money = 1 500 $ position (TK-906 pnl × 0,6; pnl there = engine net × 5), % of the 500 $ margin. First covered hour {pd.Timestamp(first, unit='ms')} UTC. "
  f"Hours excluded as a liquidation gap (liq files < 10 % of trades files): {n_suspect}. Thresholds (set from controls / sample, no outcome): C-LI p90 = {thrLI:.5f}, C-SI p90 = {thrSI:.5f} (coin controls n = {len(C)}, "
  f"share with any long liq 60 min {np.mean(C.cL60 > 0):.1%}); market p80 over {len(S)} sample hours: "
  + ", ".join(f"{k[0]}{k[1]} {v / 1e6:.2f} M$" for k, v in thr.items()) + "\n")

verdicts = []
for bname, cell in CELLS:
    B = T[T.cell == cell].copy()
    p(f"\n## {bname} ({cell}) — trades {len(B)}; coin window covered {B.coin_ok.mean():.1%}, market window covered {B.mk_ok.mean():.1%}\n")
    base_curves = {}
    for per, (lo, hi) in PER.items():
        d = B[B.period == per]
        dd = daily(d.assign(flag=False), lo, hi)
        s, sh, mdd, lg = curve_stats(dd["all"].to_numpy())
        L = lines(d)
        base_curves[per] = (s, sh, mdd, lg)
        p(f"- base {per}: {len(d)} trades, Σ {fm(s)} $ ({s / 5:+.1f} % of 500 $), Sharpe {sh:.2f}, dd {mdd:.1f} $ ({mdd / 5:.1f} %), longest re-high {lg} d; "
          f"stops {L['stop'][0]} · {fm(L['stop'][1])}, small minuses {L['minus'][0]} · {fm(L['minus'][1])}, wins {L['win'][0]} · {fm(L['win'][1])}")
    p("\n| split | period | flagged n (f) | stops n·$ (exp) | small minuses n·$ (exp) | wins n·$ (exp) | P stops ≥ / ≤ | D $ [95 %] | p | MDE / plausible | w/o top-3 days D |")
    p("|---|---|---|---|---|---|---|---|---|---|---|")
    res = []
    for k in SPLITS:
        B["flag"] = B[k] & valid(B, k)
        Bv = B[valid(B, k)]
        pooled = []
        for per in list(PER) + ["pooled"]:
            if per == "pooled":
                dd = pd.concat(pooled)
                d = Bv
            else:
                d = Bv[Bv.period == per]
                dd = daily(d.assign(flag=B.loc[d.index, "flag"]), *PER[per])
                pooled.append(dd)
            fl = d[B.loc[d.index, "flag"]]
            n, nf = len(d), len(fl)
            f = nf / n if n else 0
            La, Lf = lines(d), lines(fl)
            Dv = D_of(dd[["all", "nall", "fl", "nfl"]].to_numpy())
            Db = boot(dd)
            lo_, hi_ = np.quantile(Db, [0.025, 0.975])
            pv = float(min(1.0, 2 * min((Db <= 0).mean(), (Db >= 0).mean())))
            se = Db.std()
            plaus = 0.5 * abs(Lf["stop"][1])
            ks = La["stop"][0]
            pu, pdn = hyper_p(n, ks, nf, Lf["stop"][0]) if n else (1, 1)
            # without top-3 days: drop the 3 days with the most extreme flagged $ in the direction of D
            fd = dd["fl"].sort_values(ascending=Dv >= 0)
            drop = fd.index[:3]
            D3 = D_of(dd.drop(index=drop)[["all", "nall", "fl", "nfl"]].to_numpy())
            cell_s = lambda ln: f"{Lf[ln][0]}·{fm(Lf[ln][1])} ({f * La[ln][0]:.1f}·{fm(f * La[ln][1])})"
            p(f"| {k} | {per} | {nf} ({f:.0%}) | {cell_s('stop')} | {cell_s('minus')} | {cell_s('win')} | {pu:.2f} / {pdn:.2f} | {fm(Dv)} [{fm(lo_)}; {fm(hi_)}] | {pv:.3f} | {2.8 * se:.0f} / {plaus:.0f} | {fm(D3)} |")
            res.append({"base": bname, "split": k, "period": per, "n": n, "nf": nf, "D": Dv, "lo": lo_, "hi": hi_, "p": pv,
                        "D3": D3, "stop_sh_f": Lf["stop"][0] / nf if nf else np.nan, "stop_sh": ks / n if n else np.nan,
                        "mde": 2.8 * se, "plaus": plaus})
    R = pd.DataFrame(res)
    # Holm on pooled p over the 12 splits
    pp = R[R.period == "pooled"].sort_values("p")
    m = len(pp); adj, run = {}, 0.0
    for i, (k, pv) in enumerate(zip(pp.split, pp.p)):
        run = max(run, min(1.0, (m - i) * pv)); adj[k] = run
    p("\n| split | D 2025H2 | D 2026 | D pooled | Holm p | stop share flagged vs base (25 / 26) | reading |")
    p("|---|---|---|---|---|---|---|")
    for k in SPLITS:
        r = {per: R[(R.split == k) & (R.period == per)].iloc[0] for per in ("2025H2", "2026", "pooled")}
        a, b, c = r["2025H2"], r["2026"], r["pooled"]
        stops_up = a.stop_sh_f > a.stop_sh and b.stop_sh_f > b.stop_sh
        if a.D < 0 and b.D < 0 and adj[k] < 0.05 and stops_up and c.D3 < 0:
            rd = "skip holds"
        elif a.D > 0 and b.D > 0 and adj[k] < 0.05 and c.D3 > 0:
            rd = "boost holds"
        elif np.sign(a.D) == np.sign(b.D) and a.D != 0:
            rd = "фрейминг / not shown"
        elif a.D * b.D < 0:
            rd = "flips by period"
        else:
            rd = "no difference"
        if rd not in ("skip holds", "boost holds") and c.mde > c.plaus:
            rd += " (проверка слепа: MDE > plausible)"
        verdicts.append((bname, k, rd, a.D, b.D, c.D, adj[k]))
        p(f"| {k} | {fm(a.D)} | {fm(b.D)} | {fm(c.D)} | {adj[k]:.3f} | {a.stop_sh_f:.0%} vs {a.stop_sh:.0%} / {b.stop_sh_f:.0%} vs {b.stop_sh:.0%} | {rd} |")
    # derived variants: base − flagged, base with flagged ×1,5 (static)
    p("\n| variant | 2025H2 Σ · Sharpe · dd · re-high d | 2026 Σ · Sharpe · dd · re-high d |")
    p("|---|---|---|")
    p("| base | " + " | ".join(f"{fm(v[0])} · {v[1]:.2f} · {v[2]:.1f} · {v[3]}" for v in base_curves.values()) + " |")
    for k in SPLITS:
        for lab, wgt, inv in (("skip", 0.0, False), ("×1,5", 1.5, False), ("skip NOT", 0.0, True)):
            cells = []
            for per, (lo, hi) in PER.items():
                d = B[B.period == per].copy()
                okm = valid(d, k)
                sel = (~d[k] if inv else d[k]) & okm
                d["usd"] = np.where(sel, d.usd * wgt, d.usd)
                dd = daily(d.assign(flag=False), lo, hi)
                s, sh, mdd, lg = curve_stats(dd["all"].to_numpy())
                cells.append(f"{fm(s)} · {sh:.2f} · {mdd:.1f} · {lg}")
            p(f"| {lab} {k} | " + " | ".join(cells) + " |")

# ---------- descriptive ----------
p("\n## Descriptive (not causal, no rule)\n")
U = T.drop_duplicates(["sym", "sig_abs"])
U = U[U.coin_ok]
p(f"Signal vs coin controls (same coin, − 1 d / − 7 d): any long liq 15 min {np.mean(U.cL15 > 0):.1%} vs {np.mean(C.cL15 > 0):.1%}; "
  f"60 min {np.mean(U.cL60 > 0):.1%} vs {np.mean(C.cL60 > 0):.1%}; any short liq 15 min {np.mean(U.cS15 > 0):.1%} vs {np.mean(C.cS15 > 0):.1%}; "
  f"60 min {np.mean(U.cS60 > 0):.1%} vs {np.mean(C.cS60 > 0):.1%} (signals {len(U)}, controls {len(C)}).\n")
p("| base | period | exit | n | coin long liq during trade: share · Σ $ | coin short liq during: share · Σ $ | market long liq during: Σ M$ per trade-hour | market short: Σ M$ per trade-hour |")
p("|---|---|---|---|---|---|---|---|")
for bname, cell in CELLS:
    B = T[(T.cell == cell) & T.coin_ok & T.mk_ok]
    for per in PER:
        for ex in ("stop", "rt", "trail"):
            d = B[(B.period == per) & (B.kind == ex)]
            if not len(d):
                continue
            hrs = ((d.ext - d.ent) / H).clip(lower=1 / 60).sum()
            p(f"| {bname} | {per} | {ex} | {len(d)} | {np.mean(d.cL_in > 0):.0%} · {d.cL_in.sum() / 1e3:.0f} k | {np.mean(d.cS_in > 0):.0%} · {d.cS_in.sum() / 1e3:.0f} k | "
              f"{d.mL_in.sum() / 1e6 / hrs:.2f} | {d.mS_in.sum() / 1e6 / hrs:.2f} |")

# 1 000 ms cap
g = liq[liq.src == "all"].sort_values(["sym", "event_time"])
gap = g.groupby("sym").event_time.diff().dropna()
p(f"\n1 000 ms cap: same-symbol gaps between consecutive events {len(gap)}: < 1 000 ms {np.mean(gap < 1000):.2%}, "
  f"< 900 ms {np.mean(gap < 900):.2%}, 1 000–1 100 ms {np.mean((gap >= 1000) & (gap < 1100)):.1%} (saturated seconds = a burst capped by Binance).")
p(f"\nSignal turnover check: kline 60-min $ turnover vs qv60 on signals — median ratio {np.nanmedian(U.turn60_kl / U.qv60):.3f}, "
  f"rank corr {U.turn60_kl.rank().corr(U.qv60.rank()):.3f} (n {U.turn60_kl.notna().sum()}).")
open(f"{OUT}/tables.md", "w").write("\n".join(md) + "\n")
V = pd.DataFrame(verdicts, columns=["base", "split", "reading", "D25", "D26", "Dpool", "holm"])
V.to_csv(f"{OUT}/verdicts.csv", index=False)
print(V.to_string())
