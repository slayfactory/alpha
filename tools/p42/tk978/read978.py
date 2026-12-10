#!/usr/bin/env python3
"""TK-978 one read (prereg PS-1326, `kb/task/TK-978/prereg.md`): R1 hit share, R2 money of named subsets, R3 old big walls, R4 money
label; gates 3 (base reproduction) and 4 (month-permuted chance line); the primary line = gap-clean fits on gap-clean rows, the full
line beside.

  python3 read978.py gates <out> <tk977 out>        gates 3–4 only (no G set read) → <out>/gates.json
  python3 read978.py read  <out> <tk977 out>        R1–R4 → <out>/read.md, <out>/read.json
The core functions take plain arrays (synth.py drives them with planted data, gate 5).
"""
import glob
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
sys.path.insert(0, os.path.join(HERE, "..", "tk977"))

YEARS = ("2025", "2026")
SEEDS = (1, 2, 3)
SETS_R1 = ("G1", "G2", "G3", "G123")
LINES = ("clean", "full")
NBOOT = 2000
SMALL = -15.0
SIZE = 2500.0
R3_RATES = (0.01, 0.005, 0.001)
R2_FEATS = {"refill30_P": ("high", "high"), "absorb30_P": ("high", "high"), "canc10_lvl_P": ("low", "low"),
            "blink30_rel": ("low", "low"), "ladder30_P": ("high", "low"), "odepth_r30": ("high", "low")}
R2_LINES = (("E 2s", 0, 0), ("E 10s", 0, 1), ("Bc 5min", 2, 3), ("Bc 30min", 2, 4))  # name, TK-977 row, hold index
R4_LINES = R2_LINES[:3]


def key_of(dn, ci, ep):
    return ((np.asarray(dn, np.int64) * 256 + np.asarray(ci, np.int64)) << 24) + np.asarray(ep, np.int64)


def year_of(dn):
    return np.asarray(dn).astype("datetime64[D]").astype("datetime64[Y]").astype(str)


def month_of(dn):
    return np.asarray(dn).astype("datetime64[D]").astype("datetime64[M]").astype(str)


# ---------------------------------------------------------------- loading the score records
def load_rec(out, coins):
    """→ {model key: dict(E=(key, mx, dn), R=(key, rs, y, late, half, dn, coin)), R3 variants under key + '|R3'}."""
    ci = {c: i for i, c in enumerate(coins)}
    acc = {}
    for p in sorted(glob.glob(f"{out}/rec/*/*.npz")):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        z = np.load(p)
        c = ci[sym]
        dn = int(np.datetime64(day, "D").astype(np.int64))
        ep, y, late, half = z["ep"], z["y"], z["late"], z["half"]
        for k in z.files:
            for suf, tag in (("|e", ""), ("|R3e", "|R3")):
                if not k.endswith(suf):
                    continue
                base = k[: -len(suf)]
                pre = base + ("|R3" if tag else "|")
                e_, mx = z[base + ("|R3e" if tag else "|e")], z[base + ("|R3mx" if tag else "|mx")]
                ri, rs = z[base + ("|R3ri" if tag else "|ri")], z[base + ("|R3rs" if tag else "|rs")]
                a = acc.setdefault(base + tag, dict(E=[], R=[]))
                a["E"].append((key_of(dn, c, e_), mx.astype(np.float32), np.full(len(e_), dn, np.int32)))
                a["R"].append((key_of(dn, c, ep[ri]), rs.astype(np.float32), y[ri], late[ri], half[ri], np.full(len(ri), dn, np.int32),
                               np.full(len(ri), c, np.int32)))
                del pre
    out_ = {}
    for k, a in acc.items():
        E = tuple(np.concatenate([x[i] for x in a["E"]]) for i in range(3))
        R = tuple(np.concatenate([x[i] for x in a["R"]]) for i in range(7))
        out_[k] = dict(E=E, R=R)
    return out_


def fitlog(out):
    """{(line, set, seed, month): row of fit.jsonl} (th, floor, AUCs)."""
    r = {}
    for p in glob.glob(f"{out}/m/*/*/fit.jsonl"):
        for x in map(json.loads, open(p)):
            r[(x["line"], x["set"], x["seed"], x["month"])] = x
    return r


