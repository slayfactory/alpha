#!/usr/bin/env python3
"""TK-1125 P2 (round-2 turbo-critic record for spec v3, §6 row P2, `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v3.md`): the FILL MODEL of the R2 base.
Owner: «лимиток может быть сколько угодно много» · «все нужно в ПРОЦЕНТАХ!»

Base = the fills of the R2 run grid RUN W60 / floor 2 % / approach share >= 0.33 on 5 / 30 s (1 472 fills, 51 coins; `r2-depth-window-gate/layer-run/fills.csv.gz`). Every fill is a resting maker order at `level`, filled by the FIRST print strictly
THROUGH the level (long: price < level, short: price > level; the kernel `next_entry_r2`: `sd * (L - p) > half a tick`), size 500 $ whole, `net` in bps of the price (size-independent), $ = net x size / 1e4 (no impact).
For each fill, from the tape (the decoded aggTrades of the tick store, `wick_only.Tape`: time, price, notional of every print; no taker side), in the window [t_in, t_in + w] (the fill print included, the same `<= t_in + w` as `wick_h3.through`):
  T = the notional printed THROUGH the level (price strictly beyond the level by more than 1e-9 of the price; on the tick grid that is >= 1 tick),
  A = the notional printed AT the level (|price - level| <= 1e-9 of the price).
Windows w (fixed before any money was seen; the same for every coin): 4 ms (the latency alone, no queue), 100 ms, 1 000 ms (primary = the window of H7 / `wick_h3.through`, so the shares compare with the older layer's 35 %).
Sizes of a fill, per window:  (a) 500 $ whole (the base);  (b) min(500, T);  (c) min(500, T + A / 2).   No fill drops (T > 0: the fill print is inside T); a count of fills under 50 $ is printed.
Extra, window 1 000 ms only, the model of the OLDER layer (H7 `v2r`: a share of the notional printed at or through the level stands for our place in the queue; ALPHA written there before any money was seen):
  (d) min(500, 10 % x (T + A)), (e) min(500, 25 % x (T + A)); a fill under 50 $ does not count (dropped from trades, money and every metric).
Capital of a coin = the base's fixed capital (`best-cell-per-coin.csv` `capital`: the coin's most positions open at one instant x 500 $, across windows), the same for (a), (b), (c): a % is comparable across the three.
Stages:  run <fills.csv.gz> <outdir> [nproc]   -> fills-printed.csv.gz (every fill with T / A per window), srv, coins in parallel;
         agg <outdir> <best-cell-per-coin.csv> <e1 base-per-coin.csv> -> tables (any machine with pandas)."""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wick_e1_metrics import POS, MS0, GMT4, DAY, NDAYS, longest_run

WINDOWS = (4, 100, 1000)                      # ms after the fill print
PRIMARY = 1000
REL = 1e-9                                    # price tolerance (relative): the prices are on the tick grid, a tick is >= 1e-6 of any price here
BINS = ((-1e9, 2.0, "<2"), (2.0, 3.0, "2-3"), (3.0, 5.0, "3-5"), (5.0, 10.0, "5-10"), (10.0, 1e9, ">10"))
SCEN = ("a", "b", "c", "d", "e")
SHARE = {"d": 0.10, "e": 0.25}                # the older layer's queue share of H7 (`wick_h7.py`: ALPHA 10 % headline, 25 % sensitivity; fixed there before any money was seen)
MINSIZE = 50.0                                # H7: a fill under 50 $ does not count


def at_through(t, p, nv, i0, sd, L, t_in, w):
    """(T, A) = notional printed through / at the level `L` (side sd +1 long, -1 short) over the prints i0.. with t <= t_in + w."""
    j = int(np.searchsorted(t, t_in + w, side="right"))
    seg_p, seg_v = p[i0:j], nv[i0:j]
    eps = REL * abs(L)
    thr = sd * (L - seg_p) > eps
    at = np.abs(seg_p - L) <= eps
    return float(seg_v[thr].sum()), float(seg_v[at].sum())


