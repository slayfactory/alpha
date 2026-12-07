#!/usr/bin/env python3
"""TK-954: LightGBM with the pressure-robot park, walk-forward only (a test month is predicted by a model trained on windows of earlier days,
the TK-950 rule `day < month start − 1 day`), fixed TK-950 parameters (`model3.PARAMS`, 100 trees, no tuning).

(a) eat:   TK-950 labels a·w2 / a·pt2 on the TK-950 decision frames; feature sets `tk950` (28) vs `park` (28 + the park) vs `parkonly`;
           fires = the first frame per setup with p ≥ θ_q (θ from the inner 75/25 hold-out, as TK-950); precision of the fires (eat within the label
           lead) vs a random decision frame, AUC; importance per family: gain and permutation (Δ AUC when the family's columns are shuffled).
(b) trade: per base trade (571 setups), features at the base entry (last frame ≤ entry of the trade window) and at the touch (last frame ≤ the
           touch part's entry); labels stop / loss (stop or small minus); out-of-sample p per setup (expanding months).
(s) stop-coming: per frame after the base entry until the base exit (trade + touch windows), label = the base trade ends in a stop; walk-forward;
           first frame with p ≥ θ_q → the exit / lot-2 cut moment.
Causal set (amendment to PS-1230): eat test / fire frames and all stop-coming frames are limited to τ ≤ signal + 59,5 s (`CAUSAL`); eat training keeps
all past frames (past months, no future information). The trade model at the touch acts only where lot 2 fills (= the touch), so it stays.

  python3 models.py <f3 prefix> <join.csv> <park prefix> <outdir> [jobs]
"""
import csv
import json
import os
import pickle
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, "/data/tk950/code")
import lightgbm as lgb  # noqa: E402
import model3 as M3  # noqa: E402

G = M3.G
PARAMS = dict(M3.PARAMS)
TREES = M3.TREES
QS = (1, 2, 5)
DAY = M3.DAY
H = {}
# The causal frame set (coordinator 07.12 after the TK-953 critic): frames exist for EVERY setup only up to signal + 59,5 s (the base-trade window
# signal ± 60 s); later frames exist only in setups whose price later reached L (the touch window), and no base stop is a touch setup — a model
# firing after signal + 59,5 s avoids stops by construction. Test / fire frames (eat, stop-coming) and stop-model training frames: τ ≤ signal + 59,5 s.
CAUSAL = 59_500


def auc(y, p):
    y = np.asarray(y, bool)
    n1, n0 = y.sum(), (~y).sum()
    if n1 == 0 or n0 == 0:
        return np.nan
    r = np.argsort(np.argsort(p, kind="mergesort"), kind="mergesort") + 1.0
    return float((r[y].sum() - n1 * (n1 + 1) / 2) / (n1 * n0))


def join_park(prefix):
    z = np.load(f"{prefix}.npz")
    Xp, tp, wp, keys = z["X"], z["tau"], z["win"], [k.split("|") for k in z["keys"]]
    feats = list(z["feats"])
    fam = {}
    for r in csv.DictReader(open(f"{prefix}-features.tsv"), delimiter="\t"):
        fam[r["name"]] = r["family"]
    o = np.argsort(wp, kind="stable")
    Xp, tp, wp = Xp[o], tp[o], wp[o]
    start = np.searchsorted(wp, np.arange(len(keys) + 1))
    kw = {(k, s, int(t)): w for w, (k, s, t) in enumerate(keys)}
    return Xp, tp, start, kw, feats, fam


def park_rows_fast(P):
    """vectorised: the park row of every TK-950 frame (G['ev'], G['tau'])."""
    Xp, tp, start, kw, _, _ = P
    info = G["info"]
    wmap = np.full(len(info), -1, np.int64)
    for j, inf in enumerate(info):
        if "err" in inf:
            continue
        w = kw.get((inf["kind"], inf["key"][0], int(inf["key"][1])))
        if w is not None:
            wmap[j] = w
    w = wmap[G["ev"]]
    ok = w >= 0
    a = np.where(ok, start[np.clip(w, 0, len(start) - 2)], 0)
    b = np.where(ok, start[np.clip(w, 0, len(start) - 2) + 1], 0)
    t0 = np.where(ok, tp[np.clip(a, 0, len(tp) - 1)], 0)
    k = a + (G["tau"] - t0) // 250
    good = ok & (k >= a) & (k < b)
    k = np.where(good, k, 0)
    good &= tp[k] == G["tau"]
    return np.where(good, k, -1)


