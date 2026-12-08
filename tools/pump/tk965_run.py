"""TK-965 run: frames on the build segment, roguelike runs, test variants, metrics → SQLite (protocol P-TK965 PS-1247 §5–§9).

Usage (srv): python3 tk965_run.py --prep /data/tk965/prep --db /data/tk965/tk965.sqlite --build-end 2026-12-01T06:00 [--procs 2] [--frames 64]
Read: python3 tk965_run.py --db /data/tk965/tk965.sqlite --status
"""
from __future__ import annotations

import argparse
import json
import math
import sqlite3
import sys
from multiprocessing import Pool

import numpy as np
import pandas as pd

sys.path.insert(0, __import__("os").path.dirname(__file__))
from tk965_prep import BOOK, DERIV, HS, K_SL, K_TP, MIN, TAPE, ms  # noqa: E402

POS = 1500.0
DEATH = 100.0
COST = 2 * 3.15e-4 + 2 * 2e-4  # fees + slippage per round trip (gross = net + COST)
STEP = 30  # start points every 30 min
LGB = dict(n_estimators=150, learning_rate=0.05, num_leaves=15, min_child_samples=40, subsample=0.8, subsample_freq=1, colsample_bytree=0.8,
           reg_lambda=1.0, random_state=965, n_jobs=1, verbose=-1)
FEATS = {"tape": TAPE, "tape+book": TAPE + BOOK, "all": TAPE + BOOK + DERIV}
DEFAULT = dict(k_tp=1.5, k_sl=1.0, H=15, theta=0.0, train="all", cadence=30, feats="all", warmup=120)
MIN_ROWS = 40

G = {}  # globals for workers


def grid():
    cells = []
    for ktp in K_TP:
        for ksl in K_SL:
            for H in HS:
                for th in (0.0, 10.0, 25.0):
                    for tr in ("all", "6h"):
                        for cad in (10, 30):
                            for fs in ("tape", "tape+book", "all"):
                                for wu in (60, 180):
                                    cells.append(dict(k_tp=ktp, k_sl=ksl, H=H, theta=th, train=tr, cadence=cad, feats=fs, warmup=wu))
    return cells


def frames(k):
    cells = grid()
    assert len(cells) == 1944
    order = np.random.default_rng(965).permutation(len(cells))[:k]
    return [cells[i] for i in order]


def bkey(cfg):
    return f"{cfg['k_tp']}_{cfg['k_sl']}_{cfg['H']}"


def load(prep):
    F = pd.read_parquet(f"{prep}/feat.parquet")
    L = dict(np.load(f"{prep}/labels.npz"))
    meta = json.load(open(f"{prep}/meta.json"))
    assert (F["src_max_ms"].to_numpy() < F["t_ms"].to_numpy()).all()
    return F, L, meta


def fit_predict(X, y, Xp):
    import lightgbm as lgb
    m = lgb.LGBMRegressor(**LGB)
    m.fit(X, y)
    return m.predict(Xp)


def train_rows(ex, net, i_lo, r_idx, r_ms, train, i_w0):
    """Minutes u usable at retrain time r: W start ≤ u < r, inside the training window, exit fill time < r (leak guard)."""
    lo = i_w0 if train == "all" else max(i_w0, r_idx - 360)
    lo = max(lo, i_lo)
    u = np.arange(lo, r_idx)
    ok = np.isfinite(net[u]) & (ex[u] >= 0) & (ex[u] < r_ms)
    u = u[ok]
    assert (ex[u] < r_ms).all()
    return u


def predictions(cfg, seg_end_idx, placebo=False, frozen_at=None):
    """Walk-forward predictions (2, n) in return units for every minute in [first fit, seg_end_idx); NaN where no model."""
    F, L, meta = G["F"], G["L"], G["meta"]
    n, i_w0 = meta["n"], meta["i_w0"]
    t_ms = F["t_ms"].to_numpy()
    X = F[FEATS[cfg["feats"]]].to_numpy(np.float64)
    k = bkey(cfg)
    net, ex = L[f"net_{k}"], L[f"ex_{k}"]
    pred = np.full((2, n), np.nan)
    rng = np.random.default_rng(965)
    if frozen_at is not None:
        fits = [(frozen_at, seg_end_idx)]
    else:
        r0 = i_w0 + cfg["warmup"]
        fits = [(r, min(r + cfg["cadence"], seg_end_idx)) for r in range(r0, seg_end_idx, cfg["cadence"])]
    for r, r_end in fits:
        for si in range(2):
            u = train_rows(ex[si], net[si], 0, r, t_ms[r], cfg["train"], i_w0)
            if len(u) < MIN_ROWS:
                continue
            y = net[si][u].copy()
            if placebo:
                y = rng.permutation(y)
            pred[si, r:r_end] = fit_predict(X[u], y, X[r:r_end])
    return pred


