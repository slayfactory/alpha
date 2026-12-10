#!/usr/bin/env python3
"""TK-977 step 1 (prereg `kb/task/TK-977/prereg.md`): the money of the two trades at the wall on the TK-956 frames.

  python3 run.py eps   <walls dir> <jobs csv> <out>                      episodes.jsonl → <out>/eps/<sym>/<day>.npz (test months)
  python3 run.py score <walls dir> <model dir> <out> [workers]           walk-forward scores on ALL frames → <out>/s/<sym>/<day>.npz,
                                                                         per-episode summary → <out>/s/summ.npz
  python3 run.py theta <model dir> <out>                                 rule θ_a per month at the model's fired-episode count → <out>/theta.json
  python3 run.py fill  <store dir> <walls dir> <model dir> <out> [workers] entries + fills + no-wall candidates → <out>/f/<sym>/<day>.npz

Rows: 0 E «съедят» · 1 B «silent» (model exit) · 2 Bc (B without the model exit) · 3 Ea rule fire · 4 Ba rule silent (rule exit) ·
5 K kill-only (true w2, look-ahead). Fill variants: 4 ms, 200 ms, «next book batch» (the first book batch at or after the 4-ms
arrival); holds 2 / 10 / 60 / 300 / 1 800 s; notionals 2 500 / 500 $; exits walk the entry quantity.
  python3 run.py gate  <model dir>                                       item 9: logged per-month AUC reproduced from the model files
"""
import glob
import json
import os
import sys
import time
import zlib
from multiprocessing import Pool

import numpy as np
from numba import njit

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
import pack  # noqa: E402
from book_q import queries  # noqa: E402
from extract import H as HOUR, WARM, ms  # noqa: E402
from model import TEST_MONTHS, rule_score  # noqa: E402

MONTHS = [m for m in TEST_MONTHS if m <= "2026-11"]
LATS = (4, 200)
HOLDS = (2_000, 10_000, 60_000, 300_000, 1_800_000)
SIZES = np.array([2500.0, 500.0])
WALL_X = 5.0
NULL_EVERY = 2_000
FEE = 7.0
SPEED_MS = 10_000
SPAN = HOLDS[-1] + 2 * max(LATS) + 1_000  # coverage window after τ
ZONE_BPS = 30.0
ROWS = ("E", "B", "Bc", "Ea", "Ba", "K")
WHY = {"cancel": 1, "through": 2, "out": 3, "eaten": 4, "open_end": 5, None: 0}
BIG = np.iinfo(np.int64).max


# ---------------------------------------------------------------- episodes split
def eps(walls, jobs, out):
    allow = {tuple(x.strip().split(",")) for x in list(open(jobs))[1:]}
    acc = {}
    for line in open(f"{walls}/episodes.jsonl"):
        r = json.loads(line)
        k = (r["sym"], r["day"])
        if k not in allow or r["day"][:7] not in MONTHS:
            continue
        acc.setdefault(k, []).append((r["id"], r["ask"], r["c"], r["t0"], BIG if r["t_eat10"] is None else r["t_eat10"],
                                      WHY[r["why"]], BIG if r["t_end"] is None else r["t_end"], r["dirty"], r["P_open"] / r["norm_open"]))
    for (sym, day), v in acc.items():
        a = np.array(v, dtype=object)
        os.makedirs(f"{out}/eps/{sym}", exist_ok=True)
        np.savez(f"{out}/eps/{sym}/{day}.npz", id=a[:, 0].astype(np.int64), ask=a[:, 1].astype(bool), c=a[:, 2].astype(np.int64),
                 t0=a[:, 3].astype(np.int64), t10=a[:, 4].astype(np.int64), why=a[:, 5].astype(np.int8), tend=a[:, 6].astype(np.int64),
                 dirty=a[:, 7].astype(bool), size=a[:, 8].astype(np.float64))
    print("eps", len(acc), "coin-days", flush=True)


