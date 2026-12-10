#!/usr/bin/env python3
"""TK-978 fits (prereg PS-1326 / `kb/task/TK-978/prereg.md`): the restricted pool, the walk-forward fits of the feature sets × seeds × lines,
and the scoring of every restricted live frame into per-episode score records.

  python3 fit.py norm  <feat dir> <eps dir> <out> [workers=3]     → <out>/norm.npz (Gn: the coin's causal column levels, amendment)
  python3 fit.py pool  <feat dir> <walls dir> <eps dir> <out> [workers=3]    → <out>/pool.npz
  python3 fit.py fit   <out> <line: clean|full> <set> [threads=1] [seeds=1,2,3]   → <out>/m/<line>/<set>/s<seed>/<mo>.txt + fit.jsonl
                                                       (+ <mo>.r3.npz: the test month's stratum pool rows and scores, sets W / G123)
  python3 fit.py score <feat dir> <walls dir> <eps dir> <out> <tk956 model dir> [workers=3]  → <out>/rec/<sym>/<day>.npz (records per episode)

Pool rows: restricted live frames (τ < t_eat10, ZL(τ) ≥ 12 500 $, episode not dirty); every w2-positive (weight 1) + negatives with
hash(sym, day, episode, τ / 250) ≡ 0 mod 32 (weight 32). Sets: W (59), G1, G2, G3, G123 (W + 16), shufC (W + the G block permuted jointly
within the coin-day = the R1 bar), permM (W + the G block permuted over all rows of the month = the gate-4 chance line). LightGBM: the
PS-1240 parameters (tools/p42/tk956/model.py PARAMS, 300 trees), seed ∈ {1, 2, 3}; one Dataset per (line, set, month), the three seeds
trained on it (the seed changes bagging and feature fraction; the bins are those of seed 1).
"""
import glob
import json
import os
import sys
import time
import zlib
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
from flow import G1, G2, G3, GFEATS  # noqa: E402
from model import PARAMS, NTREES, NEG, EMBARGO_D, Q_TOP, wquant, wauc, dnum  # noqa: E402
from walls import FEATS  # noqa: E402

MONTHS = [f"2025-{m:02d}" for m in (9, 10, 11, 12)] + [f"2026-{m:02d}" for m in range(1, 12)]
NW = len(FEATS)
SETS = dict(W=[], G1=[GFEATS.index(f) for f in G1], G2=[GFEATS.index(f) for f in G2], G3=[GFEATS.index(f) for f in G3],
            G123=list(range(len(GFEATS))), shufC=list(range(len(GFEATS))), permM=list(range(len(GFEATS))), Gn=list(range(len(GFEATS))))
SEEDS = (1, 2, 3)


