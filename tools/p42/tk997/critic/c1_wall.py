#!/usr/bin/env python3
"""TK-997 critic: count 1 (wall − no wall) attacked for a false plus on the STORED TK-988 records. No re-run of the replay.

  python c1_wall.py /data/tk988/out2 /data/tk997c/c1.json     (srv; TK988_CODE = dir with read.py, H368_CODE = dir with h368/desc.py + bars42.py)

Own difference and own bootstrap (not the executor's `diff` / `boot`); the population comes from `read.trades_of` (the TK-988 rule, one position per coin).
Blocks: A reproduce · B who is in the base · C where the difference sits (entry price, exit kind, censored) · D other twins · E clustering · F censoring · G other cells.
"""
import json
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.environ.get("TK988_CODE", "/data/tk997/code"))
import read as RD  # noqa: E402

OUT = {}
RNG = np.random.default_rng(11)


def D_of(W, B, col="netP", keys=("sym", "band")):
    """Σ cells w·(wall mean − base mean)/Σ w; returns (D, wall n in matched cells, wall n dropped)."""
    keys = list(keys)
    if not len(W) or not len(B):
        return np.nan, 0, len(W)
    wm = W.groupby(keys)[col].agg(["mean", "count"])
    bm = B.groupby(keys)[col].mean().rename("b")
    j = wm.join(bm, how="inner")
    if not len(j):
        return np.nan, 0, len(W)
    return float((j["count"] * (j["mean"] - j["b"])).sum() / j["count"].sum()), int(j["count"].sum()), int(len(W) - j["count"].sum())


def boot(W, B, block, col="netP", keys=("sym", "band"), n=2000):
    """percentile interval of D, blocks drawn with replacement; block = column name(s) joined."""
    kw = W[block].astype(str).agg("|".join, axis=1).to_numpy() if isinstance(block, list) else W[block].astype(str).to_numpy()
    kb = B[block].astype(str).agg("|".join, axis=1).to_numpy() if isinstance(block, list) else B[block].astype(str).to_numpy()
    ks = sorted(set(kw) | set(kb))
    gw = {k: np.flatnonzero(kw == k) for k in ks}
    gb = {k: np.flatnonzero(kb == k) for k in ks}
    out = []
    for _ in range(n):
        pick = RNG.integers(0, len(ks), len(ks))
        iw = np.concatenate([gw[ks[i]] for i in pick]) if len(pick) else np.array([], int)
        ib = np.concatenate([gb[ks[i]] for i in pick]) if len(pick) else np.array([], int)
        d, _, _ = D_of(W.iloc[iw], B.iloc[ib], col, keys)
        if np.isfinite(d):
            out.append(d)
    if len(out) < 100:
        return [None, None, None]
    return [round(float(np.percentile(out, 2.5)), 1), round(float(np.percentile(out, 97.5)), 1), round(float(np.mean(np.array(out) <= 0)), 4)]