def load_eps(out, sym, day):
    z = np.load(f"{out}/eps/{sym}/{day}.npz")
    return {k: z[k] for k in z.files}


def ep_lookup(E, ep):
    o = np.argsort(E["id"])
    ids = E["id"][o]
    k = np.minimum(np.searchsorted(ids, ep), len(ids) - 1)
    assert (ids[k] == ep).all(), "frame without an episode row"
    return o[k]


# ---------------------------------------------------------------- scores
_BOOST = {}


def booster(mdir, mo):
    import lightgbm as lgb
    if mo not in _BOOST:
        _BOOST.clear()
        _BOOST[mo] = lgb.Booster(model_file=f"{mdir}/model-w2-{mo}.txt")
    return _BOOST[mo]


def fitrows(mdir):
    return {r["month"]: r for r in json.load(open(f"{mdir}/fit.json"))["months"] if r["label"] == "w2"}


def score_one(a):
    path, mdir, out, R = a
    sym, day = os.path.basename(os.path.dirname(path)), os.path.basename(path)[:10]
    mo = day[:7]
    z = np.load(path)
    X, M = z["X"], z["M"]
    E = load_eps(out, sym, day)
    ep, tau = M[:, 0], M[:, 1]
    s = booster(mdir, mo).predict(X, num_threads=1).astype(np.float32)
    sr = rule_score(X, R[mo]["rule_k"]).astype(np.float32)
    pi = ep_lookup(E, ep)
    live = (tau < E["t10"][pi]) & ~E["dirty"][pi]
    os.makedirs(f"{out}/s/{sym}", exist_ok=True)
    np.savez(f"{out}/s/{sym}/{day}.npz", s=s, sr=sr)
    # per-episode summary (population: episodes with ≥ 1 live frame)
    u, inv = np.unique(ep[live], return_inverse=True)
    mx_s = np.full(len(u), -np.inf)
    mx_r = np.full(len(u), -np.inf)
    np.maximum.at(mx_s, inv, s[live])
    np.maximum.at(mx_r, inv, sr[live])
    return mo, mx_s, mx_r, int(len(X)), int((live & (s >= R[mo]["th"])).sum()), int(live.sum())


def score(walls, mdir, out, workers=3):
    R = fitrows(mdir)
    todo = []
    for p in sorted(glob.glob(f"{out}/eps/*/*.npz")):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        w = f"{walls}/{sym}/{day}.npz"
        if os.path.exists(w):
            todo.append((w, mdir, out, R))
    todo.sort(key=lambda a: os.path.basename(a[0])[:7])  # month-ordered: one booster per worker at a time
    acc = {}
    t0 = time.time()
    with Pool(workers) as pp:
        for k, (mo, mx_s, mx_r, nfr, nfire, nlive) in enumerate(pp.imap(score_one, todo, chunksize=8)):
            a = acc.setdefault(mo, dict(mx_s=[], mx_r=[], frames=0, frames_fire=0, frames_live=0))
            a["mx_s"].append(mx_s)
            a["mx_r"].append(mx_r)
            a["frames"] += nfr
            a["frames_fire"] += nfire
            a["frames_live"] += nlive
            if (k + 1) % 200 == 0:
                print(f"score {k + 1}/{len(todo)} {time.time() - t0:.0f}s", flush=True)
    sv = {}
    for mo, a in acc.items():
        sv[f"{mo}_s"] = np.concatenate(a["mx_s"])
        sv[f"{mo}_r"] = np.concatenate(a["mx_r"])
        sv[f"{mo}_n"] = np.array([a["frames"], a["frames_fire"], a["frames_live"]])
    np.savez(f"{out}/s/summ.npz", **sv)
    print("score done", len(todo), "coin-days", flush=True)




