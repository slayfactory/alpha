#!/usr/bin/env python3
"""TK-956 step 2 (prereg PS-1240): the eat model at our L — a forced bid-side episode at L from the signal on the trimmed store of the
setup's coin-days, scored by the step-1 models; the first causal fire per setup and scorer.

  python3 apply.py <setups.csv> <setstore> <model dir> <out dir> [workers=4]

Scorers: wf (walk-forward model of the setup's month, θ from fit.json), lomo (leave-one-month-out, θ from lomo.json; not time-causal),
rule (towL1_P within k ticks, k / θ of the month from fit.json). A fire = the first frame τ ∈ [signal, base entry] with score ≥ θ; the
engine adds the latency to t_ms. Out: <out>/fires.csv (sym, sig_abs, ent_abs, scorer, t_ms, score, frames), <out>/frames/<sym>-<sig>.npz.
"""
import csv
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pack  # noqa: E402
import walls  # noqa: E402
from extract import ms  # noqa: E402
from model import FAMILY, FEATS, rule_score  # noqa: E402

DAY = 86_400_000
CFG = {}


def day_of(t):
    return str(np.datetime64(int(t), "ms").astype("datetime64[D]"))


def frames(store, sym, sig, end, L):
    """frames of the forced episode at L over [sig, end] (one or more coin-days)."""
    Xs, Ts = [], []
    d = ms(day_of(sig))
    while d <= end:
        p = f"{store}/{sym}/{day_of(d)}.t956"
        if not os.path.exists(p):
            return None, None, f"missing {day_of(d)}"
        meta, _ = pack.read(p)
        c_abs = int(round(L / float(meta["tick"])))
        s, _r = walls.process(p, None, forced=[(False, c_abs, max(sig, d))])
        if "_X" in s:
            t = s["_M"][:, 1]
            m = (t >= sig) & (t <= end)
            Xs.append(s["_X"][m])
            Ts.append(t[m])
        d += DAY
    if not Xs:
        return np.zeros((0, len(FEATS)), np.float32), np.zeros(0, np.int64), "no frames"
    return np.concatenate(Xs), np.concatenate(Ts), "ok"


def one(r):
    import lightgbm as lgb
    sym, sig, ent = r["sym"], int(r["sig_abs"]), int(r["ent_abs"])
    L = int(r["L_e8"]) / 1e8
    X, T, st = frames(CFG["store"], sym, sig, ent, L)
    out = dict(sym=sym, sig_abs=sig, ent_abs=ent, status=st, frames=0 if X is None else len(X), fires={})
    if X is None or not len(X):
        return out
    mo = day_of(sig)[:7]
    cols = CFG["cols"]
    sc = {}
    if mo in CFG["wf"]:
        sc["wf"] = (lgb.Booster(model_file=f"{CFG['mdir']}/model-w2-{mo}.txt").predict(X[:, cols]), CFG["wf"][mo]["th"])
        sc["rule"] = (rule_score(X, CFG["wf"][mo]["rule_k"]), CFG["wf"][mo]["th_rule"])
    if mo in CFG["lomo"]:
        sc["lomo"] = (lgb.Booster(model_file=f"{CFG['mdir']}/model-lomo-w2-{mo}.txt").predict(X[:, cols]), CFG["lomo"][mo]["th"])
    for k, (s, th) in sc.items():
        hit = np.flatnonzero(s >= th)
        if len(hit):
            out["fires"][k] = (int(T[hit[0]]), float(s[hit[0]]))
    os.makedirs(f"{CFG['out']}/frames", exist_ok=True)
    np.savez_compressed(f"{CFG['out']}/frames/{sym}-{sig}.npz", X=X, T=T, **{k: v[0] for k, v in sc.items()})
    return out


def main(setups, store, mdir, out, workers=4):
    os.makedirs(out, exist_ok=True)
    fit = json.load(open(f"{mdir}/fit.json"))
    keep = fit["selection"]["keep"]
    CFG.update(store=store, mdir=mdir, out=out, cols=[i for i, c in enumerate(FEATS) if FAMILY[c] in keep],
               wf={r["month"]: r for r in fit["months"] if r["label"] == "w2"},
               lomo=json.load(open(f"{mdir}/lomo.json")) if os.path.exists(f"{mdir}/lomo.json") else {})
    rows = [r for r in csv.DictReader(open(setups)) if r["ent_abs"]]
    with Pool(workers) as p, open(f"{out}/fires.csv", "w", newline="") as f, open(f"{out}/status.jsonl", "w") as fs:
        w = csv.writer(f)
        w.writerow(["sym", "sig_abs", "ent_abs", "scorer", "t_ms", "score", "frames"])
        for o in p.imap_unordered(one, rows):
            fs.write(json.dumps({k: v for k, v in o.items() if k != "fires"}) + "\n")
            for k, (t, s) in o["fires"].items():
                w.writerow([o["sym"], o["sig_abs"], o["ent_abs"], k, t, f"{s:.5f}", o["frames"]])


if __name__ == "__main__":
    a = sys.argv[1:]
    main(a[0], a[1], a[2], a[3], int(a[4]) if len(a) > 4 else 4)
