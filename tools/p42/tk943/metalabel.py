#!/usr/bin/env python3
"""TK-943 B (prereg PS-1215): LightGBM meta-label filter on the K5N base trades — label B1 stop / B2 loss (stop or small minus);
pre-entry book + tape features (TK-935 measures, López-normalised), purged walk-forward CV by month inside the training year,
train one year -> test the other; skip the top k % predicted.

  python3 metalabel.py <measures.csv> <join.csv> <tk930 rundir> <tk936 root> <outdir>
"""
import csv
import datetime as dt
import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "tools", "p42", "tk938"))
import lightgbm as lgb  # noqa: E402
import combos as C  # noqa: E402
import metrics as M  # noqa: E402
from join import T0, WIN  # noqa: E402

PARAMS = dict(objective="binary", num_leaves=7, max_depth=3, learning_rate=0.03, min_child_samples=15, bagging_fraction=0.8, bagging_freq=1,
              feature_fraction=0.7, lambda_l2=1.0, is_unbalance=True, seed=943, verbose=-1, num_threads=4)
TREES = (50, 100, 200, 400)
KS = (5, 10, 20)
DAY = 86_400_000
RAW_USD = ("Zb_", "ZL_", "Zu_", "Za_", "Amax_usd")


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def natr_proxy(root):
    """(sym, sig abs ms) -> first-take distance from the e1 fill, bps (take1 = t_low · NATR)."""
    out = {}
    for y, ws in WIN.items():
        for w in ws:
            d = f"{root}/{'y25' if y == '2025' else 'y26'}/{w}/c5n/short-orders.csv"
            b0 = ms(T0[w])
            e, t = {}, {}
            for r in csv.DictReader(open(d)):
                k = (r["sym"], b0 + int(r["sig_ms"]))
                if r["role"] == "e1" and r["event"] == "fill":
                    e.setdefault(k, int(r["px_e8"]))
                elif r["role"] == "take1" and r["event"] == "place":
                    t.setdefault(k, int(r["px_e8"]))
            for k in e:
                if k in t:
                    out[k] = 1e4 * (e[k] - t[k]) / e[k]
    return out


def normsum(rundir, sym, t):
    p = f"{rundir}/w/{sym}-{t}.npz"
    if not os.path.exists(p):
        return None
    z = np.load(p)
    return [float(x) for x in z["normsum"]] if "normsum" in z else None


def features(r, ev, N, ns):
    """one row: TK-938 numbers + flags + every pre-R measure (ratios as is, raw $ ÷ the coin's normal Σ 1 %, bps ÷ N) + context."""
    f = {}
    for k, v in ev["num"].items():
        f["n_" + k] = v
    for k, v in ev["fl"].items():
        f["f_" + k] = v
    nb = ns[0] if ns and ns[0] > 0 else None
    na = ns[1] if ns and ns[1] > 0 else None
    for k, v in r.items():
        pre_bin = k.startswith("b-")
        snap = k.endswith(("_m60", "_m30", "_t"))
        if not (pre_bin or snap) or v in ("", None):
            continue
        try:
            x = float(v)
        except ValueError:
            continue
        if not math.isfinite(x):
            continue
        if snap and k.startswith(RAW_USD) and "r_" not in k and "rm_" not in k:
            norm = na if k.startswith(("Za_", "Amax_usd")) else nb
            f["u_" + k] = x / norm if norm else None
        elif snap and "_bps_" in k:
            f["p_" + k] = x / N if N else None
            f[k] = x
        elif pre_bin and any(s in k for s in ("_add_", "_fill_", "_cancel_", "_taker_", "_refill_")):
            side = na if ("_a" in k.split("_", 1)[1][:8] and "taker" not in k) else nb
            if "taker" in k:
                side = (nb + na) / 2 if nb and na else None
            f["u_" + k] = x / side if side else None
        else:
            f[k] = x
    f["c_dist_N"] = ev["ctx"]["dist_bps"] / N if N else None
    f["c_N"] = N
    f["c_hour_sin"], f["c_hour_cos"], f["c_heat"] = ev["ctx"]["hour_sin"], ev["ctx"]["hour_cos"], ev["ctx"]["coin_heat"]
    return f


def purged_cv(X, y, days, months):
    """month folds, 1-day embargo around the test month; returns the best tree count and the out-of-fold predictions at it."""
    best = None
    for nt in TREES:
        oof = np.full(len(y), np.nan)
        for m in sorted(set(months)):
            te = months == m
            lo, hi = days[te].min(), days[te].max()
            tr = ~te & ((days < lo - DAY) | (days > hi + DAY))
            if y[tr].sum() < 3:
                continue
            b = lgb.train(PARAMS, lgb.Dataset(X[tr], y[tr]), num_boost_round=nt)
            oof[te] = b.predict(X[te])
        ok = ~np.isnan(oof)
        p = np.clip(oof[ok], 1e-6, 1 - 1e-6)
        ll = -float(np.mean(y[ok] * np.log(p) + (1 - y[ok]) * np.log(1 - p)))
        if best is None or ll < best[0]:
            best = (ll, nt, oof)
    return best