def last_frame(P, kind, sym, t_in, t):
    """the park row of the last frame with τ ≤ t in the window (kind, sym, t_in); -1 none."""
    Xp, tp, start, kw, _, _ = P
    w = kw.get((kind, sym, int(t_in)))
    if w is None:
        return -1
    a, b = start[w], start[w + 1]
    k = a + int(np.searchsorted(tp[a:b], t, "right")) - 1
    return k if k >= a else -1


# ───────────── (a) eat ─────────────

def fit(Xtr, ytr):
    return lgb.train(PARAMS, lgb.Dataset(Xtr, ytr.astype(float)), num_boost_round=TREES)


def eat_month(arg):
    fset, var, lab, m = arg
    X = H["X"][fset]
    tau, dec, S = G["tau"], G["dec"], G["S"]
    y, use = M3.label(var, lab)
    lim = M3.month_start(m) - DAY
    key = "t_eat01" if var == "b" else "t_eat10"
    eaten_t = np.array([M3.ms(i["day"]) for i in G["info"] if "err" not in i and i[key] is not None])
    if (eaten_t < lim).sum() < 20:
        return None
    train_mask = G["wday"] < lim
    sel = np.array([si for si, s in enumerate(S) if s["mo"] == m])
    test_rows = np.where(np.isin(dec, sel) & use & G["hasP"] & G["causal"])[0]  # causal set only (coordinator 07.12, TK-953 critic)
    if not len(test_rows):
        return None
    tr = train_mask & use & (y >= 0) & ~G["drop"]
    idx = np.where(tr)[0]
    idx = idx[(y[idx] == 1) | (idx % 4 == 0)]
    wt = G["wt"][idx]
    cut = np.quantile(wt, 0.75)
    inner = idx[wt < cut]
    hold = np.where(train_mask & use & (dec >= 0) & G["hasP"] & (G["wt"] >= cut))[0]
    if len(hold) < 100:
        hold = idx[wt >= cut]
    bi = fit(X[inner], y[inner])
    ph = bi.predict(X[hold])
    th = {q: float(np.quantile(ph, 1 - q / 100)) for q in QS}
    b = fit(X[idx], y[idx])
    p = b.predict(X[test_rows])
    gain = b.feature_importance("gain")
    # permutation by family on the test frames with a label (y 0 / 1)
    lab_rows = y[test_rows] >= 0
    yt = y[test_rows][lab_rows] == 1
    base_auc = auc(yt, p[lab_rows])
    perm = {}
    rng = np.random.default_rng(954)
    Xt = X[test_rows][lab_rows].copy()
    for fam, cols in H["fams"][fset].items():
        Xs = Xt.copy()
        pi = rng.permutation(len(Xs))
        Xs[:, cols] = Xt[pi][:, cols]
        perm[fam] = base_auc - auc(yt, b.predict(Xs))
    return dict(m=m, rows=test_rows, p=p, th=th, gain=gain, perm=perm, auc=base_auc, npos=int(y[idx].sum()), ntr=len(idx))