def _h(sym, day, ep, tau):
    base = np.uint64(zlib.crc32(f"{sym}|{day}|978".encode()))
    x = base * np.uint64(1_000_003) + ep.astype(np.uint64) * np.uint64(2654435761) + (tau // 250).astype(np.uint64) * np.uint64(40503)
    x ^= x >> np.uint64(13)
    x *= np.uint64(0x5bd1e995)
    x ^= x >> np.uint64(15)
    return x


def load_day(feat, walls, eps, sym, day):
    g = np.load(f"{feat}/{sym}/{day}.npz")
    W = np.load(f"{walls}/{sym}/{day}.npz")["X"][g["idx"]]
    e = np.load(f"{eps}/{sym}/{day}.npz")
    o = np.argsort(e["id"])
    k = o[np.searchsorted(e["id"][o], g["ep"])]
    t10, dirty = e["t10"][k], e["dirty"][k]
    return g, W, t10, dirty


# ---------------------------------------------------------------- Gn (amendment, critic review 5): each G column ÷ the coin's own causal level
NORM_MIN = 1000
_NORM = {}


def norm_coin(a):
    """per coin, days in order: the sums and finite counts of the 16 columns over the coin's earlier restricted live not-dirty frames
    (all earlier coin-days) → prefix (S0, C0) per coin-day."""
    feat, eps, sym, days = a
    S = np.zeros(len(GFEATS))
    C = np.zeros(len(GFEATS))
    res = []
    for day in days:
        res.append((sym, day, S.copy(), C.copy()))
        g = np.load(f"{feat}/{sym}/{day}.npz")
        e = np.load(f"{eps}/{sym}/{day}.npz")
        o = np.argsort(e["id"])
        ok = ~e["dirty"][o[np.searchsorted(e["id"][o], g["ep"])]]
        G = g["G"][ok].astype(np.float64)
        f = np.isfinite(G)
        S += np.where(f, G, 0).sum(0)
        C += f.sum(0)
    return res


def norm(feat, eps, out, workers=3):
    files = sorted(glob.glob(f"{feat}/*/*.npz"))
    by = {}
    for p in files:
        by.setdefault(os.path.basename(os.path.dirname(p)), []).append(os.path.basename(p)[:10])
    rows = []
    with Pool(workers) as pp:
        for r in pp.imap_unordered(norm_coin, [(feat, eps, c, sorted(d)) for c, d in sorted(by.items())]):
            rows += r
    os.makedirs(out, exist_ok=True)
    np.savez(f"{out}/norm.npz", sym=np.array([r[0] for r in rows]), day=np.array([r[1] for r in rows]), S=np.array([r[2] for r in rows]),
             C=np.array([r[3] for r in rows]))
    print("norm", len(rows), "coin-days", flush=True)


def norm_of(out, sym, day):
    if "k" not in _NORM:
        z = np.load(f"{out}/norm.npz")
        _NORM["k"] = {(a, b): i for i, (a, b) in enumerate(zip(z["sym"].tolist(), z["day"].tolist()))}
        _NORM["S"], _NORM["C"] = z["S"], z["C"]
    i = _NORM["k"][(sym, day)]
    return _NORM["S"][i], _NORM["C"][i]


def gnorm(G, tau, ok, S0, C0):
    """Gn = G ÷ the mean of the column over the coin's earlier restricted live not-dirty frames: earlier coin-days (S0, C0) + frames of
    this day with a strictly earlier τ; nan under NORM_MIN prior finite values or a prior mean ≤ 0."""
    G = G.astype(np.float64)
    o = np.argsort(tau, kind="stable")
    ts = tau[o]
    Gs = np.where(np.isfinite(G[o]) & ok[o][:, None], G[o], 0.0)
    Fs = (np.isfinite(G[o]) & ok[o][:, None]).astype(np.float64)
    cs = np.vstack([np.zeros((1, G.shape[1])), np.cumsum(Gs, 0)])
    cf = np.vstack([np.zeros((1, G.shape[1])), np.cumsum(Fs, 0)])
    first = np.searchsorted(ts, ts, "left")  # strictly earlier τ only
    Sp, Cp = S0[None, :] + cs[first], C0[None, :] + cf[first]
    mean = np.where(Cp > 0, Sp / np.maximum(Cp, 1), np.nan)
    Gn_s = np.where((Cp >= NORM_MIN) & (mean > 0), G[o] / np.where(mean > 0, mean, 1.0), np.nan)
    Gn = np.empty_like(Gn_s)
    Gn[o] = Gn_s
    return Gn.astype(np.float32)


def pool_one(a):
    feat, walls, eps, sym, day, ci, out = a
    g, W, t10, dirty = load_day(feat, walls, eps, sym, day)
    tau, ep = g["tau"], g["ep"]
    ok = ~dirty & (tau < t10)
    Gn = gnorm(g["G"], tau, ok, *norm_of(out, sym, day))
    w2 = ok & (t10 - tau <= 2000)
    keep = ok & (w2 | (_h(sym, day, ep, tau) % np.uint64(NEG) == 0))
    dn = int(np.datetime64(day, "D").astype(np.int64))
    late = ok & (t10 - tau > 200) & (t10 - tau <= 2000)
    return dict(XW=W[keep].astype(np.float32), G=g["G"][keep].astype(np.float32), Gn=Gn[keep], y=w2[keep].astype(np.int8), late=late[keep],
                wt=np.where(w2[keep], 1.0, float(NEG)).astype(np.float32), day=np.full(keep.sum(), dn, np.int32),
                coin=np.full(keep.sum(), ci, np.int32), ep=ep[keep], tau=tau[keep], clean=g["clean"][keep], zl=g["zl"][keep].astype(np.float32),
                P=g["P"][keep].astype(np.float32), age=g["age"][keep].astype(np.float32))


def pool(feat, walls, eps, out, workers=3):
    os.makedirs(out, exist_ok=True)
    files = sorted(glob.glob(f"{feat}/*/*.npz"))
    coins = sorted({os.path.basename(os.path.dirname(p)) for p in files})
    ci = {c: i for i, c in enumerate(coins)}
    todo = [(feat, walls, eps, os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10], ci[os.path.basename(os.path.dirname(p))], out)
            for p in files]
    parts = []
    t0 = time.time()
    with Pool(workers) as pp:
        for k, r in enumerate(pp.imap_unordered(pool_one, todo, chunksize=4)):
            parts.append(r)
            if (k + 1) % 500 == 0:
                print(f"pool {k + 1}/{len(todo)} {time.time() - t0:.0f}s", flush=True)
    cat = {k: np.concatenate([p[k] for p in parts]) for k in parts[0]}
    o = np.lexsort((cat["tau"], cat["coin"], cat["day"]))
    cat = {k: v[o] for k, v in cat.items()}
    # chance sets: the G block permuted (a) jointly within the coin-day, (b) over all rows of the month
    rng = np.random.default_rng(978)
    key = cat["day"].astype(np.int64) * 1000 + cat["coin"]
    st = np.flatnonzero(np.r_[True, key[1:] != key[:-1]])
    en = np.r_[st[1:], len(key)]
    pc = np.arange(len(key))
    for a_, b_ in zip(st, en):
        pc[a_:b_] = a_ + rng.permutation(b_ - a_)
    mo = np.array([np.datetime64(int(d), "D").astype("datetime64[M]").astype(np.int64) for d in np.unique(cat["day"])])
    dmo = dict(zip(np.unique(cat["day"]).tolist(), mo.tolist()))
    mon = np.array([dmo[d] for d in cat["day"].tolist()])
    pm = np.arange(len(key))
    for m in np.unique(mon):
        ii = np.flatnonzero(mon == m)
        pm[ii] = ii[rng.permutation(len(ii))]
    np.savez(f"{out}/pool.npz", **cat, permC=pc, permM=pm, coins=np.array(coins))
    gm = {}
    for m in np.unique(mon):  # permM at scoring: G rows drawn from the pool rows of the same month
        ii = np.flatnonzero(mon == m)
        ii = ii[rng.permutation(len(ii))[:500_000]]
        gm[str(np.datetime64(int(m), "M"))] = cat["G"][ii]
    np.savez(f"{out}/gmonth.npz", **gm)
    info = dict(files=len(todo), rows=int(len(key)), pos=int(cat["y"].sum()), clean_rows=int(cat["clean"].sum()),
                by_year={y: int(((cat["day"] >= dnum(f"{y}-01-01")) & (cat["day"] < dnum(f"{int(y) + 1}-01-01"))).sum()) for y in ("2025", "2026")})
    json.dump(info, open(f"{out}/pool.json", "w"))
    print(json.dumps(info), flush=True)


