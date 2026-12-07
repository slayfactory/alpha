#!/usr/bin/env python3
"""TK-950 A3 (prereg PS-1225): LightGBM on approach-phase frames, variants a (eat ≤ 10 %), b (eat ≤ 1 %), c (a + wall ≥ p99 of the
coin's bid book), labels point T_eat − 2 s / windows 1, 2, 5 s; walk-forward only (W = expanding monthly, F = frozen 2025 → 2026);
entry = market sell at the first decision frame with p ≥ θ_q + latency 0 / 4 / 10 / 50 / 200 ms; P&L = the ridden part (touch part if
the setup reached L, else the base trade) shifted by the fill difference. Compared with base K5N, the touch line and a random approach entry.

  python3 model3.py <frames prefix> <join.csv> <outdir> [jobs]
"""
import csv
import datetime as dt
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lightgbm as lgb  # noqa: E402
import metrics as M  # noqa: E402

PARAMS = dict(objective="binary", num_leaves=7, max_depth=3, learning_rate=0.03, min_child_samples=15, bagging_fraction=0.8, bagging_freq=1,
              feature_fraction=0.7, lambda_l2=1.0, is_unbalance=True, seed=943, verbose=-1, num_threads=1)
TREES = 100
POS = 2500.0
LATS = (0, 4, 10, 50, 200)
MAIN_LAT = 4
QS = (1, 2, 5)
DYN = os.environ.get("TK950_DYN") == "1"  # amendment 1 (PS-1226): + eating share / speed / acceleration features, a and b × pt2 / w2
VARS = ("a", "b") if DYN else ("a", "b", "c")
LABELS = ("pt2", "w2") if DYN else ("pt2", "w1", "w2", "w5")
DAY = 86_400_000
WIN = 60_000
REPS = 2000
PROXIES = ("A", "B")


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def month_start(m):
    return ms(m + "-01")


G = {}