def at_before(t, p, nv, i0, L, t_in, w):
    """A before the fill: the notional printed AT the level in [t_in - w, t_in) (descriptive only: the touch-and-return of the resting time; not used by (a) - (c))."""
    i_a = int(np.searchsorted(t, t_in - w, side="left"))
    seg_p, seg_v = p[i_a:i0], nv[i_a:i0]
    return float(seg_v[np.abs(seg_p - L) <= REL * abs(L)].sum())


def coin_job(job):
    import wick_only as wo
    sym, F = job
    tape = wo.Tape(sym)
    rows = []
    for D, g in F.groupby("D"):
        a = float(g.t_in.min()) - 1100.0
        b = float(g.t_in.max()) + max(WINDOWS) + 2.0
        t, pe8, nv, ok = tape.slice2(a, b, need_a=a)
        p = pe8.astype(np.float64) / 1e8
        for r in g.itertuples():
            row = dict(idx=int(r.Index), tape_ok=bool(ok))
            if len(t) == 0:
                row.update(found=False)
                rows.append(row)
                continue
            i0 = int(np.searchsorted(t, float(r.t_in), side="left"))
            L, sd = float(r.level), float(r.sd)
            row["found"] = bool(i0 < len(t) and t[i0] == int(r.t_in))
            for w in WINDOWS:
                T, A = at_through(t, p, nv, i0, sd, L, float(r.t_in), w)
                row[f"T{w}"], row[f"A{w}"] = T, A
            row["Apre1000"] = at_before(t, p, nv, i0, L, float(r.t_in), 1000)
            rows.append(row)
    return sym, rows, tape.fallback


def run(fills_path, outd, nproc):
    import pandas as pd
    t0 = time.time()
    F = pd.read_csv(fills_path)
    F["depth_pct"] = F.sd * (F.centre - F.level) / F.centre * 100.0
    jobs = [(sym, g) for sym, g in F.groupby("sym")]
    jobs.sort(key=lambda x: -len(x[1]))
    os.makedirs(outd, exist_ok=True)
    out, fb = [], 0
    with mp.Pool(nproc) as pool:
        for sym, rows, f in pool.imap_unordered(coin_job, jobs):
            out.extend(rows)
            fb += f
            print(f"{sym}: {len(rows)} fills, {time.time() - t0:.0f} s", flush=True)
    R = pd.DataFrame(out).set_index("idx").sort_index()
    X = F.join(R)
    X.to_csv(f"{outd}/fills-printed.csv.gz", index=False)
    n0 = int((~X.found.astype(bool)).sum()) if "found" in X else -1
    print(f"fills {len(X)}, coins {X.sym.nunique()}, print not found at t_in {n0}, tape fallbacks (decoder) {fb}, tape incomplete {int((~X.tape_ok.astype(bool)).sum())}, WALL {time.time() - t0:.1f} s", flush=True)


# ---------------------------------------------------------------------------------------------- aggregation
def sizes(X, w):
    T, A = X[f"T{w}"].to_numpy(), X[f"A{w}"].to_numpy()
    out = {"a": np.full(len(X), POS), "b": np.minimum(POS, T), "c": np.minimum(POS, T + 0.5 * A)}
    for k, a in SHARE.items():
        z = np.minimum(POS, a * (T + A))
        out[k] = np.where(z >= MINSIZE, z, 0.0)           # a fill under 50 $ does not count
    return out