def eat_part(outdir, jobs):
    S = G["S"]
    months = sorted({s["mo"] for s in S})
    args = [(fs, "a", lab, m) for fs in os.environ.get("TK954_FSETS", "tk950,park,parkonly").split(",") for lab in ("w2", "pt2") for m in months]
    raw = f"{outdir}/eat-raw.pkl"  # the monthly models' outputs: a crash after them does not recompute (В-213)
    if os.path.exists(raw):
        R = pickle.load(open(raw, "rb"))
    else:
        with Pool(jobs) as p:
            R = p.map(eat_month, args, chunksize=1)
        pickle.dump(R, open(raw, "wb"))
    res, fires_all, imp = [], {}, {}
    info, tau, ev, dec = G["info"], G["tau"], G["ev"], G["dec"]
    for (fs, var, lab, m), r in zip(args, R):
        if r is None:
            continue
        k = (fs, lab)
        d = fires_all.setdefault(k, {q: {} for q in QS})
        d.setdefault("months", []).append(m)
        o = np.lexsort((tau[r["rows"]], dec[r["rows"]]))
        rows, p = r["rows"][o], r["p"][o]
        for q in QS:
            seen = set()
            for rr, pv in zip(rows, p):
                si = int(dec[rr])
                if si in seen or pv < r["th"][q]:
                    continue
                seen.add(si)
                d[q][si] = int(rr)
        d.setdefault("preds", []).append((r["rows"], r["p"]))
        im = imp.setdefault(k, dict(gain={}, perm={}, n=0, auc=[]))
        im["n"] += 1
        im["auc"].append((m, r["auc"], len(r["rows"])))
        for fam, cols in H["fams"][fs].items():
            im["gain"][fam] = im["gain"].get(fam, 0.0) + float(r["gain"][cols].sum())
            if np.isfinite(r["perm"][fam]):  # a month without a positive test frame has no AUC
                im["perm"][fam] = im["perm"].get(fam, 0.0) + float(r["perm"][fam]) * len(r["rows"])
    # precision of the fires vs a random decision frame (TK-950 predcheck), per year
    lines = []
    for (fs, lab), d in sorted(fires_all.items()):
        lo, hi = (1.5, 2.5) if lab == "pt2" else (0, 2)
        for yr in ("2025", "2026"):
            mset = {m for m in d["months"] if m.startswith(yr)}
            for q in QS:
                rows = [r for si, r in d[q].items() if S[si]["yr"] == yr]
                Ld = [(info[int(ev[r])].get("t_eat10") - int(tau[r])) / 1000 if info[int(ev[r])].get("t_eat10") is not None else None for r in rows]
                hit = np.mean([v is not None and lo < v <= hi for v in Ld]) if Ld else np.nan
                pool = np.where((dec >= 0) & G["causal"] & np.array([S[x]["yr"] == yr and S[x]["mo"] in mset if x >= 0 else False for x in dec]))[0]
                Lp = np.array([(info[int(ev[r])].get("t_eat10") or -10**15) - int(tau[r]) for r in pool]) / 1000
                base = float(np.mean((Lp > lo) & (Lp <= hi))) if len(Lp) else np.nan
                pr = [(rw, pp) for rw, pp in d["preds"]]
                rr_ = np.concatenate([a for a, _ in pr])
                pp_ = np.concatenate([b for _, b in pr])
                yy, _ = M3.label("a", lab)
                selm = np.array([S[int(dec[x])]["yr"] == yr for x in rr_])
                lab_ok = (yy[rr_] >= 0) & selm
                a_ = auc(yy[rr_][lab_ok] == 1, pp_[lab_ok])
                lines.append(dict(fs=fs, lab=lab, yr=yr, q=q, fires=len(rows), hit=float(hit), base=base, lift=float(hit / base) if base else np.nan, auc=a_))
    json.dump(lines, open(f"{outdir}/eat-precision.json", "w"), indent=1, default=float)
    with open(f"{outdir}/eat-precision.md", "w") as fo:
        fo.write("| features | label | year | q % | fires | eat within the lead after a fire | random decision frame | lift | AUC (test frames) |\n|---|---|---|---|---|---|---|---|---|\n")
        for x in lines:
            fo.write(f"| {x['fs']} | {x['lab']} | {x['yr']} | {x['q']} | {x['fires']} | {100 * x['hit']:.1f} % | {100 * x['base']:.2f} % | ×{x['lift']:.1f} | {x['auc']:.3f} |\n")
    with open(f"{outdir}/eat-importance.md", "w") as fo:
        for (fs, lab), im in sorted(imp.items()):
            tg = sum(im["gain"].values())
            npr = sum(n for _, a, n in im["auc"] if np.isfinite(a))
            fo.write(f"\n### {fs} · {lab} — {im['n']} monthly models\n\n| family | gain share | permutation Δ AUC (frames-weighted) |\n|---|---|---|\n")
            for fam in sorted(im["gain"], key=lambda f: -im["gain"][f]):
                fo.write(f"| {fam} | {100 * im['gain'][fam] / tg:.1f} % | {im['perm'].get(fam, np.nan) / npr:+.4f} |\n")
    pickle.dump({k: {"months": d["months"], **{q: {si: int(tau[r]) for si, r in d[q].items()} for q in QS}} for k, d in fires_all.items()},
                open(f"{outdir}/eat-fires.pkl", "wb"))
    return fires_all


# ───────────── (b) trade outcome per base trade ─────────────