def actions_model(pred, theta_bps):
    pl, ps = pred[0], pred[1]
    best = np.where(pl >= ps, pl, ps)
    side = np.where(pl >= ps, 1, -1)
    ok = np.isfinite(best) & (best > theta_bps * 1e-4)
    return np.where(ok, side, 0).astype(np.int8)


def sim_run(s, seg_end_idx, act, net, ex, kind, t_ms, g0, H, death=True):
    """One roguelike run from minute s to death or the segment end. Returns (trades list, alive_until_ms, died)."""
    seg_end_ms = g0 + seg_end_idx * MIN
    pnl, peak = 0.0, 0.0
    tr = []
    j = s
    while j < seg_end_idx:
        if t_ms[j] + (H + 1) * MIN > seg_end_ms:
            break
        a = act[j]
        if a == 0:
            j += 1
            continue
        si = 0 if a > 0 else 1
        r = net[si, j]
        if not np.isfinite(r):
            j += 1
            continue
        pnl += POS * r
        tr.append((j, int(a), float(r), int(kind[si, j]), int(ex[si, j]), POS * r))
        peak = max(peak, pnl)
        j = int((ex[si, j] - g0) // MIN) + 1
        if death and peak - pnl >= DEATH:
            return tr, int(ex[si, tr[-1][0]]), True
    return tr, seg_end_ms, False


def run_set(act, starts, seg_end_idx, cfg_bar, g0, t_ms, first_trade_idx):
    L = G["L"]
    k = bkey(cfg_bar)
    net, ex, kind = L[f"net_{k}"], L[f"ex_{k}"], L[f"kind_{k}"]
    out = []
    for s in starts:
        tr, until, died = sim_run(max(s, first_trade_idx), seg_end_idx, act, net, ex, kind, t_ms, g0, cfg_bar["H"])
        out.append(dict(s=int(s), pnl=sum(x[5] for x in tr), trades=len(tr), alive_h=(until - t_ms[s]) / 3_600_000, died=died))
    return out


def stream(act, s, seg_end_idx, cfg_bar, g0, t_ms):
    L = G["L"]
    k = bkey(cfg_bar)
    tr, _, _ = sim_run(s, seg_end_idx, act, L[f"net_{k}"], L[f"ex_{k}"], L[f"kind_{k}"], t_ms, g0, cfg_bar["H"], death=False)
    return tr


# ───────────────────────────── metrics ─────────────────────────────

def key_metrics(tr, t0_ms, t1_ms):
    """Owner key metrics of a trade stream (exits ordered)."""
    pn = np.array([x[5] for x in tr]) if tr else np.zeros(0)
    kinds = np.array([x[3] for x in tr]) if tr else np.zeros(0, int)
    exs = np.array([x[4] for x in tr]) if tr else np.zeros(0, int)
    win = pn > 0
    stop = kinds == 2
    small = (pn <= 0) & ~stop
    minus = pn <= 0

    def max_run(b):
        best = cur = 0
        for v in b:
            cur = cur + 1 if v else 0
            best = max(best, cur)
        return best
    nh = int((t1_ms - t0_ms) // 3_600_000) + 1
    hourly = np.zeros(nh)
    for e, v in zip(exs, pn):
        hourly[min(nh - 1, max(0, int((e - t0_ms) // 3_600_000)))] += v
    sharpe = float(hourly.mean() / hourly.std()) if hourly.std() > 0 else float("nan")
    # перехай: longest time from one P&L high to the next (start 0 at t0; the unclosed tail counts to t1)
    hi, t_hi, longest = 0.0, t0_ms, 0.0
    cum = 0.0
    for e, v in zip(exs, pn):
        cum += v
        if cum > hi + 1e-12:
            longest = max(longest, (e - t_hi) / 3_600_000)
            hi, t_hi = cum, e
    longest = max(longest, (t1_ms - t_hi) / 3_600_000)
    aw = pn[win].mean() if win.any() else float("nan")
    al = -pn[minus].mean() if minus.any() else float("nan")
    return dict(trades=len(pn), sum=float(pn.sum()), wr=float(win.mean()) if len(pn) else float("nan"), sharpe_h=sharpe,
                wins_n=int(win.sum()), wins_usd=float(pn[win].sum()), stops_n=int(stop.sum()), stops_usd=float(pn[stop].sum()),
                small_n=int(small.sum()), small_usd=float(pn[small].sum()), minuses_n=int(minus.sum()), max_stops_row=max_run(stop),
                max_minus_row=max_run(minus), rr=float(aw / al) if al and al == al else float("nan"), perehigh_h=float(longest), hourly=hourly)


def boot_ci(x, nb=10_000, q=(5, 95), seed=965):
    """90 % CI of the sum of hourly P&L (block = 1 h)."""
    rng = np.random.default_rng(seed)
    if len(x) == 0:
        return float("nan"), float("nan")
    s = x[rng.integers(0, len(x), (nb, len(x)))].sum(1)
    return tuple(float(v) for v in np.percentile(s, q))


def paired_ci(a, b, block=8, nb=10_000, seed=965):
    """Mean difference a − b over start points; bootstrap of 4-h blocks (8 start points)."""
    d = np.asarray(a) - np.asarray(b)
    nbk = math.ceil(len(d) / block)
    blocks = [d[i * block:(i + 1) * block] for i in range(nbk)]
    rng = np.random.default_rng(seed)
    m = [np.concatenate([blocks[i] for i in rng.integers(0, nbk, nbk)]).mean() for _ in range(nb)]
    return float(d.mean()), float(np.percentile(m, 5)), float(np.percentile(m, 95))


def run_summary(rs):
    p = np.array([r["pnl"] for r in rs])
    al = np.array([r["alive_h"] for r in rs])
    return dict(runs=len(rs), deaths=int(sum(r["died"] for r in rs)), mean_pnl=float(p.mean()), pos_share=float((p > 0).mean()),
                mean_alive_h=float(al.mean()), alive_deciles=[round(float(v), 1) for v in np.percentile(al, range(10, 100, 10))],
                mean_trades=float(np.mean([r["trades"] for r in rs])))


# ───────────────────────────── jobs ─────────────────────────────

def init(prep):
    G["F"], G["L"], G["meta"] = load(prep)


def job_build(args):
    fi, cfg, build_end_idx, starts = args
    meta, F = G["meta"], G["F"]
    t_ms = F["t_ms"].to_numpy()
    pred = predictions(cfg, build_end_idx)
    act = actions_model(pred, cfg["theta"])
    rs = run_set(act, starts, build_end_idx, cfg, meta["g0"], t_ms, meta["i_w0"] + cfg["warmup"])
    sm = run_summary(rs)
    return fi, sm, rs


def job_full(args):
    """Full-W prediction series of a frame (online), optionally placebo."""
    name, cfg, placebo = args
    pred = predictions(cfg, G["meta"]["n"], placebo=placebo)
    return name, pred


def job_frozen(args):
    s, cfg = args
    pred = predictions(cfg, G["meta"]["n"], frozen_at=s)
    return s, pred


def db_init(db):
    con = sqlite3.connect(db)
    con.executescript("""
    create table if not exists frame(id integer, params text, build_mean real, build_pos_share real, build_deaths integer, build_runs integer, order_n integer);
    create table if not exists run(variant text, segment text, start_ms integer, pnl real, trades integer, alive_h real, died integer);
    create table if not exists trade(variant text, stream text, t_ms integer, side integer, net_bps real, kind integer, exit_ms integer, usd real);
    create table if not exists summary(variant text, segment text, metric text, value text);
    """)
    return con


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--prep")
    ap.add_argument("--db", required=True)
    ap.add_argument("--build-end", default="2026-12-01T06:00")
    ap.add_argument("--procs", type=int, default=2)
    ap.add_argument("--frames", type=int, default=64)
    ap.add_argument("--status", action="store_true")
    a = ap.parse_args()
    if a.status:
        return status(a.db)
    init(a.prep)
    F, meta = G["F"], G["meta"]
    g0, n, i_w0 = meta["g0"], meta["n"], meta["i_w0"]
    t_ms = F["t_ms"].to_numpy()
    be = (ms(a.build_end) - g0) // MIN
    b_starts = list(range(i_w0 + 180, be - 120 + 1, STEP))     # 29.11 01:00 … 01.12 04:00
    t_starts = list(range(be, n - 120 + 1, STEP))              # 01.12 06:00 … 03.12 06:00
    con = db_init(a.db)
    for tname in ("frame", "run", "trade", "summary"):
        con.execute(f"delete from {tname}")
    fr = frames(a.frames)
    with Pool(a.procs, initializer=init, initargs=(a.prep,)) as pool:
        res = sorted(pool.map(job_build, [(i, c, be, b_starts) for i, c in enumerate(fr)]), key=lambda x: x[0])
    for i, sm, rs in res:
        con.execute("insert into frame values (?,?,?,?,?,?,?)", (i, json.dumps(fr[i]), sm["mean_pnl"], sm["pos_share"], sm["deaths"], sm["runs"], i + 1))
        print("frame", i, fr[i], "build mean $", round(sm["mean_pnl"], 2), "pos", round(sm["pos_share"], 2), "deaths", sm["deaths"], flush=True)
    # best-so-far checkpoints (ties → share positive, then earlier)
    def best_of(k):
        return max(range(k), key=lambda i: (res[i][1]["mean_pnl"], res[i][1]["pos_share"], -i))
    cps = {k: best_of(k) for k in (1, 2, 4, 8, 16, 32, 64) if k <= len(fr)}
    star = cps[max(cps)]
    cfg_b = fr[star]
    print("F* =", star, cfg_b, flush=True)
    # full-W series: B, placebo, A, checkpoint frames
    jobs = [("B", cfg_b, False), ("PLACEBO", cfg_b, True), ("A", DEFAULT, False)]
    for k, i in cps.items():
        if i != star:
            jobs.append((f"CP{k}", fr[i], False))
    with Pool(a.procs, initializer=init, initargs=(a.prep,)) as pool:
        preds = dict(pool.map(job_full, jobs))
        frozen = dict(pool.map(job_frozen, [(s, cfg_b) for s in t_starts]))
    T0, T1 = t_ms[be], g0 + n * MIN
    variants = {}
    # model variants
    for name, cfg in [("B", cfg_b), ("PLACEBO", cfg_b), ("A", DEFAULT)] + [(f"CP{k}", fr[i]) for k, i in cps.items() if i != star]:
        act = actions_model(preds[name], cfg["theta"])
        rs = run_set(act, t_starts, n, cfg, g0, t_ms, i_w0 + cfg["warmup"])
        tr = stream(act, be, n, cfg, g0, t_ms)
        variants[name] = (cfg, rs, tr)
    # C frozen: a model per start point
    rs_c = []
    k = bkey(cfg_b)
    L = G["L"]
    for s in t_starts:
        act = actions_model(frozen[s], cfg_b["theta"])
        tr_s, until, died = sim_run(s, n, act, L[f"net_{k}"], L[f"ex_{k}"], L[f"kind_{k}"], t_ms, g0, cfg_b["H"])
        rs_c.append(dict(s=s, pnl=sum(x[5] for x in tr_s), trades=len(tr_s), alive_h=(until - t_ms[s]) / 3_600_000, died=died))
    act_c0 = actions_model(frozen[t_starts[0]], cfg_b["theta"])
    variants["C"] = (cfg_b, rs_c, stream(act_c0, be, n, cfg_b, g0, t_ms))
    # rules
    sgn = np.sign(F["ret15"].to_numpy())
    sgn = np.where(np.isfinite(sgn), sgn, 0).astype(np.int8)
    for name, act in (("MOM", sgn), ("MR", (-sgn).astype(np.int8))):
        variants[name] = (cfg_b, run_set(act, t_starts, n, cfg_b, g0, t_ms, i_w0), stream(act, be, n, cfg_b, g0, t_ms))
    # random: trade probability = B's test rate per flat minute
    trB = variants["B"][2]
    busy = sum(int((x[4] - g0) // MIN) + 1 - x[0] for x in trB)
    flat = max(1, (n - be) - busy)
    p = len(trB) / flat
    rnd_means, rnd_runs0, rnd_tr0 = [], None, None
    for seed in range(200):
        rng = np.random.default_rng(10_000 + seed)
        act = np.where(rng.random(n) < p, rng.choice(np.array([-1, 1], np.int8), n), 0).astype(np.int8)
        rs = run_set(act, t_starts, n, cfg_b, g0, t_ms, i_w0)
        rnd_means.append(np.mean([r["pnl"] for r in rs]))
        if seed == 0:
            rnd_runs0, rnd_tr0 = rs, stream(act, be, n, cfg_b, g0, t_ms)
    variants["RND(seed0)"] = (cfg_b, rnd_runs0, rnd_tr0)
    # build-segment B (memorisation flag)
    build_B = res[star][1]
    # write
    for name, (cfg, rs, tr) in variants.items():
        for r in rs:
            con.execute("insert into run values (?,?,?,?,?,?,?)", (name, "test", int(t_ms[r["s"]]), r["pnl"], r["trades"], r["alive_h"], int(r["died"])))
        for x in tr:
            con.execute("insert into trade values (?,?,?,?,?,?,?,?)", (name, "immortal_test", int(t_ms[x[0]]), x[1], x[2] * 1e4, x[3], x[4], x[5]))
        km = key_metrics(tr, T0, T1)
        hourly = km.pop("hourly")
        km["ci90_sum"] = boot_ci(hourly)
        top3 = sorted([x[5] for x in tr], reverse=True)[:3]
        km["sum_wo_top3"] = km["sum"] - sum(top3)
        sm = run_summary(rs)
        for kk, vv in {**sm, **km, "cfg": cfg}.items():
            con.execute("insert into summary values (?,?,?,?)", (name, "test", kk, json.dumps(vv)))
    pl = variants["PLACEBO"][2]
    if pl:
        gross = np.array([x[2] + COST for x in pl])
        rng = np.random.default_rng(965)
        bm = [gross[rng.integers(0, len(gross), len(gross))].mean() for _ in range(10_000)]
        con.execute("insert into summary values (?,?,?,?)", ("PLACEBO", "test", "gross_bps_mean_ci90",
                                                              json.dumps([float(gross.mean() * 1e4), float(np.percentile(bm, 5) * 1e4), float(np.percentile(bm, 95) * 1e4)])))
    con.execute("insert into summary values (?,?,?,?)", ("RND", "test", "mean_pnl_p50_p95", json.dumps([float(np.percentile(rnd_means, 50)), float(np.percentile(rnd_means, 95))])))
    con.execute("insert into summary values (?,?,?,?)", ("RND", "test", "p_trade_per_flat_min", json.dumps(p)))
    pB = [r["pnl"] for r in variants["B"][1]]
    for other in ("A", "C"):
        con.execute("insert into summary values (?,?,?,?)", (f"B-{other}", "test", "paired_mean_ci90", json.dumps(paired_ci(pB, [r["pnl"] for r in variants[other][1]]))))
    con.execute("insert into summary values (?,?,?,?)", ("B", "build", "mean_pnl_pos_share", json.dumps([build_B["mean_pnl"], build_B["pos_share"], build_B["deaths"], build_B["runs"]])))
    cp_rows = []
    for k_, i in cps.items():
        name = "B" if i == star else f"CP{k_}"
        cp_rows.append([k_, i, res[i][1]["mean_pnl"], run_summary(variants[name][1])["mean_pnl"]])
    con.execute("insert into summary values (?,?,?,?)", ("meta", "test", "checkpoints[n,frame,build_mean,test_mean]", json.dumps(cp_rows)))
    con.commit()
    status(a.db)


def status(db):
    con = sqlite3.connect(db)
    rows = con.execute("select variant, segment, metric, value from summary order by rowid").fetchall()
    cur = None
    for v, sg, m, val in rows:
        if v != cur:
            print(f"== {v} [{sg}]")
            cur = v
        if m in ("cfg",):
            continue
        print(f"   {m}: {val}")


if __name__ == "__main__":
    main()
