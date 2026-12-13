#!/usr/bin/env python3
"""TK-1037 stage A (prereg PS-1379 §16.2): do the sensors of the event-driven retest family separate held from failed (FAILED) and the −5 %-before-the-base-stop retests (FP4)?

Reads: the sensor files (`probe.py sensors`), the label file (`probe.py labels`, srv only), `retests.csv` of TK-1029 (class, year, windows). Counts and shuffles only: no engine, no P&L.
Order inside: Gate 0 assertions (the frozen counts of §16.1 and a light tick check of §16.1 a) → cells → shuffles → twins → labels per the reading rule → null-expected partials → action-set sizes (stage B counting only).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python stage_a.py <retests.csv> <sensors_retest.csv> <sensors_K.csv> <sensors_Kprime.csv> <labels_retest.csv> <out dir>   (one process, nice 19)
"""
import csv
import json
import math
import os
import sys

import numpy as np

SEED, B, B0 = 1037, 10_000, 2_000
FLAGS = ["T1", "T2", "T3", "T4", "T5", "T6", "T7"]
FROZEN_FLAGS = {"retest": [66, 93, 83, 70, 55, 88, 87], "K": [21, 5, 5, 32, 8, 14, 12], "Kprime": [44, 29, 30, 184, 47, 119, 73]}
FROZEN_LABELS = {"retest": (112, 201, 54, 150), "K": (29, 36, 7, 35), "Kprime": (120, 244, 77, 163)}
# cell = (flag, label, sides [(side, alpha)], frozen side or None). FAILED: frozen sides; FP4: every cell two-sided at 0,025 a side; T1 = two cells (its two sides).
FAILED_SIDE = {"T2": "dn", "T3": "up", "T4": "dn", "T5": "up", "T6": "dn", "T7": "up"}
TWIN = {"T1": ("range_pre_bps", "top"), "T2": ("ret10_bps", "bot"), "T3": ("ret10_bps", "top"), "T4": ("ret10_bps", "bot"), "T5": ("own_ret300_bps", "top"),
        "T6": ("own_ret300_bps", "bot"), "T7": ("ret10_bps", "top")}


def num(x):
    return float(x) if x not in ("", "nan", None) else float("nan")


def load(src, retests):
    S = list(csv.DictReader(open(src)))
    out = []
    for r in S:
        v10, b10, wp = num(r["v10"]), num(r["base10"]), num(r.get("wave_peak10", ""))
        o = dict(id=r["id"], sym=r["sym"], per=r["period"], D=int(r["D"]),
                 r_pre=v10 / b10 if b10 > 0 else float("nan"), r_wave=v10 / wp if wp > 0 else float("nan"),
                 bs=num(r["buy10"]) / v10 if v10 > 0 else float("nan"), btc=num(r["btc_ret300_bps"]),
                 liq_ok=r["liq_ok"] == "1", liq=num(r["liq_short300"]), ret10_bps=num(r["ret10_bps"]), own_ret300_bps=num(r["own_ret300_bps"]), range_pre_bps=num(r["range_pre_bps"]))
        t = retests.get(r["id"])
        if t:
            o.update(cls=t["cls"], month=t["month"], r4_min=num(t["r4_min"]), r24_min=num(t["r24_min"]), r4_max=num(t["r4_max"]), t_in=int(t["t_in"]) if t["t_in"] else 0, ext=int(t["ext"]), kind=t["kind"])
        out.append(o)
    return out


def flags(rows):
    f = {k: np.zeros(len(rows), bool) for k in FLAGS}
    for i, o in enumerate(rows):
        f["T1"][i] = o["r_pre"] >= 20
        f["T2"][i] = o["r_wave"] <= 0.10
        f["T3"][i] = o["bs"] >= 0.85
        f["T4"][i] = o["bs"] <= 0.25
        f["T5"][i] = o["btc"] >= 10
        f["T6"][i] = o["btc"] <= -10
        f["T7"][i] = bool(o["liq_ok"] and o["liq"] >= 1)
    return f


def lchoose(n, k):
    return math.lgamma(n + 1) - math.lgamma(k + 1) - math.lgamma(n - k + 1)


