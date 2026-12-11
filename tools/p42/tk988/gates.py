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
from sim import Qb, STEP, INF, WALL_MIN, ZONE, D_BPS, D_TICKS  # noqa: E402
import run as r977  # noqa: E402
from book_q import queries as q977  # noqa: E402

STORE = "/box/alpha/tk956/store"
SMOKE = [("FIDAUSDT", "2026-03-21"), ("LRCUSDT", "2025-11-26"), ("BTWUSDT", "2026-10-17")]


def touches58(row=1):
    out = []
    for f in sorted(glob.glob("/data/h368/x/*.npz")):
        z = np.load(f, allow_pickle=True)
        m = (z["row"] == row) & (z["natr1"] >= 1) & (z["x60"] >= -100) & (z["x60"] <= 5) & (z["zl"] >= 12500)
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
        for gt in (drv.T_SHORT, drv.T_LONG):
            drv.GRID_T = gt
            m = drv.find_triggers(D, E, collections.Counter(), only=only)
            res.append(sorted((x["e"]["id"], x["kind"], x["th"], x["w"], x["t"]) for x in m if x["T"] == drv.T_LONG))
        drv.GRID_T = drv.T_SHORT
        n_ep += len(only)
        diff += int(res[0] != res[1])
        if res[0] != res[1]:
            print("c2 DIFF", nm, len(res[0]), len(res[1]), sorted(set(res[0]) ^ set(res[1]))[:3])
    print(f"c2: {n_ep} episodes on {len(names)} coin-days, coin-days with a different trigger set (grid from t0 + 1 s (T = 10 s hits = its points ≥ t0 + 10 s) vs a grid from t0 + 10 s): {diff}")