def design(z, set_):
    XW = z["XW"]
    if set_ == "W":
        return XW
    if set_ == "Gn":
        return np.hstack([XW, z["Gn"]])
    G = z["G"]
    if set_ == "shufC":
        G = G[z["permC"]]
    elif set_ == "permM":
        G = G[z["permM"]]
    return np.hstack([XW, G[:, SETS[set_]]])


def fit(out, line, set_, threads=1, seeds=SEEDS):
    import lightgbm as lgb
    z = dict(np.load(f"{out}/pool.npz"))
    rows = z["clean"].astype(bool) if line == "clean" else np.ones(len(z["y"]), bool)
    X = design(z, set_)
    y, wt, day = z["y"], z["wt"], z["day"]
    strat = (z["zl"] >= R3_ZL) & (z["age"] >= R3_AGE)
    od = f"{out}/m/{line}/{set_}"
    for s in seeds:
        os.makedirs(f"{od}/s{s}", exist_ok=True)
    log = open(f"{od}/fit.jsonl", "a")
    for mo in MONTHS:
        if all(os.path.exists(f"{od}/s{s}/{mo}.txt") for s in seeds):
            continue
        t0 = time.time()
        a = dnum(mo + "-01")
        b = dnum((np.datetime64(mo, "M") + 1).astype("datetime64[D]").astype(str))
        tr = rows & (day < a - EMBARGO_D)
        te = rows & (day >= a) & (day < b)
        last = tr & (day >= dnum((np.datetime64(mo, "M") - 1).astype("datetime64[D]").astype(str)) - EMBARGO_D)
        if (y[tr] == 1).sum() < 50 or not te.any():
            continue
        ds = lgb.Dataset(X[tr], y[tr], weight=wt[tr], free_raw_data=False, params=dict(PARAMS, num_threads=threads, verbose=-1))
        ds.construct()
        for s in seeds:
            p = dict(PARAMS, num_threads=threads, seed=s)
            m = lgb.train(p, ds, NTREES)
            m.save_model(f"{od}/s{s}/{mo}.txt")
            st = m.predict(X[te], num_threads=threads)
            sl = m.predict(X[last], num_threads=threads)
            if set_ in ("W", "G123"):  # R3: the test month's stratum pool scores (ranks only → the R3 thresholds)
                js = np.flatnonzero(te & strat)
                np.savez(f"{od}/s{s}/{mo}.r3.npz", i=js, s=m.predict(X[js], num_threads=threads).astype(np.float32) if len(js) else np.zeros(0, np.float32))
            sub = np.flatnonzero(tr)
            sub = sub[_h("tr", mo, sub, sub) % np.uint64(20) == 0]  # a fixed 1/20 of the train rows for the train AUC
            str_ = m.predict(X[sub], num_threads=threads)
            r = dict(line=line, set=set_, seed=s, month=mo, n_tr=int(tr.sum()), n_te=int(te.sum()), auc_te=wauc(st, y[te], wt[te]),
                     auc_tr=wauc(str_, y[sub], wt[sub]), th=wquant(sl, wt[last], 1 - Q_TOP), floor=wquant(sl, wt[last], FLOOR_Q), sec=round(time.time() - t0, 1))
            log.write(json.dumps(r) + "\n")
            log.flush()
            print(json.dumps(r), flush=True)


