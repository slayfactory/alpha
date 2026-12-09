#!/usr/bin/env python3
"""TK-956 step 2 (prereg PS-1240): the eat model at our L — a forced bid-side episode at L from the signal on the trimmed store of the
setup's coin-days, scored by the step-1 models; the first causal fire per setup and scorer.

  python3 apply.py <setups.csv> <setstore> <model dir> <out dir> [workers=4]          (PS-1240 step 2 — VOID by amendment 9 PS-1286, kept for the record)
  python3 apply.py sig <cands.csv> <store> <model dir> <out dir> [workers=4]       (amendments 9 / 9b PS-1286 / PS-1288: the score at the signal)
  python3 apply.py sig2b <cands.csv> <store> <model dir> <out dir> [workers=4]     (amendment 15, step 2b: a frame forced at the signal, no zone gate)

sig mode: every owned K5N candidate of `sigjobs.py` (sym, sig_abs, L_e8, …): a forced bid episode at L opened at signal − 30 min on the store
file that holds the signal (a per-candidate window <sym>/<day>.h<h_from>.t956 of `extract.py` windowed jobs, else the coin-day file);
the frame = the LAST frame τ with signal − 60 s ≤ τ ≤ signal; scores wf (the walk-forward w2 model of the candidate's month, kept columns)
and rule (rule_score with the month's k) on that frame → <out>/sigscores.csv (sym, sig_abs, month, status, t_frame, age_ms, dist_bps,
dist_ticks, P_norm, s_wf, s_rule); the frames' feature rows → <out>/sigX.npz (for the full-vs-window check).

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
from model import FAMILY, FEATS, FI, rule_score  # noqa: E402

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


SIG_OPEN = 30 * 60_000
SIG_AGE = 60_000


def store_file(store, sym, sig):
    """the window file whose [w0, w1) holds the signal, else the coin-day file of the signal day."""
    best = None
    d = f"{store}/{sym}"
    for fn in sorted(os.listdir(d)) if os.path.isdir(d) else []:
        if ".h" in fn and fn.endswith(".t956"):
            h0 = int(fn.split(".h")[1].split(".")[0])
            if h0 + 2 * 30 * 60_000 <= sig - SIG_OPEN and h0 <= sig:
                best = f"{d}/{fn}" if best is None or h0 > int(best.split(".h")[1].split(".")[0]) else best
    if best:
        return best
    p = f"{d}/{day_of(sig)}.t956"
    return p if os.path.exists(p) else None


def sig_frame(path, sig, L, fw=False):
    """fw (step 2b, amendment 15): frames forced in [signal − 60 s, signal] without the zone / dirty / cadence gates → the last one ≤ signal."""
    meta, _ = pack.read(path, only=["rs_t"])
    c_abs = int(round(L / float(meta["tick"])))
    s, rec = walls.process(path, None, forced=[(False, c_abs, sig - SIG_OPEN)], frame_window=(sig - SIG_AGE, sig) if fw else None)
    dirty = bool(rec[0]["dirty"]) if rec else None
    if "_X" not in s:
        return None, None, dirty
    t = s["_M"][:, 1]
    i = np.flatnonzero((t >= sig - SIG_AGE) & (t <= sig))
    if not len(i):
        return None, None, dirty
    return s["_X"][i[-1]], int(t[i[-1]]), dirty


def one_sig(r):
    import lightgbm as lgb
    sym, sig, L, mo = r["sym"], int(r["sig_abs"]), int(r["L_e8"]) / 1e8, r["month"]
    out = dict(sym=sym, sig_abs=sig, month=mo, status="ok", t_frame="", age_ms="", dist_bps="", dist_ticks="", P_norm="", s_wf="", s_rule="")
    if CFG.get("fw"):
        out.update(in_zone="", dirty="")
    p = store_file(CFG["store"], sym, sig)
    if p is None:
        out["status"] = "no store"
        return out, None
    try:
        x, t, dirty = sig_frame(p, sig, L, CFG.get("fw", False))
    except Exception as e:  # noqa: BLE001  amendment 16: one failing candidate is counted («error»), it does not stop the pool
        import traceback
        out["status"] = "error"
        print("ERROR", sym, sig, repr(e), traceback.format_exc()[-800:], flush=True)
        return out, None
    if CFG.get("fw"):
        out["dirty"] = "" if dirty is None else int(dirty)
    if x is None:
        out["status"] = "no frame"
        return out, None
    if CFG.get("fw"):  # step 2b: the step-1 frame domain is −3 ≤ dist_ticks and dist_bps ≤ 30
        out["in_zone"] = int(x[FI["dist_ticks"]] >= -3 and x[FI["dist_bps"]] <= 30.0)
    out.update(t_frame=t, age_ms=sig - t, dist_bps=float(x[FI["dist_bps"]]), dist_ticks=float(x[FI["dist_ticks"]]), P_norm=float(x[FI["P_norm"]]))
    if mo in CFG["wf"]:
        out["s_wf"] = float(lgb.Booster(model_file=f"{CFG['mdir']}/model-w2-{mo}.txt").predict(x[None, CFG["cols"]])[0])
        out["s_rule"] = float(rule_score(x[None, :], CFG["wf"][mo]["rule_k"])[0])
    else:
        out["status"] = "no model"
    return out, x


def main_sig(cands, store, mdir, out, workers=4, fw=False):
    os.makedirs(out, exist_ok=True)
    wf, cols = {}, list(range(len(FEATS)))
    if os.path.exists(f"{mdir}/fit.json"):
        fit = json.load(open(f"{mdir}/fit.json"))
        keep = fit["selection"]["keep"]
        cols = [i for i, c in enumerate(FEATS) if FAMILY[c] in keep]
        wf = {r["month"]: r for r in fit["months"] if r["label"] == "w2"}
    CFG.update(store=store, mdir=mdir, out=out, cols=cols, wf=wf, fw=fw)
    rows = list(csv.DictReader(open(cands)))
    res, X, K = [], [], []
    with Pool(workers, initializer=CFG.update, initargs=(dict(CFG),)) as p:
        for o, x in p.imap(one_sig, rows, chunksize=4):
            res.append(o)
            if x is not None:
                X.append(x)
                K.append((o["sym"], o["sig_abs"]))
    with open(f"{out}/sigscores.csv", "w", newline="") as f:
        w = csv.DictWriter(f, list(res[0]))
        w.writeheader()
        w.writerows(res)
    np.savez_compressed(f"{out}/sigX.npz", X=np.array(X, np.float32) if X else np.zeros((0, len(FEATS)), np.float32),
                        sym=np.array([k[0] for k in K]), sig=np.array([k[1] for k in K], np.int64))
    st = {}
    for o in res:
        st[o["status"]] = st.get(o["status"], 0) + 1
    print("sig scores:", len(res), st, flush=True)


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
    if a[0] in ("sig", "sig2b"):  # sig2b = step 2b (amendment 15): the frame forced at the signal
        main_sig(a[1], a[2], a[3], a[4], int(a[5]) if len(a) > 5 else 4, fw=a[0] == "sig2b")
        sys.exit(0)
    main(a[0], a[1], a[2], a[3], int(a[4]) if len(a) > 4 else 4)