# ---------------------------------------------------------------- R1 core
def signals(M, theta):
    """M = dict(E, R) of one model; theta: month -> θ (or ('k', k) = the k-th largest per-episode max of the month).
    → dict of signal arrays (one per episode: the first record with score ≥ θ) + the θ used per month + floor violations."""
    ek, emx, edn = M["E"]
    rk, rs, ry, rl, rh, rdn, rc = M["R"]
    emo, rmo = month_of(edn), month_of(rdn)
    outk, used = [], {}
    for mo, th in theta.items():
        em = emo == mo
        if not em.any():
            continue
        if isinstance(th, tuple):
            k = th[1]
            srt = np.sort(emx[em])[::-1]
            th = float(srt[min(k, len(srt)) - 1]) if k > 0 else np.inf
        used[mo] = th
        m = (rmo == mo) & (rs >= th)
        idx = np.flatnonzero(m)
        _, first = np.unique(rk[idx], return_index=True)
        outk.append(idx[first])
    ii = np.concatenate(outk) if outk else np.zeros(0, np.int64)
    return dict(key=rk[ii], y=ry[ii].astype(bool), late=rl[ii].astype(bool), half=rh[ii].astype(bool), dn=rdn[ii], coin=rc[ii],
                yr=year_of(rdn[ii]), mo=month_of(rdn[ii])), used


def fired(M, theta):
    """k per month = the number of episodes with max score ≥ θ (θ per month)."""
    ek, emx, edn = M["E"]
    emo = month_of(edn)
    return {mo: int(((emo == mo) & (emx >= th)).sum()) for mo, th in theta.items()}


def N_of(S, mask=None, lab="y"):
    m = np.ones(len(S["y"]), bool) if mask is None else mask
    n = int(m.sum())
    return (100.0 * S[lab][m].mean() if n else np.nan), n


def boot_dN(A, B, lab, rng, lo_q, nb=NBOOT):
    """paired calendar-day-block bootstrap of N(A) − N(B) (signals of one year): days resampled jointly → (lo, hi) at the given tail."""
    ud = np.unique(np.r_[A["dn"], B["dn"]])
    ia, ib = np.searchsorted(ud, A["dn"]), np.searchsorted(ud, B["dn"])
    na, ra = np.bincount(ia, None, len(ud)), np.bincount(ia, A[lab].astype(float), len(ud))
    nb_, rb = np.bincount(ib, None, len(ud)), np.bincount(ib, B[lab].astype(float), len(ud))
    k = rng.integers(0, len(ud), (nb, len(ud)))
    d = 100 * (ra[k].sum(1) / np.maximum(na[k].sum(1), 1) - rb[k].sum(1) / np.maximum(nb_[k].sum(1), 1))
    return float(np.quantile(d, lo_q)), float(np.quantile(d, 1 - lo_q))


def top3_out(S, by):
    """mask without the top 3 of `by` (coin or dn) by signal count."""
    u, c = np.unique(S[by], return_counts=True)
    top = u[np.argsort(-c)[:3]]
    return ~np.isin(S[by], top)