def load(prefix, join):
    z = np.load(f"{prefix}.npz")
    P = np.load(f"{prefix}-paths.npz")
    info = [json.loads(l) for l in open(f"{prefix}-events.jsonl")]
    X, tau, ev, elig = z["X"], z["tau"], z["ev"], z["elig"]
    J = list(csv.DictReader(open(join)))
    win = {}
    for j, i in enumerate(info):
        if "err" not in i:
            win[(i["kind"], i["key"][0], int(i["key"][1]))] = j
    paths = {}

    def path(j):
        if j not in paths:
            paths[j] = (P[f"{j}_bid_t"], P[f"{j}_bid_px"], P[f"{j}_s_t"], P[f"{j}_s_px"])
        return paths[j]

    def fill(j, F):
        bt, bp, st, sp = path(j)
        i = int(np.searchsorted(bt, F, "right")) - 1
        bid = bp[i] if i >= 0 and bp[i] > 0 else np.inf
        k = int(np.searchsorted(st, F, "right")) - 1
        pr = sp[k] if k >= 0 and st[k] >= F - 100 else np.inf
        v = min(bid, pr)
        return None if not np.isfinite(v) else float(v)

    # setups
    S = []
    for r in J:
        tf = r["t_fill"] == "1"
        s = dict(sym=r["sym"], day=r["day"], mo=r["day"][:7], yr=r["day"][:4], b_entry=int(r["b_entry"]), b_net=float(r["b_net"]), b_out=r["out"],
                 tf=tf, jt=win.get(("trade", r["sym"], int(r["t"]))), jf=win.get(("tfill", r["sym"], int(r["t_entry"]))) if tf else None)
        if tf:
            s.update(p_entry=int(r["t_entry"]), p_exit=int(r["t_exit"]), p_net=float(r["t_net"]), p_stop=r["t_kind"] == "stop", pj=s["jf"])
        else:
            s.update(p_entry=int(r["b_entry"]), p_exit=int(r["b_exit"]), p_net=float(r["b_net"]), p_stop=r["b_kind"] == "stop", pj=s["jt"])
        s["ref"] = fill(s["pj"], s["p_entry"]) if s["pj"] is not None else None
        s["b_stop"] = r["b_kind"] == "stop"
        jb = s["jt"] if s["jt"] is not None else (s["jf"] if s["jf"] is not None and s["b_entry"] >= info[s["jf"]]["t"] - WIN else None)
        s["bref"] = fill(jb, s["b_entry"]) if jb is not None else None
        S.append(s)

    def price(si, j, t0, lat, proxy):
        """amendment 2: proxy A = the ridden part (PS-1225); B = an entry before the touch rides the base trade. -> (P&L $, stop?)"""
        s = S[si]
        f = fill(j, t0 + lat)
        if f is None or s["ref"] is None:
            return None
        if proxy == "B" and s["tf"] and t0 < s["p_entry"] and s["bref"] is not None:
            return s["b_net"] + POS * (f - s["bref"]) / s["bref"], s["b_stop"]
        return s["p_net"] + POS * (f - s["ref"]) / s["ref"], s["p_stop"]
    # frame -> setup decision mapping (one setup per window; a tfill or trade window belongs to its setup)
    dec_setup = np.full(len(tau), -1, np.int32)
    drop_train = np.zeros(len(tau), bool)
    order = np.argsort(ev, kind="stable")
    starts = np.searchsorted(ev[order], np.arange(len(info) + 1))
    def rows_of(j):
        return order[starts[j]:starts[j + 1]]
    unseen = []
    for si, s in enumerate(S):
        if s["ref"] is None:
            continue
        cut = s["p_entry"] - WIN if s["tf"] and s["jf"] is not None else None
        if s["jt"] is not None:
            rr = rows_of(s["jt"])
            if cut is not None:
                drop_train[rr[tau[rr] >= cut]] = True
            ok = rr[(tau[rr] >= s["b_entry"]) & (tau[rr] + max(LATS) < s["p_exit"]) & ((tau[rr] < cut) if cut is not None else True)]
            dec_setup[ok] = si
        if s["jf"] is not None:
            rr = rows_of(s["jf"])
            ok = rr[(tau[rr] >= s["b_entry"]) & (tau[rr] + max(LATS) < s["p_exit"])]
            dec_setup[ok] = si
        if s["tf"]:
            unseen.append(max(0, (s["p_entry"] - WIN) - (s["b_entry"] + WIN)))
    # P&L per decision frame and latency
    pnl = {pr: np.full((len(tau), len(LATS)), np.nan) for pr in PROXIES}
    stp = {pr: np.zeros(len(tau), bool) for pr in PROXIES}
    for i in np.where(dec_setup >= 0)[0]:
        for pr in PROXIES:
            for li, lat in enumerate(LATS):
                v = price(int(dec_setup[i]), int(ev[i]), int(tau[i]), lat, pr)
                if v is not None:
                    pnl[pr][i, li], stp[pr][i] = v
    if DYN:
        X = np.hstack([X, dyn_feats(X, tau, ev, list(z["feats"]))])
    G["fill"], G["price"] = fill, price
    G.update(X=X, tau=tau, ev=ev, elig=elig, info=info, S=S, dec=dec_setup, drop=drop_train, pnl=pnl, stp=stp, unseen=unseen,
             wday=np.array([ms(info[j]["day"]) for j in ev]), wt=np.array([info[j]["t"] for j in ev]))
    G["hasP"] = ~np.isnan(pnl["A"][:, LATS.index(MAIN_LAT)])