def trade_part(P, outdir):
    Xp = P[0]
    S = G["S"]
    J = list(csv.DictReader(open(H["join"])))
    pfeats = P[4]
    rows_e, rows_t = [], []
    for s, r in zip(S, J):
        rows_e.append(last_frame(P, "trade", s["sym"], int(r["t"]), s["b_entry"]))
        rows_t.append(last_frame(P, "tfill", s["sym"], int(r["t_entry"]), int(r["t_entry"])) if s["tf"] else -1)
    rows_e, rows_t = np.array(rows_e), np.array(rows_t)
    nanrow = np.full(Xp.shape[1], np.nan, np.float32)
    XE = np.stack([Xp[k] if k >= 0 else nanrow for k in rows_e])
    XT = np.stack([Xp[k] if k >= 0 else nanrow for k in rows_t])
    out = np.array([s["b_out"] for s in S])
    months = sorted({s["mo"] for s in S})
    mo = np.array([s["mo"] for s in S])
    btime = np.array([s["b_entry"] for s in S])
    res = {}
    for moment, X, have in (("entry", XE, rows_e >= 0), ("touch", XT, rows_t >= 0)):
        for lab, y in (("stop", out == "stop"), ("loss", out != "win")):
            p = np.full(len(S), np.nan)
            th = {}
            gain = np.zeros(X.shape[1])
            for m in months:
                tr = have & (mo < m)
                te = have & (mo == m)
                if tr.sum() < 60 or y[tr].sum() < 5 or not te.any():
                    continue
                idx = np.where(tr)[0]
                o = idx[np.argsort(btime[idx])]
                cut = int(len(o) * 0.75)
                bi = fit(X[o[:cut]], y[o[:cut]])
                ph = bi.predict(X[o[cut:]])
                b = fit(X[idx], y[idx])
                p[te] = b.predict(X[te])
                th[m] = {q: float(np.quantile(ph, 1 - q / 100)) for q in (5, 10, 20)}
                gain += b.feature_importance("gain")
            res[(moment, lab)] = dict(p=p, th=th, gain=gain)
    fams = H["pfam"]
    with open(f"{outdir}/trade-models.md", "w") as fo:
        fo.write("Per base trade, out-of-sample p (expanding months). AUC on the predicted trades per year; gain share by family.\n\n")
        fo.write("| moment | label | year | predicted trades | positives | AUC |\n|---|---|---|---|---|---|\n")
        for (moment, lab), r in res.items():
            y = (out == "stop") if lab == "stop" else (out != "win")
            for yr in ("2025", "2026"):
                ok = np.isfinite(r["p"]) & np.array([s["yr"] == yr for s in S])
                fo.write(f"| {moment} | {lab} | {yr} | {ok.sum()} | {y[ok].sum()} | {auc(y[ok], r['p'][ok]):.3f} |\n")
        for (moment, lab), r in res.items():
            tg = r["gain"].sum() or 1
            fo.write(f"\n### gain by family · {moment} · {lab}\n\n" + " · ".join(
                f"{f} {100 * r['gain'][c].sum() / tg:.0f} %" for f, c in sorted(fams.items(), key=lambda kv: -r["gain"][kv[1]].sum())) + "\n")
    pickle.dump(dict(res={k: dict(p=v["p"], th=v["th"]) for k, v in res.items()}, rows_e=rows_e, rows_t=rows_t), open(f"{outdir}/trade-scores.pkl", "wb"))
    return res


# ───────────── (s) stop coming, per frame after the base entry ─────────────

