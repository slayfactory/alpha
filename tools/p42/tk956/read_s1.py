#!/usr/bin/env python3
"""TK-956 step-1 read (PS-1240 verdict rule, PS-1269 months, PS-1284 gap-clean subset, read plan of critic review 9 item 5): the eat model
(all 6 families) vs the simple rule vs the TK-950-family model on the main label w2, per test month and per year, on the full set and on the
gap-clean subset (FRAME τ before the coin-day's first unrepaired gap + 30 min — frame-level by the Fable 3rd pass T4 / critic review 17
amendment; the episode-t0 version of gapexp.py is reported as the weight that moves), the 2026 clean line also re-weighted
to the clean-2025 hour-of-day mix (frame weights), and the Jun–Nov 2026 block (0 % gap exposure, 2026-only). Secondary labels pt2 / w2b from
the fit rows (full set only: their scores are not kept).

  python3 read_s1.py refit950 <model dir> <out dir> [threads=2]     the tk950-family model per test month (same code / params / threads as
                                                                     model.py month_fit) → <out>/<mo>.npz (s950); checks AUC vs fit.json
  python3 read_s1.py read <model dir> <eps_t0.npz> <store meta.jsonl> <out.json> [s950 dir]   (+ markdown on stdout; <out dir>/s1rows.npz)

Scores: backward months from <model>/months/<mo>.npz, forward months re-predicted from model-w2-<mo>.txt (as model.py merge); both checked
against the fit.json AUCs (|Δ| ≤ 1e-12). Year CI on the full set uses rng 956 in year order → must equal fit.json `years` (checked).

Verdict (PS-1240, w2): «работает» = ΔAUC 95 % CI lower > 0 in BOTH years AND model AUC > rule AUC in ≥ 75 % of the test months AND pooled
precision at θ (per-month causal θ) > the rule's in both years. PS-1284: full «работает» but clean not → «не ясно: данные»; a 2025-vs-2026
difference is read only on the clean subset (2026 hour-re-weighted).
"""
import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from eps_t0 import key  # noqa: E402
from model import (EMBARGO_D, LABELS, TEST_MONTHS, boot_dauc, dnum, load_pool, prec_at, rule_score, train, wauc)  # noqa: E402
from walls import FEATS, FI  # noqa: E402

WARM = 30 * 60_000
YEARS = ("2025", "2026")
SEL_N = 2_000_000  # Fable 3rd pass part 2 U1: best single feature picked per test month on ≤ 2 M random train rows (as rule_k: train only)


def best_single(X, y, w, rng=None):
    """the best of the 59 features × both signs by weighted AUC on a random train subsample (NaN → lowest): (feature index, sign, AUC)."""
    best = (None, 1, -1.0)
    for f in range(X.shape[1]):
        x = X[:, f].astype(np.float64)
        for sg in (1, -1):
            v = wauc(np.where(np.isnan(x), -1e18, sg * x), y, w)
            if v > best[2]:
                best = (f, sg, v)
    return best
JUNNOV = [f"2026-{m:02d}" for m in range(6, 12)]


def month_bounds(mo):
    return dnum(mo + "-01"), dnum((np.datetime64(mo, "M") + 1).astype("datetime64[D]").astype(str))


def refit950(mdir, out, threads=2):
    X, lab, wt, day, cols, cols950 = load_pool(mdir)
    fit = json.load(open(f"{mdir}/fit.json"))
    a950 = {r["month"]: r.get("auc_950") for r in fit["months"] if r["label"] == "w2"}
    os.makedirs(out, exist_ok=True)
    X = X[:, cols950]  # the tk950 columns only (same values / order as X[:, cols950] in month_fit; ≈ half the memory)
    c9 = list(range(len(cols950)))
    y = lab[:, 0]
    for mo in TEST_MONTHS:
        if a950.get(mo) is None or os.path.exists(f"{out}/{mo}.npz"):
            continue
        a, b = month_bounds(mo)
        trm, tem = (day < a - EMBARGO_D) & (y >= 0), (day >= a) & (day < b) & (y >= 0)
        m9 = train(X[trm], y[trm], wt[trm], c9, threads)
        s = m9.predict(X[tem])
        v = wauc(s, y[tem], wt[tem])
        np.savez(f"{out}/{mo}.npz", s=s)
        print(f"{mo} auc_950 refit {v:.12f} logged {a950[mo]:.12f} diff {v - a950[mo]:.2e}", flush=True)