def r1_eval(SIG, SIG_own, rng, alpha=0.05 / 4):
    """SIG[(set, seed)] = rank-matched signals (W = W refit at θ_W); SIG_own[(set, seed)] = each set at its own train-only θ.
    → per set: per-year table, per-month ΔN, pass checks, outcome."""
    res = {}
    for set_ in SETS_R1:
        yrs = {}
        for y in YEARS:
            d = {}
            Ns = {sd: N_of(SIG[(set_, sd)], SIG[(set_, sd)]["yr"] == y) for sd in SEEDS}
            Nw = {sd: N_of(SIG[("W", sd)], SIG[("W", sd)]["yr"] == y) for sd in SEEDS}
            Nsh = {sd: N_of(SIG[("shufC", sd)], SIG[("shufC", sd)]["yr"] == y) for sd in SEEDS}
            dN = [Ns[sd][0] - Nw[sd][0] for sd in SEEDS]
            spread = max(v[0] for v in Nw.values()) - min(v[0] for v in Nw.values())
            d["N"] = {sd: Ns[sd] for sd in SEEDS}
            d["N_W"] = {sd: Nw[sd] for sd in SEEDS}
            d["dN"] = dN
            d["dN_mean"] = float(np.mean(dN))
            d["seed_spread_W"] = float(spread)
            d["dN_shufC"] = float(np.mean([Nsh[sd][0] - Nw[sd][0] for sd in SEEDS]))
            cis, cis_late, late_d = [], [], []
            mo_d = {}
            nwo = nwd = []
            for sd in SEEDS:
                A, B = SIG[(set_, sd)], SIG[("W", sd)]
                ya, yb = A["yr"] == y, B["yr"] == y
                Ay = {k: v[ya] for k, v in A.items()}
                By = {k: v[yb] for k, v in B.items()}
                cis.append(boot_dN(Ay, By, "y", rng, alpha / 2) if len(Ay["y"]) and len(By["y"]) else (np.nan, np.nan))
                cis_late.append(boot_dN(Ay, By, "late", rng, alpha / 2) if len(Ay["y"]) and len(By["y"]) else (np.nan, np.nan))
                late_d.append(N_of(Ay, lab="late")[0] - N_of(By, lab="late")[0])
                for mo in np.unique(np.r_[Ay["mo"], By["mo"]]):
                    na_, nb2 = N_of(Ay, Ay["mo"] == mo), N_of(By, By["mo"] == mo)
                    mo_d.setdefault(str(mo), []).append((na_[0] - nb2[0], min(na_[1], nb2[1]), na_[1], na_[0]))
                # top-3 coins / days out (by the W signal counts of that year), applied to both
                mc, md = top3_out(By, "coin"), top3_out(By, "dn")
                topc = np.unique(By["coin"][~mc])
                topd = np.unique(By["dn"][~md])
                nwo = nwo + [N_of(Ay, ~np.isin(Ay["coin"], topc))[0] - N_of(By, mc)[0]]
                nwd = nwd + [N_of(Ay, ~np.isin(Ay["dn"], topd))[0] - N_of(By, md)[0]]
            d["ci"] = cis
            d["dN_late"] = late_d
            d["ci_late"] = cis_late
            d["half_share"] = float(np.mean([SIG[(set_, sd)]["half"][(SIG[(set_, sd)]["yr"] == y) & SIG[(set_, sd)]["y"]].mean()
                                             if ((SIG[(set_, sd)]["yr"] == y) & SIG[(set_, sd)]["y"]).any() else np.nan for sd in SEEDS]))
            d["months"] = {mo: dict(dN=float(np.mean([x[0] for x in v])), n=int(np.mean([x[2] for x in v])), N=float(np.mean([x[3] for x in v])))
                           for mo, v in sorted(mo_d.items())}
            cnt = [v for v in d["months"].values() if v["n"] >= 10]
            d["months_pos"] = [sum(v["dN"] > 0 for v in cnt), len(cnt)]
            d["dN_no_top3_coins"] = float(np.mean(nwo))
            d["dN_no_top3_days"] = float(np.mean(nwd))
            own = [N_of(SIG_own[(set_, sd)], SIG_own[(set_, sd)]["yr"] == y)[0] - N_of(SIG_own[("W", sd)], SIG_own[("W", sd)]["yr"] == y)[0]
                   for sd in SEEDS]
            d["dN_train_only"] = float(np.mean(own))
            d["n_train_only"] = [N_of(SIG_own[(set_, sd)], SIG_own[(set_, sd)]["yr"] == y)[1] for sd in SEEDS]
            nmin = min(v[1] for v in d["N"].values())
            chk = dict(dN_ge5=d["dN_mean"] >= 5, gt_spread=d["dN_mean"] > spread, ci_all=all(c[0] > 0 for c in cis),
                       months=cnt != [] and d["months_pos"][0] >= 2 / 3 * d["months_pos"][1], above_shufC=d["dN_mean"] > d["dN_shufC"],
                       no_top3_coins=d["dN_no_top3_coins"] > 0, no_top3_days=d["dN_no_top3_days"] > 0,
                       late=float(np.mean(late_d)) > 0 and all(c[0] > 0 for c in cis_late), train_only=d["dN_train_only"] > 0)
            d["checks"] = chk
            d["state"] = "blind" if nmin < 100 else ("pass" if all(chk.values()) else "fail")
            yrs[y] = d
        res[set_] = dict(years=yrs, outcome=combine([yrs[y]["state"] for y in YEARS]))
    return res


def combine(states):
    p = [s == "pass" for s in states]
    if all(p):
        return "pass"
    if any(p):
        return "лид, один год (" + ", ".join(y for y, s in zip(YEARS, states) if s == "pass") + ")"
    if any(s == "blind" for s in states):
        return "проверка слепа (" + ", ".join(y for y, s in zip(YEARS, states) if s == "blind") + ")"
    return "fail"


def lines_agree(a, b):
    """primary (clean) and full outcomes → read outcome (disagreement = «не решено»)."""
    if a == b or (a.startswith("лид") and b.startswith("лид") and a == b):
        return a
    if a == "fail" and b == "fail":
        return "fail"
    return f"не решено (gap-clean: {a}; full: {b})"