def theta(mdir, out):
    """Ea / Ba (item 11): θ_a per month = the n_E-th largest per-episode max rule score (n_E = the model's fired episodes); the episodes
    tied at θ_a fire with probability p_tie (a seeded per-episode hash) so that the expected fired count = n_E."""
    R = fitrows(mdir)
    z = np.load(f"{out}/s/summ.npz")
    res = {}
    for mo in MONTHS:
        if f"{mo}_s" not in z.files:
            continue
        ms_, mr = z[f"{mo}_s"], z[f"{mo}_r"]
        n_e = int((ms_ >= R[mo]["th"]).sum())
        srt = np.sort(mr)[::-1]
        th_a = float(srt[n_e - 1]) if n_e > 0 else float("inf")
        above, tied = int((mr > th_a).sum()), int((mr == th_a).sum())
        p_tie = (n_e - above) / tied if tied else 0.0
        nfr, nfire, nlive = (int(x) for x in z[f"{mo}_n"])
        res[mo] = dict(th=R[mo]["th"], rule_k=R[mo]["rule_k"], th_a=th_a, p_tie=p_tie, tied=tied, episodes=int(len(ms_)), fired_E=n_e,
                       fired_Ea_expected=above + p_tie * tied, share_ep_E=n_e / max(len(ms_), 1), frames=nfr, frames_live=nlive,
                       frames_fire=nfire, share_fr_E=nfire / max(nlive, 1))
    json.dump(res, open(f"{out}/theta.json", "w"), indent=1)
    for mo, r in res.items():
        print(mo, json.dumps(r), flush=True)


def gate(mdir):
    """item 9: scores re-predicted from model-w2-<mo>.txt on the pooled rows reproduce the logged per-month AUC of fit.json."""
    import lightgbm as lgb
    from model import load_pool, wauc, dnum
    X, lab, wt, day, cols, _ = load_pool(mdir)
    R = fitrows(mdir)
    y = lab[:, 0]
    bad = 0
    for mo in MONTHS:
        a = dnum(mo + "-01")
        b = dnum((np.datetime64(mo, "M") + 1).astype("datetime64[D]").astype(str))
        tem = (day >= a) & (day < b) & (y >= 0)
        s = lgb.Booster(model_file=f"{mdir}/model-w2-{mo}.txt").predict(X[tem][:, cols], num_threads=3)
        v = wauc(s, y[tem], wt[tem])
        d = v - R[mo]["auc"]
        bad += abs(d) > 1e-9
        print(f"gate {mo} auc {v:.12f} logged {R[mo]['auc']:.12f} diff {d:.2e}", flush=True)
    print("GATE PASS" if not bad else f"GATE FAIL {bad}", flush=True)
    if bad:
        sys.exit(1)


# ---------------------------------------------------------------- entries
@njit(cache=True)
def firsts(gs, ge, tau, live, fire, rfire, dk, t10):
    """per episode group [gs, ge) of time-sorted frames: frame index of E, B, Ea, Ba, K (−1 = none). B / Ba = the first live frame with
    dist ≤ 1 tick before the (rule) fire; its dist < 0 is checked by the caller (no entry, counted)."""
    ng = gs.shape[0]
    o = np.full((ng, 5), -1, np.int64)
    for g in range(ng):
        iE = -1
        iA = -1
        iK = -1
        for f in range(gs[g], ge[g]):
            if not live[f]:
                continue
            if iE < 0 and fire[f]:
                iE = f
            if iA < 0 and rfire[f]:
                iA = f
            if iK < 0 and t10[f] - tau[f] <= 2000:
                iK = f
        iB = -1
        iBa = -1
        for f in range(gs[g], ge[g]):
            if not live[f] or dk[f] > 1:
                continue
            if iB < 0 and (iE < 0 or tau[f] < tau[iE]):
                iB = f
            if iBa < 0 and (iA < 0 or tau[f] < tau[iA]):
                iBa = f
        o[g, 0] = iE
        o[g, 1] = iB
        o[g, 2] = iA
        o[g, 3] = iBa
        o[g, 4] = iK
    return o