def dyn_feats(X, tau, ev, feats):
    """amendment 1: eaten share, speeds r_0.5 / r_1 / r_2 (% of peak per s; $ per s ÷ normal), acceleration — from the 250 ms frames."""
    zn, pn, zp = X[:, feats.index("ZL_norm")].astype(float), X[:, feats.index("P_norm")].astype(float), X[:, feats.index("ZL_P")].astype(float)
    keyv = ev.astype(np.int64) * 10**13 + tau
    o = np.argsort(keyv)
    ks = keyv[o]

    def at(dtm):
        i = np.searchsorted(ks, keyv - dtm)
        i = np.clip(i, 0, len(ks) - 1)
        ok = ks[i] == keyv - dtm
        return np.where(ok, zn[o[i]], zn)
    out = [1 - np.nan_to_num(zp, nan=1.0)]
    z05 = at(500)
    for w, zw in ((0.5, z05), (1.0, at(1000)), (2.0, at(2000))):
        out.append((zw - zn) / np.maximum(pn, 1e-9) / w)
        out.append((zw - zn) / w)
    z10 = at(1000)
    ra = (z05 - zn) / np.maximum(pn, 1e-9) / 0.5
    rb = (z10 - z05) / np.maximum(pn, 1e-9) / 0.5
    out.append(ra / np.maximum(rb, 0.01))
    return np.nan_to_num(np.column_stack(out), nan=0.0).astype(np.float32)


def label(var, lab):
    """y (1 / 0 / -1 = drop) and the frame mask usable for the variant (frames before the eat; c: eligible)."""
    tau, ev, info = G["tau"], G["ev"], G["info"]
    key = "t_eat01" if var == "b" else "t_eat10"
    T = np.array([info[j].get(key) if info[j].get(key) is not None else -1 for j in range(len(info))], np.int64)[ev]
    w1 = np.array([info[j].get("t", 0) + WIN for j in range(len(info))], np.int64)[ev]
    has = T >= 0
    use = ~has | (tau < T)
    if var == "c":
        use &= G["elig"]
    y = np.zeros(len(tau), np.int8)
    if lab == "pt2":
        y[has & (tau >= T - 2500) & (tau < T - 1500)] = 1
        y[has & (tau >= T - 1500) & (tau < T)] = -1
    else:
        H = int(lab[1:]) * 1000
        y[has & (tau < T) & (T <= tau + H)] = 1
    y[~has & (tau > w1 - 5500)] = -1
    return y, use


def train(Xtr, ytr):
    return lgb.train(PARAMS, lgb.Dataset(Xtr, ytr.astype(float)), num_boost_round=TREES)


def fit_predict(var, lab, train_mask, test_rows):
    """inner 75/25 by window time -> θ quantiles; final model on all training -> predictions on test_rows."""
    y, use = label(var, lab)
    tr = train_mask & use & (y >= 0) & ~G["drop"]
    idx = np.where(tr)[0]
    neg_keep = (y[idx] == 1) | (idx % 4 == 0)
    idx = idx[neg_keep]
    wt = G["wt"][idx]
    cut = np.quantile(wt, 0.75)
    inner_tr = idx[wt < cut]
    hold = np.where(train_mask & use & (G["dec"] >= 0) & G["hasP"] & (G["wt"] >= cut))[0]
    if len(hold) < 100:
        hold = idx[wt >= cut]
    bi = train(G["X"][inner_tr], y[inner_tr])
    ph = bi.predict(G["X"][hold])
    th = {q: float(np.quantile(ph, 1 - q / 100)) for q in QS}
    b = train(G["X"][idx], y[idx])
    return th, b.predict(G["X"][test_rows]), int(y[idx].sum()), len(idx)


