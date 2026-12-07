#!/usr/bin/env python3
"""TK-943 A (prereg PS-1215): LightGBM on the «eaten within 2 s» frames; purged walk-forward CV by month inside the training year;
the model enters a test setup at the first frame with p >= θ_q; P&L = the k5n2 touch part (engine exits, 2,5 % stop) x full stake,
corrected by the entry price shift. Compared with the base K5N line and the plain touch line.

  python3 modela.py <frames tfill.npz> <frames touch.npz> <join.csv> <outdir>
"""
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lightgbm as lgb  # noqa: E402
import metrics as M  # noqa: E402
from metalabel import PARAMS, TREES  # noqa: E402

QS = (1, 2, 5)
POS = 2500.0
LAT = 200


def load(path):
    z = np.load(path)
    info = [json.loads(l) for l in open(path.replace(".npz", "-events.jsonl"))]
    return z, info


def purged_cv(X, y, ev_day, ev_month):
    best = None
    for nt in TREES:
        oof = np.full(len(y), np.nan)
        for m in sorted(set(ev_month)):
            te = ev_month == m
            lo, hi = ev_day[te].min(), ev_day[te].max()
            tr = ~te & ((ev_day < lo - M.DAY) | (ev_day > hi + M.DAY))
            if y[tr].sum() < 5:
                continue
            b = lgb.train(PARAMS, lgb.Dataset(X[tr], y[tr]), num_boost_round=nt)
            oof[te] = b.predict(X[te])
        ok = ~np.isnan(oof)
        p = np.clip(oof[ok], 1e-6, 1 - 1e-6)
        ll = -float(np.mean(y[ok] * np.log(p) + (1 - y[ok]) * np.log(1 - p)))
        if best is None or ll < best[0]:
            best = (ll, nt, oof)
    return best


def day_ms(d):
    import datetime as dt
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


WROOT = os.environ.get("TK943_WIN", "/data/tk943/win")
PRICE = os.environ.get("TK943_PRICE", "tape")  # amendment A (PS-1220): tape | none | replay (the void prereg pricing)
_TAPE = {}


def last_sell(sym, t_key, t):
    """the last clean CHFT taker-sell print at or before t in the tfill window (sym, t_key)."""
    k = (sym, t_key)
    if k not in _TAPE:
        z = np.load(f"{WROOT}/w/{sym}-{t_key}.npz")
        m = (z["tr_px"] > 0) & (z["tr_qty"] > 0) & z["tr_bm"].astype(bool)
        _TAPE[k] = (z["tr_t"][m], z["tr_px"][m])
    tt, pp = _TAPE[k]
    i = int(np.searchsorted(tt, t, "right")) - 1
    return float(pp[i]) if i >= 0 else None