@njit(cache=True)
def wall_free(tq, bb, ba, side, e_ask, e_c, e_t0, e_tend, px, tick, zone):
    """per candidate time / side: True if no approached episode of that side is open with its wall ≥ −3 ticks and ≤ zone bps from the near best."""
    n = tq.shape[0]
    out = np.ones(n, np.bool_)
    for i in range(n):
        near = ba[i] if side == 1 else bb[i]
        if bb[i] < 0 or ba[i] < 0:
            out[i] = False
            continue
        for e in range(e_c.shape[0]):
            if e_ask[e] != (side == 1) or e_t0[e] > tq[i] or e_tend[e] <= tq[i]:
                continue
            c = e_c[e]
            dk = (c - near) if side == 1 else (near - c)
            if dk >= -3 and 0 <= c < px.shape[0] and dk * tick / px[c] * 1e4 <= zone:
                out[i] = False
                break
    return out


def store_arrays(path):
    meta, c = pack.read(path)
    tick, qd, k0 = float(meta["tick"]), int(meta["qd"]), int(meta["k0"])
    sc = 10.0 ** (-qd)
    bt, bk = c["b_t"], c["b_k"]
    at, alo, ahi = c["an_t"], c["an_lo"], c["an_hi"]
    rs = np.zeros(len(bt) + 1, bool)
    rs[c["rs_i"][c["rs_i"] <= len(bt)]] = True
    kmin = int(min(alo.min(), bk.min() if len(bk) else 0)) - 8
    kmax = int(max(ahi.max(), bk.max() if len(bk) else 0)) + 8
    px = (np.arange(kmin, kmax + 1) + k0) * tick
    tr_t = c.get("tr_t", np.zeros(0, np.int64)).astype(np.int64)
    tr_k = c.get("tr_k", np.zeros(0, np.int64)).astype(np.int64)
    A = dict(bt=bt.astype(np.int64), bk=(bk - kmin).astype(np.int64), bq=c["b_q"] * sc, bbid=c["b_bid"].astype(np.bool_), rs=rs,
             at=at.astype(np.int64), alo=(alo - kmin).astype(np.int64), ahi=(ahi - kmin).astype(np.int64), px=px, koff=float(kmin + k0),
             tr_t=tr_t, tr_k=tr_k - kmin, tr_q=c.get("tr_q", np.zeros(0, np.int64)) * sc,
             tr_sell=c.get("tr_bm", np.zeros(0, bool)).astype(np.bool_), tr_p=(tr_k + k0) * tick)
    d0 = ms(meta["day"])
    bad = [tuple(x[:2]) for x in meta["cov"]["unv"]] + [(a - 30_000, b + 3_000) for a, b, _ in meta.get("tr_holes", [])]
    if meta.get("tr_holes_n", 0) > len(meta.get("tr_holes", [])):
        bad.append((d0 - HOUR, d0 + 25 * HOUR))
    gs = set(meta["cov"]["gaps"])
    un = sorted(a for a, b in meta["cov"]["unv"] if a in gs and b - a >= WARM)
    cut = un[0] + WARM if un else BIG
    return A, meta, dict(tick=tick, k0=k0, kmin=kmin, d0=d0, t_hi=d0 + 24 * HOUR, bad=bad, cut=cut)


def covered(t, S):
    """[t, t + SPAN] inside the store window and clear of unverified spans / trade-id holes (data quality known without the price)."""
    ok = (t >= S["d0"]) & (t + SPAN <= S["t_hi"])
    for a, b in S["bad"]:
        ok &= ~((t <= b) & (t + SPAN >= a))
    return ok