# ---------------------------------------------------------------- money statistics (TK-977 lines)
def mstats(net, coin=None, tau=None):
    from read import stats  # tk977 read.stats: wins / small / stops n · $, wr, rr, max runs
    return stats(net, coin, tau)


def boot_lo(net, dn, rng, alpha, nb=NBOOT):
    ud, inv = np.unique(dn, return_inverse=True)
    s_, c_ = np.bincount(inv, net), np.bincount(inv)
    k = rng.integers(0, len(ud), (nb, len(ud)))
    bs = s_[k].sum(1) / np.maximum(c_[k].sum(1), 1)
    return float(np.quantile(bs, alpha / 2)), float(np.quantile(bs, 1 - alpha / 2))


def money_line(net, net200, spread, dn, coin, tau, rng, alpha):
    """one set of taken trades → per year / month stats, checks of the TK-977 rule, the 200-ms line, maker lines, В-268 line."""
    r = {}
    yr, mo = year_of(dn), month_of(dn)
    for y in YEARS:
        m = (yr == y) & np.isfinite(net)
        d = mstats(net[m], coin[m], tau[m])
        if d["n"] == 0:
            r[y] = dict(n=0, state="blind")
            continue
        d["net200"] = float(np.nanmean(net200[m])) if np.isfinite(net200[m]).any() else None
        d["maker_exit"] = float((net[m] + 2.1).mean())
        d["maker_bound"] = float((net[m] + 4.2 + 2 * spread[m]).mean())
        d["ci"] = boot_lo(net[m], dn[m], rng, alpha)
        months = {}
        for mm in np.unique(mo[m]):
            k = m & (mo == mm)
            s = mstats(net[k])
            months[str(mm)] = dict(n=s["n"], mean=s["mean"], usd=s["usd"], wins=[s["wins_n"], s["wins_usd"]], small=[s["small_n"], s["small_usd"]],
                                   stops=[s["stops_n"], s["stops_usd"]])
        d["months"] = months
        cnt = [v for v in months.values() if v["n"] >= 10]
        d["months_pos"] = [sum(v["mean"] > 0 for v in cnt), len(cnt)]
        usd = net[m] * SIZE / 1e4
        cs = {c: usd[coin[m] == c].sum() for c in np.unique(coin[m])}
        ds = {x: usd[dn[m] == x].sum() for x in np.unique(dn[m])}
        tc = sorted(cs, key=cs.get, reverse=True)[:3]
        td = sorted(ds, key=ds.get, reverse=True)[:3]
        d["no_top3_coins"] = float(net[m][~np.isin(coin[m], tc)].mean()) if (~np.isin(coin[m], tc)).any() else None
        d["no_top3_days"] = float(net[m][~np.isin(dn[m], td)].mean()) if (~np.isin(dn[m], td)).any() else None
        nmo = len(np.unique(mo[m]))
        d["pct_month"] = float(usd.sum() / max(nmo, 1) / SIZE * 100)  # В-268: P&L a month ÷ notional in use, «модель»
        chk = dict(mean_pos=d["mean"] > 0, months=cnt != [] and d["months_pos"][0] >= 2 / 3 * d["months_pos"][1],
                   top3c=(d["no_top3_coins"] or -1) > 0, top3d=(d["no_top3_days"] or -1) > 0, ms200=(d["net200"] or -1) > 0)
        if y == "2026":
            chk["ci_2026"] = d["ci"][0] > 0
        d["checks"] = chk
        d["state"] = "blind" if d["n"] < 100 else ("pass" if all(chk.values()) else "fail")
        r[y] = d
    r["outcome"] = combine([r[y]["state"] for y in YEARS])
    return r


def accept_mask(T, take, hi):
    """the TK-977 one-position rule inside the subset `take` (per coin-day per row), hold index hi."""
    from read import _accept
    n = len(T["row"])
    acc = np.zeros((n, T["t_exit"].shape[1]), np.bool_)
    grp = (T["coin"].astype(np.int64) * 100_000 + T["day"]) * 8 + T["row"]
    o = np.lexsort((T["tau"], grp))
    _accept(o, grp, T["tau"] + 4, T["t_exit"], take, acc)
    return acc[:, hi]


