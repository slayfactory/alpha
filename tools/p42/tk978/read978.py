#!/usr/bin/env python3
"""TK-978 one read (prereg PS-1326, `kb/task/TK-978/prereg.md`): R1 hit share, R2 money of named subsets, R3 old big walls, R4 money
label; gates 3 (base reproduction) and 4 (month-permuted chance line); the primary line = gap-clean fits on gap-clean rows, the full
line beside.

  python3 read978.py ent   <tk977 f dir> <feat dir> <walls dir> <out> [workers]   → <out>/ent (W score, spread, XW, G at the TK-977 entries)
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
SETS_R1 = ("G1", "G2", "G3", "G123", "Gn")  # Gn = the amendment set (critic review 5)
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


def r1_eval(SIG, SIG_own, rng, alpha=0.05 / 5):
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
            ncon = min(int(top3_out(S_, "coin").sum()) for S_ in ({k: v[SIG[(set_, sd)]["yr"] == y] for k, v in SIG[(set_, sd)].items()}
                                                                  for sd in SEEDS))
            d["n_no_top3_coins"] = ncon
            chk = dict(dN_ge5=d["dN_mean"] >= 5, gt_spread=d["dN_mean"] > spread, ci_all=all(c[0] > 0 for c in cis),
                       months=cnt != [] and d["months_pos"][0] >= 2 / 3 * d["months_pos"][1], above_shufC=d["dN_mean"] > d["dN_shufC"],
                       no_top3_coins=d["dN_no_top3_coins"] > 0, no_top3_days=d["dN_no_top3_days"] > 0,
                       late=float(np.mean(late_d)) > 0 and all(c[0] > 0 for c in cis_late), train_only=d["dN_train_only"] > 0)
            d["checks"] = chk
            d["state"] = "blind" if nmin < 100 else ("blind (concentration)" if ncon < 100 else ("pass" if all(chk.values()) else "fail"))
            yrs[y] = d
        res[set_] = dict(years=yrs, outcome=combine([yrs[y]["state"] for y in YEARS]))
    return res


def combine(states):
    p = [s == "pass" for s in states]
    if all(p):
        return "pass"
    if any(p):
        bl = [y for y, s in zip(YEARS, states) if s.startswith("blind")]
        return "лид, один год (" + ", ".join(y for y, s in zip(YEARS, states) if s == "pass") + ")" + (f"; {', '.join(bl)} слепа" if bl else "")
    if any(s.startswith("blind") for s in states):
        return "проверка слепа (" + ", ".join(y + (" concentration" if "conc" in s else "") for y, s in zip(YEARS, states) if s.startswith("blind")) + ")"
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
        d["n_no_top3_coins"] = int(d["n"] - np.sort(np.unique(coin[m], return_counts=True)[1])[::-1][:3].sum())  # top 3 by trade count
        d["state"] = "blind" if d["n"] < 100 else ("blind (concentration)" if d["n_no_top3_coins"] < 100 else ("pass" if all(chk.values()) else "fail"))
        r[y] = d
    r["outcome"] = combine([r[y]["state"] for y in YEARS])
    return r


def accept_mask(T, take, hi):
    """the TK-977 one-position rule inside the subset `take` (per coin-day per row), hold index hi."""
    from read import _accept
    n = len(T["row"])
    acc = np.zeros((n, T["t_exit"].shape[1]), np.bool_)
    bc = np.flatnonzero(take & (T["row"] == 2))
    v = take & (T["row"] != 2)
    v[T["pair"][bc]] = True  # Bc = B's taken set (the TK-977 rule): the subset's B partners run the accept rule
    grp = (T["coin"].astype(np.int64) * 100_000 + T["day"]) * 8 + T["row"]
    o = np.lexsort((T["tau"], grp))
    _accept(o, grp, T["tau"] + 4, T["t_exit"], v, acc)
    out = acc[:, hi] & take & (T["row"] != 2)
    out[bc] = acc[T["pair"][bc], hi]
    return out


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
                             n_no_top3=int(top3_out(Ay, "coin").sum()) if n else 0,
                             months={str(mo): N_of(Ay, Ay["mo"] == mo) for mo in np.unique(Ay["mo"])})
                    yy[f"{st} s{sd}"] = e
            spread = max(yy[f"W s{sd}"]["N"] for sd in SEEDS) - min(yy[f"W s{sd}"]["N"] for sd in SEEDS)
            yy["W_seed_spread"] = spread
            for st, acc in (("G123", okG), ("W", okW)):
                acc.append(_r3_state(yy, st))
            d["years"][y] = yy
        d["outcome"] = combine(okG)
        d["outcome_W"] = combine(okW)
        res[str(rate)] = d
    return res


def _r3_state(yy, st):
    e = [yy[f"{st} s{sd}"] for sd in SEEDS]
    blind = min(x["n"] for x in e) < 100 or min(x["n_no_top3"] for x in e) < 100
    ok = all(x["N"] >= 70 and x["boot_lo"] >= 60 and x["N_no_top3_coins"] >= 70 and x["N_no_top3_days"] >= 70 for x in e)
    if st == "G123":
        ok &= float(np.mean([yy[f"G123 s{sd}"]["N"] - yy[f"W s{sd}"]["N"] for sd in SEEDS])) > yy["W_seed_spread"]
    return "blind" if blind else ("pass" if ok else "fail")


# ---------------------------------------------------------------- gate 3 (base reproduction) and gate 4 (chance line)
def gate3(T, REC956, theta956, SIGm, SIGt, FL, line):
    """(a) TK-977 E entries (not dirty, valid 4-ms entry, ZL ≥ 12 500 $) hit share (cell eaten ≤ 2 s) per year from the f files = 13 / 38 ± 1;
    (b) the same entries found among this pipeline's W956 first signals at θ_956: the pipeline's w2 label share ± 1 of (a) on the matched set;
    (c) (critic review 7, matched-count reading, tolerance 5): W refit at W956's k_m (SIGm, every seed) vs W956 at θ_956 on the same months
    within ± 5 of 100; beside, W refit at its own θ_W (SIGt) — a different operating point, not a test."""
    res = {}
    E = (T["row"] == 0) & ~T["dirty"] & np.isfinite(T["net4"][:, 0])
    S9, _ = signals(REC956, theta956)
    sk = S9["key"]  # coin codes are the pool's; T["coin_pool"] maps the TK-977 codes to them
    tk = key_of(T["day"], T["coin_pool"], T["ep"])
    S9m = SIGm[("W956", 0)]
    for y in YEARS:
        m = E & (T["yr"] == y)
        a = float(100 * (T["cell"][m] == 0).mean()) if m.any() else np.nan
        o = np.argsort(sk)
        j = np.minimum(np.searchsorted(sk[o], tk[m]), len(sk) - 1)
        hit = sk[o][j] == tk[m]
        mi = np.flatnonzero(m)[hit]
        b_f = float(100 * (T["cell"][mi] == 0).mean()) if len(mi) else np.nan
        b_p = float(100 * S9["y"][o][j[hit]].mean()) if len(mi) else np.nan
        W9 = N_of(S9m, S9m["yr"] == y)
        Wr = {sd: N_of(SIGm[("W", sd)], SIGm[("W", sd)]["yr"] == y) for sd in SEEDS}
        Wt = {sd: N_of(SIGt[("W", sd)], SIGt[("W", sd)]["yr"] == y) for sd in SEEDS}
        res[y] = dict(f_entries=int(m.sum()), f_N=a, matched=int(len(mi)), matched_f_N=b_f, matched_pipeline_N=b_p,
                      W956_same_months_N=W9[0], W956_same_months_n=W9[1], Wrefit_at_k956_N={str(sd): v[0] for sd, v in Wr.items()},
                      Wrefit_at_k956_n={str(sd): v[1] for sd, v in Wr.items()}, Wrefit_at_thW_N={str(sd): v[0] for sd, v in Wt.items()},
                      Wrefit_at_thW_n={str(sd): v[1] for sd, v in Wt.items()},
                      ok_a=bool(abs(a - {"2025": 13, "2026": 38}[y]) <= 1), ok_b=bool(abs(b_p - b_f) <= 1),
                      ok_c=bool(all(abs(v[0] - W9[0]) <= 5 for v in Wr.values())))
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


# ---------------------------------------------------------------- orchestration
def load_all(out, tk977, need_T=True):
    P = dict(np.load(f"{out}/pool.npz"))
    coins = [str(c) for c in P["coins"]]
    REC = load_rec(out, coins)
    FL = fitlog(out)
    T = None
    if need_T:
        T = load_T(tk977, out)
        cp = {c: i for i, c in enumerate(coins)}
        T["coin_pool"] = np.array([cp.get(c, -1) for c in T["coins"]], np.int64)[T["coin"]]
    th956 = {mo: v["th"] for mo, v in json.load(open(f"{tk977}/theta.json")).items()}
    return P, coins, REC, FL, T, th956


def months_of_fit(FL, line, sd):
    return {mo for (l_, st, s_, mo) in FL if l_ == line and st == "W" and s_ == sd}


def k956_of(REC, FL, th956, line, sd):
    """amendment 2: k_m = the episodes W as fitted in TK-956 fires at θ_956 in month m (θ_956 and the W956 model of month m come from days
    before month m: `tools/p42/tk956/model.py`, th = the weighted 98 % quantile on the last train month), months where W refit has a fit."""
    k = fired(REC[f"{line}|W956|0"], th956)
    ms = months_of_fit(FL, line, sd)
    return {mo: v for mo, v in k.items() if mo in ms}


def r1_signals(REC, FL, line, sets, th956=None, point="k956"):
    """rank-matched signals per (set, seed) + train-only (each set at its own θ) signals.
    point 'k956' (amendment 2, main): every set incl. W refit fires k_m = W956's episodes at θ_956 per month;
    point 'thW' (prereg as written, beside): the other sets fire k_m = the episodes W refit (seed i) fires at its own θ_W."""
    SIG, OWN, K = {}, {}, {}
    for sd in SEEDS:
        thW = {mo: r["th"] for (l_, st, s_, mo), r in FL.items() if l_ == line and st == "W" and s_ == sd}
        M = REC[f"{line}|W|{sd}"]
        OWN[("W", sd)], _ = signals(M, thW)
        if point == "k956":
            k = k956_of(REC, FL, th956, line, sd)
            SIG[("W", sd)], _ = signals(M, {mo: ("k", kk) for mo, kk in k.items()})
        else:
            SIG[("W", sd)] = OWN[("W", sd)]
            k = fired(M, thW)
        K[sd] = k
        for st in sets:
            if st == "W":
                continue
            Ms = REC[f"{line}|{st}|{sd}"]
            SIG[(st, sd)], _ = signals(Ms, {mo: ("k", kk) for mo, kk in k.items()})
            th = {mo: r["th"] for (l_, s2, s_, mo), r in FL.items() if l_ == line and s2 == st and s_ == sd}
            OWN[(st, sd)], _ = signals(Ms, th)
    if point == "k956":
        S9, _ = signals(REC[f"{line}|W956|0"], {mo: ("k", kk) for mo, kk in K[1].items()})
        SIG[("W956", 0)] = S9
    return SIG, OWN, K


def r3_inputs(REC, P, out, line):
    R, TH = {}, {}
    for st in ("W", "G123"):
        for sd in SEEDS:
            R[(st, sd)] = REC[f"{line}|{st}|{sd}|R3"]
            for rate in R3_RATES:
                TH[(st, sd, rate)] = r3_theta(out, P, line, st, sd, rate)
    return R, TH


def top3_2025(P, coins, pm):
    """the 3 coins with the most 2025 restricted pool weight (label-free, the same for every set)."""
    y25 = year_of(P["day"]) == "2025"
    cw = np.bincount(P["coin"][y25 & pm], P["wt"][y25 & pm].astype(np.float64), len(coins))
    return np.argsort(-cw)[:3]


def counts_point(SIG, top25, coins):
    """label-free counts of the signals at the operating point (amendment 2 item 5): per year and month, 2025 without the top 3 coins;
    months under 10 signals. Uses only the signal keys / years / months / coins — never the label."""
    out = {}
    for name, S in (("W956", SIG[("W956", 0)]), ("W refit s1", SIG[("W", 1)]), ("W refit s2", SIG[("W", 2)]), ("W refit s3", SIG[("W", 3)]),
                    ("permM s1", SIG[("permM", 1)])):
        d = dict(year={y: int((S["yr"] == y).sum()) for y in YEARS}, month={str(m): int((S["mo"] == m).sum()) for m in np.unique(S["mo"])})
        keep = ~((S["yr"] == "2025") & np.isin(S["coin"], top25))
        d["year_no_top3_2025"] = {y: int((keep & (S["yr"] == y)).sum()) for y in YEARS}
        d["month_no_top3_2025"] = {str(m): int((keep & (S["mo"] == m)).sum()) for m in np.unique(S["mo"])}
        d["months_under_10"] = [m for m, v in d["month"].items() if v < 10]
        d["months_per_year"] = {y: int(len({m for m in d["month"] if m[:4] == y})) for y in YEARS}
        out[name] = d
    out["top3_2025"] = [coins[int(c)] for c in top25]
    return out


def cmd_gates(out, tk977):
    P, coins, REC, FL, T, th956 = load_all(out, tk977)
    res = dict(ent_unmatched=int(T["ent_unmatched"]))
    for line in LINES:
        pm = P["clean"].astype(bool) if line == "clean" else np.ones(len(P["y"]), bool)
        SIG, _, K = r1_signals(REC, FL, line, ("W", "permM"), th956, "k956")
        SIGt, _, Kt = r1_signals(REC, FL, line, ("W", "permM"), th956, "thW")
        top25 = top3_2025(P, coins, pm)
        res[line] = dict(gate3=gate3(T, REC[f"{line}|W956|0"], th956, SIG, SIGt, FL, line), gate4=gate4(SIG), gate4_thW_line=gate4(SIGt),
                         counts_k956=counts_point(SIG, top25, coins), k956_per_month={str(sd): K[sd] for sd in SEEDS},
                         k_thW_per_month={str(sd): Kt[sd] for sd in SEEDS})
    # counts before any read (A3 / F5): restricted pool rows, stratum, expected n per year
    yr = year_of(P["day"])
    st_ = (P["zl"] >= 28_000) & (P["age"] >= 84)
    res["counts"] = {y: dict(pool_rows=int((yr == y).sum()), pool_rows_clean=int(((yr == y) & P["clean"]).sum()),
                             stratum_rows=int(((yr == y) & st_).sum()), stratum_rows_clean=int(((yr == y) & st_ & P["clean"]).sum()))
                     for y in YEARS}
    res["entries"] = {y: {ln: dict(full=int((~T["dirty"] & T["hit"] & (T["row"] == row) & (T["yr"] == y)).sum()),
                                   clean=int((~T["dirty"] & T["hit"] & T["clean"] & (T["row"] == row) & (T["yr"] == y)).sum()))
                          for ln, row, _ in R2_LINES} for y in YEARS}
    json.dump(res, open(f"{out}/gates.json", "w"), indent=1, default=float)
    print(json.dumps(res, default=float)[:3000])
    for line in LINES:
        print(line, "GATE3", "PASS" if res[line]["gate3"]["pass"] else "FAIL", "GATE4(k956)", "PASS" if res[line]["gate4"]["pass"] else "FAIL",
              "GATE4(thW)", "PASS" if res[line]["gate4_thW_line"]["pass"] else "FAIL")


def r1_matrix(main, beside):
    """amendment 2 outcome matrix: main (k956) × θ_W line. main pass and dN > 0 in both years on the θ_W line → pass; main pass and dN ≤ 0
    there → «лид (operating point)»; main not pass and the θ_W line passes → «лид (prereg-as-written line)»; fail only when both fail."""
    m, t = main["outcome"], beside["outcome"]
    if m == "pass":
        if all(beside["years"][y]["dN_mean"] > 0 for y in YEARS):
            return "pass"
        return "лид (operating point): main pass, θ_W line dN ≤ 0 in a year (" + t + ")"
    if t == "pass":
        return "лид (prereg-as-written line): main " + m + ", θ_W line pass"
    if m == "fail" and t == "fail":
        return "fail"
    if m == t:
        return m
    return f"не решено (main k956: {m}; θ_W line: {t})"


def r1_read(SIG, OWN, top25, coins, rng):
    """one operating point: 2025 without the top 3 coins first, 2026 as is; context = 2025 with them."""
    drop = lambda S_: {k: v[~((S_["yr"] == "2025") & np.isin(S_["coin"], top25))] for k, v in S_.items()}  # noqa: E731
    r1x = r1_eval({k: drop(v) for k, v in SIG.items() if k[0] != "W956"}, {k: drop(v) for k, v in OWN.items()}, rng)
    r1c = r1_eval({k: v for k, v in SIG.items() if k[0] != "W956"}, OWN, rng)
    r1 = {}
    for st in SETS_R1:
        yrs = {"2025": r1x[st]["years"]["2025"], "2026": r1c[st]["years"]["2026"]}
        r1[st] = dict(years=yrs, outcome=combine([yrs[y]["state"] for y in YEARS]), context_2025_with_top3=r1c[st]["years"]["2025"],
                      top3_2025=[coins[int(c)] for c in top25])
    r1["W"] = {y: {str(sd): N_of(SIG[("W", sd)], SIG[("W", sd)]["yr"] == y) for sd in SEEDS} for y in YEARS}
    if ("W956", 0) in SIG:
        r1["W956"] = {y: N_of(SIG[("W956", 0)], SIG[("W956", 0)]["yr"] == y) for y in YEARS}
    r1["per_coin"] = per_coin(SIG, coins)
    return r1


def cmd_read(out, tk977):
    P, coins, REC, FL, T, th956 = load_all(out, tk977)
    rng = np.random.default_rng(978)
    R = {}
    for line in LINES:
        pm = P["clean"].astype(bool) if line == "clean" else np.ones(len(P["y"]), bool)
        st_ = (P["zl"] >= 28_000) & (P["age"] >= 84)
        sets = ("W",) + SETS_R1 + ("shufC",)
        SIG, OWN, K = r1_signals(REC, FL, line, sets, th956, "k956")
        SIGt, OWNt, Kt = r1_signals(REC, FL, line, sets, th956, "thW")
        # critic review 5 / amendment 1: 2025 is read first without the 3 coins with the most 2025 restricted pool frames (weighted,
        # label-free, the same coins for every set); the with-top-3 2025 line is context. Amendment 2: main = k956, θ_W line beside.
        top25 = top3_2025(P, coins, pm)
        r1m = r1_read(SIG, OWN, top25, coins, rng)
        r1t = r1_read(SIGt, OWNt, top25, coins, rng)
        r1 = dict(main=r1m, thW=r1t)
        for st in SETS_R1:
            r1[st] = dict(years=r1m[st]["years"], outcome_main=r1m[st]["outcome"], outcome_thW=r1t[st]["outcome"],
                          outcome=r1_matrix(r1m[st], r1t[st]))
        r1["base"] = base_rates(P, pm)
        RR, TH = r3_inputs(REC, P, out, line)
        dropR = lambda M: dict(E=M["E"], R=tuple(v[~((year_of(M["R"][5]) == "2025") & np.isin(M["R"][6], top25))] for v in M["R"]))  # noqa: E731
        r3x = r3_eval({k: dropR(v) for k, v in RR.items()}, TH, line, rng)
        r3c = r3_eval(RR, TH, line, rng)
        r3 = {}
        for rate in R3_RATES:
            a_, c_ = r3x[str(rate)], r3c[str(rate)]
            yrs = {"2025": a_["years"]["2025"], "2026": c_["years"]["2026"]}
            st_g = [_r3_state(yrs[y], "G123") for y in YEARS]
            st_w = [_r3_state(yrs[y], "W") for y in YEARS]
            r3[str(rate)] = dict(years=yrs, outcome=combine(st_g), outcome_W=combine(st_w), context_2025_with_top3=c_["years"]["2025"])
        r3["base"] = base_rates(P, pm & st_)
        use = ~T["dirty"] & T["hit"] & (T["clean"] if line == "clean" else True)
        Tl = dict(T, use=use)
        from flow import GFEATS
        r2 = r2_eval(Tl, T["G"], GFEATS, rng)
        r4 = r4_fit(Tl, T["XW"], T["G"], use, rng)
        R[line] = dict(R1=r1, R2=r2, R3=r3, R4=r4)
    out_ = dict(lines=R, outcome=outcomes(R), auc=auc_table(FL))
    json.dump(out_, open(f"{out}/read.json", "w"), indent=1, default=lambda x: float(x) if np.isscalar(x) else str(x))
    open(f"{out}/read.md", "w").write(write_md(out_))
    print(json.dumps(out_["outcome"], ensure_ascii=False, indent=1))


def per_coin(SIG, coins):
    """per coin: signals, N of G123 and W (seed 1), ΔN — the R1 per-coin table."""
    A, B = SIG[("G123", 1)], SIG[("W", 1)]
    r = {}
    for c in np.unique(np.r_[A["coin"], B["coin"]]):
        na, nb = N_of(A, A["coin"] == c), N_of(B, B["coin"] == c)
        r[coins[int(c)]] = dict(n_G123=na[1], N_G123=na[0], n_W=nb[1], N_W=nb[0], dN=na[0] - nb[0])
    return r


def outcomes(R):
    o = {}
    for k in SETS_R1:
        o[f"R1 {k}"] = lines_agree(R["clean"]["R1"][k]["outcome"], R["full"]["R1"][k]["outcome"])
    for ln, _, _ in R2_LINES:
        for c, v in R["clean"]["R2"][ln].items():
            if c != "all" and v["predicted"] or (c != "all" and v["outcome"].startswith("лид")):
                o[f"R2 {ln} {c}"] = lines_agree(v["outcome"], R["full"]["R2"][ln][c]["outcome"])
    for rate in R3_RATES:
        o[f"R3 top {rate:.1%}"] = lines_agree(R["clean"]["R3"][str(rate)]["outcome"], R["full"]["R3"][str(rate)]["outcome"])
        o[f"R3 top {rate:.1%} (W alone)"] = lines_agree(R["clean"]["R3"][str(rate)]["outcome_W"], R["full"]["R3"][str(rate)]["outcome_W"])
    for ln, _, _ in R4_LINES:
        o[f"R4 {ln}"] = lines_agree(R["clean"]["R4"][ln]["outcome"], R["full"]["R4"][ln]["outcome"])
        o[f"R4 {ln} (W alone)"] = lines_agree(R["clean"]["R4"][ln]["outcome_W"], R["full"]["R4"][ln]["outcome_W"])
    return o


def auc_table(FL):
    r = {}
    for (line, st, sd, mo), x in FL.items():
        y = mo[:4]
        a = r.setdefault(f"{line}|{st}", {}).setdefault(y, dict(te=[], tr=[]))
        a["te"].append(x["auc_te"])
        a["tr"].append(x["auc_tr"])
    return {k: {y: dict(auc_te=float(np.mean(v["te"])), auc_tr=float(np.mean(v["tr"]))) for y, v in d.items()} for k, d in r.items()}


# ---------------------------------------------------------------- read.md
def _f(x, d=1):
    return "—" if x is None or (isinstance(x, float) and not np.isfinite(x)) else f"{x:.{d}f}".replace(".", ",")


def _nu(n, usd):
    return f"{n} · {_f(usd, 0)} $"


def _mline(name, d):
    """one money row per year: n, mean bps, wins / small minuses / stops n · $, win rate, R:R, max stops / minuses in a row."""
    c = []
    for y in YEARS:
        e = d.get(y, {})
        if not e or e.get("n", 0) == 0:
            c.append("n 0")
            continue
        c.append(f"n {e['n']}, {_f(e['mean'])} bps, wins {_nu(e['wins_n'], e['wins_usd'])}, small − {_nu(e['small_n'], e['small_usd'])}, "
                 f"stops {_nu(e['stops_n'], e['stops_usd'])}, wr {_f(100 * e['wr'], 0)} %, R:R {_f(e.get('rr'), 2)}, "
                 f"stops in a row {e.get('max_stops_row', '—')}, minuses in a row {e.get('max_minus_row', '—')}")
    return f"| {name} | {c[0]} | {c[1]} | {d.get('outcome', '')} |"


def _months(d):
    L = ["| month | n | mean bps | wins n · $ | small minuses n · $ | stops n · $ |", "|---|---|---|---|---|---|"]
    for y in YEARS:
        for mo, v in d.get(y, {}).get("months", {}).items():
            L.append(f"| {mo} | {v['n']} | {_f(v['mean'])} | {_nu(*v['wins'])} | {_nu(*v['small'])} | {_nu(*v['stops'])} |")
    return L


def write_md(R):
    L = ["# TK-978 read (H-369, prereg PS-1326) — real vs fake size at the wall", "",
         "Primary = the gap-clean fits read on gap-clean frames / entries; the full line beside. Outcome per read: pass / «лид, один год» / "
         "fail / «проверка слепа» / «не решено» (the two lines disagree).", "", "## Outcomes (best first)", ""]
    order = {"pass": 0, "лид": 1, "не решено": 2, "проверка слепа": 3, "fail": 4}
    oc = sorted(R["outcome"].items(), key=lambda kv: min(v for k, v in order.items() if kv[1].startswith(k)) if any(kv[1].startswith(k) for k in order) else 9)
    L += ["| read | outcome |", "|---|---|"] + [f"| {k} | {v} |" for k, v in oc]
    for line in LINES:
        X = R["lines"][line]
        r1 = X["R1"]
        L += ["", f"## R1 outcome matrix — {line}", "", "| set | main (k_m = W956 at θ_956) | θ_W line (prereg as written, beside) | R1 outcome |", "|---|---|---|---|"]
        for st in SETS_R1:
            L.append(f"| {st} | {r1[st]['outcome_main']} | {r1[st]['outcome_thW']} | {r1[st]['outcome']} |")
        for pname, blk in (("MAIN: every set fires W956's k_m (episodes at θ_956)", r1["main"]), ("BESIDE: θ_W line, the other sets fire W refit's k_m", r1["thW"])):
            L += ["", f"## R1 hit share — {line} — {pname}", "",
                  "| set | year | из 100 сигналов верны N (seeds 1 / 2 / 3) | W refit N | ΔN mean | W seed spread | ΔN shuffled | interval ΔN (per seed) | "
                  "months ΔN > 0 | no top-3 coins / days | ΔN late | train-only ΔN | n | из 100 случайных кадров M | state |",
                  "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
            for st in SETS_R1:
                for y in YEARS:
                    d = blk[st]["years"][y]
                    L.append(f"| {st} | {y}{' (no top-3 coins)' if y == '2025' else ''} | {' / '.join(_f(d['N'][sd][0]) for sd in SEEDS)} | {' / '.join(_f(d['N_W'][sd][0]) for sd in SEEDS)} | "
                             f"{_f(d['dN_mean'])} | {_f(d['seed_spread_W'])} | {_f(d['dN_shufC'])} | "
                             f"{'; '.join(_f(a) + '…' + _f(b) for a, b in d['ci'])} | {d['months_pos'][0]} / {d['months_pos'][1]} | "
                             f"{_f(d['dN_no_top3_coins'])} / {_f(d['dN_no_top3_days'])} | {_f(float(np.mean(d['dN_late'])))} | {_f(d['dN_train_only'])} | "
                             f"{min(v[1] for v in d['N'].values())} | {_f(r1['base']['year'].get(y))} | {d['state']} |")
            if "W956" in blk:
                L.append(f"\nW as fitted in TK-956 at θ_956 (beside): " + "; ".join(f"{y}: N {_f(v[0])}, n {v[1]}" for y, v in blk["W956"].items()))
        L += ["", f"## R3 old big walls (ZL ≥ 28 000 $, age ≥ 84 s) — {line}", "",
              "| rate | year | G123 N (seeds) | G123 n | W refit N (seeds) | W seed spread | boot lo G123 | no top-3 coins / days (s1) | из 100 случайных кадров страты |",
              "|---|---|---|---|---|---|---|---|---|"]
        for rate in R3_RATES:
            d = X["R3"][str(rate)]
            for y in YEARS:
                yy = d["years"][y]
                g = [yy[f"G123 s{sd}"] for sd in SEEDS]
                w = [yy[f"W s{sd}"] for sd in SEEDS]
                L.append(f"| {rate:.1%} | {y}{' (no top-3 coins)' if y == '2025' else ''} | {' / '.join(_f(x['N']) for x in g)} | {g[0]['n']} | {' / '.join(_f(x['N']) for x in w)} | "
                         f"{_f(yy['W_seed_spread'])} | {_f(g[0]['boot_lo'])} | {_f(g[0]['N_no_top3_coins'])} / {_f(g[0]['N_no_top3_days'])} | "
                         f"{_f(X['R3']['base']['year'].get(y))} |")
        L += ["", f"## R2 named subsets on the TK-977 entries — {line} (one position; 4 ms, 2 500 $, taker + taker 7,0 bps)", "",
              "| line · subset | 2025 | 2026 | outcome |", "|---|---|---|---|"]
        for ln, _, _ in R2_LINES:
            r2 = X["R2"][ln]
            L.append(_mline(f"{ln} · all entries", r2["all"]))
            for c, v in r2.items():
                if c == "all":
                    continue
                L.append(_mline(f"{ln} · {c}{' (predicted)' if v['predicted'] else ''}", v))
        L += ["", f"## R4 money label — {line}", "", "| line · set seed | 2025 | 2026 | outcome |", "|---|---|---|---|"]
        for ln, _, _ in R4_LINES:
            for k, v in X["R4"][ln].items():
                if isinstance(v, dict):
                    L.append(_mline(f"{ln} · {k}", v))
    # months of the best money cell (primary line)
    best, bv = None, -np.inf
    for ln, _, _ in R2_LINES:
        for c, v in R["lines"]["clean"]["R2"][ln].items():
            m = min(v.get(y, {}).get("mean", -np.inf) or -np.inf for y in YEARS)
            if m > bv:
                best, bv = (ln, c, v), m
    if best:
        L += ["", f"## Months of the best R2 cell (gap-clean): {best[0]} · {best[1]}", ""] + _months(best[2])
    L += ["", "## AUC (mean over seeds and months; test / train)", "", "| line · set | 2025 | 2026 |", "|---|---|---|"]
    for k, d in sorted(R["auc"].items()):
        L.append(f"| {k} | " + " | ".join(f"{_f(d.get(y, {}).get('auc_te'), 3)} / {_f(d.get(y, {}).get('auc_tr'), 3)}" for y in YEARS) + " |")
    L += ["", "No account curve / перехай / Sharpe: random coin-days (prereg); money per trade per year and month.", ""]
    return "\n".join(L)


if __name__ == "__main__":
    cmd, a = sys.argv[1], sys.argv[2:]
    if cmd == "ent":
        ent(a[0], a[1], a[2], a[3], int(a[4]) if len(a) > 4 else 3)
    elif cmd == "gates":
        cmd_gates(a[0], a[1])
    elif cmd == "read":
        cmd_read(a[0], a[1])
    else:
        sys.exit(__doc__)