# ---------------------------------------------------------------- scoring: per-episode records
R3_ZL, R3_AGE = 28_000.0, 84.0
FLOOR_Q = 0.80
_MOD = {}


def models(out, mo, w956):
    """{(line, set, seed): (booster, floor)} for month mo; + (line, 'W956', 0) = the TK-956 model (beside)."""
    import lightgbm as lgb
    if _MOD.get("mo") == mo:
        return _MOD["m"]
    m = {}
    for line in ("clean", "full"):
        for set_ in SETS:
            fl = {}
            p = f"{out}/m/{line}/{set_}/fit.jsonl"
            if os.path.exists(p):
                for r in map(json.loads, open(p)):
                    if r["month"] == mo:
                        fl[r["seed"]] = r["floor"]
            for sd in SEEDS:
                f = f"{out}/m/{line}/{set_}/s{sd}/{mo}.txt"
                if os.path.exists(f):
                    m[(line, set_, sd)] = (lgb.Booster(model_file=f), fl.get(sd, -np.inf))
        m[(line, "W956", 0)] = (lgb.Booster(model_file=f"{w956}/model-w2-{mo}.txt"), -np.inf)
    _MOD.clear()
    _MOD.update(mo=mo, m=m, gm=np.load(f"{out}/gmonth.npz")[mo].astype(np.float64))
    return m


def records(ep, tau, s, floor):
    """frames sorted by (ep, τ): per episode the max score; the record frames (score > every earlier score of the episode) with score ≥ floor."""
    st = np.flatnonzero(np.r_[True, ep[1:] != ep[:-1]])
    en = np.r_[st[1:], len(ep)]
    mx = np.maximum.reduceat(s, st)
    run = np.empty_like(s)
    for a, b in zip(st, en):  # running max per episode (episodes are short)
        run[a:b] = np.maximum.accumulate(s[a:b])
    prev = np.r_[-np.inf, run[:-1]]
    prev[st] = -np.inf
    isrec = (s > prev) & (s >= floor)
    return ep[st], mx.astype(np.float32), np.flatnonzero(isrec)