def job(arg):
    var, lab = arg
    tau, dec = G["tau"], G["dec"]
    y, use = label(var, lab)
    months = sorted({s["mo"] for s in G["S"]})
    out = {}
    # eaten windows per month (training availability)
    info = G["info"]
    key = "t_eat01" if var == "b" else "t_eat10"
    eaten_t = np.array([ms(i["day"]) for i in info if "err" not in i and i[key] is not None])
    def block(lim, mlist, fires):
        if (eaten_t < lim).sum() < 20:
            return
        sel = np.array([si for si, s in enumerate(G["S"]) if s["mo"] in mlist])
        test_rows = np.where(np.isin(dec, sel) & use & G["hasP"])[0]
        if not len(test_rows):
            return
        th, p, npos, ntr = fit_predict(var, lab, G["wday"] < lim, test_rows)
        o = np.lexsort((tau[test_rows], dec[test_rows]))
        tr_, p_ = test_rows[o], p[o]
        for q in QS:
            seen = set()
            for r, pv in zip(tr_, p_):
                si = int(dec[r])
                if si in seen or pv < th[q]:
                    continue
                seen.add(si)
                fires.setdefault(q, {})[si] = int(r)
        fires.setdefault("months", []).extend(mlist)
        fires.setdefault("train", []).append((mlist[0], npos, ntr, {q: th[q] for q in QS}))

    W, F = {}, {}
    for m in months:
        block(month_start(m) - DAY, [m], W)
    block(ms("2026-01-01") - DAY, [m for m in months if m.startswith("2026")], F)
    out["W"], out["F"] = W, F
    out.pop("F_model", None)
    return (var, lab), out, use


def lines_of(S, fires, li, pr="A"):
    tr = []
    for si, r in fires.items():
        s = S[si]
        pn = float(G["pnl"][pr][r, li])
        if np.isnan(pn):
            continue
        tr.append(dict(t=int(G["tau"][r]) + LATS[li], pnl=pn, out="stop" if G["stp"][pr][r] else ("win" if pn > 0 else "loss"), sym=s["sym"], si=si,
                       wait=(int(G["tau"][r]) - s["b_entry"]) / 1000, arrived=bool(G["X"][r, 27] > 0)))
    return sorted(tr, key=lambda e: e["t"])