class Q:
    """query builder: blocks of (t, dir, mode, amt[n, 2], c, side); run → per-block results."""

    def __init__(self):
        self.b = []

    def add(self, t, d=0, mode=0, amt=None, c=None, side=None):
        n = len(t)
        self.b.append((np.asarray(t, np.int64), np.broadcast_to(np.asarray(d, np.int64), (n,)), np.full(n, mode, np.int64),
                       np.broadcast_to(SIZES, (n, 2)) if amt is None else amt, np.full(n, -1, np.int64) if c is None else c,
                       np.zeros(n, np.int64) if side is None else side))
        return len(self.b) - 1

    def run(self, A):
        cat = [np.concatenate([x[k] for x in self.b]) for k in range(6)]
        o = np.argsort(cat[0], kind="stable")
        r = queries(A["bt"], A["bk"], A["bq"], A["bbid"], A["rs"], A["at"], A["alo"], A["ahi"], A["px"], A["koff"], A["tr_t"], A["tr_k"],
                    A["tr_q"], A["tr_sell"], A["tr_p"], cat[0][o], cat[1][o], cat[2][o], np.ascontiguousarray(cat[3][o], np.float64),
                    cat[4][o], cat[5][o])
        inv = np.empty_like(o)
        inv[o] = np.arange(len(o))
        r = [x[inv] for x in r]
        out, p = [], 0
        for x in self.b:
            n = len(x[0])
            out.append([y[p:p + n] for y in r])  # bb, ba, far, avg, flag, zl, alt
            p += n
        return out


def mid_of(A, bb, ba):
    ok = (bb >= 0) & (ba >= 0) & (bb < ba)
    return np.where(ok, (A["px"][np.maximum(bb, 0)] + A["px"][np.maximum(ba, 0)]) / 2, np.nan)


def next_batch(A, t):
    """the first book-row time ≥ t, + 1 ms (rows with t ≤ that batch applied); none → t."""
    k = np.searchsorted(A["bt"], t, "left")
    return np.where(k < len(A["bt"]), A["bt"][np.minimum(k, len(A["bt"]) - 1)] + 1, t)


def pick_tie(sym, day, eps_, p):
    if p <= 0:
        return np.zeros(len(eps_), bool)
    if p >= 1:
        return np.ones(len(eps_), bool)
    return np.array([zlib.crc32(f"{sym}|{day}|{int(e)}|977".encode()) / 2 ** 32 < p for e in eps_], bool)