def auc(y, p):
    o = np.argsort(p)
    r = np.empty(len(p))
    r[o] = np.arange(1, len(p) + 1)
    n1 = y.sum()
    n0 = len(y) - n1
    return float((r[y == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)) if n1 and n0 else None


def main(meas, join, rundir, root, outdir):
    os.makedirs(outdir, exist_ok=True)
    J = {(r["sym"], int(r["t"])): r for r in csv.DictReader(open(join))}
    evs = {(e["sym"], e["t"]): e for e in C.load(meas) if e["ev"] == "trade"}
    raw = {(r["sym"], int(r["t"])): r for r in csv.DictReader(open(meas, encoding="utf-8")) if r["ev"] == "trade"}
    NP = natr_proxy(root)
    rows = []
    for k, j in J.items():
        if k not in evs:
            continue
        ev = evs[k]
        f = features(raw[k], ev, NP.get(k), normsum(rundir, k[0], k[1]))
        rows.append(dict(sym=k[0], t=k[1], out=j["out"], pnl=float(j["b_net"]), year=j["day"][:4], month=j["day"][:7],
                         when=ev["when"], f=f))
    names = sorted({n for r in rows for n in r["f"]})
    mode = os.environ.get("TK943_B", "prereg")
    if mode.startswith("compact") or mode == "pooled-compact":
        names = [n for n in names if n.startswith(("n_", "c_"))] + ["p_Wb_bps_t"]
    X = np.array([[r["f"].get(n) if r["f"].get(n) is not None else np.nan for n in names] for r in rows], dtype=float)
    meta = dict(mode=mode, rows=len(rows), features=len(names), natr_missing=sum(r["f"]["c_N"] is None for r in rows))
    print(json.dumps(meta))
    years = np.array([r["year"] for r in rows])
    days = np.array([M.DAY * (r["t"] // M.DAY) for r in rows])
    months = np.array([r["month"] for r in rows])
    res = []
    preds = {}
    for lab, yfun in (("B1 stop", lambda r: r["out"] == "stop"), ("B2 loss", lambda r: r["out"] != "win")):
        y = np.array([yfun(r) for r in rows], dtype=float)
        if mode.startswith("pooled"):
            # amendment F2: one purged walk-forward CV over both years (month folds, 1-day embargo) -> every trade predicted out of fold
            ll, nt, oof = purged_cv(X, y, days, months)
            dirs = [("oof", "2025", oof[years == "2025"], oof), ("oof", "2026", oof[years == "2026"], oof)]
            imp = []
        else:
            dirs = []
            for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
                tr, te = years == tr_y, years == te_y
                ll, nt, oof = purged_cv(X[tr], y[tr], days[tr], months[tr])
                b = lgb.train(PARAMS, lgb.Dataset(X[tr], y[tr]), num_boost_round=nt)
                dirs.append((tr_y, te_y, b.predict(X[te]), oof, ll, nt, b))
        for d in dirs:
            if mode.startswith("pooled"):
                tr_y, te_y, p, oofd = d
                b = None
            else:
                tr_y, te_y, p, oofd, ll, nt, b = d
            te = years == te_y
            imp = sorted(zip(b.feature_importance("gain"), names), reverse=True)[:12] if b is not None else []
            ok = ~np.isnan(oofd)
            preds[(lab, te_y)] = p
            test = [rows[i] for i in np.where(te)[0]]
            for k in KS:
                th = float(np.quantile(oofd[ok], 1 - k / 100))
                skip = p >= th
                sk = [e for e, s in zip(test, skip) if s]
                kept = [e for e, s in zip(test, skip) if not s]
                V = -sum(e["pnl"] for e in sk)
                pct = M.random_pct(test, len(sk), V, lambda s: -sum(e["pnl"] for e in s)) if sk else (None, None)
                yo = y[te]
                res.append(dict(label=lab, train=tr_y, test=te_y, k=k, trees=nt, cv_logloss=round(ll, 4), cv_auc=auc(y[~np.isnan(oofd)] if mode.startswith("pooled") else y[years == tr_y][ok], oofd[ok]),
                                test_auc=auc(yo[~np.isnan(p)], p[~np.isnan(p)]), th=th, n_skip=len(sk), V=V, pct=pct[0], p95=pct[1],
                                passed=bool(sk) and V > 0 and pct[0] is not None and V >= pct[1],
                                skip_lines=M.lines(sk), base_lines=M.lines(test), kept_lines=M.lines(kept),
                                base_curve=M.curve(sorted(test, key=lambda e: e["t"])), kept_curve=M.curve(sorted(kept, key=lambda e: e["t"])),
                                top_gain=[(n, round(g, 1)) for g, n in imp], skipped=[(e["when"], e["sym"], e["out"], round(e["pnl"], 1)) for e in sk]))
                with open(f"{outdir}/months-{lab.split()[0]}-k{k}-{te_y}.md", "w") as fo:
                    fo.write(chr(10).join(M.table(test, kept)) + chr(10))
    json.dump(res, open(f"{outdir}/results.json", "w"), indent=1, default=float)
    with open(f"{outdir}/preds.csv", "w", newline="") as fo:
        w = csv.writer(fo)
        w.writerow(["sym", "t", "year", "out", "pnl", "p_B1", "p_B2"])
        for i, r in enumerate(rows):
            te_y = r["year"]
            idx = int(np.sum(years[:i] == te_y))
            w.writerow([r["sym"], r["t"], te_y, r["out"], r["pnl"], preds[("B1 stop", te_y)][idx], preds[("B2 loss", te_y)][idx]])
    for x in res:
        s = x["skip_lines"]
        print(f"{x['label']} {x['train']}->{x['test']} k{x['k']} trees {x['trees']} cvAUC {x['cv_auc']:.2f} testAUC {x['test_auc']:.2f} skip {x['n_skip']}: "
              f"stops {s['stop'][0]} ({s['stop'][1]:+.0f}) small {s['small'][0]} ({s['small'][1]:+.0f}) wins {s['win'][0]} ({s['win'][1]:+.0f}) "
              f"V {x['V']:+.0f} pct {x['pct']} p95 {x['p95']} pass {x['passed']}")


if __name__ == "__main__":
    main(*sys.argv[1:6])
