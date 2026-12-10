#!/usr/bin/env python3
"""TK-988 gates (prereg Gates 1–3, F11, critic C2). Commands (run on srv with P42=<code dir>):

  kernel      bk.queries2 == tk977 book_q.queries (outputs 0–6) on random queries of the 3 smoke coin-days
  identity    M at the stored TK-977 decision times (τ + 4 ms, dir `dirn`) == `ent[:, 0, :]` on the coin-days of the 58 touches
  truncation  trigger inputs (bb / ba / zl / qsz / dep) at ≥ 1 000 grid times identical when the store is cut at t_g; L / NATR identical on bars cut at t_g
  c2          trigger identity: production grid (first_zone − 5 s) vs a grid from t0 + T, 200+ episodes
  subset      each of the 58 stored touches has a trigger at or before its touch (needs the `trig` stage)
  counts      label-free counts, the funnel and the dropped-moment table F5 (needs the `trig` stage)
"""
import collections
import glob
import os
import pickle
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import drv  # noqa: E402
import lvl  # noqa: E402
import go  # noqa: E402
from sim import Qb, STEP, INF, WALL_MIN  # noqa: E402
import run as r977  # noqa: E402
from book_q import queries as q977  # noqa: E402

STORE = "/box/alpha/tk956/store"
SMOKE = [("FIDAUSDT", "2026-03-21"), ("LRCUSDT", "2025-11-26"), ("BTWUSDT", "2026-10-17")]


def touches58():
    out = []
    for f in sorted(glob.glob("/data/h368/x/*.npz")):
        z = np.load(f, allow_pickle=True)
        m = (z["row"] == 1) & (z["natr1"] >= 1) & (z["x60"] >= -100) & (z["x60"] <= 5) & (z["zl"] >= 12500)
        sym = os.path.basename(f)[:-4]
        for d, t in zip(z["day"][m], z["tau"][m]):
            s = str(int(d))
            out.append((sym, f"{s[:4]}-{s[4:6]}-{s[6:]}", int(t)))
    return out


def kernel():
    rng = np.random.default_rng(1)
    bad = tot = 0
    for sym, day in SMOKE:
        A, meta, S = r977.store_arrays(f"{STORE}/{sym}/{day}.t956")
        n = 20_000
        qt = np.sort(rng.integers(S["d0"], S["t_hi"], n)).astype(np.int64)
        qd = rng.integers(-1, 2, n).astype(np.int64)
        qm = rng.integers(0, 2, n).astype(np.int64)
        qa = np.ascontiguousarray(np.stack([rng.choice([2500.0, 500.0, 50.0], n), rng.choice([2500.0, 500.0, 5.0], n)], 1))
        qc = rng.integers(10, len(A["px"]) - 10, n).astype(np.int64)
        qs = rng.integers(0, 2, n).astype(np.int64)
        args = (A["bt"], A["bk"], A["bq"], A["bbid"], A["rs"], A["at"], A["alo"], A["ahi"], A["px"], A["koff"], A["tr_t"], A["tr_k"], A["tr_q"], A["tr_sell"], A["tr_p"])
        r0 = q977(*args, qt, qd, qm, qa, qc, qs)
        r1 = drv.sim.queries2(*args, qt, qd, qm, qa, qc, qs, np.full(n, -1, np.int64), np.full(n, -1, np.int64), np.full(n, -1, np.int64))
        nb = 0
        for i in range(7):
            a, b = np.asarray(r0[i]), np.asarray(r1[i])
            ok = np.array_equal(a, b, equal_nan=True) if a.dtype.kind == "f" else np.array_equal(a, b)
            nb += 0 if ok else 1
        print(f"kernel {sym} {day}: {n} queries, outputs 0-6 equal: {nb == 0}")
        bad += nb
        tot += n
    print(f"kernel: {tot} queries, {bad} unequal outputs")