def metrics(t_in, t_out, net_bps, size, cap):
    """The metric set of one coin on the FIXED capital `cap` (definitions of `wick_e1_metrics.coin_metrics`), the fills of sizes `size` ($)."""
    t_out, nb, sz = np.asarray(t_out, float), np.asarray(net_bps, float), np.asarray(size, float)
    usd = sz * nb / 1e4
    o = np.argsort(t_out, kind="stable")
    cum = np.concatenate([[0.0], np.cumsum(usd[o])])
    dd = float((np.maximum.accumulate(cum) - cum).max())
    day = np.clip(((t_out[o] + GMT4) // DAY - (MS0 + GMT4) // DAY).astype(np.int64), 0, NDAYS - 1)
    daily = np.bincount(day, weights=usd[o], minlength=NDAYS)[:NDAYS] / cap
    sdv = float(daily.std(ddof=1))
    sh = float(daily.mean() / sdv) if sdv > 0 else np.nan
    return dict(trades=len(nb), net_pct=usd.sum() / cap * 100, gross_profit_pct=usd[usd > 0].sum() / cap * 100, gross_loss_pct=usd[usd < 0].sum() / cap * 100, max_dd_pct=dd / cap * 100, sharpe=sh,
                best_pct=nb.max() / 100, worst_pct=nb.min() / 100, max_losses_row=longest_run(usd[o] < 0), win_pct=float((usd > 0).mean() * 100), capital=cap, net_usd=float(usd.sum()))


def md_table(df, fmt):
    cols = list(df.columns)
    L = ["| " + " | ".join(cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        L.append("| " + " | ".join(fmt.get(c, lambda v: str(v))(r[c]) for c in cols) + " |")
    return "\n".join(L)


def f1(v):
    return "" if v != v else f"{v:.1f}"


def f2(v):
    return "" if v != v else f"{v:.2f}"


def f0(v):
    return "" if v != v else f"{v:.0f}"


def agg(outd, best_path, base_path):
    import pandas as pd
    X = pd.read_csv(f"{outd}/fills-printed.csv.gz")
    best = pd.read_csv(best_path).set_index("coin")
    base = pd.read_csv(base_path).set_index("coin")
    assert int(X.found.sum()) == len(X), "a fill without a print at t_in"
    assert X.sym.isin(best.index).all()
    coins = sorted(X.sym.unique())
    X["bin"] = pd.cut(X.depth_pct, [b[0] for b in BINS] + [BINS[-1][1]], labels=[b[2] for b in BINS], right=False)
    rows = []                                        # per coin x scenario x window metric rows
    for w in WINDOWS:
        S = sizes(X, w)
        for sc in SCEN:
            if (sc == "a" and w != WINDOWS[0]) or (sc in SHARE and w != PRIMARY):
                continue                              # (a) does not depend on the window; (d), (e) only at the primary one
            for sym in coins:
                g = X[X.sym == sym]
                ix = g.index.to_numpy()
                sz = S[sc][ix]
                keep = sz > 0
                if not keep.any():
                    rows.append(dict(coin=sym, scen=sc, window_ms=w, trades=0, capital=float(best.capital[sym]), net_usd=0.0, net_pct=0.0, max_dd_pct=0.0, dropped=int(len(sz))))
                    continue
                m = metrics(g.t_in.to_numpy()[keep], g.t_out.to_numpy()[keep], g.net.to_numpy()[keep], sz[keep], float(best.capital[sym]))
                m.update(coin=sym, scen=sc, window_ms=0 if sc == "a" else w, under50=int(((sz < MINSIZE) & keep).sum()), under500=int((sz[keep] < POS - 1e-9).sum()), dropped=int((~keep).sum()))
                if keep.all():
                    m.update(mfe_med_pct=float(best.mfe_med_pct[sym]), mfe_min_pct=float(best.mfe_min_pct[sym]), mae_med_pct=float(best.mae_med_pct[sym]), mae_worst_pct=float(best.mae_worst_pct[sym]))
                rows.append(m)
    M = pd.DataFrame(rows)
    M.to_csv(f"{outd}/per-coin-metrics.csv", index=False)
    # --- reproduction of (a)
    Ma = M[M.scen == "a"].set_index("coin")
    rep = {c: float(np.abs(Ma[c].to_numpy() - best.loc[Ma.index, c].to_numpy()).max()) for c in ("trades", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "win_pct", "net_usd")}
    rep["max_losses_row"] = float(np.abs(Ma.max_losses_row.to_numpy() - best.loc[Ma.index, "max_losses_row"].to_numpy()).max())
    L = []
    L.append("# P2 fill model on the R2 base — tables (% of the coin's fixed capital, $ last; one month 14.10–13.11.2026 by UTC entry date)\n")
    L.append("## A. Reproduction of (a) against the stored best-cell table (`r2-depth-window-gate/best-cell-per-coin.csv`)\n")
    L.append("Largest absolute difference over the 51 coins, per metric: " + ", ".join(f"{k} {v:.2e}" for k, v in rep.items()) + f"; fills {len(X)}, coins {len(coins)}, Σ net {X.usd.sum():.2f} $ (stored 2 815.04 $).\n")
    # --- depth bins (counts)
    L.append("## B. Fills with a printed size under 500 $, by depth of the level from the centre (in % of the centre)\n")
    L.append("Counts, never averages. «T < 500» = (b) caps the fill; «T + A/2 < 500» = (c) cuts it; «T + A < 500» = even all the printed size at the level does not fill 500 $; «10 % (T + A) < 500» = the older layer's model (H7: a queue share of the notional printed at or through the level; the «counted size under 500 $» of the 115 of 330 fills at 2 – 5 % depth, `r0-one-capital/README.md`), «D10 dropped» = under 50 $, not counted. Coins = coins with at least one such fill in the bin / coins with a fill in the bin.\n")
    bl = []
    for w in WINDOWS:
        T, A = X[f"T{w}"], X[f"A{w}"]
        for b in BINS:
            g = X[X.bin == b[2]]
            n = len(g)
            r = dict(window_ms=w, depth_bin_pct=b[2], fills=n)
            for name, mask in (("T_lt_500", g[f"T{w}"] < POS), ("TA2_lt_500", g[f"T{w}"] + 0.5 * g[f"A{w}"] < POS), ("TA_lt_500", g[f"T{w}"] + g[f"A{w}"] < POS), ("T_lt_50", g[f"T{w}"] < 50)):
                r[name] = int(mask.sum())
                r[name + "_coins"] = int(g[mask].sym.nunique())
            P_ = g[f"T{w}"] + g[f"A{w}"]
            r["D10_lt_500"], r["D10_lt_500_coins"] = int((0.10 * P_ < POS).sum()), int(g[0.10 * P_ < POS].sym.nunique())
            r["D10_lt_50_dropped"] = int((0.10 * P_ < MINSIZE).sum())
            r["D25_lt_500"] = int((0.25 * P_ < POS).sum())
            r["coins_in_bin"] = int(g.sym.nunique())
            bl.append(r)
    Bd = pd.DataFrame(bl)
    Bd.to_csv(f"{outd}/depth-bins.csv", index=False)
    for w in WINDOWS:
        d = Bd[Bd.window_ms == w].copy()
        d["T<500 share %"] = d.T_lt_500 / d.fills.replace(0, np.nan) * 100
        d["T+A/2<500 share %"] = d.TA2_lt_500 / d.fills.replace(0, np.nan) * 100
        d["T+A<500 share %"] = d.TA_lt_500 / d.fills.replace(0, np.nan) * 100
        d["10%(T+A)<500 share %"] = d.D10_lt_500 / d.fills.replace(0, np.nan) * 100
        d["25%(T+A)<500 share %"] = d.D25_lt_500 / d.fills.replace(0, np.nan) * 100
        show = d[["depth_bin_pct", "fills", "coins_in_bin", "T_lt_500", "T_lt_500_coins", "T<500 share %", "TA2_lt_500", "TA2_lt_500_coins", "T+A/2<500 share %", "TA_lt_500", "T+A<500 share %", "T_lt_50", "D10_lt_500", "D10_lt_500_coins", "10%(T+A)<500 share %", "25%(T+A)<500 share %", "D10_lt_50_dropped"]]
        L.append(f"**window {w} ms{' (primary)' if w == PRIMARY else ''}** — all {len(X)} fills\n")
        L.append(md_table(show, {"T<500 share %": f1, "T+A/2<500 share %": f1, "T+A<500 share %": f1, "10%(T+A)<500 share %": f1, "25%(T+A)<500 share %": f1}) + "\n")
    # per-coin x bin counts
    pb = X.assign(T_lt_500=X[f"T{PRIMARY}"] < POS, TA2_lt_500=X[f"T{PRIMARY}"] + 0.5 * X[f"A{PRIMARY}"] < POS).groupby(["sym", "bin"], observed=True).agg(fills=("net", "size"), T_lt_500=("T_lt_500", "sum"), TA2_lt_500=("TA2_lt_500", "sum")).reset_index()
    pb.to_csv(f"{outd}/depth-bins-per-coin-primary.csv", index=False)
    # --- per coin comparison at the primary window
    P = {sc: M[(M.scen == sc) & (M.window_ms == (0 if sc == "a" else PRIMARY))].set_index("coin") for sc in SCEN}
    cmp = pd.DataFrame(index=coins)
    cmp["trades"] = P["a"].trades
    cmp["capital $"] = P["a"].capital
    cmp["under 500 (b)"] = P["b"].under500
    cmp["under 500 (c)"] = P["c"].under500
    for k, nm in (("net_pct", "net %"), ("max_dd_pct", "max dd %")):
        for sc in SCEN:
            cmp[f"{nm} ({sc})"] = P[sc][k]
    for sc in SCEN:
        cmp[f"$ ({sc})"] = P[sc].net_usd
    cmp["trades (d)"] = P["d"].trades
    cmp = cmp.reset_index().rename(columns={"index": "coin"})
    cmp.to_csv(f"{outd}/per-coin-compare-primary.csv", index=False)
    ff = {c: f2 for c in cmp.columns if "%" in c}
    ff.update({"trades": f0, "capital $": f0, "under 500 (b)": f0, "under 500 (c)": f0, "$ (a)": f0, "$ (b)": f0, "$ (c)": f0, "$ (d)": f0, "$ (e)": f0, "trades (d)": f0})
    L.append(f"## C. Per coin, window {PRIMARY} ms: net % and largest drawdown % of the coin's fixed capital under (a) 500 $ whole, (b) min(500, T), (c) min(500, T + A/2), (d) min(500, 10 % (T + A)), (e) the same at 25 %, fills under 50 $ dropped; $ last\n")
    L.append(md_table(cmp, ff) + "\n")
    # --- headline and window sensitivity
    uai = "UAIUSDT"
    ex = [c for c in coins if c != uai]
    bex = float(base.net_usd.drop(uai).sum())            # the E1 base ex-UAI over ALL its coins (R2's «107 %» is a share of this)
    L.append("## D. Headline (coin counts and the pooled Σ $ only as a cost column; no pooled average of a %)\n")
    hl = []
    for sc, w in (("a", 0), ("b", 4), ("b", 100), ("b", 1000), ("c", 4), ("c", 100), ("c", 1000), ("d", 1000), ("e", 1000)):
        d = M[(M.scen == sc) & (M.window_ms == w)].set_index("coin")
        top = d.max_dd_pct.sort_values(ascending=False)
        ref = P["a"]
        mv = (d.net_pct - ref.net_pct).abs()
        rel = (d.net_usd - ref.net_usd).abs() / ref.net_usd.abs().replace(0, np.nan)
        hl.append(dict(scenario=sc, window_ms=w, coins=len(d), largest_dd_pct=float(top.iloc[0]), largest_dd_coin=top.index[0], dd_5th_pct=float(top.iloc[4]), coins_dd_ge_10=int((d.max_dd_pct >= 10).sum()),
                       sum_usd=float(d.net_usd.sum()), sum_usd_ex_uai=float(d.net_usd.reindex(ex).sum()), share_of_base_ex_uai_pct=float(d.net_usd.reindex(ex).sum() / bex * 100),
                       dropped_fills=int(d.dropped.sum()) if "dropped" in d else 0, trades=int(d.trades.sum()), coins_net_lower=int((d.net_pct < ref.net_pct - 1e-9).sum()), coins_net_moved_ge_1pp=int((mv >= 1).sum()), coins_money_moved_gt_10pct=int((rel > 0.10).sum()), uai_net_pct=float(d.net_pct[uai]), uai_dd_pct=float(d.max_dd_pct[uai])))
    H = pd.DataFrame(hl)
    H.to_csv(f"{outd}/headline.csv", index=False)
    L.append(f"Base ex-UAI money (the E1 base, `e1-exit-grid/base-per-coin.csv`, all its {len(base) - 1} coins without UAI) = {bex:.2f} $; «share» = Σ $ of the 50 R2 coins without UAI under the scenario / that, as R2's cost column («107 %» in R2 for (a)).\n")
    L.append(md_table(H, {"largest_dd_pct": f1, "dd_5th_pct": f1, "sum_usd": f0, "sum_usd_ex_uai": f0, "share_of_base_ex_uai_pct": f1, "uai_net_pct": f1, "uai_dd_pct": f1}) + "\n")
    L.append("`largest_dd_pct` = the largest per-coin drawdown in % of the coin's fixed capital; `coins_net_lower` = coins whose net % is below (a); `coins_money_moved_gt_10pct` = coins whose net $ moves by more than 10 % of its (a) net $.\n")
    # --- full metric sets at primary
    L.append(f"## E. Full per-coin metric set, window {PRIMARY} ms (best / worst trade, losses in a row, win rate and MFE / MAE do not depend on the size: % of one position, the same fills; MFE / MAE from the stored best-cell table)\n")
    cols = ["trades", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct", "capital", "under500", "net_usd"]
    ff2 = {c: f2 for c in cols}
    ff2.update({"trades": f0, "max_losses_row": f0, "capital": f0, "under500": f0, "net_usd": f0})
    for sc, nm in (("a", "(a) 500 $ whole"), ("b", "(b) min(500, T)"), ("c", "(c) min(500, T + A/2)"), ("d", "(d) min(500, 10 % (T + A)), under 50 $ dropped (MFE / MAE blank where the set of fills differs)"), ("e", "(e) min(500, 25 % (T + A)), under 50 $ dropped")):
        d = P[sc].reindex(columns=cols).reset_index().rename(columns={"index": "coin"})
        L.append(f"**{nm}**\n")
        L.append(md_table(d, ff2) + "\n")
    # --- descriptive: prints AT the level in the second before the fill (the resting time; the base fills only on a print THROUGH the level)
    Xb = X.assign(pre_any=X.Apre1000 > 0, pre_ge_500=X.Apre1000 >= POS, thin=X[f"T{PRIMARY}"] < POS)
    fb = Xb.groupby("bin", observed=True).agg(fills=("net", "size"), at_print_before=("pre_any", "sum"), at_before_ge_500=("pre_ge_500", "sum"), through_lt_500=("thin", "sum")).reset_index().rename(columns={"bin": "depth_bin_pct"})
    fb.to_csv(f"{outd}/at-before-bins.csv", index=False)
    L.append("## F. Prints AT the level in the second BEFORE the fill print (counts; descriptive, not used by (a) – (e))\n")
    L.append("The base fills only on a print THROUGH the level; a print at the level earlier in the second would already have taken (part of) a real queue. «A before ≥ 500» = the notional printed at the level in [t_in − 1 s, t_in) is at least 500 $. The tape has no taker side: «at» includes prints of the other side, so A (and this) is an upper bound.\n")
    L.append(md_table(fb, {}) + "\n")
    open(f"{outd}/tables.md", "w", encoding="utf-8").write("\n".join(L))
    print("tables written; reproduction:", rep)


if __name__ == "__main__":
    if sys.argv[1] == "run":
        run(sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 4)
    elif sys.argv[1] == "agg":
        agg(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        raise SystemExit(__doc__)