def r2_eval(T, G, gfe, rng, alpha=0.05 / 24):
    """T: TK-977 entries (valid main, primary or full population mask applied by the caller as T['use']); G: features at the entries
    (nan = no restricted frame); gfe: feature names of G's columns."""
    res = {}
    for ln, row, hi in R2_LINES:
        base = T["use"] & (T["row"] == row)
        net, n200 = T["net4"][:, hi], T["net200"][:, hi]
        sp = T["spread"]
        yr = year_of(T["day"])
        acc_all = accept_mask(T, base, hi)
        r = dict(all=money_line(net[acc_all], n200[acc_all], sp[acc_all], T["day"][acc_all], T["coin"][acc_all], T["tau"][acc_all], rng, alpha))
        for f, dirs in R2_FEATS.items():
            x = G[:, gfe.index(f)]
            pred = dirs[0] if row == 0 else dirs[1]
            for dr in ("low", "high"):
                take = np.zeros(len(net), bool)
                for y in YEARS:
                    oth = base & (yr != y) & np.isfinite(x)
                    if not oth.any():
                        continue
                    q1, q2 = np.quantile(x[oth], [1 / 3, 2 / 3])
                    me = base & (yr == y) & np.isfinite(x)
                    take |= me & ((x <= q1) if dr == "low" else (x >= q2))
                acc = accept_mask(T, take, hi)
                ml = money_line(net[acc], n200[acc], sp[acc], T["day"][acc], T["coin"][acc], T["tau"][acc], rng, alpha)
                ml["per_signal"] = {y: mstats(net[take & (yr == y) & np.isfinite(net)]) for y in YEARS}
                # same-size subset by the TK-956 W score (top by score), per year
                wt = np.zeros(len(net), bool)
                for y in YEARS:
                    ny = int((take & (yr == y)).sum())
                    cand = np.flatnonzero(base & (yr == y))
                    if ny and len(cand):
                        wt[cand[np.argsort(-T["s"][cand])[:ny]]] = True
                accw = accept_mask(T, wt, hi)
                ml["w_score_same_size"] = {y: mstats(net[accw & (yr == y) & np.isfinite(net)]) for y in YEARS}
                ml["predicted"] = dr == pred
                if not ml["predicted"] and ml["outcome"] == "pass":
                    ml["outcome"] = "лид (обратное направление)"
                r[f"{f} {dr}"] = ml
        res[ln] = r
    return res


# ---------------------------------------------------------------- R4 money label
R4_PARAMS = None


def r4_fit(T, XW, G, use, rng, alpha=0.05 / 3):
    """walk-forward LightGBM regression on the clipped net of each R4 line; W and W + G1–G3, 3 seeds; taken = pred ≥ the 2/3 quantile of
    the in-sample train predictions; then the one-position rule. O1 mirror on Bc (bottom third, «модель»)."""
    import lightgbm as lgb
    from model import PARAMS, NTREES, EMBARGO_D
    res = {}
    mo = month_of(T["day"])
    months = sorted(set(mo[use]))
    for ln, row, hi in R4_LINES:
        base = use & (T["row"] == row) & np.isfinite(T["net4"][:, hi])
        lab = np.clip(T["net4"][:, hi], -100, 100)
        r = {}
        for set_ in ("W", "G123"):
            X = XW if set_ == "W" else np.hstack([XW, G])
            for sd in SEEDS:
                p = dict(PARAMS, objective="regression", min_data_in_leaf=200, seed=sd, num_threads=1, verbose=-1)
                take = np.zeros(len(lab), bool)
                low = np.zeros(len(lab), bool)
                for m_ in months:
                    a = np.datetime64(m_ + "-01", "D").astype(np.int64)
                    tr = base & (T["day"] < a - EMBARGO_D)
                    te = base & (mo == m_)
                    if tr.sum() < 1000 or not te.any():
                        continue
                    mdl = lgb.train(p, lgb.Dataset(X[tr], lab[tr]), NTREES)
                    ptr = mdl.predict(X[tr])
                    q1, q2 = np.quantile(ptr, [1 / 3, 2 / 3])
                    pte = mdl.predict(X[te])
                    ii = np.flatnonzero(te)
                    take[ii[pte >= q2]] = True
                    low[ii[pte <= q1]] = True
                acc = accept_mask(T, take, hi)
                net = T["net4"][:, hi]
                ml = money_line(net[acc], T["net200"][:, hi][acc], T["spread"][acc], T["day"][acc], T["coin"][acc], T["tau"][acc], rng, alpha)
                ml["per_signal"] = {y: mstats(net[take & (year_of(T["day"]) == y)]) for y in YEARS}
                if row == 2:  # O1 mirror: with the eaters at the touch on the predicted-worst bounces («модель», lead only)
                    accl = accept_mask(T, low, hi)
                    mir = -(net + 7.0) - 2 * T["spread"] - 7.0
                    ml["O1_mirror_model"] = {y: mstats(mir[accl & (year_of(T["day"]) == y)]) for y in YEARS}
                r[f"{set_} s{sd}"] = ml
        g = [r[f"G123 s{sd}"]["outcome"] for sd in SEEDS]
        w = [r[f"W s{sd}"]["outcome"] for sd in SEEDS]
        r["outcome"] = "pass" if all(x == "pass" for x in g) else (g[0] if len(set(g)) == 1 else "fail (seeds disagree: " + ", ".join(g) + ")")
        r["outcome_W"] = "pass" if all(x == "pass" for x in w) else "fail"
        res[ln] = r
    return res