def score_one(a):
    feat, walls, eps, out, w956, sym, day = a
    mo = day[:7]
    if mo not in MONTHS:
        return sym, day, "month"
    g, W, t10, dirty = load_day(feat, walls, eps, sym, day)
    tau, ep = g["tau"], g["ep"]
    ok = ~dirty & (tau < t10)
    o = np.flatnonzero(ok)
    o = o[np.lexsort((tau[o], ep[o]))]
    ep_o, tau_o = ep[o], tau[o]
    y = (t10[o] - tau_o <= 2000)
    late = (t10[o] - tau_o > 200) & y
    half = g["zl"][o] <= 0.5 * g["P"][o]
    clean = g["clean"][o]
    strat = (g["zl"][o] >= R3_ZL) & (g["age"][o] >= R3_AGE)
    Xw = W[o].astype(np.float64)
    Gm = g["G"][o].astype(np.float64)
    Gnm = gnorm(g["G"], tau, ok, *norm_of(out, sym, day))[o].astype(np.float64)
    res = dict(ep=ep_o, tau=tau_o, y=y, late=late, half=half, clean=clean, strat=strat)
    for (line, set_, sd), (bst, floor) in models(out, mo, w956).items():
        rng = np.random.default_rng(zlib.crc32(f"{sym}|{day}|{set_}".encode()))
        if set_ == "shufC":  # the G block permuted within the coin-day (as in the pool)
            Gx = Gm[rng.permutation(len(Gm))]
        elif set_ == "permM":  # the G block drawn from the pool rows of the month (as the month-wide permutation of the pool)
            gm = _MOD["gm"]
            Gx = gm[rng.integers(0, len(gm), len(Gm))]
        elif set_ == "Gn":
            Gx = Gnm
        else:
            Gx = Gm
        X = Xw if set_ in ("W", "W956") else np.hstack([Xw, Gx[:, SETS[set_]]])
        sel = clean if line == "clean" else np.ones(len(o), bool)
        if not sel.any():
            continue
        s = bst.predict(X[sel], num_threads=1).astype(np.float32)
        ii = np.flatnonzero(sel)
        key = f"{line}|{set_}|{sd}"
        e_, mx, r = records(ep_o[ii], tau_o[ii], s, floor)
        res[f"{key}|e"], res[f"{key}|mx"], res[f"{key}|ri"], res[f"{key}|rs"] = e_, mx, ii[r], s[r]
        if set_ in ("W", "G123"):
            js = np.flatnonzero(strat[ii])
            if len(js):
                e2, mx2, r2 = records(ep_o[ii][js], tau_o[ii][js], s[js], -np.inf)
                res[f"{key}|R3e"], res[f"{key}|R3mx"], res[f"{key}|R3ri"], res[f"{key}|R3rs"] = e2, mx2, ii[js][r2], s[js][r2]
    os.makedirs(f"{out}/rec/{sym}", exist_ok=True)
    np.savez_compressed(f"{out}/rec/{sym}/{day}.npz", **res)
    return sym, day, "ok"


def score(feat, walls, eps, out, w956, workers=3):
    files = sorted(glob.glob(f"{feat}/*/*.npz"))
    todo = []
    for p in files:
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        if not os.path.exists(f"{out}/rec/{sym}/{day}.npz"):
            todo.append((feat, walls, eps, out, w956, sym, day))
    todo.sort(key=lambda a: a[6])  # month order: one model set per worker at a time
    t0 = time.time()
    with Pool(workers, maxtasksperchild=50) as pp, open(f"{out}/score.jsonl", "a") as lg:
        for k, r in enumerate(pp.imap(score_one, todo, chunksize=4)):
            lg.write(json.dumps(r) + "\n")
            if (k + 1) % 100 == 0:
                print(f"score {k + 1}/{len(todo)} {time.time() - t0:.0f}s", flush=True)
    print("score done", len(todo), flush=True)


if __name__ == "__main__":
    cmd, a = sys.argv[1], sys.argv[2:]
    if cmd == "norm":
        norm(a[0], a[1], a[2], int(a[3]) if len(a) > 3 else 3)
    elif cmd == "pool":
        pool(a[0], a[1], a[2], a[3], int(a[4]) if len(a) > 4 else 3)
    elif cmd == "score":
        score(a[0], a[1], a[2], a[3], a[4], int(a[5]) if len(a) > 5 else 3)
    elif cmd == "fit":
        fit(a[0], a[1], a[2], int(a[3]) if len(a) > 3 else 1, tuple(int(x) for x in a[4].split(",")) if len(a) > 4 else SEEDS)
    else:
        sys.exit(__doc__)