def touch_table(T_ms=10_000, th=1, row=1):
    """Critic review 3 (b): each of the 60 stored touches by the FIRST condition that fails on the «any» trigger stream (grid from t0 + T up to the touch τ):
    wall age < T · level data invalid · level bar younger than 5 min · NATR(30) < θ · x_w outside the zone · near best never within D under the edge
    (split: best never ≥ 1 tick under the edge = the wall stood at / inside the best · always farther than D) · ZL < 12 500 $ on the grid · episode not in the
    candidate file · episode P < 12 500 $ · other (all conditions met = a trigger exists). Label-free (no fill, no exit, no money)."""
    C, days = go.load_cands("/data/tk988/cands.npz")
    stages = ["age", "invalid", "bar<5", "natr", "zone", "gap<1", "far>D", "zl", "TRIGGER"]
    res, cache = [], {}
    for sym, day, tau in touches58(row):
        nm = f"{sym}:{day}"
        z = np.load(f"/data/tk977/out/f/{sym}/{day}.npz")
        eps = sorted(set(z["ep"][(z["row"] == row) & (z["tau"] == tau)].tolist()))
        if nm not in days:
            res.append((sym, day, tau, "ep not in cands", np.nan, -1))
            continue
        if nm not in cache:
            lv = lvl.load(sym)
            cache = {nm: (go.episodes_of(C, days[nm]), drv.Day(f"{STORE}/{sym}/{day}.t956", lv), lv)}
        E, D, lv = cache[nm]
        best = (-1, "ep not in cands", np.nan)
        zx = np.load(f"/data/h368/x/{sym}.npz", allow_pickle=True)
        sel = (zx["day"] == int(day.replace("-", ""))) & (zx["tau"] == tau) & (zx["row"] == row)
        x60s = float(zx["x60"][sel][0]) if sel.any() else np.nan
        xwr = (np.nan, np.nan)
        for ep in eps:
            ii = np.flatnonzero(E["id"] == ep)
            if not len(ii):
                continue
            i = int(ii[0])
            if E["P"][i] < WALL_MIN:
                best = max(best, (-0.5, "P<12500", np.nan), key=lambda x: x[0])
                continue
            G, S, A = D.G, D.S, D.A
            px = A["px"]
            d = 1 if E["ask"][i] else -1
            c = int(E["c"][i] - D.off)
            t0 = int(E["t0"][i])
            age_s = (tau - t0) / 1000
            lo = t0 + T_ms
            hi = min(int(tau), S["t_hi"] - 1)
            st, why = 0, "age"
            if hi >= lo:
                st, why = 1, "invalid"
                mins = np.arange(lo // 60000, hi // 60000 + 1)
                Lm = lv.at(mins * 60000)
                Lp = Lm["hi"] if d == 1 else Lm["lo"]
                age = Lm["agehi"] if d == 1 else Lm["agelo"]
                with np.errstate(all="ignore"):
                    xw = d * (px[c] - Lp) / Lp * 1e4
                    m1 = Lm["valid"]
                    m2 = m1 & (age >= 5)
                    m3 = m2 & (Lm["natr"] >= th)
                    m4 = m3 & (xw >= ZONE[0]) & (xw <= ZONE[1])
                if m3.any():
                    xwr = (float(np.nanmin(xw[m3])), float(np.nanmax(xw[m3])))
                for k, m, w in ((2, m1, "bar<5"), (3, m2, "natr"), (4, m3, "zone"), (5, m4, "gap<1")):
                    if m.any():
                        st, why = k, w
                    else:
                        break
                if st == 5:
                    first = (mins[m4] * 60000 - D.g0) // STEP
                    idx = (first[:, None] + np.arange(60000 // STEP)[None, :]).ravel()
                    idx = idx[(idx >= 0) & (idx < len(G["g"]))]
                    g = G["g"][idx]
                    s_ = (g >= lo) & (g <= hi)
                    idx, g = idx[s_], g[s_]
                    okb = G["okb"][idx]
                    near = (G["ba"] if d == 1 else G["bb"])[idx]
                    nc = np.clip(near, 0, len(px) - 1)
                    edge = c - 2 * d
                    gap = d * (edge - near)
                    dist = np.abs(px[edge] - px[nc]) / px[nc] * 1e4
                    a1 = okb & (gap >= 1)
                    a2 = a1 & ((dist <= D_BPS) | (gap <= D_TICKS))
                    if not a1.any():
                        st, why = 5, "gap<1"
                    elif not a2.any():
                        st, why = 6, "far>D"
                    else:
                        q = Qb()
                        b = q.add(g[a2], 0, 0, None, c, 1 if d == 1 else 0)
                        zl = q.run(A)[b]["zl"]
                        if (zl >= WALL_MIN).any():
                            st, why = 8, "TRIGGER"
                        else:
                            st, why = 7, "zl"
            best = max(best, (st, why, age_s), key=lambda x: x[0])
        res.append((sym, day, tau, best[1], best[2], best[0], x60s, xwr))
    import collections as _c
    cnt = _c.Counter(r[3] for r in res)
    print(f"touch_table T={T_ms} ms θ={th} % row {row}: {len(res)} touches")
    for k in ["age", "invalid", "bar<5", "natr", "zone", "gap<1", "far>D", "zl", "TRIGGER", "P<12500", "ep not in cands"]:
        if cnt.get(k):
            ages = sorted(r[4] for r in res if r[3] == k and not np.isnan(r[4]))
            print(f"  {k:16s} {cnt[k]:3d}   wall age s: {', '.join(f'{a:.1f}' for a in ages[:14])}")
    old = [r for r in res if not np.isnan(r[4]) and r[4] >= T_ms / 1000]
    print(f"  touches with wall age >= T: {len(old)}:", _c.Counter(r[3] for r in old))
    young = [r for r in res if not np.isnan(r[4]) and r[4] < 1]
    print(f"  wall age < 1 s at the touch ('no time to enter before'): {len(young)}")
    for r in res:
        print("   ", r[0], r[1], r[2], r[3], "" if np.isnan(r[4]) else f"{r[4]:.1f}", f"stored x60 {r[6]:.1f} | x_w over the window min {r[7][0]:.1f} max {r[7][1]:.1f}")



def holes():
    """Critic review 3 (label-free): holes per coin-day from the store headers only — count, median length, share of the day (unverified spans + trade-id holes with the
    30 s / 3 s margins of `store_arrays`, merged), the whole-day flag, by month."""
    import json
    import struct
    C, days = go.load_cands("/data/tk988/cands.npz")
    rows = []
    for nm in sorted(days):
        sym, day = nm.split(":")
        with open(f"{STORE}/{sym}/{day}.t956", "rb") as f:
            n = struct.unpack("<I", f.read(10)[6:10])[0]
            meta = json.loads(f.read(n))["meta"]
        d0 = r977.ms(meta["day"])
        bad = [tuple(x[:2]) for x in meta["cov"]["unv"]] + [(a - 30_000, b + 3_000) for a, b, _ in meta.get("tr_holes", [])]
        whole = meta.get("tr_holes_n", 0) > len(meta.get("tr_holes", []))
        ev = sorted((max(a, d0), min(b, d0 + 86_400_000)) for a, b in bad if b > d0 and a < d0 + 86_400_000)
        mg = []
        for a, b in ev:
            if mg and a <= mg[-1][1]:
                mg[-1][1] = max(mg[-1][1], b)
            else:
                mg.append([a, b])
        ln = np.array([b - a for a, b in mg], float)
        rows.append((nm, len(mg), float(np.median(ln)) / 1000 if len(ln) else 0.0, float(ln.sum()) / 86_400_000 if len(ln) else 0.0, whole))
    n = np.array([r[1] for r in rows])
    sh = np.array([r[3] for r in rows])
    print(f"holes: {len(rows)} coin-days; whole-day (tr_holes overflow) {sum(r[4] for r in rows)}; with ≥ 1 hole {int((n > 0).sum())}; holes a day: mean {n.mean():.1f} median {np.median(n):.0f} max {n.max()}")
    print(f"  median hole length (s) over coin-days with holes: median {np.median([r[2] for r in rows if r[1]]):.1f}; share of the day in holes: mean {sh.mean():.3f} median {np.median(sh):.3f} p90 {np.percentile(sh, 90):.3f} p99 {np.percentile(sh, 99):.3f}")
    import collections as _c
    bm = _c.defaultdict(list)
    for r in rows:
        bm[r[0].split(":")[1][:7]].append(r[3])
    print("  share of the day in holes by month:", {k: round(float(np.mean(v)), 3) for k, v in sorted(bm.items())})



def load_trig(out="/data/tk988/out2/trig"):   # out/ (first run, old grid start and rule 7) is void
    for f in sorted(glob.glob(f"{out}/*/*.pkl")):
        yield os.path.basename(os.path.dirname(f)), os.path.basename(f)[:-4], pickle.load(open(f, "rb"))


def subset():
    T = touches58()
    trig = {}
    for sym, day, r in load_trig():
        if "moments" in r:
            for m in r["moments"]:
                if m["kind"] == "ml" and m["th"] == 1.0 and m["T"] == 10_000:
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
            nb[(j["kind"], "base" if j["bd"] else "wall", "th0" if j["th0"] else "", "th1" if j["th1"] else "", "s0" if j["s0"] else "", "s1" if j["s1"] else "", "clean" if j["clean"] else "gap")] += 1
    print(f"counts: {n} coin-days, {errs} errors, mean covered share of the grid {np.mean(cov):.3f}")
    for k, v in sorted(fun.items(), key=str):
        print("  funnel", k, v)
    for k, v in sorted(nb.items(), key=str):
        print("  jobs", k, v)
    import pandas as pd
    M = pd.DataFrame(mom)
    if len(M):
        a0 = M[(M.kind == "ml") & (M.w == "any")]
        kp = {}
        for T_, th in ((10_000, 1.0), (1_000, 1.0)):
            x = a0[(a0["T"] == T_) & (a0.th == th)]
            kp[T_] = (len(x), int((x["cov"] & ~x.dirty).sum()))
        print(f"  1.5 × rule (θ = 1, ml first triggers: all / kept by (7a), not dirty): T = 10 s {kp[10_000]}, T = 1 s {kp[1_000]}; ratio all {kp[1_000][0] / max(kp[10_000][0], 1):.2f}, "
              f"kept {kp[1_000][1] / max(kp[10_000][1], 1):.2f} → the T = 1 s rows are {'RUN' if kp[1_000][1] >= 1.5 * kp[10_000][1] else 'NOT run (count only)'}")
        for T_, th in ((10_000, 0.45), (10_000, 1.0), (1_000, 0.45), (1_000, 1.0)):
            a = a0[a0["T"] == T_]
            x = a[a.th == th]
            kept = x[x["cov"] & ~x.dirty]
            print(f"  F5 T={T_ // 1000} s θ={th}: first triggers {len(x)}; dirty {int(x.dirty.sum())}; not covered {int((~x['cov']).sum())}; kept (covered, not dirty) {len(kept)}; kept gap-clean {int(kept.clean.sum())}")
            for nm, g in (("kept", kept), ("dirty", x[x.dirty]), ("not covered", x[~x["cov"]]), ("kept, gap", kept[~kept.clean])):
                g = g.dropna(subset=["fwd"])
                if len(g):
                    print(f"      {nm}: n {len(g)} fwd60 (signed bps to the 60-min extreme) median {g.fwd.median():.0f} mean {g.fwd.mean():.0f}, share reaching L+N {g.reach.mean():.3f}")


if __name__ == "__main__":
    globals()[sys.argv[1]](*[int(a) for a in sys.argv[2:]])
