#!/usr/bin/env python3
"""TK-975 / H-368: untouched-year check of the Fable critic's «hot entry» (15-min run toward the level >= 118.3 bps) and «coin breaks
while BTC is flat» (|BTC 24-h return| <= 100 bps) on the fixed 30-day-extreme rule — prereg «H-368 2023» in kb/task/TK-975.md.

Reuses the critic's code unchanged (srv): /data/tk-975/crit3/code/crit_bars.py (bar model = D1 replica, var 0) and
/data/tk-975/combo/code/cuts.py (`run_coin` = trades + features, `btc_feats`), only the archive directory and the year are parameters.

  python3 h368.py feat <archive_dir> <year> <first YYYY-MM-DD> <last YYYY-MM-DD> <out>   trades + features, top-100 PIT (2 workers)
  python3 h368.py report <out> <year>                                                   tables -> stdout
"""
import datetime as dt
import glob
import os
import sys

import numpy as np

sys.path.insert(0, "/data/tk-975/combo/code")
sys.path.insert(0, "/data/tk-975/crit3/code")
import crit_bars as CB  # noqa: E402
import cuts as C  # noqa: E402

D = 1440
HOT = 118.3          # critic's 2024 upper-tercile edge of pre15, fixed
FLAT = 100.0         # |BTC 24-h return| <= 1 %, fixed
ARCH = None