def hyp_pmf(N, K, n):
    lo, hi = max(0, n - (N - K)), min(n, K)
    ks = np.arange(lo, hi + 1)
    lp = np.array([lchoose(K, k) + lchoose(N - K, n - k) - lchoose(N, n) for k in ks])
    pm = np.zeros(n + 1); pm[lo:hi + 1] = np.exp(lp)
    return pm


def hyp_p(x, N, K, n):
    pm = hyp_pmf(N, K, n)
    return float(pm[x:].sum()), float(pm[:x + 1].sum())          # p_up = P(X >= x), p_dn = P(X <= x)


def binom_cdf_arr(n, p):
    k = np.arange(n + 1)
    lp = np.array([lchoose(n, int(j)) for j in k]) + k * math.log(p) + (n - k) * math.log(1 - p) if 0 < p < 1 else None
    if lp is None:
        pm = np.zeros(n + 1); pm[n if p >= 1 else 0] = 1.0
    else:
        pm = np.exp(lp)
    return np.cumsum(pm)


def shuffle_counts(f, y, strata, rng, nb):
    """X_b = the label count of the flagged set after nb permutations of f within the strata."""
    X = np.zeros(nb, np.int64)
    for m in np.unique(strata):
        ix = np.nonzero(strata == m)[0]
        fm = np.tile(f[ix], (nb, 1)); fm = rng.permuted(fm, axis=1)
        X += (fm * y[ix]).sum(1).astype(np.int64)
    return X


def power_effect(n, base, side, crit, alpha_label):
    """smallest lift (up, steps 0,05) / cut (dn, steps 0,025) with power >= 0,8 against the critical count `crit`."""
    if side == "up":
        for lift in np.arange(1.0, 8.0, 0.05):
            p = min(1.0, base * lift)
            if 1 - (binom_cdf_arr(n, p)[crit - 1] if crit > 0 else 0.0) >= 0.8:
                return round(float(lift), 2)
        return None
    for cut in np.arange(0.0, 1.0, 0.025):
        p = base * (1 - cut)
        if crit >= 0 and binom_cdf_arr(n, p)[min(crit, n)] >= 0.8:
            return round(float(cut), 3)
    return None


def twin_count(rows, pop, flagged_n, y, metric, how, idx_all):
    cand = [(rows[i][metric], rows[i]["id"], i) for i in idx_all if pop[i] and not math.isnan(rows[i][metric])]
    cand.sort(key=lambda t: ((-t[0]) if how == "top" else t[0], t[1]))
    sel = [i for _v, _id, i in cand[:flagged_n]]
    return int(sum(y[i] for i in sel))


def year_sides(f, y, pop, years):
    out = {}
    for yr in ("2025", "2026"):
        m = pop & (years == yr)
        fm = f & m
        base = y[m].mean() if m.sum() else float("nan")
        sh = y[fm].mean() if fm.sum() else float("nan")
        out[yr] = (None if math.isnan(sh) else ("up" if sh > base else "dn" if sh < base else "eq"), None if math.isnan(sh) else round(float(sh), 3), round(float(base), 3), int(fm.sum()))
    return out


def window_stats(rows, f, pop, y):
    res = {}
    for cls_name, want in (("held", 0), ("failed", 1)):
        sel = [i for i in range(len(rows)) if f[i] and pop[i] and y_failed[i] == want]
        for w in ("r4_min", "r24_min", "r4_max"):
            v = np.array([rows[i][w] for i in sel])
            if len(v) == 0:
                res[f"{cls_name}_{w}"] = (0, None, None); continue
            top3 = np.sort(np.abs(v))[::-1][:3]
            keep = np.delete(v, np.argsort(-np.abs(v))[:3]) if len(v) > 3 else v[:0]
            res[f"{cls_name}_{w}"] = (int(len(v)), round(float(v.mean()), 2), round(float(keep.mean()), 2) if len(keep) else None)
    return res