# ---------------------------------------------------------------- TK-977 entries: W score, spread, XW and G at the entry frame
def ent_one(a):
    fdir, feat, walls, out, sym, day = a
    z = np.load(f"{fdir}/{sym}/{day}.npz")
    row = z["row"].astype(np.int8)
    k = np.isin(row, (0, 1, 2)) & (z["zl_dec"] >= 12_500.0)
    ix = np.flatnonzero(k)
    res = dict(row=row[ix], ep=z["ep"][ix].astype(np.int64), tau=z["tau"][ix].astype(np.int64), s=z["s"][ix].astype(np.float32),
               spread=z["spread"][ix].astype(np.float32), hit=np.zeros(len(ix), bool), G=np.full((len(ix), 16), np.nan, np.float32),
               XW=np.full((len(ix), 59), np.nan, np.float32))
    fp = f"{feat}/{sym}/{day}.npz"
    if len(ix) and os.path.exists(fp):
        g = np.load(fp)
        kg = g["ep"].astype(np.int64) * (1 << 40) + g["tau"].astype(np.int64)
        kf = res["ep"] * (1 << 40) + res["tau"]
        o = np.argsort(kg)
        j = np.minimum(np.searchsorted(kg[o], kf), max(len(o) - 1, 0))
        hit = (kg[o][j] == kf) if len(o) else np.zeros(len(kf), bool)
        h = np.flatnonzero(hit)
        res["hit"] = hit
        res["G"][h] = g["G"][o][j[h]]
        X = np.load(f"{walls}/{sym}/{day}.npz")["X"]
        res["XW"][h] = X[g["idx"][o][j[h]]]
    os.makedirs(f"{out}/ent/{sym}", exist_ok=True)
    np.savez_compressed(f"{out}/ent/{sym}/{day}.npz", **res)
    return sym, day, int(len(ix)), int(res["hit"].sum())


def ent(fdir, feat, walls, out, workers=3):
    from multiprocessing import Pool
    todo = [(fdir, feat, walls, out, os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]) for p in sorted(glob.glob(f"{fdir}/*/*.npz"))]
    todo = [a for a in todo if not os.path.exists(f"{out}/ent/{a[4]}/{a[5]}.npz")]
    n = h = 0
    with Pool(workers) as pp:
        for r in pp.imap_unordered(ent_one, todo, chunksize=4):
            n, h = n + r[2], h + r[3]
    print(f"ent: {len(todo)} coin-days, entries ≥ 12 500 $ {n}, with a restricted frame {h}", flush=True)


def load_T(tk977, out):
    """TK-977 valid entries (tk977 read.load) + W score s, spread, restricted-frame G (16) and XW (59) at the entry frame (ent step)."""
    from read import load
    T, _, _, coins = load(tk977)
    n = len(T["row"])
    for k_, w in (("s", 1), ("spread", 1), ("hit", 1), ("G", 16), ("XW", 59)):
        T[k_] = np.full((n, w) if w > 1 else n, np.nan if k_ != "hit" else 0, np.float32 if k_ != "hit" else bool)
    def key(dn, r, e, t):  # within one coin-day: (episode, row) × ms since day − 1 h
        t_ = np.asarray(t, np.int64) - (int(dn) * 86_400_000 - 3_600_000)
        assert (t_ >= 0).all() and (t_ < 1 << 28).all() and (np.asarray(e, np.int64) < 1 << 31).all()
        return (np.asarray(e, np.int64) * 8 + np.asarray(r, np.int64)) * (1 << 28) + t_

    cd = T["coin"].astype(np.int64) * 100_000 + T["day"]
    oc = np.argsort(cd, kind="stable")
    ucd, st = np.unique(cd[oc], return_index=True)
    en = np.r_[st[1:], len(oc)]
    grp = {int(u): oc[a_:b_] for u, a_, b_ in zip(ucd, st, en)}
    miss = 0
    for ci, sym in enumerate(coins):
        for p in sorted(glob.glob(f"{out}/ent/{sym}/*.npz")):
            day = os.path.basename(p)[:10]
            dn = int(np.datetime64(day, "D").astype(np.int64))
            ti_all = grp.get(ci * 100_000 + dn)
            if ti_all is None:
                continue
            z = np.load(p)
            kt = key(dn, T["row"][ti_all], T["ep"][ti_all], T["tau"][ti_all])
            ot = np.argsort(kt)
            ks = kt[ot]
            assert len(np.unique(ks)) == len(ks), f"entry keys not unique {sym} {day}"
            ke = key(dn, z["row"], z["ep"], z["tau"])
            j = np.searchsorted(ks, ke)
            ok = (j < len(ks)) & (ks[np.minimum(j, len(ks) - 1)] == ke)
            ti = ti_all[ot[j[ok]]]
            miss += int(np.isin(T["row"][ti_all], (0, 1, 2)).sum() - ok.sum())
            for k_ in ("s", "spread", "hit", "G", "XW"):
                T[k_][ti] = z[k_][ok]
    T["ent_unmatched"] = miss  # valid TK-977 entries without an ent row (should be 0)
    T["coins"] = coins
    return T