def fill_one(a):
    store, walls, out, sym, day, R, TH = a
    mo = day[:7]
    sp = f"{store}/{sym}/{day}.t956"
    if not os.path.exists(sp):
        return sym, day, "no store"
    z = np.load(f"{walls}/{sym}/{day}.npz")
    M = z["M"]
    ep, tau, dk = M[:, 0], M[:, 1], M[:, 2]
    sc_ = np.load(f"{out}/s/{sym}/{day}.npz")
    s, sr = sc_["s"].astype(np.float64), sc_["sr"].astype(np.float64)
    E = load_eps(out, sym, day)
    pi = ep_lookup(E, ep)
    t10f = E["t10"][pi]
    live = tau < t10f  # the causal population; dirty episodes are kept here and flagged (item 3)
    th_a, p_tie = TH[mo]["th_a"], TH[mo]["p_tie"]
    ue = np.unique(ep)
    pk = dict(zip(ue.tolist(), pick_tie(sym, day, ue, p_tie)))
    rfire = (sr > th_a) | ((sr == th_a) & np.array([pk[e] for e in ep.tolist()], bool))
    fire = s >= R[mo]["th"]
    o = np.lexsort((tau, ep))
    epo = ep[o]
    st = np.flatnonzero(np.r_[True, epo[1:] != epo[:-1]])
    en = np.r_[st[1:], len(o)]
    F = firsts(st, en, tau[o], live[o], fire[o], rfire[o], dk[o], t10f[o])
    ent = []
    for g in range(len(st)):
        iE, iB, iA, iBa, iK = (int(o[x]) if x >= 0 else -1 for x in F[g])
        if iE >= 0:
            ent.append((0, iE, -1))
        if iB >= 0:
            ent.append((1, iB, iE))
            ent.append((2, iB, -1))  # Bc: always right after its B entry (paired)
        if iA >= 0:
            ent.append((3, iA, -1))
        if iBa >= 0:
            ent.append((4, iBa, iA))
        if iK >= 0:
            ent.append((5, iK, -1))
    A, meta, S = store_arrays(sp)
    off = S["k0"] + S["kmin"]
    ent = np.array(ent, np.int64).reshape(-1, 3)
    row, fi, xi = ent[:, 0], ent[:, 1], ent[:, 2]
    n = len(row)
    eidx = pi[fi]
    side = E["ask"][eidx].astype(np.int64)
    cidx = E["c"][eidx] - off
    with_ = np.isin(row, (0, 3, 5))
    dirn = np.where(with_, np.where(side == 1, 1, -1), np.where(side == 1, -1, 1))
    te = tau[fi]
    tx = np.where(xi >= 0, tau[np.maximum(xi, 0)], BIG)
    nh = len(HOLDS)
    # ---- pass 1: decision-time state + entry fills (variants: 4 ms, 200 ms, next book batch after the 4-ms arrival)
    arr = [te + LATS[0], te + LATS[1], next_batch(A, te + LATS[0])]
    q1 = Q()
    b10 = q1.add(te - SPEED_MS)
    b1 = q1.add(te - 1000)
    b0 = q1.add(te, c=cidx, side=side)
    bv = [q1.add(t, dirn, 0) for t in arr]
    # no-wall candidates (baseline b): a 2-s grid, both entry directions at 4 ms
    tg = np.arange(S["d0"] + SPEED_MS, S["t_hi"] - SPAN, NULL_EVERY, dtype=np.int64)
    tg = tg[covered(tg, S)]
    nb10 = q1.add(tg - SPEED_MS)
    nb1 = q1.add(tg - 1000)
    nb0 = q1.add(tg)
    nbuy = q1.add(tg + LATS[0], 1, 0)
    nsell = q1.add(tg + LATS[0], -1, 0)
    r1 = q1.run(A)
    mid10, mid1, mid0 = (mid_of(A, r1[b][0], r1[b][1]) for b in (b10, b1, b0))
    sgn = np.where(side == 1, 1.0, -1.0)  # toward the wall side (bid: falling = +)
    spd10 = (mid0 / mid10 - 1) * 1e4 * sgn
    spd1 = (mid0 / mid1 - 1) * 1e4 * sgn
    zl_dec = r1[b0][5]
    # G1: the distance at τ from this replay (near best to c, ticks; − = beyond) vs the stored M[:, 2]
    near = np.where(side == 1, r1[b0][1], r1[b0][0])
    dk_rep = np.where(near >= 0, np.where(side == 1, cidx - near, near - cidx), -10 ** 9)
    ent_px = np.stack([r1[b][3] for b in bv], 1)  # [n, 3, 2]
    far = r1[bv[0]][2]
    spread = (A["px"][np.maximum(r1[b0][1], 0)] - A["px"][np.maximum(r1[b0][0], 0)]) / mid0 * 1e4
    # ---- pass 2: exits (coins = the entry quantity of that variant)
    t_exit = np.zeros((n, nh), np.int64)
    by_model = np.zeros((n, nh), bool)
    q2 = Q()
    bx = {}
    for v in range(3):
        qty = SIZES[None, :] / ent_px[:, v]
        qty = np.where(np.isfinite(qty), qty, 0.0)
        for hi, Hh in enumerate(HOLDS):
            L = LATS[1] if v == 1 else LATS[0]
            a_ = arr[1] if v == 1 else arr[0]
            fx = a_ + Hh + L
            mx = np.where(tx < BIG, tx + L, BIG)
            use = mx < fx
            t4 = np.where(use, mx, fx)
            if v == 0:
                t_exit[:, hi], by_model[:, hi] = t4, use
            tq = next_batch(A, t4) if v == 2 else t4
            bx[(v, hi)] = q2.add(tq, -dirn, 1, qty)
    nqb = SIZES[0] / r1[nbuy][3][:, 0]
    nqs = SIZES[0] / r1[nsell][3][:, 0]
    nxb, nxs = {}, {}
    for hi, Hh in enumerate(HOLDS):
        t4 = tg + LATS[0] + Hh + LATS[0]
        nxs[hi] = q2.add(t4, -1, 1, np.stack([np.where(np.isfinite(nqb), nqb, 0.0)] * 2, 1))  # close the long
        nxb[hi] = q2.add(t4, 1, 1, np.stack([np.where(np.isfinite(nqs), nqs, 0.0)] * 2, 1))  # close the short
    r2 = q2.run(A)
    ex_px = np.full((n, 3, nh, 2), np.nan)
    ex_alt = np.full((n, 3, nh, 2), np.nan)
    ex_fl = np.zeros((n, 3, nh, 2), np.int8)
    ex_far = np.zeros((n, nh), bool)
    for (v, hi), b in bx.items():
        ex_px[:, v, hi] = r2[b][3]
        ex_fl[:, v, hi] = r2[b][4]
        ex_alt[:, v, hi] = r2[b][6]
        if v == 0:
            ex_far[:, hi] = r2[b][2]
    # book batch gap around the 4-ms arrival (item 10)
    k = np.searchsorted(A["bt"], arr[0], "left")
    gap = np.where((k > 0) & (k < len(A["bt"])), A["bt"][np.minimum(k, len(A["bt"]) - 1)] - A["bt"][np.maximum(k - 1, 0)], -1)
    cov = covered(te, S)
    a4 = arr[0]
    t10e, why, tend = E["t10"][eidx], E["why"][eidx], E["tend"][eidx]
    cell = np.full(n, 3, np.int8)  # 0 eaten, 1 pulled, 2 other end, 3 held — the wall within 2 s after the 4-ms arrival
    endin = (tend >= a4) & (tend <= a4 + 2000)
    cell[endin & ((why == 2) | (why == 3))] = 2
    cell[endin & (why == 1)] = 1
    cell[(t10e >= a4) & (t10e <= a4 + 2000)] = 0
    res = dict(row=row.astype(np.int8), ep=ep[fi], tau=te, side=side.astype(np.int8), dirn=dirn.astype(np.int8), dk=dk[fi],
               s=s[fi].astype(np.float32), wsize=E["size"][eidx], dirty=E["dirty"][eidx], cov=cov, clean=te < S["cut"], far=far,
               zl_dec=zl_dec, spd10=spd10, spd1=spd1, spread=spread, gap=gap, t10e=t10e, why=why, tend=tend, cell=cell, ent=ent_px,
               ex=ex_px, exalt=ex_alt, exfl=ex_fl, exfar=ex_far, dk_rep=dk_rep, t_exit=t_exit, by_model=by_model)
    # null nets (4 ms, 2 500 $): long = buy then sell, short = sell then buy; entry failure / far → nan
    eb, es = r1[nbuy][3][:, 0], r1[nsell][3][:, 0]
    okb = ~r1[nbuy][2]
    oks = ~r1[nsell][2]
    n_long = np.stack([np.where(okb, (r2[nxs[hi]][3][:, 0] / eb - 1) * 1e4 - FEE, np.nan) for hi in range(nh)], 1).astype(np.float32)
    n_short = np.stack([np.where(oks, (1 - r2[nxb[hi]][3][:, 0] / es) * 1e4 - FEE, np.nan) for hi in range(nh)], 1).astype(np.float32)
    nm0 = mid_of(A, r1[nb0][0], r1[nb0][1])
    free = np.stack([wall_free(tg, r1[nb0][0], r1[nb0][1], sd, E["ask"], E["c"] - off, E["t0"], E["tend"], A["px"], S["tick"], ZONE_BPS)
                     for sd in (0, 1)], 1)
    res.update(n_t=tg, n_d10=((nm0 / mid_of(A, r1[nb10][0], r1[nb10][1]) - 1) * 1e4).astype(np.float32),
               n_d1=((nm0 / mid_of(A, r1[nb1][0], r1[nb1][1]) - 1) * 1e4).astype(np.float32), n_free=free, n_long=n_long, n_short=n_short)
    os.makedirs(f"{out}/f/{sym}", exist_ok=True)
    np.savez(f"{out}/f/{sym}/{day}.npz", **res)
    return sym, day, "ok"