def prof(T):
    hr = (T.t_g // 3_600_000 % 24).astype(int)
    return dict(n=len(T), coins=int(T.sym.nunique()), coin_days=int((T.sym + T.day).nunique()), days=int(T.day.nunique()), long_share=round(float((T.d == 1).mean()), 3),
                band={int(k): int(v) for k, v in T.band.value_counts().sort_index().items()}, natr_mean=round(float(T.natr.mean()), 3), natr_med=round(float(T.natr.median()), 3),
                natr_p90=round(float(T.natr.quantile(0.9)), 3), x_mean=round(float(T.x.mean()), 1), x_med=round(float(T.x.median()), 1),
                hours={f"{a}-{a + 6}": int(((hr >= a) & (hr < a + 6)).sum()) for a in (0, 6, 12, 18)}, entered=round(float(T.entered.mean()), 3),
                months={k: int(v) for k, v in T.month.value_counts().sort_index().items()}, top3_coins={k: int(v) for k, v in T.sym.value_counts().head(3).items()})


def kinds(T):
    o = {}
    for k, nm in ((6, "target"), (4, "stop"), (5, "cap"), (7, "hole")):
        S = T[T.kP == k]
        o[nm] = dict(n=len(S), share=round(len(S) / max(len(T), 1), 3), mean_net=round(float(S.netP.mean()), 1) if len(S) else None, sum_per_trade=round(float(S.netP.sum() / max(len(T), 1)), 1))
    return o


def add_parts(T):
    """entry cost against the near best seen at the decision (bps, + = paid more); stop size against −1 N; the path part of the result."""
    T = T.copy()
    pn = T.L * (1 + T.d * T.x / 1e4)
    T["slip"] = T.d * (T.px / pn - 1) * 1e4
    T["stop_exp"] = -T.natr * T.L / T.px * 100
    T["over"] = np.where(T.kP == 4, T.grossP - T.stop_exp, np.nan)
    T["net_noslip"] = T.netP + T.slip
    T["is_t"] = (T.kP == 6).astype(float)
    T["is_s"] = (T.kP == 4).astype(float)
    T["is_h"] = (T.kP == 7).astype(float)
    T["dur"] = (T.txP - T.t_fill) / 1000.0
    for k, nm in ((6, "p_t"), (4, "p_s"), (5, "p_c"), (7, "p_h")):
        T[nm] = np.where(T.kP == k, T.netP, 0.0)
    T["year"] = T.day.str[:4]
    T["cd"] = T.sym + "|" + T.day
    return T


def premove(T):
    """signed move of the closed minute bars before the decision, in the trade direction (bps): 1, 5, 15 min; + the level distance in NATR units."""
    sys.path.insert(0, os.environ.get("H368_CODE", "/data/tk988/code"))
    sys.path.insert(0, os.environ.get("H368_CODE", "/data/tk988/code") + "/h368")
    import desc
    T = T.copy()
    for k in (1, 5, 15):
        T[f"pm{k}"] = np.nan
    cache = {}
    for sym, G in T.groupby("sym"):
        try:
            if sym not in cache:
                cache[sym] = desc.bars(sym)
            m0, h, l, c, ok = cache[sym]
        except Exception as e:  # noqa: BLE001
            print("bars fail", sym, e, flush=True)
            continue
        j = (G.t_g // 60000 - m0).to_numpy().astype(int)
        for k in (1, 5, 15):
            a, b = j - 1, j - 1 - k
            good = (b >= 0) & (a < len(c))
            v = np.full(len(G), np.nan)
            v[good] = (c[a[good]] / c[b[good]] - 1) * 1e4
            T.loc[G.index, f"pm{k}"] = v * G.d.to_numpy()
    return T


def ols_cluster(y, X, g):
    """OLS with cluster-robust SE (clusters g). Returns beta, se."""
    XtXi = np.linalg.pinv(X.T @ X)
    b = XtXi @ X.T @ y
    e = y - X @ b
    meat = np.zeros((X.shape[1], X.shape[1]))
    for k in np.unique(g):
        m = g == k
        s = X[m].T @ e[m]
        meat += np.outer(s, s)
    V = XtXi @ meat @ XtXi
    return b, np.sqrt(np.diag(V))


def r1(x):
    return None if x is None or not np.isfinite(x) else round(float(x), 1)


def main(out, outp):
    R, _ = RD.load(out)
    P = {}
    for kind in ("M", "L", "I"):
        for th in (1.0, 0.45):
            for clean in (True, False):
                W, _, _ = RD.trades_of(R, kind, th, "P", "a", clean)
                B = RD.cell_base(R, kind, th, clean, "a")
                P[(kind, th, clean)] = (add_parts(W), add_parts(B))

    # ---- A reproduce + intervals by day / coin-day / coin / coin-month
    for kind in ("M", "L", "I"):
        W, B = P[(kind, 1.0, True)]
        d, nw, dr = D_of(W, B)
        o = dict(D=r1(d), n_wall=len(W), n_wall_matched=nw, n_base=len(B), by_day=boot(W, B, "day"), by_coin_day=boot(W, B, "cd"), by_coin=boot(W, B, "sym"), by_month=boot(W, B, "month"))
        for y in ("2025", "2026"):
            w, b = W[W.year == y], B[B.year == y]
            dy, nwy, _ = D_of(w, b)
            o[y] = dict(D=r1(dy), n_wall=len(w), n_base=len(b), by_day=boot(w, b, "day"), by_coin=boot(w, b, "sym"))
        # pooled (no cells), and plain means
        o["pooled_diff"] = r1(W.netP.mean() - B.netP.mean())
        o["wall_mean"], o["base_mean"] = r1(W.netP.mean()), r1(B.netP.mean())
        OUT[f"A_{kind}"] = o
        print("A", kind, json.dumps(o), flush=True)

    # ---- B population profile (M, gap-clean, θ = 1 %)
    W, B = P[("M", 1.0, True)]
    wcd = set(W.cd)
    OUT["B_wall"], OUT["B_base"] = prof(W), prof(B)
    OUT["B_base_on_wall_coin_days"] = dict(n=int(B.cd.isin(wcd).sum()), share=round(float(B.cd.isin(wcd).mean()), 3), wall_coin_days=len(wcd), base_coin_days=int(B.cd.nunique()))
    OUT["B_wall_parts"] = {c: r1(W[c].mean()) for c in ("slip", "over", "dur", "grossP", "net_noslip")}
    OUT["B_base_parts"] = {c: r1(B[c].mean()) for c in ("slip", "over", "dur", "grossP", "net_noslip")}
    OUT["B_wall_kinds"], OUT["B_base_kinds"] = kinds(W), kinds(B)
    for k in ("B_wall", "B_base", "B_base_on_wall_coin_days", "B_wall_parts", "B_base_parts", "B_wall_kinds", "B_base_kinds"):
        print(k, json.dumps(OUT[k]), flush=True)

    # ---- C where D sits: cell-weighted difference of every part (M and L)
    for kind in ("M", "L", "I"):
        W, B = P[(kind, 1.0, True)]
        o = {}
        for col in ("netP", "grossP", "slip", "net_noslip", "p_t", "p_s", "p_c", "p_h", "is_t", "is_s", "is_h", "dur", "natr", "x"):
            o[col] = round(D_of(W, B, col)[0], 2)
        for y in ("2025", "2026"):
            o[y] = {col: round(D_of(W[W.year == y], B[B.year == y], col)[0], 2) for col in ("netP", "slip", "net_noslip", "p_t", "p_s", "p_h", "is_t", "is_s", "is_h", "natr")}
        o["over_wall"], o["over_base"] = r1(W.over.mean()), r1(B.over.mean())
        o["D_net_noslip_by_day"] = boot(W, B, "day", "net_noslip")
        OUT[f"C_{kind}"] = o
        print("C", kind, json.dumps(o), flush=True)

    # ---- D other twins (M, L, I gap-clean θ = 1 %)
    for kind in ("M", "L", "I"):
        W, B = P[(kind, 1.0, True)]
        o = {}
        for nm, keys in (("coin_band", ("sym", "band")), ("coin_band_side", ("sym", "band", "d")), ("coin_day_band", ("sym", "day", "band")), ("coin_day", ("sym", "day")), ("coin", ("sym",)), ("band", ("band",)),
                         ("day_band", ("day", "band"))):
            d, nw, dr = D_of(W, B, "netP", keys)
            o[nm] = dict(D=r1(d), n_wall=nw, dropped=dr)
            if nm in ("coin_day_band", "coin_day", "coin_band_side"):
                o[nm]["by_day"] = boot(W, B, "day", "netP", keys)
        Be = B[B.entered]
        d, nw, dr = D_of(W, Be)
        o["base_entered_only"] = dict(D=r1(d), n_wall=nw, n_base=len(Be), by_day=boot(W, Be, "day"))
        # NATR-matched: cells coin × band × natr half (cut = wall median)
        cut = float(W.natr.median())
        W2, B2 = W.assign(nb=(W.natr >= cut).astype(int)), B.assign(nb=(B.natr >= cut).astype(int))
        d, nw, dr = D_of(W2, B2, "netP", ("sym", "band", "nb"))
        o["coin_band_natr_half"] = dict(D=r1(d), n_wall=nw, dropped=dr, cut=round(cut, 2), by_day=boot(W2, B2, "day", "netP", ("sym", "band", "nb")))
        # base within ± 2 h of a wall trade of the same coin
        near = np.zeros(len(B), bool)
        for sym, G in W.groupby("sym"):
            m = (B.sym == sym).to_numpy()
            if m.any():
                tb = B.t_g.to_numpy()[m]
                near[np.flatnonzero(m)] = (np.abs(tb[:, None] - G.t_g.to_numpy()[None, :]).min(1) <= 7_200_000)
        Bn = B[near]
        d, nw, dr = D_of(W, Bn)
        o["base_within_2h"] = dict(D=r1(d), n_wall=nw, dropped=dr, n_base=len(Bn), by_day=boot(W, Bn, "day") if len(Bn) >= 20 else None)
        OUT[f"D_{kind}"] = o
        print("D", kind, json.dumps(o), flush=True)

    # ---- D2 regression with controls + approach speed from minute bars (M, L)
    for kind in ("M", "L"):
        W, B = P[(kind, 1.0, True)]
        A = premove(pd.concat([W.assign(wall=1.0), B.assign(wall=0.0)], ignore_index=True))
        o = dict(pm_wall={k: r1(A[A.wall == 1][k].mean()) for k in ("pm1", "pm5", "pm15")}, pm_base={k: r1(A[A.wall == 0][k].mean()) for k in ("pm1", "pm5", "pm15")},
                 pm_wall_med={k: r1(A[A.wall == 1][k].median()) for k in ("pm1", "pm5", "pm15")}, pm_base_med={k: r1(A[A.wall == 0][k].median()) for k in ("pm1", "pm5", "pm15")})
        A = A.dropna(subset=["pm1", "pm5", "pm15"]).reset_index(drop=True)
        g = pd.factorize(A.day)[0]
        y = A.netP.to_numpy()
        coin = pd.get_dummies(A.sym, drop_first=True).to_numpy(float)
        band = pd.get_dummies(A.band, drop_first=True).to_numpy(float)
        one = np.ones((len(A), 1))
        base_ctl = [one, A[["wall"]].to_numpy(float)]
        specs = {"wall_only": base_ctl, "+band": base_ctl + [band], "+band+coin": base_ctl + [band, coin], "+band+coin+natr+x+side": base_ctl + [band, coin, A[["natr", "x"]].to_numpy(float), (A.d == 1).to_numpy(float)[:, None]],
                 "+approach(pm1,pm5,pm15)": base_ctl + [band, coin, A[["natr", "x", "pm1", "pm5", "pm15"]].to_numpy(float), (A.d == 1).to_numpy(float)[:, None]],
                 "+approach, no coin": base_ctl + [band, A[["natr", "x", "pm1", "pm5", "pm15"]].to_numpy(float), (A.d == 1).to_numpy(float)[:, None]]}
        if kind == "M":
            specs["+approach+slip"] = base_ctl + [band, coin, A[["natr", "x", "pm1", "pm5", "pm15", "slip"]].to_numpy(float), (A.d == 1).to_numpy(float)[:, None]]
        for nm, parts in specs.items():
            X = np.hstack(parts)
            b, se = ols_cluster(y, X, g)
            o[nm] = dict(wall=r1(b[1]), se=r1(se[1]), t=round(float(b[1] / se[1]), 2), n=len(y))
        for y_ in ("2025", "2026"):
            m = (A.day.str[:4] == y_).to_numpy()
            X = np.hstack([one, A[["wall"]].to_numpy(float), band, A[["natr", "x", "pm1", "pm5", "pm15"]].to_numpy(float), (A.d == 1).to_numpy(float)[:, None]])[m]
            b, se = ols_cluster(y[m], X, g[m])
            o[f"approach_no_coin_{y_}"] = dict(wall=r1(b[1]), se=r1(se[1]), n=int(m.sum()))
        # approach twin: base rows whose 5-min pre-move is in the wall's inter-quartile range
        q1, q3 = A[A.wall == 1].pm5.quantile([0.25, 0.75])
        Wq, Bq = A[(A.wall == 1)], A[(A.wall == 0) & (A.pm5 >= q1)]
        d, nw, dr = D_of(Wq, Bq)
        o["base_pm5_ge_wall_q1"] = dict(D=r1(d), n_wall=nw, dropped=dr, n_base=len(Bq), q1=r1(q1), by_day=boot(Wq, Bq, "day"))
        A["pmb"] = (A.pm5 >= A[A.wall == 1].pm5.median()).astype(int)
        d, nw, dr = D_of(A[A.wall == 1], A[A.wall == 0], "netP", ("sym", "band", "pmb"))
        o["coin_band_pm5_half"] = dict(D=r1(d), n_wall=nw, dropped=dr, by_day=boot(A[A.wall == 1], A[A.wall == 0], "day", "netP", ("sym", "band", "pmb")))
        OUT[f"D2_{kind}"] = o
        print("D2", kind, json.dumps(o), flush=True)

    # ---- E concentration: leave one coin / day out, top 3 out, smoke out, by month, halves of 2026
    for kind in ("M", "L", "I"):
        W, B = P[(kind, 1.0, True)]
        d0 = D_of(W, B)[0]
        loo = sorted(((D_of(W[W.sym != s], B[B.sym != s])[0], s, int((W.sym == s).sum())) for s in W.sym.unique()))
        lod = sorted(((D_of(W[W.day != s], B[B.day != s])[0], s, int((W.day == s).sum())) for s in W.day.unique()))
        o = dict(D=r1(d0), loo_coin_min=[r1(loo[0][0]), loo[0][1], loo[0][2]], loo_coin_max=[r1(loo[-1][0]), loo[-1][1], loo[-1][2]], loo_day_min=[r1(lod[0][0]), lod[0][1], lod[0][2]])
        # contribution per coin = w · (wall mean − base mean)
        wm = W.groupby(["sym", "band"]).netP.agg(["mean", "count"]).join(B.groupby(["sym", "band"]).netP.mean().rename("b"), how="inner")
        wm["c"] = wm["count"] * (wm["mean"] - wm["b"])
        cc = wm.groupby("sym").agg(c=("c", "sum"), n=("count", "sum")).sort_values("c", ascending=False)
        tot = float(wm["count"].sum())
        o["coin_contrib_top5"] = [[s, int(r.n), r1(r.c / tot)] for s, r in cc.head(5).iterrows()]
        o["coin_contrib_bottom3"] = [[s, int(r.n), r1(r.c / tot)] for s, r in cc.tail(3).iterrows()]
        o["coins_plus"], o["coins_all"] = int((cc.c > 0).sum()), len(cc)
        top3 = list(cc.head(3).index)
        o["top3_coins_out"] = r1(D_of(W[~W.sym.isin(top3)], B[~B.sym.isin(top3)])[0])
        dd = W.assign(v=W.netP).groupby("day").v.sum().sort_values(ascending=False)
        t3d = list(dd.head(3).index)
        o["top3_wall_days_out"] = [r1(D_of(W[~W.day.isin(t3d)], B[~B.day.isin(t3d)])[0]), t3d]
        sm = {s + "|" + d for s, d in RD.SMOKE}
        o["smoke_out"] = r1(D_of(W[~W.cd.isin(sm)], B[~B.cd.isin(sm)])[0])
        mo = {}
        for m_, G in W.groupby("month"):
            dm, nw, _ = D_of(G, B[B.month == m_])
            mo[m_] = [r1(dm), nw]
        o["by_month"] = mo
        o["months_plus"] = [sum(1 for v in mo.values() if v[0] is not None and v[0] > 0), sum(1 for v in mo.values() if v[0] is not None)]
        for nm, (a, b) in (("2026H1", ("2026-01", "2026-06")), ("2026H2", ("2026-07", "2026-12"))):
            w, bb = W[(W.month >= a) & (W.month <= b)], B[(B.month >= a) & (B.month <= b)]
            o[nm] = dict(D=r1(D_of(w, bb)[0]), n_wall=len(w), by_day=boot(w, bb, "day"))
        OUT[f"E_{kind}"] = o
        print("E", kind, json.dumps(o), flush=True)

    # ---- F censoring: uncensored only, censored at the stop floor, target share of the resolved
    for kind in ("M", "L", "I"):
        W, B = P[(kind, 1.0, True)]
        Wu, Bu = W[W.kP != 7], B[B.kP != 7]
        o = dict(cens_wall=round(float((W.kP == 7).mean()), 3), cens_base=round(float((B.kP == 7).mean()), 3), uncensored=dict(D=r1(D_of(Wu, Bu)[0]), n_wall=len(Wu), by_day=boot(Wu, Bu, "day")),
                 at_stop_floor=dict(D=r1(D_of(W, B, "netsP")[0]), by_day=boot(W, B, "day", "netsP")),
                 wall_cens_at_floor_base_marked=r1(D_of(W.assign(z=W.netsP), B.assign(z=B.netP), "z")[0]), hole_mean_wall=r1(W[W.kP == 7].netP.mean()), hole_mean_base=r1(B[B.kP == 7].netP.mean()),
                 target_of_resolved_wall=[int((Wu.kP == 6).sum()), len(Wu)], target_of_resolved_base=[int((Bu.kP == 6).sum()), len(Bu)])
        for y in ("2025", "2026"):
            o[f"uncensored_{y}"] = dict(D=r1(D_of(Wu[Wu.year == y], Bu[Bu.year == y])[0]), n_wall=int((Wu.year == y).sum()), by_day=boot(Wu[Wu.year == y], Bu[Bu.year == y], "day"))
        OUT[f"F_{kind}"] = o
        print("F", kind, json.dumps(o), flush=True)

    # ---- G other cells: full scope, θ = 0.45 %, NATR bins on the wide set, wall age / size, b pricing, W exits
    for kind in ("M", "L", "I"):
        o = {}
        for th in (1.0, 0.45):
            for clean in (True, False):
                W, B = P[(kind, th, clean)]
                o[f"th{th}_{'clean' if clean else 'full'}"] = dict(D=r1(D_of(W, B)[0]), n_wall=len(W), n_base=len(B), by_day=boot(W, B, "day", n=1000), by_coin=boot(W, B, "sym", n=1000))
        W, B = P[(kind, 0.45, True)]
        W1, B1 = P[(kind, 1.0, True)]
        Wa, Ba = pd.concat([W, W1], ignore_index=True), pd.concat([B, B1], ignore_index=True)
        o["th045_plus_th1"] = dict(D=r1(D_of(Wa, Ba)[0]), n_wall=len(Wa), by_day=boot(Wa, Ba, "day", n=1000))
        for lo, hi in ((0.45, 0.6), (0.6, 0.8), (0.8, 1.0), (1.0, 1.5), (1.5, 99)):
            w, b = Wa[(Wa.natr >= lo) & (Wa.natr < hi)], Ba[(Ba.natr >= lo) & (Ba.natr < hi)]
            o[f"natr_{lo}_{hi}"] = dict(D=r1(D_of(w, b)[0]), n_wall=len(w), n_base=len(b), wall_mean=r1(w.netP.mean()), base_mean=r1(b.netP.mean()), slip_w=r1(w.slip.mean()), slip_b=r1(b.slip.mean()))
        for y in ("2025", "2026"):
            o[f"th045_{y}"] = dict(D=r1(D_of(W[W.year == y], B[B.year == y])[0]), n_wall=int((W.year == y).sum()), by_day=boot(W[W.year == y], B[B.year == y], "day", n=1000))
        for col, nm in (("S0", "wall_size"), ("wage", "wall_age")):
            q = W1[col].quantile([1 / 3, 2 / 3]).to_numpy()
            o[nm] = {}
            for i, (a, b_) in enumerate(((-np.inf, q[0]), (q[0], q[1]), (q[1], np.inf))):
                w = W1[(W1[col] > a) & (W1[col] <= b_)]
                o[nm][f"t{i}"] = dict(D=r1(D_of(w, B1)[0]), n=len(w), lo=r1(a) if np.isfinite(a) else None, hi=r1(b_) if np.isfinite(b_) else None, wall_mean=r1(w.netP.mean()))
        OUT[f"G_{kind}"] = o
        print("G", kind, json.dumps(o), flush=True)
    # b pricing and W exits
    o = {}
    for kind in ("M", "L", "I"):
        Wb, _, _ = RD.trades_of(R, kind, 1.0, "P", "b", True)
        Bb = RD.cell_base(R, kind, 1.0, True, "b")
        o[f"{kind}_b_pricing"] = dict(D=r1(D_of(Wb, Bb)[0]), n_wall=len(Wb), by_day=boot(Wb.assign(), Bb, "day", n=1000))
    OUT["G_b"] = o
    print("G_b", json.dumps(o), flush=True)
    json.dump(OUT, open(outp, "w"), default=lambda x: None)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