# ---------------------------------------------------------------- base rates (weighted restricted pool)
def base_rates(P, mask):
    """«из 100 случайных кадров съедают M»: the weighted w2 share of the restricted pool rows in mask, per year and month."""
    yr, mo = year_of(P["day"]), month_of(P["day"])
    w, y = P["wt"].astype(np.float64), P["y"].astype(np.float64)
    r = {}
    for k, v in (("year", yr), ("month", mo)):
        r[k] = {str(u): float(100 * (w * y)[mask & (v == u)].sum() / w[mask & (v == u)].sum()) for u in np.unique(v[mask])}
    return r


# ---------------------------------------------------------------- R3 old big walls
def wilson_lo(k, n, alpha):
    from scipy.stats import norm
    if n == 0:
        return np.nan
    z = norm.ppf(1 - alpha / 2)
    p = k / n
    return float(100 * (p + z * z / (2 * n) - z * np.sqrt(p * (1 - p) / n + z * z / (4 * n * n))) / (1 + z * z / n))


def boot_N(S, rng, alpha, nb=NBOOT):
    ud, inv = np.unique(S["dn"], return_inverse=True)
    n_, r_ = np.bincount(inv), np.bincount(inv, S["y"].astype(float))
    k = rng.integers(0, len(ud), (nb, len(ud)))
    b = 100 * r_[k].sum(1) / np.maximum(n_[k].sum(1), 1)
    return float(np.quantile(b, alpha / 2))


def r3_theta(out, P, line, set_, sd, rate):
    """θ per test month = the weighted top `rate` quantile of that month's stratum pool scores (fit.py *.r3.npz)."""
    from model import wquant
    th = {}
    for p in sorted(glob.glob(f"{out}/m/{line}/{set_}/s{sd}/*.r3.npz")):
        mo = os.path.basename(p)[:7]
        z = np.load(p)
        if len(z["i"]):
            th[mo] = float(wquant(z["s"].astype(np.float64), P["wt"][z["i"]].astype(np.float64), 1 - rate))
    return th


def r3_eval(REC, TH, line, rng, alpha=0.05 / 6):
    """REC[(set, seed)] = R3 records (stratum frames); TH[(set, seed, rate)] = θ per month → per rate: tables, checks, outcome."""
    res = {}
    for rate in R3_RATES:
        d = dict(years={})
        S = {(st, sd): signals(REC[(st, sd)], TH[(st, sd, rate)])[0] for st in ("W", "G123") for sd in SEEDS}
        okG, okW = [], []
        for y in YEARS:
            yy = {}
            for st in ("W", "G123"):
                for sd in SEEDS:
                    A = S[(st, sd)]
                    m = A["yr"] == y
                    Ay = {k: v[m] for k, v in A.items()}
                    N, n = N_of(Ay)
                    e = dict(N=N, n=n, wilson_lo=wilson_lo(int(Ay["y"].sum()), n, alpha), boot_lo=boot_N(Ay, rng, alpha) if n else np.nan,
                             N_no_top3_coins=N_of(Ay, top3_out(Ay, "coin"))[0] if n else np.nan,
                             N_no_top3_days=N_of(Ay, top3_out(Ay, "dn"))[0] if n else np.nan,
                             months={str(mo): N_of(Ay, Ay["mo"] == mo) for mo in np.unique(Ay["mo"])})
                    yy[f"{st} s{sd}"] = e
            spread = max(yy[f"W s{sd}"]["N"] for sd in SEEDS) - min(yy[f"W s{sd}"]["N"] for sd in SEEDS)
            yy["W_seed_spread"] = spread
            for st, acc in (("G123", okG), ("W", okW)):
                e = [yy[f"{st} s{sd}"] for sd in SEEDS]
                blind = min(x["n"] for x in e) < 100
                ok = all(x["N"] >= 70 and x["boot_lo"] >= 60 and x["N_no_top3_coins"] >= 70 and x["N_no_top3_days"] >= 70 for x in e)
                if st == "G123":
                    ok &= float(np.mean([yy[f"G123 s{sd}"]["N"] - yy[f"W s{sd}"]["N"] for sd in SEEDS])) > spread
                acc.append("blind" if blind else ("pass" if ok else "fail"))
            d["years"][y] = yy
        d["outcome"] = combine(okG)
        d["outcome_W"] = combine(okW)
        res[str(rate)] = d
    return res