def main(f_tfill, f_touch, join, outdir):
    os.makedirs(outdir, exist_ok=True)
    J = list(csv.DictReader(open(join)))
    by_touch = {(r["sym"], int(r["t_entry"])): r for r in J if r["t_fill"] == "1"}
    parts = []
    for path in (f_tfill, f_touch):
        z, info = load(path)
        ev = z["ev"]
        parts.append(dict(X=z["X"], y=z["y"], tau=z["tau"], bb=z["bb"], ev=ev, info=info, feats=list(z["feats"])))
    feats = parts[0]["feats"]
    summary = dict(frames={}, events={})
    res = []
    for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
        Xs, ys, days, months = [], [], [], []
        for p in parts:
            yr = np.array([p["info"][i]["day"][:4] for i in p["ev"]])
            m = yr == tr_y
            Xs.append(p["X"][m]); ys.append(p["y"][m])
            days.append(np.array([day_ms(p["info"][i]["day"]) for i in p["ev"][m]]))
            months.append(np.array([p["info"][i]["day"][:7] for i in p["ev"][m]]))
        X, y, d, mo = np.concatenate(Xs), np.concatenate(ys).astype(float), np.concatenate(days), np.concatenate(months)
        ll, nt, oof = purged_cv(X, y, d, mo)
        ok = ~np.isnan(oof)
        b = lgb.train(PARAMS, lgb.Dataset(X, y), num_boost_round=nt)
        imp = sorted(zip(b.feature_importance("gain"), feats), reverse=True)[:10]
        summary["frames"][tr_y] = dict(frames=int(len(y)), positive=int(y.sum()), trees=nt, cv_logloss=ll)
        # test: tfill events of the test year
        P = parts[0]
        yr = np.array([P["info"][i]["day"][:4] for i in P["ev"]])
        mt = yr == te_y
        pt = b.predict(P["X"][mt])
        evt, taut, bbt = P["ev"][mt], P["tau"][mt], P["bb"][mt]
        base = []
        for r in J:
            if r["day"][:4] == te_y:
                base.append(dict(t=int(r["b_entry"]), pnl=float(r["b_net"]), out=r["out"], sym=r["sym"]))
        pool_keys = {tuple(P["info"][i]["key"]) for i in set(evt.tolist())}
        touch_line = []
        for k in pool_keys:
            r = by_touch[(k[0], int(k[1]))]
            pn = float(r["t_net"])
            touch_line.append(dict(t=int(r["t_entry"]), pnl=pn, out="stop" if r["t_kind"] == "stop" else ("win" if pn > 0 else "loss"), sym=r["sym"]))
        for q in QS:
            th = float(np.quantile(oof[ok], 1 - q / 100))
            model, broken, ex = [], 0, []
            for e in sorted(set(evt.tolist())):
                idx = np.where(evt == e)[0]
                hit = idx[pt[idx] >= th]
                if not len(hit):
                    continue
                i = hit[0]
                tau = int(taut[i])
                nxt = idx[idx > i]
                pm = float(bbt[nxt[0]]) if len(nxt) else float(bbt[i])
                k = tuple(P["info"][e]["key"])
                r = by_touch[(k[0], int(k[1]))]
                tpx = float(r["t_px"])
                if PRICE == "replay":
                    pn = float(r["t_net"]) + POS * (pm - tpx) / tpx
                elif PRICE == "none":
                    pm = tpx
                    pn = float(r["t_net"])
                else:
                    ref = last_sell(k[0], int(k[1]), int(r["t_entry"]))
                    pm_ = last_sell(k[0], int(k[1]), tau + LAT)
                    if ref is None or pm_ is None:
                        ref = pm_ = 1.0
                    pm, tpx = pm_, ref
                    pn = float(r["t_net"]) + POS * (pm - tpx) / tpx
                if int(r["t_exit"]) < tau + LAT:
                    broken += 1
                    pn = float(r["t_net"])
                o = "stop" if r["t_kind"] == "stop" else ("win" if pn > 0 else "loss")
                model.append(dict(t=tau + LAT, pnl=pn, out=o, sym=r["sym"]))
                ex.append(dict(sym=r["sym"], when=tau + LAT, wait_s=round((tau - int(P["info"][e]["arr"])) / 1000, 2), shift_bps=round(1e4 * (pm / tpx - 1), 1),
                               touch_usd=round(float(r["t_net"]), 1), model_usd=round(pn, 1), base_out=r["out"], base_usd=round(float(r["b_net"]), 1), exit=r["t_kind"]))
            S = sum(e["pnl"] for e in model)
            pct = M.random_pct(touch_line, len(model), S, lambda s: sum(e["pnl"] for e in s)) if model else (None, None)
            Sb = sum(e["pnl"] for e in base)
            res.append(dict(train=tr_y, test=te_y, q=q, th=th, trees=nt, n=len(model), broken=broken, sum=S, base_sum=Sb, touch_sum=sum(e["pnl"] for e in touch_line),
                            touch_n=len(touch_line), pct=pct[0], p95=pct[1], passed=bool(model) and S > Sb and pct[1] is not None and S >= pct[1],
                            lines=M.lines(model), base_lines=M.lines(base), touch_lines=M.lines(touch_line), curve=M.curve(sorted(model, key=lambda e: e["t"])),
                            base_curve=M.curve(sorted(base, key=lambda e: e["t"])), touch_curve=M.curve(sorted(touch_line, key=lambda e: e["t"])),
                            top_gain=[(n, round(float(g), 1)) for g, n in imp], examples=ex))
            with open(f"{outdir}/months-q{q}-{te_y}-base.md", "w") as fo:
                fo.write("\n".join(M.table(base, model)) + "\n")
            with open(f"{outdir}/months-q{q}-{te_y}-touch.md", "w") as fo:
                fo.write("\n".join(M.table(touch_line, model)) + "\n")
    json.dump(dict(summary=summary, res=res), open(f"{outdir}/results.json", "w"), indent=1, default=float)
    print(json.dumps(summary, default=float))
    for x in res:
        L_, B_, T_ = x["lines"], x["base_lines"], x["touch_lines"]
        f = lambda d: f"st {d['stop'][0]} ({d['stop'][1]:+.0f}) sm {d['small'][0]} ({d['small'][1]:+.0f}) w {d['win'][0]} ({d['win'][1]:+.0f}) Σ {d['sum']:+.0f}"  # noqa: E731
        print(f"{x['train']}->{x['test']} q{x['q']} n {x['n']} broken {x['broken']} | model {f(L_)} hi {x['curve'][0]} gap {x['curve'][1]:.0f} | "
              f"base {f(B_)} hi {x['base_curve'][0]} gap {x['base_curve'][1]:.0f} | touch {f(T_)} | pct {x['pct']} p95 {x['p95']} pass {x['passed']}")


if __name__ == "__main__":
    main(*sys.argv[1:5])
