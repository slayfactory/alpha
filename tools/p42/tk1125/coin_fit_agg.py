"""TK-1125 per-coin walk-forward fit: the aggregation (selection by the last 8 earlier windows, the per-coin table, the class tables, the controls, the report). See coin_fit.py for the definitions."""
import datetime as dt
import glob
import os
import sys

import numpy as np
import pandas as pd

import coin_fit as cf
from coin_fit import AI, KNOWN, MEVAL, MINEVAL, MINKNOWN, NVAR, POS, POST, VNAMES

CLSN = {0: "A", 1: "B", 2: "C"}
NSHUF = 4000


def hms4(ms):
    return (dt.datetime(1970, 1, 1) + dt.timedelta(milliseconds=int(ms)) + dt.timedelta(hours=4)).strftime("%d.%m.%Y %H:%M:%S")


def md(df, nd=1):
    cols = list(df.columns)
    out = ["| " + " | ".join(str(c) for c in cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        cells = []
        for c in cols:
            v = r[c]
            if isinstance(v, (float, np.floating)):
                cells.append("" if v != v else (f"{v:,.{nd}f}".replace(",", " ")))
            else:
                cells.append(str(v))
        out.append("| " + " | ".join(cells) + " |")
    return "\n".join(out)


def load(attrs_path, s2dir):
    z = np.load(attrs_path, allow_pickle=True)
    A = pd.DataFrame(z["M"], columns=[str(c) for c in z["cols"]])
    syms = z["syms"]
    A["sym"] = [str(syms[int(c)]) for c in A["coin"]]
    Ws, Ts, off = [], [], 0
    for f in sorted(glob.glob(f"{s2dir}/shard*.npz")):
        s = np.load(f, allow_pickle=True)
        W, T = s["W"], s["T"].copy()
        if len(T):
            T[:, 0] += off
        off += len(W)
        Ws.append(W)
        Ts.append(T)
    W = pd.DataFrame(np.concatenate(Ws), columns=list(cf.WCOLS))
    T = np.concatenate(Ts)
    return A, W, T


def window_sums(W, T):
    nw = len(W)
    nf, usd, usd_bs, nto, nmk, usd_l, usd_s, nf_bs = (np.zeros((nw, NVAR)) for _ in range(8))
    w = T[:, 0].astype(int)
    v = T[:, 1].astype(int)
    sd = T[:, 2]
    net = T[:, 9]
    how = T[:, 8]
    d = net * POS / 1e4
    bs = W["burst_side"].to_numpy()[w]
    np.add.at(nf, (w, v), 1)
    np.add.at(usd, (w, v), d)
    m = sd == bs
    np.add.at(usd_bs, (w[m], v[m]), d[m])
    np.add.at(nf_bs, (w[m], v[m]), 1)
    np.add.at(nto, (w[how == 2], v[how == 2]), 1)
    np.add.at(nmk, (w[how == 0], v[how == 0]), 1)
    np.add.at(usd_l, (w[sd > 0], v[sd > 0]), d[sd > 0])
    np.add.at(usd_s, (w[sd < 0], v[sd < 0]), d[sd < 0])
    return dict(nf=nf, nf_bs=nf_bs, usd=usd, usd_bs=usd_bs, nto=nto, nmk=nmk, usd_l=usd_l, usd_s=usd_s)


def choose(pool_tl, pool_idx, S, D):
    """The fit at decision D: the last MEVAL earlier burst windows (last event + 20 min <= D) -> (variant 0..3 or -1, scores (4,), n_eval, best even if <= 0)."""
    m = np.nonzero(pool_tl + KNOWN <= D)[0]
    m = m[-MEVAL:]
    if len(m) < MINEVAL:
        return None, np.full(4, np.nan), len(m), None
    sc = S[pool_idx[m], :4].sum(axis=0)
    b = int(np.argmax(sc))
    return (b if sc[b] > 0 else -1), sc, len(m), b


def predict_class(cls, tl, D):
    kn = (tl + KNOWN <= D) & np.isfinite(cls)
    if kn.sum() < 3:
        return np.nan, np.zeros(3)
    cnt = np.bincount(cls[kn].astype(int), minlength=3).astype(float)
    top = cnt.max()
    tied = np.nonzero(cnt == top)[0]
    if len(tied) == 1:
        return float(tied[0]), cnt
    last = cls[kn][-1]                                    # ties: the class of the most recent known burst
    return float(last if int(last) in tied else tied[0]), cnt


def main(argv):
    attrs_path, s2dir, outd = argv[0], argv[1], argv[2]
    os.makedirs(outd, exist_ok=True)
    A, W, T = load(attrs_path, s2dir)
    S = window_sums(W, T)
    # attrs row of (coin, k)
    A["row"] = np.arange(len(A))
    first = A.groupby("coin")["row"].min()
    W["arow"] = [int(first[int(c)] + int(k)) for c, k in zip(W["coin"], W["k"])]
    rng = np.random.default_rng(cf.SEED)
    cls_all = A["cls"].to_numpy()
    tl_all = A["t_last"].to_numpy()
    rows, ctl = [], []
    reasons = {"no ladder (< 2 earlier)": 0, "< 5 earlier known": 0, "tape gap / short": 0, "< 3 evaluation windows": 0}
    for c, g in W.groupby("coin"):
        a = A[A["coin"] == c]
        cls, tl = a["cls"].to_numpy(), a["t_last"].to_numpy()
        bw = g[g["kind"] == 0].sort_values("t_first")
        pool = bw[(bw["status"] == 0) & (bw["n_known"] >= 2)]
        pool_tl, pool_idx = pool["t_last"].to_numpy(), pool.index.to_numpy()
        for kind, gg in ((0, bw), (1, g[g["kind"] == 1].sort_values("t_first"))):
            for w, r in gg.iterrows():
                if r["status"] == -1:
                    if kind == 0:
                        reasons["no ladder (< 2 earlier)"] += 1
                    continue
                if r["n_known"] < MINKNOWN:
                    if kind == 0:
                        reasons["< 5 earlier known"] += 1
                    continue
                if r["status"] != 0:
                    if kind == 0:
                        reasons["tape gap / short"] += 1
                    continue
                D = r["D"]
                vf, sc, ne, best = choose(pool_tl, pool_idx, S["usd"], D)
                if vf is None:
                    if kind == 0:
                        reasons["< 3 evaluation windows"] += 1
                    continue
                pc, cnt = predict_class(cls, tl, D)
                k = int(r["k"])
                ar = a.iloc[k]
                kn_all = (tl_all + KNOWN <= D) & np.isfinite(cls_all)
                gcnt = np.bincount(cls_all[kn_all].astype(int), minlength=3)
                rec = dict(coin=int(c), sym=ar["sym"], kind=kind, k=k, w=w, D=D, t_first=r["t_first"], t_ext=ar["t_ext"], side=ar["side"], depth_pct=ar["depth_pct"], depth_sig=ar["depth_sig"], cls=ar["cls"],
                           t_half=ar["t_half"], pred=pc, nA=cnt[0], nB=cnt[1], nC=cnt[2], pooled_pred=float(np.argmax(gcnt)) if gcnt.sum() else np.nan, fit=vf, best=best, n_eval=ne, n_known=r["n_known"],
                           shift=r["shift_days"], r60=ar["r60"], cont300=ar["cont300"], cont600=ar["cont600"], date=dt.datetime(1970, 1, 1) + dt.timedelta(milliseconds=float(r["t_first"])))
                for v in range(NVAR):
                    rec[f"usd{v}"], rec[f"bs{v}"], rec[f"nf{v}"], rec[f"to{v}"] = S["usd"][w, v], S["usd_bs"][w, v], S["nf"][w, v], S["nto"][w, v]
                    rec[f"nb{v}"] = S["nf_bs"][w, v]
                    rec[f"L{v}"], rec[f"S{v}"] = S["usd_l"][w, v], S["usd_s"][w, v]
                for v in range(4):
                    rec[f"sc{v}"] = sc[v]
                (rows if kind == 0 else ctl).append(rec)
    B = pd.DataFrame(rows)
    C = pd.DataFrame(ctl)

    def apply(df):
        v = df["fit"].to_numpy().astype(int)
        idx = np.arange(len(df))
        df["fit_usd"] = np.where(v >= 0, np.array([[df[f"usd{j}"].iloc[i] for j in range(4)] for i in idx])[idx, np.maximum(v, 0)] if len(df) else 0, 0.0)
        df["fit_bs"] = np.where(v >= 0, np.array([[df[f"bs{j}"].iloc[i] for j in range(4)] for i in idx])[idx, np.maximum(v, 0)] if len(df) else 0, 0.0)
        df["fit_nf"] = np.where(v >= 0, np.array([[df[f"nf{j}"].iloc[i] for j in range(4)] for i in idx])[idx, np.maximum(v, 0)] if len(df) else 0, 0.0)
        df["fit_to"] = np.where(v >= 0, np.array([[df[f"to{j}"].iloc[i] for j in range(4)] for i in idx])[idx, np.maximum(v, 0)] if len(df) else 0, 0.0)
        b = df["best"].to_numpy().astype(int)
        df["forced_usd"] = np.array([df[f"usd{j}"].iloc[i] for i, j in zip(idx, b)]) if len(df) else 0
        # the class rule: predicted A -> v0, C -> v3, B / unknown -> stand aside
        cr = np.where(df["pred"] == 0, 0, np.where(df["pred"] == 2, 3, -1))
        df["cr"] = cr
        df["cr_usd"] = np.array([df[f"usd{j}"].iloc[i] if j >= 0 else 0.0 for i, j in zip(idx, cr)]) if len(df) else 0
        df["cr_nf"] = np.array([df[f"nf{j}"].iloc[i] if j >= 0 else 0.0 for i, j in zip(idx, cr)]) if len(df) else 0
        return df

    B, C = apply(B), apply(C)
    B.to_csv(f"{outd}/bursts-traded.csv", index=False)
    C.to_csv(f"{outd}/controls.csv", index=False)

    # ---------------------------------------------------------------- per coin
    pc = []
    for c, g in B.groupby("sym"):
        gc = C[C["sym"] == c]
        last = g.sort_values("t_first").iloc[-1]
        ncl = last["nA"] + last["nB"] + last["nC"]
        ok_pred = g[np.isfinite(g["pred"]) & np.isfinite(g["cls"])]
        mode_r = int(((g["fit"] == 0) | (g["fit"] == 1)).sum())
        mode_v = int(((g["fit"] == 2) | (g["fit"] == 3)).sum())
        pc.append(dict(coin=c, bursts=len(g), aside=int((g["fit"] < 0).sum()), resting=mode_r, virtual=mode_v, fills=g["fit_nf"].sum(), usd=g["fit_usd"].sum(), usd_burst_side=g["fit_bs"].sum(),
                       shared=g["usd4"].sum(), class_rule=g["cr_usd"].sum(), forced=g["forced_usd"].sum(), v0=g["usd0"].sum(), v2=g["usd2"].sum(), v3=g["usd3"].sum(), touch_fill_v5=g["usd5"].sum(), timeouts=g["fit_to"].sum(),
                       shareA=last["nA"] / ncl if ncl else np.nan, shareB=last["nB"] / ncl if ncl else np.nan, shareC=last["nC"] / ncl if ncl else np.nan,
                       hits=int((ok_pred["pred"] == ok_pred["cls"]).sum()), n_pred=len(ok_pred), ctl_n=len(gc), ctl_usd=gc["fit_usd"].sum(), ctl_fills=gc["fit_nf"].sum(),
                       t_half_med=pd.to_numeric(g["t_half"], errors="coerce").median(), depth_pct_med=g["depth_pct"].median()))
    P = pd.DataFrame(pc).sort_values("usd", ascending=False).reset_index(drop=True)
    P["up"] = np.where(P["usd"] > 0, "up", np.where(P["usd"] < 0, "down", "flat"))
    P["vs_shared"] = np.where(P["usd"] > P["shared"], "above", np.where(P["usd"] < P["shared"], "below", "equal"))
    P.to_csv(f"{outd}/per-coin.csv", index=False)

    # ---------------------------------------------------------------- the class prediction
    ok = B[np.isfinite(B["pred"]) & np.isfinite(B["cls"])].copy()
    pa, pr = ok["cls"].astype(int).to_numpy(), ok["pred"].astype(int).to_numpy()
    cont = np.zeros((3, 3), int)
    np.add.at(cont, (pr, pa), 1)
    hits = int((pa == pr).sum())
    pooled_hits = int((ok["pooled_pred"].astype(int).to_numpy() == pa).sum())
    shuf = np.array([(rng.permutation(pr) == pa).sum() for _ in range(NSHUF)])
    p_hits = float((shuf >= hits).mean())
    auc = {}
    for ci, nm in ((0, "A"), (1, "B")):
        share = (ok[f"n{nm}"] / (ok["nA"] + ok["nB"] + ok["nC"])).to_numpy()
        act = (pa == ci)
        rk = pd.Series(share).rank().to_numpy()
        npos, nneg = act.sum(), (~act).sum()
        a0 = (rk[act].sum() - npos * (npos + 1) / 2) / (npos * nneg) if npos and nneg else np.nan
        sh = np.array([(lambda a_: (rk[a_].sum() - npos * (npos + 1) / 2) / (npos * nneg))(rng.permutation(act)) for _ in range(NSHUF)]) if npos and nneg else np.zeros(1)
        auc[nm] = (a0, float((sh >= a0).mean()), npos, float(np.mean(sh)))
    ok["month"] = pd.to_datetime(ok["date"]).dt.strftime("%Y-%m").to_numpy()
    shareA = (ok["nA"] / (ok["nA"] + ok["nB"] + ok["nC"])).to_numpy()
    rkA = pd.Series(shareA).rank().to_numpy()
    actA = (pa == 0)
    mo = ok["month"].to_numpy()
    idx_by_month = [np.nonzero(mo == m_)[0] for m_ in np.unique(mo)]
    nposA, nnegA = actA.sum(), (~actA).sum()
    shm = []
    for _ in range(NSHUF):
        lab = actA.copy()
        for ix_ in idx_by_month:
            lab[ix_] = rng.permutation(actA[ix_])
        shm.append((rkA[lab].sum() - nposA * (nposA + 1) / 2) / (nposA * nnegA))
    shm = np.array(shm)
    auc_month = (auc["A"][0], float(shm.mean()), float((shm >= auc["A"][0]).mean()))
    # the coins' own share against the other coins' share at the same date: the predicted-A bursts hit A on x % against y % for the rest
    pA_hit = (actA[pr == 0]).mean() if (pr == 0).any() else np.nan
    nA_hit = (actA[pr != 0]).mean()
    # trades of the traded burst windows, each attributed to the burst whose span holds its entry (5 min before the first event .. 10 min after the last, the burst's side), else «background»
    wsel = B["w"].to_numpy()
    in_tr = np.zeros(len(W), bool)
    in_tr[wsel] = True
    TT = pd.DataFrame(dict(w=T[:, 0].astype(int), vid=T[:, 1].astype(int), sd=T[:, 2], rung=T[:, 3].astype(int), t_in=T[:, 4], t_out=T[:, 6], how=T[:, 8].astype(int), usd=T[:, 9] * POS / 1e4))
    TT = TT[in_tr[TT["w"].to_numpy()]].copy()
    TT["coin"] = W["coin"].to_numpy()[TT["w"].to_numpy()].astype(int)
    TT["burst"] = -1
    arow_all = np.arange(len(A))
    for c_, g_ in TT.groupby("coin"):
        a_ = A[A["coin"] == c_]
        tf_, tl_, sdd_ = a_["t_first"].to_numpy(), a_["t_last"].to_numpy(), a_["side"].to_numpy()
        j0 = np.searchsorted(tf_ - 300_000, g_["t_in"].to_numpy(), side="right") - 1
        asg = np.full(len(g_), -1)
        anyspan = np.zeros(len(g_), bool)
        for off in range(4):
            jj = j0 - off
            jc = np.maximum(jj, 0)
            inspan = (jj >= 0) & (g_["t_in"].to_numpy() <= tl_[jc] + POST)
            anyspan |= inspan
            okj = inspan & (asg < 0) & (g_["sd"].to_numpy() == sdd_[jc])
            asg = np.where(okj, a_["row"].to_numpy()[jc], asg)
        TT.loc[g_.index, "burst"] = asg
        TT.loc[g_.index, "anyspan"] = anyspan
    cls_of = np.where(TT["burst"].to_numpy() >= 0, A["cls"].to_numpy()[np.maximum(TT["burst"].to_numpy(), 0)], np.nan)
    TT["lab"] = np.where(TT["burst"] < 0, np.where(TT["anyspan"].astype(bool), "other side inside a burst span", "outside every burst span"), np.where(np.isfinite(cls_of), np.array(["A", "B", "C"])[np.nan_to_num(cls_of).astype(int)], "unclassified"))
    wl = []
    nb_cls = {"A": 0, "B": 0, "C": 0}
    for lab in ("A", "B", "C", "unclassified", "other side inside a burst span", "outside every burst span"):
        row = dict(attributed_to=lab, bursts=int(TT.loc[TT["lab"] == lab, "burst"].nunique()) if lab in ("A", "B", "C", "unclassified") else 0)
        for v in range(4):
            m = (TT["lab"] == lab) & (TT["vid"] == v)
            row[f"v{v} fills"] = int(m.sum())
            row[f"v{v} $"] = float(TT.loc[m, "usd"].sum())
        wl.append(row)
    WL = pd.DataFrame(wl)
    # was the wick's own extreme filled (a fill on the burst's side within 2 s of its extreme; virtual: the entry 0 - 10 s after it)
    wfrows = []
    sets = (("v0 resting: a fill within 2 s of the extreme", 0, -2000, 2000), ("v5 touch-fill: a fill within 2 s of the extreme", 5, -2000, 2000), ("v2 virtual: the entry 0 - 10 s after the extreme", 2, 0, 10000))
    TTall = pd.DataFrame(dict(w=T[:, 0].astype(int), vid=T[:, 1].astype(int), sd=T[:, 2], t_in=T[:, 4]))
    TTall = TTall[in_tr[TTall["w"].to_numpy()]]
    TTall["coin"] = W["coin"].to_numpy()[TTall["w"].to_numpy()].astype(int)
    hit = {nm: np.zeros(len(B), bool) for nm, *_ in sets}
    for c_, g_ in B.groupby("coin"):
        tt_ = TTall[TTall["coin"] == c_]
        for nm, vv, lo, hi in sets:
            x = tt_[tt_["vid"] == vv]
            xt, xs = x["t_in"].to_numpy(), x["sd"].to_numpy()
            o_ = np.argsort(xt)
            xt, xs = xt[o_], xs[o_]
            for ii, (te_, sd_) in zip(g_.index, zip(g_["t_ext"], g_["side"])):
                i1_, i2_ = np.searchsorted(xt, [te_ + lo, te_ + hi + 1])
                hit[nm][ii] = bool((xs[i1_:i2_] == sd_).any())
    for nm, vv, lo, hi in sets:
        row = dict(reading=nm)
        for ci in (0, 1, 2):
            m = (B["cls"] == ci).to_numpy()
            row[f"{CLSN[ci]} ({int(m.sum())} bursts)"] = int(hit[nm][m].sum())
        wfrows.append(row)
    WF = pd.DataFrame(wfrows)
    # the A leg of the class rule (predicted A -> resting f 1) per coin, by month, concentration
    aleg = B[B["pred"] == 0].copy()
    aleg["month"] = pd.to_datetime(aleg["date"]).dt.strftime("%Y-%m")
    acoin = aleg.groupby("sym").agg(bursts=("k", "size"), fills=("nf0", "sum"), usd=("usd0", "sum"), usd_burst_side=("bs0", "sum"), actual_A=("cls", lambda x: int((x == 0).sum()))).sort_values("usd", ascending=False).reset_index()
    amonth = aleg.groupby("month").agg(bursts=("k", "size"), fills=("nf0", "sum"), usd=("usd0", "sum")).reset_index()
    acoin_sorted = acoin["usd"].to_numpy()
    aleg_stat = dict(n=len(aleg), coins=len(acoin), usd=float(aleg["usd0"].sum()), fills=float(aleg["nf0"].sum()), up=int((acoin["usd"] > 0).sum()), down=int((acoin["usd"] < 0).sum()),
                     top3=float(acoin_sorted[:3].sum()), without_top3=float(acoin_sorted[3:].sum()), months_pos=int((amonth["usd"] > 0).sum()), months=len(amonth))
    # a within-coin permutation of the fit assignments (the same mode mix and the same stand-aside count of every coin, the timing broken)
    U = np.column_stack([B[f"usd{j}"].to_numpy() for j in range(4)] + [np.zeros(len(B))])
    fv = B["fit"].to_numpy().astype(int)
    fv = np.where(fv < 0, 4, fv)
    groups = [np.nonzero((B["sym"] == c_).to_numpy())[0] for c_ in B["sym"].unique()]
    real = float(U[np.arange(len(B)), fv].sum())
    perm_tot = np.empty(2000)
    for q in range(2000):
        tot_q = 0.0
        for gi in groups:
            tot_q += U[gi, rng.permutation(fv[gi])].sum()
        perm_tot[q] = tot_q
    from scipy.stats import spearmanr
    pers = []
    for j in range(4):
        sc_, us_ = B[f"sc{j}"].to_numpy(), B[f"usd{j}"].to_numpy()
        rho = spearmanr(sc_, us_)[0]
        pers.append(dict(variant=VNAMES[j], spearman_earlier8_vs_next=rho, p_next_positive_after_positive=float((us_[sc_ > 0] > 0).mean()) if (sc_ > 0).any() else np.nan, n_after_positive=int((sc_ > 0).sum()),
                         p_next_positive_after_nonpositive=float((us_[sc_ <= 0] > 0).mean()) if (sc_ <= 0).any() else np.nan, n_after_nonpositive=int((sc_ <= 0).sum()), usd_after_positive=float(us_[sc_ > 0].sum()), usd_after_nonpositive=float(us_[sc_ <= 0].sum())))
    PERS = pd.DataFrame(pers)
    perm = dict(real=real, p5=float(np.percentile(perm_tot, 5)), p50=float(np.percentile(perm_tot, 50)), p95=float(np.percentile(perm_tot, 95)), p_ge=float((perm_tot >= real).mean()))
    # ---------------------------------------------------------------- position level of the fit (chosen variant in the traded burst windows)
    fitv = np.full(len(W), -2)
    fitv[B["w"].to_numpy()] = B["fit"].to_numpy().astype(int)
    wi, vi = T[:, 0].astype(int), T[:, 1].astype(int)
    pm = fitv[wi] == vi
    PT = T[pm]
    pusd = PT[:, 9] * POS / 1e4
    coin_of_w = W["coin"].to_numpy()[PT[:, 0].astype(int)].astype(int)
    pos = dict(n=len(PT), wins=int((pusd > 0).sum()), wins_usd=float(pusd[pusd > 0].sum()), mins=int((pusd <= 0).sum()), mins_usd=float(pusd[pusd <= 0].sum()),
               to_n=int((PT[:, 8] == 2).sum()), to_usd=float(pusd[PT[:, 8] == 2].sum()), net=float(pusd.sum()), top3=float(np.sort(pusd)[-3:].sum()), bot3=float(np.sort(pusd)[:3].sum()))
    byrung = pd.DataFrame([dict(rung=f"{int(r) + 1} of 5 (quantile {cf.QS[int(r)] * 100:.0f} %)", fills=int((PT[:, 3] == r).sum()), usd=float(pusd[PT[:, 3] == r].sum()), timeouts=int(((PT[:, 3] == r) & (PT[:, 8] == 2)).sum())) for r in range(5)])
    byside = pd.DataFrame([dict(side=nm, fills=int((PT[:, 2] == sdv).sum()), usd=float(pusd[PT[:, 2] == sdv].sum())) for nm, sdv in (("long (buy under)", 1.0), ("short (sell over)", -1.0))])
    byhow = pd.DataFrame([dict(exit=nm, fills=int((PT[:, 8] == h).sum()), usd=float(pusd[PT[:, 8] == h].sum())) for nm, h in (("maker at the target", 0), ("taker at arming", 1), ("time-out 600 s", 2), ("end of tape", 3))])
    cs = pd.Series(pusd).groupby(coin_of_w).sum().sort_values()
    pos["coin_top3"] = float(cs.iloc[-3:].sum())
    pos["coin_bot3"] = float(cs.iloc[:3].sum())
    # ---------------------------------------------------------------- money by class (burst side) with a label shuffle
    def money_by(lab, name, df=None):
        df = B if df is None else df
        out = []
        for ci in (0, 1, 2):
            m = (df[lab] == ci).to_numpy()
            row = dict(cls=CLSN[ci], bursts=int(m.sum()))
            for v in range(4):
                row[f"v{v} fills"] = df.loc[m, f"nf{v}"].sum()
                row[f"v{v} $ both sides"] = df.loc[m, f"usd{v}"].sum()
                row[f"v{v} $ burst side"] = df.loc[m, f"bs{v}"].sum()
            row["fit $ both sides"] = df.loc[m, "fit_usd"].sum()
            row["fit $ burst side"] = df.loc[m, "fit_bs"].sum()
            out.append(row)
        return pd.DataFrame(out)

    byact = WL
    bypred = money_by("pred", "predicted")
    ctlpred = money_by("pred", "predicted", C)
    nullrows = []
    for ci in (0, 1, 2):
        m = (B["cls"] == ci).to_numpy()
        n = int(m.sum())
        valid = np.isfinite(B["cls"].to_numpy())
        idx = np.nonzero(valid)[0]
        for v in range(4):
            vals = B[f"bs{v}"].to_numpy()
            obs = vals[m].sum()
            sh = np.array([vals[rng.choice(idx, n, replace=False)].sum() for _ in range(NSHUF)])
            nullrows.append(dict(cls=CLSN[ci], variant=VNAMES[v], n=n, observed=obs, null_p5=np.percentile(sh, 5), null_p50=np.percentile(sh, 50), null_p95=np.percentile(sh, 95), p_ge=float((sh >= obs).mean())))
    NL = pd.DataFrame(nullrows)
    # the other way: from +60 s the price still < 50 % back, enter with the break, exit at +300 s / +600 s, 2 taker fees
    cm = A[np.isfinite(A["cls"])].copy()
    cm["knownB"] = cm["r60"] < 0.5
    ow = []
    for nm, m in (("class B (the rule at 300 s)", cm["cls"] == 1), ("class A", cm["cls"] == 0), ("class C", cm["cls"] == 2)):
        for lab, mm in (("settled < 50 % back at +60 s", m & cm["knownB"]), ("back >= 50 % at +60 s", m & ~cm["knownB"])):
            g = cm[mm]
            ow.append(dict(set=nm, at_60s=lab, bursts=len(g), usd_300=((g["cont300"] - 7.0) * POS / 1e4).sum(), usd_600=((g["cont600"] - 7.0) * POS / 1e4).sum(), positive_300=float((g["cont300"] - 7.0 > 0).mean()) if len(g) else np.nan))
    OW = pd.DataFrame(ow)
    # ---------------------------------------------------------------- the headline sums
    def block(df, col):
        return dict(n=len(df), fills=df["fit_nf" if col == "fit" else "nf4"].sum(), usd=df["fit_usd" if col == "fit" else "usd4"].sum())
    tot = dict(bursts=len(B), aside=int((B["fit"] < 0).sum()), fills=B["fit_nf"].sum(), usd=B["fit_usd"].sum(), shared=B["usd4"].sum(), shared_fills=B["nf4"].sum(), cr=B["cr_usd"].sum(), forced=B["forced_usd"].sum(),
               ctl_n=len(C), ctl_usd=C["fit_usd"].sum(), ctl_fills=C["fit_nf"].sum(), ctl_aside=int((C["fit"] < 0).sum()), v5=B["usd5"].sum(), nf5=B["nf5"].sum(), nf0=B["nf0"].sum(), v0=B["usd0"].sum(),
               to=B["fit_to"].sum())
    # trade-level list of the chosen variant (position rows), without top 3
    mon = B.copy()
    mon["month"] = pd.to_datetime(mon["date"]).dt.strftime("%Y-%m")
    bymonth = mon.groupby("month").agg(bursts=("k", "size"), fills=("fit_nf", "sum"), usd=("fit_usd", "sum"), shared=("usd4", "sum")).reset_index()
    # best / worst 5 coins with one example
    ex = []
    for tag, sub in (("best", P.head(5)), ("worst", P.tail(5).iloc[::-1])):
        for _, r in sub.iterrows():
            g = B[B["sym"] == r["coin"]]
            e = g.loc[g["fit_usd"].idxmax()] if tag == "best" else g.loc[g["fit_usd"].idxmin()]
            ex.append(dict(set=tag, coin=r["coin"], usd_coin=r["usd"], bursts=r["bursts"], example_time_gmt4=hms4(e["t_ext"]), side="down wick (buy)" if e["side"] > 0 else "up wick (sell)", depth_pct=e["depth_pct"], cls=CLSN.get(int(e["cls"]), "?") if np.isfinite(e["cls"]) else "?",
                           mode=("stand aside" if e["fit"] < 0 else VNAMES[int(e["fit"])]), example_usd=e["fit_usd"]))
    EX = pd.DataFrame(ex)
    # ------------------------------------------------------------------------ write the report
    nW = len(W)
    L = []
    L.append("# TK-1125 per-coin walk-forward fit on the wick bursts (seen data 12.12.2025 – 13.11.2026, Binance futures, descriptive, nothing registered)\n")
    L.append("Money in $ of 500 $ positions, fees included (maker 1.4 / taker 3.5 bps a leg), latency 4 ms, no queue (a print at the level is not a fill). Labels: измерено on the tape of srv. The windows are chosen by the outcome (a burst happens in them) — an upper bound; the controls are the same clock hours on days without an event.\n")
    L.append(f"## 1. Scope\n\n- Bursts in the catalogue: {len(A)} on {A['sym'].nunique()} coins; windows simulated: {nW} (kind 0 = burst windows {int((W['kind'] == 0).sum())}, kind 1 = controls {int((W['kind'] == 1).sum())}), 6 variants each, trades {len(T)}.")
    L.append(f"- Traded burst windows (≥ 5 earlier bursts known, ≥ 3 evaluation windows, tape complete): **{tot['bursts']}** on **{B['sym'].nunique()}** coins. Not traded: " + ", ".join(f"{k} {v}" for k, v in reasons.items()) + ".")
    kw = W[(W["kind"] == 0) & (W["status"] == 0)]
    trimmed = kw[kw["entry_from"] > kw["D"]]
    cover = ((np.minimum(trimmed["entry_from"], trimmed["wend"]) - trimmed["D"]) / (trimmed["wend"] - trimmed["D"])).mean() if len(trimmed) else 0.0
    L.append(f"- Overlapping windows of one coin: entries of a window start at the end of the coin's previous window (no position counted twice): {len(trimmed)} of {len(kw)} simulated burst windows were trimmed, on average {cover * 100:.0f} % of their span; {int((trimmed['entry_from'] >= trimmed['wend']).sum())} lay wholly inside the previous window (zero new entries).")
    L.append(f"- Controls (the same fit, the same clock hours on another day without an event): {tot['ctl_n']} windows on {C['sym'].nunique() if len(C) else 0} coins.\n")
    L.append("## 2. The headline sums (not a pooled per-fill average; the per-coin table is section 3)\n")
    L.append(f"- Fit by the last 8 earlier windows, burst windows: **{tot['usd']:,.0f} $** on {tot['fills']:,.0f} fills, {tot['bursts'] - tot['aside']} windows traded and {tot['aside']} stood aside (best earlier sum ≤ 0); {tot['to']:,.0f} fills ended by the 600-s time-out.".replace(",", " "))
    L.append(f"- Shared ladder, the same bursts (resting, f = 1, one ladder for all coins): {tot['shared']:,.0f} $ on {tot['shared_fills']:,.0f} fills. Class rule (A → resting, C → virtual f .5, B aside): {tot['cr']:,.0f} $. The best variant forced even when its earlier sum is ≤ 0: {tot['forced']:,.0f} $.".replace(",", " "))
    L.append(f"- Controls with the same fit: {tot['ctl_usd']:,.0f} $ on {tot['ctl_fills']:,.0f} fills in {tot['ctl_n']} windows ({tot['ctl_aside']} stood aside); per window {tot['ctl_usd'] / max(tot['ctl_n'], 1):,.1f} $ against {tot['usd'] / max(tot['bursts'], 1):,.1f} $ in the burst windows.".replace(",", " "))
    L.append(f"- Queue-free diagnostic (a print AT the level counts as a fill, v5): {tot['nf5']:,.0f} fills / {tot['v5']:,.0f} $ against {tot['nf0']:,.0f} fills / {tot['v0']:,.0f} $ for the strict print-through rule (v0) on the same windows.\n".replace(",", " "))
    L.append(f"- Position level of the fit (burst windows): {pos['n']} positions; wins {pos['wins']} · {pos['wins_usd']:,.0f} $; minuses {pos['mins']} · {pos['mins_usd']:,.0f} $, of them 600-s time-outs {pos['to_n']} · {pos['to_usd']:,.0f} $; NET {pos['net']:,.0f} $; the three best positions {pos['top3']:,.0f} $, the three worst {pos['bot3']:,.0f} $; the three best coins {pos['coin_top3']:,.0f} $, the three worst {pos['coin_bot3']:,.0f} $.".replace(",", " "))
    L.append("\nBy rung, by side, by exit (fit, burst windows):\n")
    L.append(md(byrung, 0) + "\n")
    L.append(md(byside, 0) + "\n")
    L.append(md(byhow, 0) + "\n")
    L.append("By month (fit, burst windows):\n")
    L.append(md(bymonth, 0) + "\n")
    L.append(f"## 3. Per coin ({len(P)} coins; up {int((P['up'] == 'up').sum())}, down {int((P['up'] == 'down').sum())}, flat {int((P['up'] == 'flat').sum())}; the fit above the shared ladder on {int((P['vs_shared'] == 'above').sum())}, below on {int((P['vs_shared'] == 'below').sum())})\n")
    show = P[["coin", "bursts", "aside", "resting", "virtual", "fills", "usd", "usd_burst_side", "shared", "class_rule", "ctl_n", "ctl_usd", "shareA", "shareB", "shareC", "hits", "n_pred", "t_half_med", "depth_pct_med"]].copy()
    for c_ in ("shareA", "shareB", "shareC"):
        show[c_] = show[c_] * 100
    show.columns = ["coin", "bursts", "aside", "resting", "virtual", "fills", "$ fit", "$ burst side", "$ shared", "$ class rule", "ctl n", "$ ctl", "A %", "B %", "C %", "class hits", "of", "t½ med s", "depth % med"]
    L.append(md(show, 1) + "\n")
    L.append("Columns: resting / virtual = the number of bursts for which the fit chose that mode; A / B / C % = the class shares among the coin's earlier bursts at its last traded burst; class hits = the majority class of the earlier bursts equals the actual class of the burst.\n")
    L.append("## 4. Best and worst 5 coins, one example each (time GMT+4)\n")
    L.append(md(EX, 1) + "\n")
    L.append("## 5. Classes A / B / C (thresholds in coin_fit.py: A back ≥ 80 % within 1 s; B settled < 50 % back at 30–60 s and 240–300 s, within 25 % of each other, a 60–300 s range < 50 % of the depth; C the rest)\n")
    cc = A["cls"].value_counts()
    L.append(f"- All {int(cc.sum())} classified bursts: A {int(cc.get(0, 0))}, B {int(cc.get(1, 0))}, C {int(cc.get(2, 0))}.")
    L.append(f"- Does the coin's earlier class predict its next? (traded bursts with a class, {len(ok)}): majority of earlier bursts = actual class on **{hits}** ({hits / max(len(ok), 1) * 100:.1f} %); the all-coin majority at that date on {pooled_hits} ({pooled_hits / max(len(ok), 1) * 100:.1f} %); shuffle of the predictions: mean {shuf.mean():.1f}, p(≥ observed) {p_hits:.3f}.")
    L.append(f"- Share of A among earlier bursts → actual A: AUC {auc['A'][0]:.3f} (shuffle mean {auc['A'][3]:.3f}, p {auc['A'][1]:.3f}, {auc['A'][2]} A bursts). Share of B → actual B: AUC {auc['B'][0]:.3f} (shuffle mean {auc['B'][3]:.3f}, p {auc['B'][1]:.3f}, {auc['B'][2]} B bursts).")
    L.append("- Confusion (rows = predicted, columns = actual A / B / C):\n")
    L.append(md(pd.DataFrame(cont, index=["pred A", "pred B", "pred C"], columns=["act A", "act B", "act C"]).reset_index().rename(columns={"index": ""}), 0) + "\n")
    L.append(f"- Within-month label shuffle (the market-wide months kept): the A-share AUC {auc_month[0]:.3f} against a shuffle mean {auc_month[1]:.3f}, p {auc_month[2]:.3f}. Predicted A (majority of earlier bursts) was A on {pA_hit * 100:.1f} % of its bursts, the others on {nA_hit * 100:.1f} %. The bursts of one coin are not independent: the p-values above are optimistic.")
    L.append("Was the wick's own extreme filled? Bursts with a fill on the burst's side at the extreme itself (±2 s; virtual: the entry within 10 s after it), by actual class:\n")
    L.append(md(WF, 0) + "\n")
    L.append("- Does the money of the last 8 earlier windows predict the next window of the same variant? (the selection signal; windows with a defined fit):\n")
    L.append(md(PERS, 3) + "\n")
    L.append(f"- The fit against its own timing broken (within each coin the chosen variants and the stand-asides permuted over its windows, 2000 draws): real {perm['real']:,.0f} $, draws p5 {perm['p5']:,.0f} · p50 {perm['p50']:,.0f} · p95 {perm['p95']:,.0f} $, share of draws ≥ real {perm['p_ge']:.3f}. The draws keep every coin's own mix of variants and stand-asides, so they carry the coin-level information of the whole period (a look-ahead in the mix): they test the timing, not a random choice.\n".replace(",", " "))
    L.append("Money by the ACTUAL class of the burst (ex post: the class is read from the burst's own future, so A pays the resting trade and B loses it by construction). Every position of the traded windows is attributed to the burst of its side whose span holds its entry (5 min before the first event .. 10 min after the last); a position of the other side inside a burst span and a position outside every span are separate rows; v0 resting f 1, v1 resting f .5, v2 virtual f 1, v3 virtual f .5:\n")
    L.append(md(byact, 0) + "\n")
    L.append("Money by the PREDICTED class (ex ante, from the coin's earlier bursts; both sides and the burst's side):\n")
    L.append(md(bypred, 0) + "\n")
    L.append("The same fit on the CONTROL windows (the same clock hours, no event), by the class predicted at that date:\n")
    L.append(md(ctlpred, 0) + "\n")
    L.append("Label shuffle (the class labels drawn at random among the traded bursts, 4000 draws): observed $ of the class against the draws:\n")
    L.append(md(NL, 0) + "\n")
    L.append(f"The A leg of the class rule (the coin's earlier bursts mostly A -> resting, f 1, both sides; written before the money was seen): {aleg_stat['n']} bursts on {aleg_stat['coins']} coins, {aleg_stat['fills']:,.0f} fills, {aleg_stat['usd']:,.0f} $; coins up {aleg_stat['up']} / down {aleg_stat['down']}; the three best coins {aleg_stat['top3']:,.0f} $, without them {aleg_stat['without_top3']:,.0f} $; months positive {aleg_stat['months_pos']} of {aleg_stat['months']}.\n".replace(",", " "))
    L.append(md(amonth, 0) + "\n")
    L.append(md(acoin.head(15), 0) + "\n")
    L.append("«The other way» (descriptive, every classified burst, not walk-forward): from +60 s with the price still < 50 % back, enter with the break (taker), exit at +300 s / +600 s (taker), 7 bps of fees, $ at 500 $:\n")
    L.append(md(OW, 1) + "\n")
    L.append("## 6. How many variants were tried\n")
    L.append(f"- Per window 6 simulations (v0 – v3 selectable, v4 shared, v5 diagnostic) on {int((W['status'] == 0).sum())} windows = {6 * int((W['status'] == 0).sum())} window-variant runs; per burst the fit chooses among 4 variants + stand aside (last 8 earlier windows), plus the class rule and the shared contrast = 6 readings of the same windows. The constants (gain 0.05, clip 4 sigma, sigma window 1800 s, 5 rungs at 15/30/50/70/85 %, turn 25 %, time-out 600 s, window −60 / +10 min, 8 evaluation windows, class thresholds) were fixed before any money was seen and each tried once.\n")
    open(f"{outd}/report.md", "w", encoding="utf-8").write("\n".join(L))
    byact.to_csv(f"{outd}/class-money-actual.csv", index=False)
    ctlpred.to_csv(f"{outd}/class-money-controls-predicted.csv", index=False)
    WF.to_csv(f"{outd}/wick-filled.csv", index=False)
    PERS.to_csv(f"{outd}/selection-persistence.csv", index=False)
    acoin.to_csv(f"{outd}/a-leg-per-coin.csv", index=False)
    byrung.to_csv(f"{outd}/fit-by-rung.csv", index=False)
    bypred.to_csv(f"{outd}/class-money-predicted.csv", index=False)
    NL.to_csv(f"{outd}/class-money-shuffle.csv", index=False)
    OW.to_csv(f"{outd}/other-way.csv", index=False)
    EX.to_csv(f"{outd}/examples.csv", index=False)
    print("tot", tot)
    print("coins", len(P), "up", int((P["up"] == "up").sum()), "down", int((P["up"] == "down").sum()), "above shared", int((P["vs_shared"] == "above").sum()))
    print("class hits", hits, len(ok), "p", p_hits, "auc", auc)
    print("reasons", reasons)


if __name__ == "__main__":
    main(sys.argv[1:])