# ---------------------------------------------------------------- gate 3 (base reproduction) and gate 4 (chance line)
def gate3(T, REC956, theta956, Pmask_first, RECW, thW):
    """(a) TK-977 E entries (not dirty, covered, ZL ≥ 12 500 $, valid 4-ms entry) hit share (cell eaten ≤ 2 s) per year from the f files
    = 13 / 38 ± 1; (b) the same entries found among this pipeline's W956 first signals at θ_956: the pipeline's w2 label share ± 1 of (a)
    on the matched set; (c) W refit (seed 1, own θ) N within ± 5 of W956 at θ_956 on the restricted first signals."""
    res = {}
    E = (T["row"] == 0) & ~T["dirty"] & np.isfinite(T["net4"][:, 0])
    S9, _ = signals(REC956, theta956)
    ks = key_of(S9["dn"], S9["coin"], 0)  # coin codes are the pool's; T["coin_pool"] maps TK-977 codes to them
    kt = key_of(T["day"], T["coin_pool"], 0)
    sk = S9["key"]
    tk = key_of(T["day"], T["coin_pool"], T["ep"])
    del ks, kt
    for y in YEARS:
        m = E & (T["yr"] == y)
        a = float(100 * (T["cell"][m] == 0).mean()) if m.any() else np.nan
        o = np.argsort(sk)
        j = np.minimum(np.searchsorted(sk[o], tk[m]), len(sk) - 1)
        hit = sk[o][j] == tk[m]
        mi = np.flatnonzero(m)[hit]
        b_f = float(100 * (T["cell"][mi] == 0).mean()) if len(mi) else np.nan
        b_p = float(100 * S9["y"][o][j[hit]].mean()) if len(mi) else np.nan
        sy = S9["yr"] == y
        W9 = N_of(S9, sy)
        SW, _ = signals(RECW, thW)
        Wr = N_of(SW, SW["yr"] == y)
        res[y] = dict(f_entries=int(m.sum()), f_N=a, matched=int(len(mi)), matched_f_N=b_f, matched_pipeline_N=b_p,
                      W956_first_N=W9[0], W956_first_n=W9[1], Wrefit_N=Wr[0], Wrefit_n=Wr[1],
                      ok_a=bool(abs(a - {"2025": 13, "2026": 38}[y]) <= 1), ok_b=bool(abs(b_p - b_f) <= 1),
                      ok_c=bool(abs(Wr[0] - W9[0]) <= 5))
    res["pass"] = all(res[y][k] for y in YEARS for k in ("ok_a", "ok_b", "ok_c"))
    return res


def gate4(SIG):
    """permM (G block permuted over the month) vs W refit, rank-matched: |mean ΔN| inside the W seed spread in both years."""
    res = {}
    for y in YEARS:
        Nw = [N_of(SIG[("W", sd)], SIG[("W", sd)]["yr"] == y)[0] for sd in SEEDS]
        Np = [N_of(SIG[("permM", sd)], SIG[("permM", sd)]["yr"] == y)[0] for sd in SEEDS]
        dN = float(np.mean([a - b for a, b in zip(Np, Nw)]))
        res[y] = dict(N_W=Nw, N_permM=Np, dN=dN, spread=float(max(Nw) - min(Nw)), ok=bool(abs(dN) <= max(Nw) - min(Nw)))
    res["pass"] = all(res[y]["ok"] for y in YEARS)
    return res