def stop_part(P, outdir, jobs):
    Xp, tp, start, kw, _, _ = P
    S = G["S"]
    J = list(csv.DictReader(open(H["join"])))
    R, SI = [], []
    for si, (s, r) in enumerate(zip(S, J)):
        for kind, tin in (("trade", int(r["t"])), ("tfill", int(r["t_entry"]) if s["tf"] else None)):
            if tin is None:
                continue
            w = kw.get((kind, s["sym"], tin))
            if w is None:
                continue
            a, b = start[w], start[w + 1]
            t = tp[a:b]
            ok = (t > s["b_entry"]) & (t + 4 < int(r["b_exit"])) & (t <= int(r["t"]) + CAUSAL)  # causal set: frames every setup has
            R.append(np.arange(a, b)[ok])
            SI.append(np.full(ok.sum(), si))
    R, SI = np.concatenate(R), np.concatenate(SI)
    # one row per (setup, τ): the trade window first, the touch window adds frames it alone covers
    key = SI.astype(np.int64) * 10**13 + tp[R]
    _, first = np.unique(key, return_index=True)
    R, SI = R[first], SI[first]
    y = np.array([S[i]["b_out"] == "stop" for i in SI])
    mo = np.array([S[i]["mo"] for i in SI])
    months = sorted(set(mo))
    X = Xp[R]
    fires = {q: {} for q in (2, 5, 10)}
    gain = np.zeros(X.shape[1])
    have = []
    for m in months:
        tr = mo < m
        te = mo == m
        if y[tr].sum() < 200 or not te.any():
            continue
        have.append(m)
        idx = np.where(tr)[0]
        sub = idx[(y[idx]) | (idx % 4 == 0)]
        o = sub[np.argsort(tp[R[sub]])]
        cut = int(len(o) * 0.75)
        bi = fit(X[o[:cut]], y[o[:cut]])
        ph = bi.predict(X[o[cut:]])
        th = {q: float(np.quantile(ph, 1 - q / 100)) for q in fires}
        b = fit(X[sub], y[sub])
        gain += b.feature_importance("gain")
        tei = np.where(te)[0]
        p = b.predict(X[tei])
        o2 = tei[np.lexsort((tp[R[tei]], SI[tei]))]
        pm = dict(zip(tei.tolist(), p.tolist()))
        for q in fires:
            for i in o2:
                si = int(SI[i])
                if si not in fires[q] and pm[int(i)] >= th[q]:
                    fires[q][si] = int(tp[R[i]])
    fams = H["pfam"]
    tg = gain.sum() or 1
    with open(f"{outdir}/stop-model.md", "w") as fo:
        fo.write(f"Frames after the base entry: {len(R)}, setups {len(set(SI.tolist()))}, stop frames {y.sum()}.\n\n")
        for q, f in fires.items():
            if q == "months":
                continue
            for yr in ("2025", "2026"):
                ss = [si for si in f if S[si]["yr"] == yr]
                cnt = {o: sum(S[si]["b_out"] == o for si in ss) for o in ("stop", "loss", "win")}
                tot = {o: sum(1 for s in S if s["yr"] == yr and s["b_out"] == o) for o in ("stop", "loss", "win")}
                fo.write(f"- q {q} % {yr}: fires in {len(ss)} setups — stops {cnt['stop']} of {tot['stop']}, small {cnt['loss']} of {tot['loss']}, wins {cnt['win']} of {tot['win']}\n")
        fo.write("\nGain by family: " + " · ".join(f"{f} {100 * gain[c].sum() / tg:.0f} %" for f, c in sorted(fams.items(), key=lambda kv: -gain[kv[1]].sum())) + "\n")
    fires["months"] = have
    pickle.dump(fires, open(f"{outdir}/stop-fires.pkl", "wb"))
    return fires


def main(prefix, join, park, outdir, jobs=6):
    os.makedirs(outdir, exist_ok=True)
    H["join"] = join
    M3.load(prefix, join)
    sig = np.array([int(r["t"]) for r in csv.DictReader(open(join))], np.int64)
    G["causal"] = np.zeros(len(G["tau"]), bool)
    d = G["dec"] >= 0
    G["causal"][d] = G["tau"][d] <= sig[G["dec"][d]] + CAUSAL
    P = join_park(park)
    Xp, _, _, _, pfeats, fam = P
    k = park_rows_fast(P)
    print(f"TK-950 frames {len(G['tau'])} · with a park row {(k >= 0).sum()} · decision frames {(G['dec'] >= 0).sum()} with park {((G['dec'] >= 0) & (k >= 0)).sum()}", flush=True)
    nan = np.full((1, Xp.shape[1]), np.nan, np.float32)
    PX = np.where((k >= 0)[:, None], Xp[np.clip(k, 0, None)], nan)
    base = G["X"].astype(np.float32)
    n0 = base.shape[1]
    H["X"] = dict(tk950=base, park=np.hstack([base, PX]), parkonly=PX)
    pf = {}
    for i, f in enumerate(pfeats):
        pf.setdefault(fam[f], []).append(i)
    H["pfam"] = {f: np.array(c) for f, c in pf.items()}
    H["fams"] = dict(tk950={"tk950": np.arange(n0)}, park={"tk950": np.arange(n0), **{f: np.array(c) + n0 for f, c in pf.items()}},
                     parkonly={f: np.array(c) for f, c in pf.items()})
    # beside (descriptive, after the prereg looks): the park without the liquidation family (gain 33–42 %, permutation Δ AUC ≤ 0 in the eat models)
    keep = np.array([i for i, f in enumerate(pfeats) if fam[f] != "liq"])
    H["X"]["parknoliq"] = np.hstack([base, PX[:, keep]])
    rem = {f: np.searchsorted(keep, c) + n0 for f, c in pf.items() if f != "liq"}
    H["fams"]["parknoliq"] = {"tk950": np.arange(n0), **rem}
    parts = os.environ.get("TK954_PARTS", "eat,trade,stop").split(",")
    if "eat" in parts:
        eat_part(outdir, jobs)
        print("eat done", flush=True)
    if "trade" in parts:
        trade_part(P, outdir)
        print("trade done", flush=True)
    if "stop" in parts:
        stop_part(P, outdir, jobs)
    print("stop done", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:5], int(sys.argv[5]) if len(sys.argv) > 5 else 6)