def main(retests_csv, s_ret, s_k, s_kp, lab_csv, outdir):
    global y_failed
    R = {f'{r["sym"]}_{r["ent"]}': dict(r, month=__import__("datetime").datetime.fromtimestamp(int(r["t_in"]) / 1000, __import__("datetime").timezone.utc).strftime("%Y-%m") if r["t_in"] else "") for r in csv.DictReader(open(retests_csv))}
    rows = load(s_ret, R)
    N = len(rows)
    y_failed = np.array([1 if o["cls"] == "failed" else 0 for o in rows])
    LAB = {r["id"]: r for r in csv.DictReader(open(lab_csv))}
    y_fp4 = np.array([int(LAB[o["id"]]["fp4"]) for o in rows])
    months = np.array([o["month"] for o in rows]); years = np.array([o["per"] for o in rows])
    F = flags(rows)
    # ---- Gate 0 assertions
    assert N == 367 and int(y_failed.sum()) == 33 and sum(1 for o in rows if o["cls"] == "held") == 334, "class counts"
    assert [int(F[k].sum()) for k in FLAGS] == FROZEN_FLAGS["retest"], ("retest flag counts", [int(F[k].sum()) for k in FLAGS])
    lab = (int(y_fp4.sum()), sum(int(LAB[o["id"]]["up_first"]) for o in rows), sum(int(LAB[o["id"]]["neither"]) for o in rows), sum(int(LAB[o["id"]]["fall4"]) for o in rows))
    assert lab == FROZEN_LABELS["retest"], ("retest labels", lab)
    arms = {}
    for nm, src in (("K", s_k), ("Kprime", s_kp)):
        rr = load(src, R)
        ff = flags(rr)
        assert [int(ff[k].sum()) for k in FLAGS] == FROZEN_FLAGS[nm], (nm, [int(ff[k].sum()) for k in FLAGS])
        arms[nm] = (rr, ff)
    # light tick check (Gate 0 a): the last print at or before t_in equals p_in of the csv and is >= L x 0,997
    import ev_tape as T
    S = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
    bad = 0
    for o in rows:
        t, p, _v, _b, _okd = S[o["per"]].span(o["sym"], o["t_in"] - 2000, o["t_in"] + 1)
        r = R[o["id"]]
        i = int(np.searchsorted(t, o["t_in"], "right")) - 1
        at = (t == o["t_in"]) & (p == int(r["p_in"]))
        if i < 0 or not at.any() or int(r["p_in"]) < int(r["level_e8"]) * 0.997:
            bad += 1
    assert bad == 0, f"gate 0 a: {bad} rows where the last print at t_in differs from p_in"
    print("GATE0 OK: classes 334 / 33, flag counts and label marginals equal the frozen §16.1; tick check on 367 rows passed", flush=True)

    rng = np.random.default_rng(SEED)
    cells = []
    for lab_name, y in (("FAILED", y_failed), ("FP4", y_fp4)):
        for fl in FLAGS:
            if fl == "T1":
                cells += [(fl, lab_name, y, "up", 0.025), (fl, lab_name, y, "dn", 0.025)]
            elif lab_name == "FAILED":
                cells.append((fl, lab_name, y, FAILED_SIDE[fl], 0.05))
            else:
                cells.append((fl, lab_name, y, "both", 0.025))
    report, results = [], []
    obs_partial = 0
    cell_rep = {}
    for (fl, lab_name, y, side, alpha) in cells:
        pop = np.array([True] * N) if fl != "T7" else np.array([o["liq_ok"] for o in rows])
        f = F[fl] & pop
        n = int(f.sum()); Np = int(pop.sum()); Ky = int(y[pop].sum()); base = Ky / Np
        e = Ky * n / Np
        x = int(y[f].sum())
        key = (fl, lab_name)
        if key not in cell_rep:
            ix = np.nonzero(pop)[0]
            Xb = shuffle_counts(f[ix], y[ix], months[ix], rng, B)
            cell_rep[key] = Xb
        Xb = cell_rep[key]
        p_up = (1 + int((Xb >= x).sum())) / (1 + B); p_dn = (1 + int((Xb <= x).sum())) / (1 + B)
        q = np.percentile(Xb, [5, 50, 95])
        metric, how = TWIN[fl]
        tw = twin_count(rows, pop, n, y, metric, how, range(N))
        tw_v = twin_count(rows, pop, n, y, "range_pre_bps", "top", range(N)) if lab_name == "FP4" and fl != "T1" else None
        ys = year_sides(f, y, pop, years)
        data_side = "up" if x > e else ("dn" if x < e else "eq")
        obs_side = side if side in ("up", "dn") else data_side
        same_year = all(v[0] == obs_side for v in ys.values())
        p_obs = p_up if obs_side == "up" else p_dn
        p_data = p_up if data_side == "up" else p_dn          # the p on the side where the data lie (the reversed-sign test of a cell with a frozen side)
        def beyond(xt):
            return xt is None or (x > xt if obs_side == "up" else x < xt)
        twins_ok = beyond(tw) and beyond(tw_v)
        # robustness: without the most frequent flagged coin / the best month
        syms = [rows[i]["sym"] for i in np.nonzero(f)[0]]
        coin = max(set(syms), key=lambda s: (syms.count(s), s)) if syms else None
        def robust(mask_keep):
            pp = pop & mask_keep; ff = f & mask_keep
            if ff.sum() == 0: return False
            ee = y[pp].sum() * ff.sum() / pp.sum(); xx = y[ff].sum()
            return (xx > ee) if obs_side == "up" else (xx < ee)
        no_coin = robust(np.array([o["sym"] != coin for o in rows]))
        exc = {m: (y[f & (months == m)].sum() - y[pop & (months == m)].sum() * (f & (months == m)).sum() / max(1, (pop & (months == m)).sum())) for m in np.unique(months)}
        best_m = max(exc, key=lambda m: (exc[m] if obs_side == "up" else -exc[m]))
        no_month = robust(months != best_m)
        lvl = alpha
        part_lvl = 0.20 if (lab_name == "FAILED" and fl != "T1") else 0.10
        is_lead_p = p_obs <= lvl
        partial_p = p_obs <= part_lvl
        # a cell with a frozen side only counts on that side
        if side in ("up", "dn") and data_side != side:
            is_lead_p = partial_p = False
        label = "not distinguishable"
        if is_lead_p and same_year and twins_ok and no_coin and no_month:
            label = "lead"
        elif is_lead_p and same_year and not twins_ok:
            label = "partial: plus, not distinguishable from impulse / volatility"
        elif partial_p and same_year:
            label = "partial"
        elif fl != "T1" and side in ("up", "dn") and data_side not in (side, "eq") and p_data <= (0.05 if lab_name == "FAILED" else 0.025):
            label = "reversed sign"
        crit_up = int(np.min(np.nonzero([(Xb >= k).mean() <= alpha for k in range(0, n + 1)])[0])) if any((Xb >= k).mean() <= alpha for k in range(0, n + 1)) else n + 1
        dn_ok = [k for k in range(0, n + 1) if (Xb <= k).mean() <= alpha]
        crit_dn = max(dn_ok) if dn_ok else -1
        x80_up = power_effect(n, base, "up", crit_up, alpha) if n else None
        x80_dn = power_effect(n, base, "dn", crit_dn, alpha) if n else None
        cell = dict(flag=fl, label_name=lab_name, side=side, alpha=alpha, n=n, pop=Np, base=round(base, 4), expected=round(e, 1), x=x, shuffle_5_50_95=[float(v) for v in q],
                    p_up=round(p_up, 4), p_dn=round(p_dn, 4), obs_side=obs_side, twin=tw, twin_vol=tw_v, years={k: list(v) for k, v in ys.items()}, same_year=same_year, beyond_twins=twins_ok,
                    no_top_coin=no_coin, no_best_month=no_month, label=label, x80_up_lift=x80_up, x80_dn_cut=x80_dn, crit_up=crit_up, crit_dn=crit_dn)
        if lab_name == "FAILED":
            held_in = int(n - x)
            cell.update(held_lost=held_in, failed_caught=x)
        cell["windows"] = window_stats(rows, f, pop, y_failed)
        if partial_p and same_year and (side == "both" or obs_side == side):
            obs_partial += 1
        results.append(cell)
    # ---- null-expected partials: permute both labels within months, flags fixed, exact hypergeometric p per cell
    rng0 = np.random.default_rng(SEED + 1)
    null_counts = []
    midx = {m: np.nonzero(months == m)[0] for m in np.unique(months)}
    liq_pop = np.array([o["liq_ok"] for o in rows])
    for b in range(B0):
        perm = np.arange(N)
        for ix in midx.values():
            perm[ix] = rng0.permutation(ix)
        yf, yp = y_failed[perm], y_fp4[perm]
        cnt = 0
        for (fl, lab_name, y, side, alpha) in cells:
            yb = yf if lab_name == "FAILED" else yp
            pop = np.array([True] * N) if fl != "T7" else liq_pop
            f = F[fl] & pop
            n, Np, Ky = int(f.sum()), int(pop.sum()), int(yb[pop].sum())
            x = int(yb[f].sum())
            pu, pd = hyp_p(x, Np, Ky, n)
            e = Ky * n / Np
            obs_side = side if side in ("up", "dn") else ("up" if x > e else "dn")
            p = pu if obs_side == "up" else pd
            if side in ("up", "dn") and ((x > e) != (side == "up")):
                continue
            lvl = 0.20 if (side in ("up", "dn") and fl != "T1" and lab_name == "FAILED") else 0.10
            if p > lvl:
                continue
            ok = True
            for yr in ("2025", "2026"):
                m = pop & (years == yr); fm = f & m
                if fm.sum() == 0: ok = False; break
                sh, bs_ = yb[fm].mean(), yb[m].mean()
                if (sh > bs_) != (obs_side == "up") or sh == bs_: ok = False; break
            cnt += int(ok)
        null_counts.append(cnt)
    nc = np.array(null_counts)
    summary = dict(cells=len(cells), observed_partial_or_better=obs_partial, null_mean=round(float(nc.mean()), 2), null_5_95=[float(np.percentile(nc, 5)), float(np.percentile(nc, 95))], null_draws=B0)
    # ---- stage B counting only: action-set sizes
    sizes = []
    A_mask = np.array([o["t_in"] >= o["ext"] for o in rows])
    for arm in ("A", "K", "Kprime"):
        if arm == "A":
            rr, ff = rows, F
            sel = A_mask
        else:
            rr, ff = arms[arm]
            sel = np.array([(o.get("kind") == "rt") if arm == "K" else True for o in rr]) if arm == "K" else np.array([True] * len(rr))
        yrs = np.array([o["per"] for o in rr])
        for fl in FLAGS:
            for yr in ("2025", "2026"):
                m = sel & (yrs == yr)
                fm = ff[fl] & m
                act_flag = fl in ("T2", "T4", "T6")
                n_act = int(fm.sum()) if act_flag else int((m & ~ff[fl]).sum())
                sizes.append(dict(arm=arm, flag=fl, year=yr, rows=int(m.sum()), flagged=int(fm.sum()), action_set=n_act, action="flagged" if act_flag else ("both" if fl == "T1" else "not flagged"), few_trades=n_act < 20))
    pop_stats = dict(failed=int(y_failed.sum()), fp4=int(y_fp4.sum()), n=N, years={yr: dict(n=int((years == yr).sum()), failed=int(y_failed[years == yr].sum()), fp4=int(y_fp4[years == yr].sum())) for yr in ("2025", "2026")},
                     windows_all={w: dict(held=[round(float(np.mean([o[w] for o in rows if o["cls"] == "held"])), 2)], failed=[round(float(np.mean([o[w] for o in rows if o["cls"] == "failed"])), 2)]) for w in ("r4_min", "r24_min", "r4_max")})
    os.makedirs(outdir, exist_ok=True)
    def js(v):
        if isinstance(v, np.integer): return int(v)
        if isinstance(v, np.floating): return None if math.isnan(float(v)) else float(v)
        if isinstance(v, np.bool_): return bool(v)
        return str(v)
    json.dump(dict(summary=summary, cells=results, action_set_sizes=sizes, population=pop_stats), open(os.path.join(outdir, "stage_a.json"), "w"), indent=1, default=js)
    print(json.dumps(summary))
    for c in results:
        print(c["label_name"], c["flag"], c["side"], "n", c["n"], "x", c["x"], "exp", c["expected"], "p_up", c["p_up"], "p_dn", c["p_dn"], "twin", c["twin"], c["twin_vol"], "yrs", {k: v[0] for k, v in c["years"].items()}, "->", c["label"], "| X80", c["x80_up_lift"], c["x80_dn_cut"])


if __name__ == "__main__":
    main(*sys.argv[1:7])