def load_arch(sym):
    """crit_bars.load_k24 with the archive directory as a parameter (prices x 1e8)."""
    a = np.load(f"{ARCH}/{sym}.npz")
    t = a["t"]
    m0 = int(t.min()) // D * D
    n = (int(t.max()) // D + 1) * D - m0
    cols = np.zeros((5, n))
    ok = np.zeros(n, bool)
    i = t - m0
    for k, key in enumerate("ohlc"):
        cols[k, i] = a[key] * 1e8
    cols[4, i] = a["qv"]
    ok[i] = True
    ok &= cols[1] > 0
    return m0, cols[0], cols[1], cols[2], cols[3], cols[4], ok


def ranks_arch(year, out):
    """crit_bars.ranks_k24 logic: month -> rank by quote volume of the 90 days before the 1st, all archive USDT symbols (PIT)."""
    files = sorted(glob.glob(f"{ARCH}/*.npz"))
    a0, a1 = CB.aday(dt.date(year - 1, 10, 1)), CB.aday(dt.date(year, 12, 31))
    syms, dv = [], np.zeros((len(files), a1 - a0 + 1))
    for i, f in enumerate(files):
        a = np.load(f)
        syms.append(os.path.basename(f)[:-4])
        di = a["t"] // D - a0
        q = (di >= 0) & (di <= a1 - a0)
        np.add.at(dv[i], di[q], a["qv"][q])
    r = {}
    with open(f"{out}/ranks.csv", "w") as fo:
        fo.write("month,rank,sym,quote_volume_90d\n")
        for mth in range(1, 13):
            k1 = CB.aday(dt.date(year, mth, 1)) - a0
            tot = dv[:, k1 - 90:k1].sum(1)
            for k, i in enumerate(np.argsort(-tot)[:300], 1):
                if tot[i] > 0:
                    r.setdefault(syms[i], {})[f"{year}-{mth:02d}"] = k
                    fo.write(f"{year}-{mth:02d},{k},{syms[i]},{int(tot[i])}\n")
    return r


def cmd_feat(arch, year, lo, hi, out):
    global ARCH
    ARCH = arch
    CB.load_k24 = load_arch          # run_coin(src="k24") loads through CB.load_k24; fork keeps the patch in the workers
    os.makedirs(out, exist_ok=True)
    ranks = ranks_arch(int(year), out)
    lo, hi = dt.date.fromisoformat(lo), dt.date.fromisoformat(hi)
    jobs = [("k24", s, r, lo, hi, out) for s, r in sorted(ranks.items()) if min(r.values()) <= 100]
    import multiprocessing as mp
    with mp.Pool(2) as p:
        list(p.imap_unordered(C.run_coin, jobs))
    m0, o, h, l, c, qv, ok = load_arch("BTCUSDT")
    np.savez_compressed(f"{out}/k24-btc.npz", m0=m0, c=c, ok=ok)
    print("ALLDONE", flush=True)


# ---------------------------------------------------------------- report
def net(kind, g):
    return g - 3.5 - np.where(kind == 1, 1.4, 3.5)


def run_max(b):
    best = cur = 0
    for x in b:
        cur = cur + 1 if x else 0
        best = max(best, cur)
    return best


def metrics(m, kind, nt, year):
    """n, net [day-boot], win, R:R, stops n·$, small losses n·$, Sharpe, max days to a new high, months +, max minuses / stops in a row."""
    n = len(nt)
    if n < 8:
        return None
    day = (m // D).astype(np.int64)
    lo, hi = C.boot(day, nt)
    w, ls = nt[nt > 0], nt[nt <= 0]
    rr = (w.mean() / -ls.mean()) if len(w) and len(ls) and ls.mean() < 0 else np.nan
    st, sm = kind == 2, (kind == 3) & (nt <= 0)
    d0, d1 = CB.aday(dt.date(year, 1, 1)), CB.aday(dt.date(year, 12, 31))
    pnl = np.zeros(d1 - d0 + 1)
    np.add.at(pnl, np.clip(day - d0, 0, d1 - d0), nt * 0.05)
    sh = pnl.mean() / pnl.std() * np.sqrt(365) if pnl.std() > 0 else np.nan
    eq = np.cumsum(pnl)
    peak, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > peak + 1e-9:
            peak, last = v, i
        gap = max(gap, i - last)
    mon = np.array([CB.ym(x) for x in m])
    um = np.unique(mon)
    mp_ = sum(nt[mon == u].sum() > 0 for u in um)
    o = np.argsort(m, kind="stable")
    return dict(n=n, net=nt.mean(), lo=lo, hi=hi, win=100 * (nt > 0).mean(), rr=rr, st=int(st.sum()), st_usd=nt[st].sum() * 0.05,
                sm=int(sm.sum()), sm_usd=nt[sm].sum() * 0.05, sh=sh, gap=gap, mp=mp_, mn=len(um),
                runm=run_max(nt[o] <= 0), runs=run_max(kind[o] == 2))


HDR = ("| row | n | net VIP 3 bps [95 %] | win | R:R | stops n · $ | small losses n · $ | Sharpe | max days to a new high | months + | "
       "max minuses / stops in a row |\n|---|---|---|---|---|---|---|---|---|---|---|")


def fmt(lab, r):
    if r is None:
        return f"| {lab} | < 8 | | | | | | | | | |"
    return (f"| {lab} | {r['n']} | {r['net']:+.1f} [{r['lo']:+.1f}; {r['hi']:+.1f}] | {r['win']:.0f} % | {r['rr']:.2f} | "
            f"{r['st']} · {r['st_usd']:+.0f} | {r['sm']} · {r['sm_usd']:+.0f} | {r['sh']:.2f} | {r['gap']} | {r['mp']} / {r['mn']} | "
            f"{r['runm']} / {r['runs']} |")


def cmd_report(out, year):
    year = int(year)
    A = [np.load(f) for f in sorted(glob.glob(f"{out}/k24-*.npy"))]
    a = np.concatenate([x for x in A if len(x)])
    a = a[a[:, C.CI["var"]] == 0]
    col = lambda nm: a[:, C.CI[nm]]  # noqa: E731
    d, m, kind = col("d").astype(int), col("m"), col("kind").astype(int)
    nt = net(kind, col("g"))
    hot = col("pre15") >= HOT
    _, b24, _ = C.btc_feats(out, "k24", m)
    x = d * b24
    flat = np.abs(x) <= FLAT
    known = ~np.isnan(x)
    P = [f"# H-368 {year}: hot (15-min run >= {HOT} bps) and BTC flat (|24-h| <= {FLAT:.0f} bps), top-100 PIT, bar model var 0\n",
         f"All trades n {len(nt)}; pre15 missing {int(np.isnan(col('pre15')).sum())}; BTC 24-h missing {int((~known).sum())}; "
         f"$ at 500 $ per trade, net = gross − taker 3,5 − exit (take maker 1,4 / else taker 3,5).\n"]
    res = {}
    P.append("## Variant 1 — hot vs rest\n\n" + HDR)
    for side, qs in (("both", np.ones(len(d), bool)), ("longs", d == 1), ("shorts", d == -1)):
        for lab, q in (("all", qs), ("hot", qs & hot), ("rest", qs & ~hot)):
            r = metrics(m[q], kind[q], nt[q], year)
            res[(side, lab)] = r
            P.append(fmt(f"{side} · {lab}", r))
    rng = np.random.default_rng(975)
    P.append("\nhot − rest, day bootstrap of the difference (2 000, seed 975):")
    for side, qs in (("both", np.ones(len(d), bool)), ("longs", d == 1), ("shorts", d == -1)):
        day = (m[qs] // D).astype(np.int64)
        ud, inv = np.unique(day, return_inverse=True)
        h_, v_ = hot[qs], nt[qs]
        sh_, ch_ = np.bincount(inv, v_ * h_, len(ud)), np.bincount(inv, h_, len(ud))
        sr_, cr_ = np.bincount(inv, v_ * ~h_, len(ud)), np.bincount(inv, ~h_, len(ud))
        k = rng.integers(0, len(ud), (2000, len(ud)))
        df = sh_[k].sum(1) / np.maximum(ch_[k].sum(1), 1) - sr_[k].sum(1) / np.maximum(cr_[k].sum(1), 1)
        P.append(f"- {side}: {v_[h_].mean() - v_[~h_].mean():+.1f} [{np.quantile(df, .025):+.1f}; {np.quantile(df, .975):+.1f}]")
    P.append("\n## Variant 2 — BTC flat vs not flat\n\n" + HDR)
    for side, qs in (("both", np.ones(len(d), bool)), ("longs", d == 1), ("shorts", d == -1)):
        for lab, q in (("BTC flat", qs & known & flat), ("BTC not flat", qs & known & ~flat),
                       ("hot & BTC flat", qs & known & flat & hot), ("hot & BTC not flat", qs & known & ~flat & hot)):
            r = metrics(m[q], kind[q], nt[q], year)
            res[(side, lab)] = r
            P.append(fmt(f"{side} · {lab}", r))
    P.append("\n## Hot by month (both sides): n · net bps (stops n · $; small losses n · $) — rest beside\n")
    mon = np.array([CB.ym(v) for v in m])
    P.append("| month | hot | rest |\n|---|---|---|")
    for u in np.unique(mon):
        cells = []
        for q in (hot & (mon == u), ~hot & (mon == u)):
            st, sm = q & (kind == 2), q & (kind == 3) & (nt <= 0)
            cells.append(f"{int(q.sum())} · {nt[q].mean() if q.any() else 0:+.0f} ({int(st.sum())} · {nt[st].sum() * .05:+.0f}; "
                         f"{int(sm.sum())} · {nt[sm].sum() * .05:+.0f})")
        P.append(f"| {u} | {cells[0]} | {cells[1]} |")
    P.append("\n## Kill rules (prereg)\n")
    for side in ("both", "longs", "shorts"):
        h_, r_ = res[(side, "hot")], res[(side, "rest")]
        if h_ is None or r_ is None:
            P.append(f"- V1 {side}: n too small")
            continue
        alive = h_["net"] > r_["net"] and h_["lo"] > 0
        P.append(f"- V1 {side}: hot {h_['net']:+.1f} vs rest {r_['net']:+.1f}, hot lower edge {h_['lo']:+.1f} → {'ALIVE' if alive else 'KILLED'}")
    for side in ("both", "longs", "shorts"):
        f_, nf = res[(side, "BTC flat")], res[(side, "BTC not flat")]
        hf, hn = res[(side, "hot & BTC flat")], res[(side, "hot & BTC not flat")]
        if f_ is None or nf is None:
            P.append(f"- V2 {side}: n too small")
            continue
        alive = f_["net"] > nf["net"] and f_["lo"] > 0
        add = (hf is not None and hn is not None and hf["net"] > hn["net"])
        P.append(f"- V2 {side}: flat {f_['net']:+.1f} vs not flat {nf['net']:+.1f}, flat lower edge {f_['lo']:+.1f} → "
                 f"{'ALIVE' if alive else 'KILLED'}; inside hot: flat {hf['net'] if hf else float('nan'):+.1f} vs not flat "
                 f"{hn['net'] if hn else float('nan'):+.1f} → {'adds' if add else 'adds nothing'}")
    print("\n".join(P))


if __name__ == "__main__":
    c, a = sys.argv[1], sys.argv[2:]
    {"feat": lambda: cmd_feat(*a), "report": lambda: cmd_report(*a)}[c]()