def _cap(gb):
    import resource
    if gb:
        b = int(float(gb) * 2 ** 30)
        resource.setrlimit(resource.RLIMIT_AS, (b, b))


def fill_safe(a):
    try:
        return fill_one(a)
    except MemoryError:
        return a[3], a[4], "err MemoryError"
    except Exception as e:  # one bad coin-day must not stop the pool; the reader refuses on any «err» coin-day
        return a[3], a[4], f"err {type(e).__name__}: {e}"


def g1(out):
    """G1 gate: the replay distance at τ equals the stored M[:, 2] on every entry frame."""
    n = bad = 0
    for p in sorted(glob.glob(f"{out}/f/*/*.npz")):
        z = np.load(p)
        k = z["dk_rep"] != z["dk"]
        n += len(k)
        bad += int(k.sum())
        if k.any():
            print("G1 mismatch", p, int(k.sum()), list(zip(z["dk"][k][:5].tolist(), z["dk_rep"][k][:5].tolist())), flush=True)
    print(f"G1 entries {n} mismatches {bad}", "G1 PASS" if bad == 0 else "G1 FAIL", flush=True)
    if bad:
        sys.exit(1)


def fill(store, walls, mdir, out, workers=3, mem_gb=None, only=None):
    R = fitrows(mdir)
    TH = json.load(open(f"{out}/theta.json"))
    todo = []
    for p in sorted(glob.glob(f"{out}/s/*/*.npz")):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        if (only and sym != only) or os.path.exists(f"{out}/f/{sym}/{day}.npz"):
            continue
        todo.append((store, walls, out, sym, day, R, TH))
    t0 = time.time()
    log = open(f"{out}/fill.jsonl", "a")
    todo.sort(key=lambda a: -os.path.getsize(f"{a[1]}/{a[3]}/{a[4]}.npz"))  # heavy days first
    with Pool(workers, initializer=_cap, initargs=(mem_gb,), maxtasksperchild=20) as pp:
        for k, (sym, day, st) in enumerate(pp.imap_unordered(fill_safe, todo, chunksize=1)):
            log.write(json.dumps(dict(sym=sym, day=day, status=st)) + "\n")
            log.flush()
            if (k + 1) % 100 == 0:
                print(f"fill {k + 1}/{len(todo)} {time.time() - t0:.0f}s", flush=True)
    print("fill done", len(todo), flush=True)


if __name__ == "__main__":
    cmd, args = sys.argv[1], sys.argv[2:]
    kw = {}
    pos = []
    for x in args:
        if x.startswith("--only="):
            kw["only"] = x.split("=", 1)[1]
        else:
            pos.append(x)
    if cmd == "eps":
        eps(*pos)
    elif cmd == "score":
        score(pos[0], pos[1], pos[2], *(int(x) for x in pos[3:]))
    elif cmd == "theta":
        theta(*pos)
    elif cmd == "gate":
        gate(*pos)
    elif cmd == "g1":
        g1(*pos)
    elif cmd == "fill":
        fill(pos[0], pos[1], pos[2], pos[3], *(float(x) if i else int(x) for i, x in enumerate(pos[4:])), **kw)
    else:
        sys.exit(__doc__)