def main(prefix, join, outdir, jobs=6):
    os.makedirs(outdir, exist_ok=True)
    load(prefix, join)
    S = G["S"]
    print(f"setups {len(S)} · with ref {sum(s['ref'] is not None for s in S)} · decision frames {(G['dec'] >= 0).sum()} · priced {G['hasP'].sum()} · "
          f"unseen stretch > 0: {sum(u > 0 for u in G['unseen'])} of {len(G['unseen'])} touch setups, median {np.median(G['unseen']) / 1000:.0f} s", flush=True)
    with Pool(jobs) as p:
        R = p.map(job, [(v, l) for v in VARS for l in LABELS], chunksize=1)
    import pickle
    pickle.dump([(k, o) for k, o, _ in R], open(f"{outdir}/fires.pkl", "wb"))
    res = []
    rng = np.random.default_rng(950)
    li4 = LATS.index(MAIN_LAT)
    for (var, lab), out, use in R:
        for mode in ("W", "F"):
            fires = out[mode]
            mset = set(fires.get("months", []))
            for q in QS:
                for pr in PROXIES:
                    fq = fires.get(q, {})
                    rec = dict(var=var, lab=lab, mode=mode, q=q, proxy=pr, years={})
                    for yr in ("2025", "2026"):
                        ms_ = {m for m in mset if m.startswith(yr)}
                        if not ms_:
                            continue
                        fy = {si: r for si, r in fq.items() if S[si]["mo"] in ms_}
                        base = sorted([dict(t=s["b_entry"], pnl=s["b_net"], out=s["b_out"], sym=s["sym"]) for s in S if s["mo"] in ms_], key=lambda e: e["t"])
                        touch = sorted([dict(t=s["p_entry"], pnl=s["p_net"], out="stop" if s["p_stop"] else ("win" if s["p_net"] > 0 else "loss"), sym=s["sym"])
                                        for s in S if s["mo"] in ms_ and s["tf"]], key=lambda e: e["t"])
                        same = [dict(t=S[si]["p_entry"], pnl=S[si]["p_net"], out="stop" if S[si]["p_stop"] else ("win" if S[si]["p_net"] > 0 else "loss")) for si in fy]
                        lat_rows = {}
                        for li, lat in enumerate(LATS):
                            tr = lines_of(S, fy, li, pr)
                            c = M.curve(tr)
                            lat_rows[lat] = dict(lines=M.lines(tr), highs=c[0], gap=c[1], dd=c[2])
                        tr4 = lines_of(S, fy, li4, pr)
                        # random approach control: n random setups of the decision pool, a random decision frame each
                        pool = {}
                        rows = np.where((G["dec"] >= 0) & use & G["hasP"])[0]
                        for r in rows:
                            si = int(G["dec"][r])
                            if S[si]["mo"] in ms_:
                                pool.setdefault(si, []).append(r)
                        keys = list(pool)
                        n = len(fy)
                        pct = p95 = None
                        if n and n <= len(keys):
                            vals = np.empty(REPS)
                            for k in range(REPS):
                                pick = rng.choice(len(keys), n, replace=False)
                                vals[k] = sum(G["pnl"][pr][pool[keys[i]][rng.integers(len(pool[keys[i]]))], li4] for i in pick)
                            Sm = sum(e["pnl"] for e in tr4)
                            pct = 100.0 * float((vals < Sm).mean())
                            p95 = float(np.percentile(vals, 95))
                        cb = M.curve(base)
                        rec["years"][yr] = dict(months=sorted(ms_), n=n, pool=len(keys), lat=lat_rows, base=M.lines(base), base_highs=cb[0], base_gap=cb[1], base_dd=cb[2],
                                                touch=M.lines(touch), same_part=M.lines(same), pct=pct, p95=p95,
                                                wait_med=float(np.median([e["wait"] for e in tr4])) if tr4 else None,
                                                arrived_share=float(np.mean([e["arrived"] for e in tr4])) if tr4 else None,
                                                passed=bool(n) and lat_rows[MAIN_LAT]["lines"]["sum"] > M.lines(base)["sum"] and pct is not None and pct >= 95)
                        with open(f"{outdir}/months-{var}-{lab}-{mode}-q{q}-{pr}-{yr}.md", "w") as fo:
                            fo.write("\n".join(M.table(base, tr4)) + "\n")
                        with open(f"{outdir}/trades-{var}-{lab}-{mode}-q{q}-{pr}-{yr}.csv", "w") as fo:
                            fo.write("time_utc,sym,wait_s,arrived,pnl_4ms,out\n")
                            for e in tr4:
                                fo.write(f"{dt.datetime.fromtimestamp(e['t'] / 1000, dt.timezone.utc):%Y-%m-%d %H:%M:%S},{e['sym']},{e['wait']:.2f},{int(e['arrived'])},{e['pnl']:.2f},{e['out']}\n")
                    rec["passed"] = all(v["passed"] for v in rec["years"].values()) and len(rec["years"]) == 2
                    res.append(rec)
    json.dump(res, open(f"{outdir}/results.json", "w"), indent=1, default=float)
    f = lambda d: f"st {d['stop'][0]} ({d['stop'][1]:+.0f}) sm {d['small'][0]} ({d['small'][1]:+.0f}) w {d['win'][0]} ({d['win'][1]:+.0f}) Σ {d['sum']:+.0f}"  # noqa: E731
    for x in res:
        for yr, v in x["years"].items():
            L4 = v["lat"][MAIN_LAT]
            print(f"{x['var']} {x['lab']} {x['mode']} q{x['q']} {x['proxy']} {yr} n {v['n']}/{v['pool']} | 4ms {f(L4['lines'])} hi {L4['highs']} gap {L4['gap']:.0f} | "
                  f"base {f(v['base'])} | lat Σ " + " ".join(f"{lat}:{v['lat'][lat]['lines']['sum']:+.0f}" for lat in LATS) +
                  f" | pct {v['pct'] if v['pct'] is None else round(v['pct'])} | wait {v['wait_med']} arr {v['arrived_share']} | pass {v['passed']}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 6)