def first_unrepaired(meta):
    out = {}
    for line in open(meta):
        m = json.loads(line)
        if m.get("status", "ok") != "ok":
            continue
        gs = set(m["cov"]["gaps"])
        un = sorted(a for a, b in m["cov"]["unv"] if a in gs and b - a >= WARM)
        out[(m["sym"], m["day"])] = un[0] if un else None
    return out


def rows_of(mdir, eps, meta, s950dir):
    """per test-month w2 rows: s, sr, y, w, day, clean, hour, dist_bps, s950 (nan if absent), month index."""
    import lightgbm as lgb
    X, lab, wt, day, cols, cols950 = load_pool(mdir)
    z = np.load(f"{mdir}/pool.npz")
    sym, ep, tau_all, syms = z["sym"], z["ep"], z["tau"], [str(s) for s in z["syms"]]
    E = np.load(eps)
    assert [str(s) for s in E["syms"]] == syms, "eps_t0.npz built on another pool"
    ek, et0 = E["key"], E["t0"]
    fu = first_unrepaired(meta)
    fit = json.load(open(f"{mdir}/fit.json"))
    R = {(r["month"], r["label"]): r for r in fit["months"]}
    y = lab[:, 0]
    parts, chk = [], []
    rsel = np.random.default_rng(1296)
    for mi, mo in enumerate(TEST_MONTHS):
        r = R.get((mo, "w2"))
        if r is None:
            continue
        a, b = month_bounds(mo)
        idx = np.flatnonzero((day >= a) & (day < b) & (y >= 0))
        if os.path.exists(f"{mdir}/months/{mo}.npz"):
            zm = np.load(f"{mdir}/months/{mo}.npz")
            s = zm["s"]
            assert len(s) == len(idx) and (zm["y"] == y[idx]).all() and (zm["d"] == day[idx]).all(), f"{mo}: months npz rows != pool rows"
            src = "backward"
        else:
            s = lgb.Booster(model_file=f"{mdir}/model-w2-{mo}.txt").predict(X[idx][:, cols])
            src = "forward"
        sr = rule_score(X[idx], r["rule_k"])
        # U1: the best single feature (59 × both signs) of this month, picked on its train rows (≤ 2 M random), NaN → lowest
        trm = np.flatnonzero((day < a - EMBARGO_D) & (y >= 0))
        sub = trm if len(trm) <= SEL_N else np.sort(rsel.choice(trm, SEL_N, replace=False))
        bf, bsg, bauc = best_single(X[sub], y[sub], wt[sub], rsel)
        sbest = np.where(np.isnan(X[idx, bf]), -1e18, bsg * X[idx, bf].astype(np.float64))
        for nm, v in (("auc", wauc(s, y[idx], wt[idx])), ("auc_rule", wauc(sr, y[idx], wt[idx]))):
            if abs(v - r[nm]) > 1e-12:
                sys.exit(f"read_s1: {mo} {nm} recomputed {v!r} != fit.json {r[nm]!r}")
        k = key(sym[idx], day[idx], ep[idx])
        p = np.minimum(np.searchsorted(ek, k), len(ek) - 1)
        if not (ek[p] == k).all():
            sys.exit(f"read_s1: {mo}: {(ek[p] != k).sum()} pooled frames without an episode t0")
        t0 = et0[p]
        cd, inv = np.unique(sym[idx].astype(np.int64) * 32768 + day[idx], return_inverse=True)
        cds = [(syms[c // 32768], str(np.datetime64(int(c % 32768), "D"))) for c in cd]
        miss = [c for c in cds if c not in fu]
        if miss:
            sys.exit(f"read_s1: {mo}: {len(miss)} coin-days not in the store meta, e.g. {miss[:3]}")
        cut = np.array([np.inf if fu[c] is None else float(fu[c] + WARM) for c in cds])[inv]
        tau = tau_all[idx]
        clean_ep = t0 < cut  # episode-level (PS-1284 text, gapexp.py)
        clean = tau < cut  # frame-level (Fable 3rd pass T4 / critic review 17, amendment): post-gap frames of long-lived walls are not clean
        hour = ((tau // 3_600_000) % 24).astype(np.int8)
        s9 = np.load(f"{s950dir}/{mo}.npz")["s"] if s950dir and os.path.exists(f"{s950dir}/{mo}.npz") else np.full(len(idx), np.nan)
        assert len(s9) == len(idx)
        parts.append((s, sr, y[idx].astype(np.int8), wt[idx], day[idx], clean, hour,
                      X[idx, FI["dist_bps"]].astype(np.float32), s9, np.full(len(idx), mi, np.int8), clean_ep,
                      np.nan_to_num(-X[idx, FI["dist_bps"]].astype(np.float64), nan=-1e18),
                      np.nan_to_num(-X[idx, FI["ZL_P"]].astype(np.float64), nan=-1e18),
                      (inv.astype(np.int64) + 100_000 * mi) * 24 + hour, sbest,
                      np.where(np.isnan(X[idx, FI["dist_N"]]), -1e18, -X[idx, FI["dist_N"]].astype(np.float64)),
                      np.where(np.isnan(X[idx, FI["tow10_P"]]), -1e18, X[idx, FI["tow10_P"]].astype(np.float64))))
        w_ = wt[idx]
        chk.append(dict(month=mo, source=src, n=len(idx), clean_share=float(w_[clean].sum() / w_.sum()),
                        clean_share_episode=float(w_[clean_ep].sum() / w_.sum()), moved_share=float(w_[clean_ep & ~clean].sum() / w_.sum()),
                        best_single=f"{'+' if bsg > 0 else '−'}{FEATS[bf]}", best_single_train_auc=bauc))
    names = ("s", "sr", "y", "w", "d", "clean", "hour", "dist_bps", "s950", "mi", "clean_ep", "s_negdist", "s_negzlp", "cdh", "s_best", "s_negdistN", "s_tow10")
    D = {nm: np.concatenate([p[i] for p in parts]) for i, nm in enumerate(names)}
    return D, R, fit, chk


def metr(s, sr, y, w, th, thr):
    """AUCs and the weighted tp / fp at the causal θ (for pooling)."""
    m, mr = s >= th, sr >= thr
    tp, fp = w[m & (y == 1)].sum(), w[m & (y == 0)].sum()
    tpr, fpr = w[mr & (y == 1)].sum(), w[mr & (y == 0)].sum()
    return dict(n=int(len(y)), pos=int((y == 1).sum()), auc=wauc(s, y, w), auc_rule=wauc(sr, y, w), tp=float(tp), fp=float(fp),
                tpr=float(tpr), fpr=float(fpr), prec_th=float(tp / (tp + fp)) if tp + fp else np.nan,
                prec_th_rule=float(tpr / (tpr + fpr)) if tpr + fpr else np.nan)


def year_line(D, R, sel, months, rng, w=None, rng950=None, rngb=None):
    """pooled over the months of the selection: AUCs, ΔAUC CI (day-block bootstrap), months model better, pooled precision at θ."""
    w = D["w"] if w is None else w
    per = {}
    for mi, mo in months:
        r = R[(mo, "w2")]
        m = sel & (D["mi"] == mi)
        if (D["y"][m] == 1).sum() == 0 or (D["y"][m] == 0).sum() == 0:
            continue
        per[mo] = metr(D["s"][m], D["sr"][m], D["y"][m], w[m], r["th"], r["th_rule"])
        s9 = D["s950"][m]
        per[mo]["auc_950"] = wauc(s9, D["y"][m], w[m]) if not np.isnan(s9).any() else None
    if not per:
        return None
    m = sel & np.isin(D["mi"], [mi for mi, mo in months if mo in per])
    s, sr, y, ww, d = D["s"][m], D["sr"][m], D["y"][m], w[m], D["d"][m]
    tp, fp = sum(p["tp"] for p in per.values()), sum(p["fp"] for p in per.values())
    tpr, fpr = sum(p["tpr"] for p in per.values()), sum(p["fpr"] for p in per.values())
    s9 = D["s950"][m]
    out = dict(months=len(per), n=int(m.sum()), auc=wauc(s, y, ww), auc_rule=wauc(sr, y, ww),
               auc_950=wauc(s9, y, ww) if not np.isnan(s9).any() else None, dauc_ci=boot_dauc(s, sr, y, ww, d, rng),
               months_model_better=sum(1 for p in per.values() if p["auc"] > p["auc_rule"]),
               touch_rule_months=[mo for mo in per if R[(mo, "w2")]["th_rule"] == 0],
               months_model_better_ex_touch=sum(1 for mo, p in per.items() if p["auc"] > p["auc_rule"] and R[(mo, "w2")]["th_rule"] != 0),
               prec_th=tp / (tp + fp) if tp + fp else np.nan, prec_th_rule=tpr / (tpr + fpr) if tpr + fpr else np.nan)
    # Fable 3rd pass T6: one-feature baselines; T5: Kish effective n, base rate, frames per coin-day-hour (weighted)
    out["auc_negdist"], out["auc_negzlp"] = wauc(D["s_negdist"][m], y, ww), wauc(D["s_negzlp"][m], y, ww)
    out["auc_negdistN"], out["auc_tow10"], out["auc_best"] = (wauc(D[k][m], y, ww) for k in ("s_negdistN", "s_tow10", "s_best"))
    # U1: model − the per-month best single feature (picked on train), day-block CI (own rng, after the rule / tk950 CIs)
    out["dbest_ci"] = boot_dauc(s, D["s_best"][m], y, ww, d, rngb) if rngb is not None else None
    out["kish_n"] = float(ww.sum() ** 2 / (ww ** 2).sum())
    out["base_rate"] = float(ww[y == 1].sum() / ww.sum())
    ratio = ww / D["w"][m]
    _, first = np.unique(D["cdh"][m], return_index=True)
    out["coin_day_hours"] = int(len(first))
    out["frames_per_cdh"] = float(ww.sum() / ratio[first].sum())
    # critic review 16 (1): PS-1278 § 7 headline — day-block CI of AUC(model) − AUC(tk950), own rng (the rule CI above keeps rng 956)
    out["dauc950_ci"] = boot_dauc(s, s9, y, ww, d, rng950) if rng950 is not None and not np.isnan(s9).any() else None
    return out, per


BINS = (-np.inf, 0, 5, 10, 15, 20, 25, 30.0001, np.inf)


def dist_bins(D, sel, ym):
    """Fable 3rd pass T3: w2 base rate and AUC (model / rule / −ZL_P) per distance bin (bps from the wall) per year."""
    out = {}
    for y, ms in ym.items():
        sy = sel & np.isin(D["mi"], [mi for mi, _ in ms])
        for a, b in zip(BINS[:-1], BINS[1:]):
            m = sy & (D["dist_bps"] >= a) & (D["dist_bps"] < b)
            yy, ww = D["y"][m], D["w"][m]
            lab = "< 0" if a == -np.inf else (f"{a:g}–{min(b, 30):g}" if b != np.inf else "> 30")
            ok = (yy == 1).any() and (yy == 0).any()
            out[f"{y} {lab}"] = dict(n=int(m.sum()), pos=int((yy == 1).sum()), base_rate=float(ww[yy == 1].sum() / ww.sum()) if m.any() else None,
                                     auc=wauc(D["s"][m], yy, ww) if ok else None, auc_rule=wauc(D["sr"][m], yy, ww) if ok else None,
                                     auc_negzlp=wauc(D["s_negzlp"][m], yy, ww) if ok else None)
    return out


def verdict(yl):
    if any(yl.get(y) is None for y in YEARS):
        return "не ясно: нет года", {}
    nm = sum(yl[y][0]["months"] for y in YEARS)
    nb = sum(yl[y][0]["months_model_better"] for y in YEARS)
    c = dict(ci_both=all(yl[y][0]["dauc_ci"][0] > 0 for y in YEARS), months_75=nb >= 0.75 * nm,
             prec_both=all(yl[y][0]["prec_th"] > yl[y][0]["prec_th_rule"] for y in YEARS), months_better=f"{nb}/{nm}")
    return ("работает" if c["ci_both"] and c["months_75"] and c["prec_both"] else "не работает"), c


def read(mdir, eps, meta, outp, s950dir=None):
    D, R, fit, chk = rows_of(mdir, eps, meta, s950dir)
    np.savez(os.path.join(os.path.dirname(outp), "s1rows.npz"), **D)
    months = [(mi, mo) for mi, mo in enumerate(TEST_MONTHS) if (mo, "w2") in R]
    ym = {y: [(mi, mo) for mi, mo in months if mo.startswith(y)] for y in YEARS}
    allr = np.ones(len(D["y"]), bool)
    out = dict(check=chk, lines={})
    # full set — must reproduce fit.json years (rng 956, year order)
    rng = np.random.default_rng(956)
    r9 = np.random.default_rng(1278)
    rb = np.random.default_rng(1297)
    full = {y: year_line(D, R, allr, ym[y], rng, rng950=r9, rngb=rb) for y in YEARS}
    for y in YEARS:
        fy = fit["years"].get(y)
        if fy and (abs(fy["auc"] - full[y][0]["auc"]) > 1e-12 or fy["dauc_ci"] != full[y][0]["dauc_ci"]):
            sys.exit(f"read_s1: full {y} != fit.json years: {fy} vs {full[y][0]}")
    # clean subset (rng 1284), 2026 hour re-weighted to the clean-2025 mix
    cl = D["clean"]
    rng = np.random.default_rng(1284)
    clean = {y: year_line(D, R, cl, ym[y], rng, rng950=r9, rngb=rb) for y in YEARS}
    hist = {y: np.bincount(D["hour"][cl & np.isin(D["mi"], [mi for mi, _ in ym[y]])], weights=D["w"][cl & np.isin(D["mi"], [mi for mi, _ in ym[y]])],
                           minlength=24) for y in YEARS}
    pm = {y: h / h.sum() for y, h in hist.items()}
    hw = np.array([pm["2025"][h] / pm["2026"][h] if pm["2026"][h] > 0 else 0.0 for h in range(24)])
    clean_hw = year_line(D, R, cl, ym["2026"], rng, w=D["w"] * hw[D["hour"]], rng950=r9, rngb=rb)
    jn = [(mi, mo) for mi, mo in months if mo in JUNNOV]
    junnov = year_line(D, R, allr, jn, rng, rng950=r9, rngb=rb)
    vf, cf = verdict(full)
    vc, cc = verdict(clean)
    final = vf if vf != "работает" else ("работает" if vc == "работает" else "не ясно: данные")
    out["lines"] = dict(full={y: v[0] for y, v in full.items()}, clean={y: v[0] for y, v in clean.items()}, clean_2026_hourw=clean_hw[0],
                        junnov_2026=junnov[0] if junnov else None)
    out["months"] = dict(full={**full["2025"][1], **full["2026"][1]}, clean={**clean["2025"][1], **clean["2026"][1]})
    out["verdict"] = dict(full=vf, full_checks=cf, clean=vc, clean_checks=cc, final=final)
    out["hour"] = dict(clean_hist={y: [float(x) for x in h] for y, h in hist.items()}, weights_2026=[float(x) for x in hw])
    out["w2_rows"] = [R[(mo, "w2")] for _, mo in months]
    out["dist_bins"] = {nm: dist_bins(D, sel, ym) for nm, sel in (("full", allr), ("clean", cl))}
    out["moved"] = {y: float(D["w"][D["clean_ep"] & ~cl & np.isin(D["mi"], [mi for mi, _ in ym[y]])].sum()
                             / D["w"][np.isin(D["mi"], [mi for mi, _ in ym[y]])].sum()) for y in YEARS}
    # Fable re-validation (revalidate-b row 3): model − tk950 as the paired monthly Δ of the LOGGED fit.json AUCs (no refit; sign count)
    pr = {}
    for y in YEARS:
        dd = [R[(mo, "w2")]["auc"] - R[(mo, "w2")]["auc_950"] for _, mo in ym[y] if R[(mo, "w2")].get("auc_950") is not None]
        k, n = sum(x > 0 for x in dd), len(dd)
        sp = min(1.0, 2 * sum(math.comb(n, i) for i in range(max(k, n - k), n + 1)) / 2 ** n) if n else None
        pr[y] = dict(months=n, model_better=k, median=float(np.median(dd)) if dd else None, min=min(dd) if dd else None,
                     max=max(dd) if dd else None, sign_p=sp)
    out["verdict"]["paired_950"] = pr
    if s950dir:  # Fable 3rd pass T7: refit950 vs logged auc_950 (forward ≡ backward reproducibility on real data)
        d9 = [abs(p["auc_950"] - R[(mo, "w2")]["auc_950"]) for mo, p in out["months"]["full"].items() if p.get("auc_950") is not None]
        out["refit950_max_abs_diff"] = max(d9) if d9 else None
    out["verdict"]["best_single_full"] = {y: dict(auc=full[y][0]["auc_best"], dbest_ci=full[y][0]["dbest_ci"],
                                                  picks=sorted({c["best_single"] for c in chk if c["month"].startswith(y)})) for y in YEARS}
    # U2 (Fable 3rd pass part 2): gap-clean = «no chain gap yet», not a data control — a warm-only book (every 2025 frame, every 2026
    # coin-day without a snapshot) differs before the first gap too (≈ 20 % of episodes on the snapgap days)
    out["verdict"]["data_note"] = ("clean = «no chain gap yet», not «book verified»: a 2025-vs-2026 difference stays «не ясно: данные» on the "
                                   "clean subset too; full + clean passing does not clear the data question")
    out["secondary"] = {ln: [R[(mo, ln)] for _, mo in months if (mo, ln) in R] for ln in LABELS[1:]}
    out["not_fitted"] = fit.get("merge", {}).get("not_fitted", {})  # speed (owner 09.12): secondary label months not fitted
    json.dump(out, open(outp, "w"), indent=1, default=float)
    md(out, R, months)


def f3(x):
    return "—" if x is None or (isinstance(x, float) and np.isnan(x)) else f"{x:.3f}"


def md(out, R, months):
    print("## Step 1 read (w2): model (6 families) vs rule vs tk950-family\n")
    v = out["verdict"]
    L = out["lines"]
    sets = (("full", L["full"]), ("clean", L["clean"]), ("clean, 2026 hour-w", {"2026": L["clean_2026_hourw"]}),
            ("Jun–Nov 2026", {"2026": L["junnov_2026"]}))
    ci = lambda c: "—" if c is None else "[" + ", ".join(f"{x:+.4f}" for x in c) + "]"  # noqa: E731
    print("### Headline (PS-1278 § 7): all families vs the tk950 family — ΔAUC = AUC(model) − AUC(tk950), day-block 95 % CI\n")
    print("| set | year | months | AUC model | AUC tk950 | ΔAUC | CI |")
    print("|---|---|---|---|---|---|---|")
    for nm, ys in sets:
        for y, r in ys.items():
            if r is None:
                continue
            d9 = r["auc"] - r["auc_950"] if r["auc_950"] is not None else None
            print(f"| {nm} | {y} | {r['months']} | {f3(r['auc'])} | {f3(r['auc_950'])} | {'—' if d9 is None else f'{d9:+.4f}'} | {ci(r['dauc950_ci'])} |")
    print("\nModel vs tk950 (logged fit.json AUCs per month, no refit; critic review 21: no size wording): " + "; ".join(
        f"{y} model > tk950 in {p['model_better']} / {p['months']} months, median Δ {p['median']:+.4f}"
        for y, p in v["paired_950"].items() if p["months"]))
    if "refit950_max_abs_diff" in out:
        print(f"\nrefit950 vs logged auc_950: max |diff| = {out['refit950_max_abs_diff']}")
    print("\n### PS-1240 verdict: vs the simple rule (beaten by construction — the rule has no partial-eat term)\n")
    bt = v["best_single_full"]
    print(f"Verdict: **{v['final']}** (full: {v['full']} {v['full_checks']}; clean: {v['clean']} {v['clean_checks']}); best single feature "
          f"(picked per month on train, full): " + "; ".join(f"{y} AUC {b['auc']:.3f}, model − it CI {ci(b['dbest_ci'])}, picks {', '.join(b['picks'])}"
                                                           for y, b in bt.items()) + "; model − tk950 (review 20): monthly Δ from fit.json, full set only: "
          + "; ".join(f"{y} model > tk950 in {p['model_better']} / {p['months']} months, median Δ {p['median']:+.4f}" for y, p in v["paired_950"].items() if p["months"])
          + ("" if "refit950_max_abs_diff" in out else " (per-frame CI, clean-subset tk950 line, T7: deferred, not computed)") + f". {v['data_note']}.\n")
    print("| set | year | AUC model | AUC rule | AUC best single (train-picked) | model − best single CI | AUC −dist_N | AUC +tow10_P | AUC −dist_bps | AUC −ZL_P | "
          "base rate | Kish n_eff | coin-day-hours | weighted frames / coin-day-hour |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for nm, ys in sets:
        for y, r in ys.items():
            if r is None:
                continue
            print(f"| {nm} | {y} | {f3(r['auc'])} | {f3(r['auc_rule'])} | {f3(r['auc_best'])} | {ci(r['dbest_ci'])} | {f3(r['auc_negdistN'])} | "
                  f"{f3(r['auc_tow10'])} | {f3(r['auc_negdist'])} | {f3(r['auc_negzlp'])} | {r['base_rate']:.4f} | "
                  f"{r['kish_n']:,.0f}{' (мало)' if r['kish_n'] < 30 else ''} | {r['coin_day_hours']:,} | {r['frames_per_cdh']:.1f} |")
    print("\nBest single feature per month (picked on train): " + ", ".join(f"{c['month']} {c['best_single']} ({c['best_single_train_auc']:.3f})" for c in out["check"]))
    print(f"\nClean is frame-level (τ < first unrepaired gap + 30 min); weight share clean by episode t0 but not by frame (moved): "
          + ", ".join(f"{y} {v_:.1%}" for y, v_ in out["moved"].items()) + "\n")
    print("| set | year | months | n frames | AUC model | AUC rule | ΔAUC vs rule CI | months model > rule (excl. touch-rule months) | prec@θ model | prec@θ rule |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for nm, ys in sets:
        for y, r in ys.items():
            if r is None:
                continue
            tr = r["touch_rule_months"]
            print(f"| {nm} | {y} | {r['months']} | {r['n']:,} | {f3(r['auc'])} | {f3(r['auc_rule'])} | {ci(r['dauc_ci'])} | "
                  f"{r['months_model_better']} / {r['months']} ({r['months_model_better_ex_touch']} / {r['months'] - len(tr)}; touch rule θ = 0: {', '.join(tr) or 'none'}) | "
                  f"{f3(r['prec_th'])} | {f3(r['prec_th_rule'])} |")
    print("\n| month | src | clean share | AUC model | tk950 | rule | Δ model − tk950 | clean AUC model | clean tk950 | clean rule | prec@θ m / r | clean prec@θ m / r |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    ck = {c["month"]: c for c in out["check"]}
    for _, mo in months:
        f, c, r = out["months"]["full"].get(mo), out["months"]["clean"].get(mo), R[(mo, "w2")]
        if f is None:
            continue
        a9 = r.get("auc_950")
        c = c or {}
        print(f"| {mo}{' (touch rule θ = 0)' if r['th_rule'] == 0 else ''} | {ck[mo]['source']} | {ck[mo]['clean_share']:.0%} | {f3(f['auc'])} | {f3(a9)} | {f3(f['auc_rule'])} | "
              f"{(f['auc'] - a9) if a9 is not None else float('nan'):+.3f} | {f3(c.get('auc'))} | {f3(c.get('auc_950'))} | {f3(c.get('auc_rule'))} | "
              f"{f3(f['prec_th'])} / {f3(f['prec_th_rule'])} | {f3(c.get('prec_th'))} / {f3(c.get('prec_th_rule'))} |")
    print("\nw2 by distance to the wall (bps), per year (step 2 acts at ≈ 28 bps):\n")
    print("| set | year bin | n frames | n pos | base rate | AUC model | AUC rule | AUC −ZL_P |")
    print("|---|---|---|---|---|---|---|---|")
    for nm, bins in out["dist_bins"].items():
        for k, b in bins.items():
            br = "—" if b["base_rate"] is None else f"{b['base_rate']:.4f}"
            print(f"| {nm} | {k} | {b['n']:,} | {b['pos']:,} | {br} | "
                  f"{f3(b['auc'])} | {f3(b['auc_rule'])} | {f3(b['auc_negzlp'])} |")
    print("\nPS-1240 w2 per-month metrics (fit.json rows, full set):\n")
    print("| month | n | n pos | base rate | prec@θ m / r | rec@θ m / r | prec@top2 % m / r | rec@top2 % m / r |")
    print("|---|---|---|---|---|---|---|---|")
    for r in out["w2_rows"]:
        print(f"| {r['month']}{' (touch rule θ = 0)' if r['th_rule'] == 0 else ''} | {r['n']:,} | {r['pos']:,} | {r['base_rate']:.4f} | "
              f"{f3(r['prec_th'])} / {f3(r['prec_th_rule'])} | {f3(r['rec_th'])} / {f3(r['rec_th_rule'])} | "
              f"{f3(r['prec_top'])} / {f3(r['prec_top_rule'])} | {f3(r['rec_top'])} / {f3(r['rec_top_rule'])} |")
    print("\nSecondary labels (full set only; scores not kept):\n")
    if out.get("not_fitted"):
        print("Not fitted (speed, owner 09.12; secondary labels feed no verdict): " + "; ".join(f"{ln} {', '.join(ms)}" for ln, ms in out["not_fitted"].items()) + "\n")
    print("| label | month | AUC model | AUC rule | prec@θ m / r | rec@θ m / r | base rate |")
    print("|---|---|---|---|---|---|---|")
    print("Months per secondary label: " + "; ".join(f"{ln} {y} {sum(r['month'].startswith(y) for r in rs)}" for ln, rs in out["secondary"].items() for y in YEARS) + "\n")
    for ln, rs in out["secondary"].items():
        for r in rs:
            print(f"| {ln} | {r['month']} | {f3(r['auc'])} | {f3(r['auc_rule'])} | {f3(r['prec_th'])} / {f3(r['prec_th_rule'])} | "
                  f"{f3(r['rec_th'])} / {f3(r['rec_th_rule'])} | {r['base_rate']:.4f} |")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[0] == "refit950":
        refit950(a[1], a[2], int(a[3]) if len(a) > 3 else 2)
    elif a[0] == "read":
        read(a[1], a[2], a[3], a[4], a[5] if len(a) > 5 else None)