def identity():
    days = sorted({(s, d) for s, d, _ in touches58()})
    tot = bad = nan_eq = 0
    for sym, day in days:
        fz = f"/data/tk977/out/f/{sym}/{day}.npz"
        if not os.path.exists(fz):
            print("no f file", sym, day)
            continue
        z = np.load(fz)
        A, meta, S = r977.store_arrays(f"{STORE}/{sym}/{day}.t956")
        D = type("D", (), {})()
        for k, amt, col in (("2500", 2500.0, 0), ("500", 500.0, 1)):
            q = Qb()
            b = q.add(z["tau"] + 4, z["dirn"].astype(np.int64), 0, amt)
            r = q.run(A)[b]
            exp = z["ent"][:, 0, col]
            ok = np.isclose(r["avg"], exp, rtol=1e-12, atol=0, equal_nan=True)
            tot += len(ok)
            bad += int((~ok).sum())
            nan_eq += int(np.isnan(exp).sum())
    print(f"identity: {len(days)} coin-days, {tot} fills (2 500 $ and 500 $, 4 ms), {bad} differ, {nan_eq} are NaN in both")


def truncation(n_days=5, per=250):
    rng = np.random.default_rng(2)
    tot = bad = 0
    lv_bad = lv_tot = 0
    days = sorted({(s, d) for s, d, _ in touches58()})[:n_days]
    for sym, day in days:
        A, meta, S = r977.store_arrays(f"{STORE}/{sym}/{day}.t956")
        lv = lvl.load(sym)
        ts = np.sort(rng.integers(S["d0"] + 3_600_000, S["t_hi"] - 3_600_000, per)).astype(np.int64)
        ts = (ts // STEP) * STEP
        c = rng.integers(10, len(A["px"]) - 10, per).astype(np.int64)
        q = Qb()
        b = q.add(ts, 1, 0, 2500.0, c, 1, -2)
        full = q.run(A)[b]
        for i, t in enumerate(ts):
            kb, ka, kt = np.searchsorted(A["bt"], t, "left"), np.searchsorted(A["at"], t, "left"), np.searchsorted(A["tr_t"], t, "left")
            Ac = dict(A)
            Ac["bt"], Ac["bk"], Ac["bq"], Ac["bbid"] = A["bt"][:kb], A["bk"][:kb], A["bq"][:kb], A["bbid"][:kb]
            Ac["rs"] = A["rs"][:kb + 1]
            Ac["at"], Ac["alo"], Ac["ahi"] = A["at"][:ka], A["alo"][:ka], A["ahi"][:ka]
            for k in ("tr_t", "tr_k", "tr_q", "tr_sell", "tr_p"):
                Ac[k] = A[k][:kt]
            q2 = Qb()
            b2 = q2.add(np.array([t]), 1, 0, 2500.0, c[i], 1, -2)
            cut = q2.run(Ac)[b2]
            for k in ("bb", "ba", "zl", "qsz", "dep", "avg", "far"):
                tot += 1
                if not np.array_equal(np.asarray(full[k][i]), np.asarray(cut[k][0]), equal_nan=True):
                    bad += 1
        m0 = lv.m0
        for t in ts:
            j = int(t // 60000 - m0 - 1)   # last closed bar
            if j < 61 or j >= lv.n:
                continue
            lc = lvl.Levels(m0, lv.h[:j + 1], lv.l[:j + 1], lv.c[:j + 1], lv.ok[:j + 1])
            a, b_ = lv.at(np.array([t])), lc.at(np.array([t]))
            for k in ("valid", "hi", "agehi", "lo", "agelo", "natr"):
                lv_tot += 1
                lv_bad += 0 if np.array_equal(a[k], b_[k], equal_nan=True) else 1
    print(f"truncation: book / queue / ZL / walk at {tot // 7} grid times × 7 outputs: {bad} differ; levels / NATR at {lv_tot // 6} times: {lv_bad} differ")


def c2(n_days=10, per=20):
    C, days = go.load_cands("/data/tk988/cands.npz")
    rng = np.random.default_rng(3)
    names = sorted({f"{s}:{d}" for s, d, _ in touches58()})[:n_days]
    n_ep = diff = 0
    for nm in names:
        sym, day = nm.split(":")
        E = go.episodes_of(C, days[nm])
        lv = lvl.load(sym)
        D = drv.Day(f"{STORE}/{sym}/{day}.t956", lv)
        P = np.flatnonzero(E["P"] >= WALL_MIN)
        tr = pickle.load(open(f"/data/tk988/out/trig/{sym}/{day}.pkl", "rb")) if os.path.exists(f"/data/tk988/out/trig/{sym}/{day}.pkl") else None
        hot = set(m["ep"] for m in tr["moments"]) if tr else set()
        idh = [i for i in P if int(E["id"][i]) in hot][:per]
        idr = list(rng.choice(P, min(per, len(P)), replace=False)) if len(P) else []
        only = np.array(sorted(set(idh) | set(int(i) for i in idr)), np.int64)
        if not len(only):
            continue
        res = []
        for full in (False, True):
            m = drv.find_triggers(D, E, collections.Counter(), full=full, only=only)
            res.append(sorted((x["e"]["id"], x["kind"], x["th"], x["w"], x["t"]) for x in m))
        n_ep += len(only)
        diff += int(res[0] != res[1])
        if res[0] != res[1]:
            print("c2 DIFF", nm, len(res[0]), len(res[1]), sorted(set(res[0]) ^ set(res[1]))[:3])
    print(f"c2: {n_ep} episodes on {len(names)} coin-days, coin-days with a different trigger set (first_zone − 5 s start vs t0 + T start): {diff}")


def load_trig(out="/data/tk988/out/trig"):
    for f in sorted(glob.glob(f"{out}/*/*.pkl")):
        yield os.path.basename(os.path.dirname(f)), os.path.basename(f)[:-4], pickle.load(open(f, "rb"))


def subset():
    T = touches58()
    trig = {}
    for sym, day, r in load_trig():
        if "moments" in r:
            for m in r["moments"]:
                if m["kind"] == "ml" and m["th"] == 1.0 and m["w"] == "any":
                    trig.setdefault((sym, day), []).append((m["ep"], m["t"], m["cov"], m["dirty"]))
    lead, miss, n = [], [], 0
    for sym, day, tau in T:
        n += 1
        z = np.load(f"/data/tk977/out/f/{sym}/{day}.npz")
        ep = z["ep"][(z["row"] == 1) & (z["tau"] == tau)]
        best = None
        for e in ep.tolist():
            for ee, t, cv, dy in trig.get((sym, day), []):
                if ee == e and t <= tau and (best is None or t < best[0]):
                    best = (t, cv, dy)
        if best is None:
            miss.append((sym, day, tau))
        else:
            lead.append((tau - best[0]) / 1000)
    print(f"subset: {n} touches, {len(lead)} have a trigger at / before the touch (lead s: median {np.median(lead) if lead else 'n/a'}, min {min(lead) if lead else 'n/a'}), "
          f"{len(miss)} without a trigger: {miss[:6]}")


def counts():
    fun = collections.Counter()
    nb = collections.Counter()
    mom = []
    cov = []
    errs = 0
    n = 0
    for sym, day, r in load_trig():
        n += 1
        if "error" in r:
            errs += 1
            continue
        fun.update(r["funnel"])
        mom += r["moments"]
        cov.append(r["cov_frac"])
        nb["base moments"] += r["nbase"]
        nb["episodes P≥12 500"] += r["n_ep"]
        for j in r["jobs"]:
            nb[(j["kind"], "base" if j["bd"] else "wall", "th0" if j["th0"] else "", "th1" if j["th1"] else "", "clean" if j["clean"] else "gap")] += 1
    print(f"counts: {n} coin-days, {errs} errors, mean covered share of the grid {np.mean(cov):.3f}")
    for k, v in sorted(fun.items(), key=str):
        print("  funnel", k, v)
    for k, v in sorted(nb.items(), key=str):
        print("  jobs", k, v)
    import pandas as pd
    M = pd.DataFrame(mom)
    if len(M):
        a = M[(M.kind == "ml") & (M.w == "any")]
        for th in (0.45, 1.0):
            x = a[a.th == th]
            kept = x[x["cov"] & ~x.dirty]
            print(f"  F5 θ={th}: first triggers {len(x)}; dirty {int(x.dirty.sum())}; not covered {int((~x['cov']).sum())}; kept (covered, not dirty) {len(kept)}; kept gap-clean {int(kept.clean.sum())}")
            for nm, g in (("kept", kept), ("dirty", x[x.dirty]), ("not covered", x[~x["cov"]]), ("kept, gap", kept[~kept.clean])):
                g = g.dropna(subset=["fwd"])
                if len(g):
                    print(f"      {nm}: n {len(g)} fwd60 (signed bps to the 60-min extreme) median {g.fwd.median():.0f} mean {g.fwd.mean():.0f}, share reaching L+N {g.reach.mean():.3f}")


if __name__ == "__main__":
    globals()[sys.argv[1]](*[int(a) for a in sys.argv[2:]])
