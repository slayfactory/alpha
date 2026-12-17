#!/usr/bin/env python3
"""TK-1125 break signal at the return (owner words in `kb/task/TK-1125.md`, section «Break signal at the return»).
Seen data only (the tick store 2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial, no engine. Everything below is OURS and was written BEFORE any money of a rule was seen.

The fills are those of `levers.py`: top 20 coins by the 3-h NATR (24-h quote volume >= 1 M$), armed 24 h after a catalogue wick, the per-coin fit of `coin_fit.py` (the chosen variant per window), the base setting = the 600-s hold, 500 $ a position,
maker 1.4 / taker 3.5 bps, latency 4 ms (the stored shards of the levers run; the same 8 533 fills, the same selector). For each fill a SIGNAL is read from the tape at checkpoints after the fill; when the rule fires the position is closed at taker
(the order arrives 4 ms after the checkpoint, the first print at or after is the exit, 3.5 bps); otherwise the fill keeps its base exit (maker at the target, or the 600-s time-out). Same fills: no later fill of a rung freed by an early exit is simulated.

Checkpoints a after the fill (s): 0.1 0.25 0.5 1 2 3 5 10 20 30 60 120 300, and the coin's OWN p50 / p90 time to half back (from the coin's earlier wicks whose 600 s are over, `tc50` / `tc90` of the window, 600 s = none).
Features at a checkpoint (prints with t <= fill + a only; d0 = the rung depth |centre - level|; p_in = the entry price; sd = +1 a buy):
  x  = sd (p_last - p_in) / d0          progress toward the centre
  b  = max over the prints after the fill of sd (p - p_in) / d0 (>= 0)      best progress so far
  e  = max over the prints after the fill of sd (p_in - p) / d0 (>= 0)      NEW EXTREME beyond the fill
  D  = notional in the last w s / notional in the w s before the fill (w = min(a, 1 s))        TAPE SPEED against the burst's (decay when small)
  sh = share of the taker notional AGAINST the position (a buy: taker sells) in the last w s;  sc = the same since the fill
  R  = notional printed within 1 tick of p_in since the fill / the same in the 1 s before the fill      REPEATED VOLUME at the fill price
Rules (24, every one is a fixed setting; the first checkpoint where the condition holds and the fill is still open cuts; all written before the run):
  clock (control, no signal): cut at 1 / 3 / 10 / 30 / 60 s, at the coin's own p50, at the coin's own p90 time (7)
  price only (control, the price stop at a checkpoint): a >= 0.25 s and e >= 0.25 / 0.5 / 1.0 (3)
  tape not decaying: a >= 1 s, x < 0.1 and D >= 0.5 / 1 / 2 (3)
  flow against: a >= 1 s, x < 0.1 and sh >= 0.7 / 0.85 (2)
  repeated volume: a >= 1 s, x < 0.1 and R >= 1 / 3 (2)
  new extreme with the tape: a >= 0.25 s, (e >= 0.25 and D >= 1), (e >= 0.25 and sc >= 0.7), (e >= 0.5 and D >= 0.5) (3)
  tape died without a return: a >= 10 s, x < 0.1 and D <= 0.1 (1)
  gated by the coin's own profile: (tape not decaying D >= 1), (flow against sh >= 0.7), (new extreme e >= 0.25 and D >= 1), each only from the coin's own p50 time on (3)
Per-coin walk-forward (the fit in the moment, the coin's own earlier fills only): at a fill, among {hold, the rules of a family} choose the one with the highest sum of $ over the coin's earlier fills whose BASE exit is at or before the fill's time,
  at least NMIN = 20 such fills, ties and a gain below MARGIN go to hold; settings (NMIN 20, margin 0 $) and (NMIN 20, margin 100 $). Families: all 24 rules; clock rules only (control); signal rules only (17 = 24 - 7 clock).
Controls: (1) random cut with the same number of cuts at every checkpoint among the open fills (200 draws) for every fixed signal rule; (2) the walk-forward on the signals permuted among the fills of the coin (100 draws).
Vessels (item 1 of levers): a fill is a win if > 0 $, a small minus if -5 .. 0 $, a tail if < -5 $ (at 500 $). No average is a result: sums, counts, coins / episodes up / down against the base.
"""
import multiprocessing as mp
import os
import sys
import time

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
from coin_fit import AI, DAY_MS, MK, POS, TK, POST

LAT = 4.0                                       # ms, the order arrives this long after the decision
CK = (0.1, 0.25, 0.5, 1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 30.0, 60.0, 120.0, 300.0)
NF = len(CK)
NC = NF + 2                                     # + the coin's own p50 / p90 time to half back
OWN50, OWN90 = NF, NF + 1
FEATS = ("x", "b", "e", "D", "sh", "sc", "R", "v_post", "v_pre")
FI = {k: i for i, k in enumerate(FEATS)}
TAIL_USD = -5.0
NMIN = 20
MARGINS = (0.0, 100.0)
N_RAND = 200
N_PERM = 100
SEED = 20261217
TAIL_MS = 30_000                                # the tape kept after the last checkpoint (the exit print of a cut there)


# ---------------------------------------------------------------------------------------------- the features of one fill
def fill_features(t, p, nv, tb, te, t_out, sd, p_in, d0, tick, fee_in, a_s):
    """The signals of one fill at the checkpoints a_s (s; NaN = none) and the exit of a cut there.
    t (ms), p (price), nv (notional), tb (taker buy) = the prints around the fill (from >= 1 s before it to the end of the longest checkpoint); te = the fill time, t_out = the base exit time.
    -> F (nc, 9) features, t_ex (nc) the exit time of a cut, net (nc) bps of a cut (fees in), opn (nc) the cut happens before the base exit."""
    nc = len(a_s)
    F = np.full((nc, len(FEATS)), np.nan)
    t_ex = np.full(nc, np.nan)
    net = np.full(nc, np.nan)
    opn = np.zeros(nc, bool)
    n = len(t)
    if n == 0 or not (d0 > 0):
        return F, t_ex, net, opn
    cn = np.concatenate([[0.0], np.cumsum(nv)])
    ag = (~tb) if sd > 0 else tb
    cag = np.concatenate([[0.0], np.cumsum(nv * ag)])
    near = np.abs(p - p_in) <= tick * 1.001
    clv = np.concatenate([[0.0], np.cumsum(nv * near)])
    i_f = int(np.searchsorted(t, te, side="right"))              # the first print strictly after the fill instant
    adv = sd * (p_in - p) / d0
    cadv = np.maximum.accumulate(adv[i_f:]) if i_f < n else np.zeros(0)
    cprog = np.maximum.accumulate(-adv[i_f:]) if i_f < n else np.zeros(0)
    for m in range(nc):
        a = a_s[m]
        if not (a == a):
            continue
        tt = te + a * 1000.0
        if tt >= t_out:
            continue
        jx = int(np.searchsorted(t, tt + LAT, side="left"))
        if jx >= n or t[jx] >= t_out:
            continue
        opn[m] = True
        t_ex[m] = t[jx]
        net[m] = sd * (p[jx] - p_in) / p_in * 1e4 - fee_in - TK
        k = int(np.searchsorted(t, tt, side="right"))             # prints with t <= tt are the indexes < k
        w = min(a * 1000.0, 1000.0)
        k_w = int(np.searchsorted(t, tt - w, side="right"))
        k_pre = int(np.searchsorted(t, te - w, side="right"))
        pre = cn[i_f] - cn[k_pre]                                  # (te - w, te]
        rec = cn[k] - cn[k_w]                                      # (tt - w, tt]
        F[m, FI["D"]] = rec / pre if pre > 0 else np.nan
        F[m, FI["v_post"]] = rec / (w / 1000.0)
        F[m, FI["v_pre"]] = pre / (w / 1000.0)
        F[m, FI["sh"]] = (cag[k] - cag[k_w]) / rec if rec > 0 else np.nan
        tot = cn[k] - cn[i_f]
        F[m, FI["sc"]] = (cag[k] - cag[i_f]) / tot if tot > 0 else np.nan
        k_1 = int(np.searchsorted(t, te - 1000.0, side="right"))
        lv_pre = clv[i_f] - clv[k_1]
        F[m, FI["R"]] = (clv[k] - clv[i_f]) / lv_pre if lv_pre > 0 else np.nan
        last = k - 1
        F[m, FI["x"]] = sd * (p[last] - p_in) / d0 if last >= 0 else 0.0
        F[m, FI["e"]] = max(cadv[k - 1 - i_f], 0.0) if k - 1 >= i_f and len(cadv) else 0.0
        F[m, FI["b"]] = max(cprog[k - 1 - i_f], 0.0) if k - 1 >= i_f and len(cprog) else 0.0
    return F, t_ex, net, opn


def checkpoints(tc50, tc90):
    """(NC,) seconds: the 13 fixed ones and the coin's own p50 / p90 (NaN when the coin has none: 600 s or more)."""
    a = np.full(NC, np.nan)
    a[:NF] = CK
    for j, tc in ((OWN50, tc50), (OWN90, tc90)):
        if tc == tc and tc < 600_000.0:
            a[j] = tc / 1000.0
    return a


# ---------------------------------------------------------------------------------------------- the tape of one coin
def slice4(tape, a, b):
    """The prints of [a, b) ms: (t, price, notional, taker_buy); empty arrays when a day is missing."""
    ts, ps, qs, bs = [], [], [], []
    for d in range(int(a // DAY_MS), int((b - 1) // DAY_MS) + 1):
        r = tape.day(d)
        if r is None:
            return np.zeros(0, np.int64), np.zeros(0), np.zeros(0), np.zeros(0, bool)
        t, pe8, nv, tb = r[0], r[1], r[2], r[3]
        i, j = np.searchsorted(t, [a, b], side="left")
        ts.append(t[i:j])
        ps.append(pe8[i:j])
        qs.append(nv[i:j])
        bs.append(tb[i:j])
    if not ts:
        return np.zeros(0, np.int64), np.zeros(0), np.zeros(0), np.zeros(0, bool)
    return np.concatenate(ts), np.concatenate(ps).astype(np.float64) / 1e8, np.concatenate(qs), np.concatenate(bs).astype(bool)


def coin_features(job):
    """One coin: the fills (a DataFrame sorted by t_in) -> the arrays of fill_features for every fill."""
    sym, fl = job
    tape = cf.CoinTape(sym)
    n = len(fl)
    F = np.full((n, NC, len(FEATS)), np.nan)
    TX = np.full((n, NC), np.nan)
    NT = np.full((n, NC), np.nan)
    OP = np.zeros((n, NC), bool)
    A = np.zeros((n, NC))
    ok = np.zeros(n, bool)
    for i, r in enumerate(fl.itertuples(index=False)):
        a_s = checkpoints(r.tc50, r.tc90)
        A[i] = a_s
        te, tout = float(r.t_in), float(r.t_out)
        t, p, nv, tb = slice4(tape, te - 1500.0, min(tout + 1.0, te + float(np.nanmax(a_s)) * 1000.0 + TAIL_MS))
        if len(t) == 0:
            continue
        ok[i] = True
        f, tx, nt, op = fill_features(t, p, nv, tb, te, tout, float(r.sd), float(r.p_in), float(r.d0), float(r.tick), float(r.fee_in), a_s)
        F[i], TX[i], NT[i], OP[i] = f, tx, nt, op
    return sym, F, TX, NT, OP, A, ok


# ---------------------------------------------------------------------------------------------- the base fills (from the stored levers shards)
def stage_fills(attrs, events, watch, shard_dir, out):
    import levers as lv
    import levers_agg as la
    M, asyms, df, rank, widx = lv.build_ctx(attrs, events, watch)
    W, T, I = la.load(shard_dir)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    W["sym"] = W["coin"].map(sym_of)
    ri_h = lv.RUNS.index(("H", -1, 0))
    S0 = np.zeros((len(W), 4))
    Th = T[T["run"] == ri_h]
    np.add.at(S0, (Th["w"].to_numpy(), Th["vid"].to_numpy()), Th["net"].to_numpy() * POS / 1e4)
    vf, _ = la.decide(W, S0, la.pools(W))
    si = lv.MAIN_SEL
    ri = lv.RUNS.index(("T", si, 0))
    Tr = la.run_fills(T, ri, vf, W)
    armed = set(I[I["sel"] == si]["w"])
    dec = {w for w in armed if vf.get(w, np.nan) == vf.get(w, np.nan)}
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    Wms = lv.SELECTORS[si]["w"] * 60_000
    fl = la.add_episode(Tr[Tr["w"].isin(dec)], sym_of, EV, Wms).reset_index(drop=True)
    for c in ("tc50", "tc90", "tick"):
        fl[c] = fl["w"].map(W[c])
    fl["fee_in"] = np.where(fl["vid"] < 2, MK, TK)
    fl["d0"] = (fl["centre"] - fl["level"]).abs()
    # the class of the burst the fill sits in (ex post, from the coin's own attrs): A / B / C, "-" = no burst window
    A = pd.DataFrame(M, columns=list(AI))
    cls = np.full(len(fl), "-", dtype=object)
    for c, g in fl.groupby("coin"):
        b = A[A["coin"] == c].sort_values("t_first")
        if not len(b):
            continue
        tf, tl, cl = b["t_first"].to_numpy(), b["t_last"].to_numpy(), b["cls"].to_numpy()
        k = np.searchsorted(tf, g["t_in"].to_numpy() + 1000.0, side="right") - 1
        for ix, kk, ti in zip(g.index, k, g["t_in"]):
            if kk >= 0 and ti <= tl[kk] + POST:
                cls[ix] = {0: "A", 1: "B", 2: "C"}.get(int(cl[kk]), "-") if cl[kk] == cl[kk] else "-"
    fl["cls"] = cls
    # the start of the episode (GMT+4) for the case tables
    st = {}
    for s, tk in EV.items():
        a, _ = la.chains(tk, Wms)
        st[s] = a
    fl["ep_start"] = [la.hms4(st[ep.split("|")[0]][int(ep.split("|")[1])]) if ep else "" for ep in fl["ep"]]
    fl["usd"] = fl["net"] * POS / 1e4
    os.makedirs(out, exist_ok=True)
    fl.to_pickle(f"{out}/fills.pkl")
    print(f"base fills {len(fl)} usd {fl['usd'].sum():.2f} coins {fl['coin'].nunique()} episodes {fl['ep'].nunique()}; classes {fl['cls'].value_counts().to_dict()}; tc50 known {int(fl['tc50'].notna().sum())}", flush=True)


def stage_feat(out, nproc):
    fl = pd.read_pickle(f"{out}/fills.pkl")
    fl = fl.sort_values(["sym", "t_in"]).reset_index(drop=True)
    jobs = [(s, g) for s, g in fl.groupby("sym")]
    jobs.sort(key=lambda j: -len(j[1]))
    t0 = time.time()
    res = {}
    with mp.Pool(nproc) as pool:
        for k, r in enumerate(pool.imap_unordered(coin_features, jobs)):
            res[r[0]] = r
            if k % 10 == 0:
                print(f"features {k + 1} / {len(jobs)} coins, {time.time() - t0:.0f} s", flush=True)
    n = len(fl)
    F = np.full((n, NC, len(FEATS)), np.nan)
    TX = np.full((n, NC), np.nan)
    NT = np.full((n, NC), np.nan)
    OP = np.zeros((n, NC), bool)
    A = np.zeros((n, NC))
    OK = np.zeros(n, bool)
    pos = 0
    for s, g in fl.groupby("sym", sort=True):
        ix = g.index.to_numpy()
        _, f, tx, nt, op, a, ok = res[s]
        F[ix], TX[ix], NT[ix], OP[ix], A[ix], OK[ix] = f, tx, nt, op, a, ok
    fl["tape_ok"] = OK
    fl.to_pickle(f"{out}/fills-sorted.pkl")
    np.savez_compressed(f"{out}/feat.npz", F=F, TX=TX, NT=NT, OP=OP, A=A, OK=OK)
    print(f"features done: fills {n}, tape ok {int(OK.sum())}, open cut options {int(OP.sum())}, wall {time.time() - t0:.0f} s", flush=True)


# ---------------------------------------------------------------------------------------------- the rules
def _fx(F, a, name):
    return F[:, :, FI[name]]


def rule_family():
    """[(name, group, fn)]: fn(F, A, tc50) -> bool (n, NC) condition before the 'open' test. Fixed checkpoints only (columns < NF) except the clock rules on the own columns."""
    R = []

    def fixed_cols(A):
        m = np.zeros(A.shape, bool)
        m[:, :NF] = True
        return m

    def clock(col):
        def fn(F, A, tc50):
            c = np.zeros(A.shape, bool)
            c[:, col] = True
            return c
        return fn

    for nm, col in (("clock 1 s", CK.index(1.0)), ("clock 3 s", CK.index(3.0)), ("clock 10 s", CK.index(10.0)), ("clock 30 s", CK.index(30.0)), ("clock 60 s", CK.index(60.0)), ("clock own p50", OWN50), ("clock own p90", OWN90)):
        R.append((nm, "clock", clock(col)))

    def price(E):
        return lambda F, A, tc50: fixed_cols(A) & (A >= 0.25) & (_fx(F, A, "e") >= E)

    for E in (0.25, 0.5, 1.0):
        R.append((f"price only: new extreme >= {E} rung depths", "price", price(E)))

    def tape(th):
        return lambda F, A, tc50: fixed_cols(A) & (A >= 1.0) & (_fx(F, A, "x") < 0.1) & (_fx(F, A, "D") >= th)

    for th in (0.5, 1.0, 2.0):
        R.append((f"tape not decaying: no progress and D >= {th}", "tape", tape(th)))

    def flow(s):
        return lambda F, A, tc50: fixed_cols(A) & (A >= 1.0) & (_fx(F, A, "x") < 0.1) & (_fx(F, A, "sh") >= s)

    for s in (0.7, 0.85):
        R.append((f"flow against: no progress and share >= {s}", "flow", flow(s)))

    def rep(r):
        return lambda F, A, tc50: fixed_cols(A) & (A >= 1.0) & (_fx(F, A, "x") < 0.1) & (_fx(F, A, "R") >= r)

    for r in (1.0, 3.0):
        R.append((f"repeated volume: no progress and R >= {r}", "repeat", rep(r)))
    R.append(("new extreme >= 0.25 and tape D >= 1", "extreme+tape", lambda F, A, tc50: fixed_cols(A) & (A >= 0.25) & (_fx(F, A, "e") >= 0.25) & (_fx(F, A, "D") >= 1.0)))
    R.append(("new extreme >= 0.25 and flow share since the fill >= 0.7", "extreme+tape", lambda F, A, tc50: fixed_cols(A) & (A >= 0.25) & (_fx(F, A, "e") >= 0.25) & (_fx(F, A, "sc") >= 0.7)))
    R.append(("new extreme >= 0.5 and tape D >= 0.5", "extreme+tape", lambda F, A, tc50: fixed_cols(A) & (A >= 0.25) & (_fx(F, A, "e") >= 0.5) & (_fx(F, A, "D") >= 0.5)))
    R.append(("tape died, no progress (D <= 0.1, from 10 s)", "died", lambda F, A, tc50: fixed_cols(A) & (A >= 10.0) & (_fx(F, A, "x") < 0.1) & (_fx(F, A, "D") <= 0.1)))

    def gated(base):
        def fn(F, A, tc50):
            return base(F, A, tc50) & (A * 1000.0 >= tc50[:, None])
        return fn

    R.append(("own-profile gate: tape D >= 1 from the coin's p50", "gated", gated(tape(1.0))))
    R.append(("own-profile gate: flow share >= 0.7 from the coin's p50", "gated", gated(flow(0.7))))
    R.append(("own-profile gate: new extreme >= 0.25 and D >= 1 from the coin's p50", "gated", gated(lambda F, A, tc50: fixed_cols(A) & (A >= 0.25) & (_fx(F, A, "e") >= 0.25) & (_fx(F, A, "D") >= 1.0))))
    return R


def cut_of(cond, OP):
    """First checkpoint where the condition holds and the cut is open: (any (n,), m (n,))."""
    c = cond & OP
    return c.any(axis=1), c.argmax(axis=1)


def rule_net(cond, OP, NT, base_bps):
    """bps of every fill under a rule (the cut exit when it fires, else the base) and the cut index (-1 = none)."""
    anyc, m = cut_of(cond, OP)
    rows = np.arange(len(m))
    net = np.where(anyc, NT[rows, m], base_bps)
    return net, np.where(anyc, m, -1)


# ---------------------------------------------------------------------------------------------- the walk-forward
def walk_forward(coin, t_in, t_out, NR, nmin=NMIN, margin=0.0):
    """NR (n, K1) the $ of every fill under every option (column 0 = hold). For each fill the option with the highest sum of $ over the coin's earlier fills (base exit <= the fill's time); fewer than nmin of them, or a gain over hold
    below margin -> hold. -> (chosen (n,), usd (n,), nearlier (n,))."""
    n, K1 = NR.shape
    chosen = np.zeros(n, int)
    nearl = np.zeros(n, int)
    for c in np.unique(coin):
        ix = np.nonzero(coin == c)[0]
        order = ix[np.argsort(t_out[ix], kind="stable")]
        cs = np.vstack([np.zeros(K1), np.cumsum(NR[order], axis=0)])
        to = t_out[order]
        for i in ix:
            k = int(np.searchsorted(to, t_in[i], side="right"))
            nearl[i] = k
            if k < nmin:
                continue
            sc = cs[k]
            j = int(np.argmax(sc))
            if j != 0 and sc[j] - sc[0] >= margin and sc[j] > sc[0]:
                chosen[i] = j
    usd = NR[np.arange(n), chosen]
    return chosen, usd, nearl


# ---------------------------------------------------------------------------------------------- the readings
def vessel(u):
    return np.where(u > 0, "win", np.where(u >= TAIL_USD, "small minus", "tail"))


def tails_wins(base_usd, new_usd, cut):
    """Which tails a rule cuts and which wins it loses (the same fill): counts and $."""
    vb = vessel(base_usd)
    vn = vessel(new_usd)
    d = new_usd - base_usd
    r = {}
    for v in ("tail", "win", "small minus"):
        m = vb == v
        r[f"base {v} n"] = int(m.sum())
        r[f"base {v} $"] = float(base_usd[m].sum())
        mc = m & cut
        r[f"{v} cut n"] = int(mc.sum())
        r[f"{v} cut $ change"] = float(d[mc].sum())
    mt = (vb == "tail") & cut
    r["tails cut, now not a tail n"] = int((mt & (vn != "tail")).sum())
    r["tails cut, now not a tail $ change"] = float(d[mt & (vn != "tail")].sum())
    r["tails cut, smaller n"] = int((mt & (vn == "tail") & (d > 0)).sum())
    r["tails cut, worse n"] = int((mt & (d < 0)).sum())
    mw = (vb == "win") & cut
    r["wins cut, now <= 0 n"] = int((mw & (vn != "win")).sum())
    r["wins cut, now <= 0 $ change"] = float(d[mw & (vn != "win")].sum())
    r["wins cut, still a win (cut short) n"] = int((mw & (vn == "win")).sum())
    r["wins cut, still a win $ change"] = float(d[mw & (vn == "win")].sum())
    return r


def up_down(keys, base_usd, new_usd):
    df = pd.DataFrame({"k": keys, "b": base_usd, "n": new_usd})
    g = df.groupby("k")[["b", "n"]].sum()
    d = g["n"] - g["b"]
    return int((d > 1e-9).sum()), int((d < -1e-9).sum()), int((d.abs() <= 1e-9).sum()), g


def random_cut(OP, NT, base_bps, counts, rng, reps):
    """The money of cutting the same number of fills as the rule at every checkpoint, chosen at random among the open uncut fills, in $ (reps draws)."""
    n = OP.shape[0]
    out = np.zeros(reps)
    for r in range(reps):
        cur = base_bps.copy()
        done = np.zeros(n, bool)
        for m in range(OP.shape[1]):
            c = int(counts[m])
            if c == 0:
                continue
            pool = np.nonzero(OP[:, m] & ~done)[0]
            if not len(pool):
                continue
            pick = rng.choice(pool, size=min(c, len(pool)), replace=False)
            cur[pick] = NT[pick, m]
            done[pick] = True
        out[r] = cur.sum() * POS / 1e4
    return out


def stage_agg(out):
    fl = pd.read_pickle(f"{out}/fills-sorted.pkl")
    z = np.load(f"{out}/feat.npz")
    F, NT, OP, A, OK = z["F"], z["NT"], z["OP"], z["A"], z["OK"]
    n = len(fl)
    base_bps = fl["net"].to_numpy()
    base_usd = base_bps * POS / 1e4
    coin = fl["coin"].to_numpy().astype(int)
    t_in, t_out = fl["t_in"].to_numpy(), fl["t_out"].to_numpy()
    tc50 = fl["tc50"].to_numpy()
    tc50 = np.where(np.isfinite(tc50), tc50, 600_000.0)
    sym = fl["sym"].to_numpy()
    ep = fl["ep"].to_numpy()
    fam = rule_family()
    rng = np.random.default_rng(SEED)
    conds = [fn(F, A, tc50) & OK[:, None] for _, _, fn in fam]
    nets, cuts = [], []
    for c in conds:
        nb, m = rule_net(c, OP, NT, base_bps)
        nets.append(nb * POS / 1e4)
        cuts.append(m)
    NR = np.column_stack([base_usd] + nets)                      # column 0 = hold
    CUT = np.column_stack([np.full(n, -1)] + cuts)               # the checkpoint of the cut of every option (-1 = none)
    names = ["hold"] + [nm for nm, _, _ in fam]
    groups = ["hold"] + [g for _, g, _ in fam]
    print(f"fills {n}, with a tape {int(OK.sum())}, base $ {base_usd.sum():.2f}; rules {len(fam)}", flush=True)
    # ---- fixed rules, all fills
    rows, tw_rows = [], []
    for k, (nm, gr, _) in enumerate(fam, start=1):
        u = NR[:, k]
        cut = cuts[k - 1] >= 0
        cu, cd, cf_, _ = up_down(coin, base_usd, u)
        eu, ed, ef, _ = up_down(ep, base_usd, u)
        row = dict(rule=nm, group=gr, fills_cut=int(cut.sum()), usd=float(u.sum()), change_vs_base=float(u.sum() - base_usd.sum()), coins_up=cu, coins_down=cd, coins_flat=cf_, episodes_up=eu, episodes_down=ed, episodes_flat=ef)
        if gr != "clock":
            counts = np.bincount(cuts[k - 1][cut], minlength=NC)
            rc = random_cut(OP, NT, base_bps, counts, rng, N_RAND)
            row.update(random_p5=float(np.percentile(rc, 5)), random_p50=float(np.percentile(rc, 50)), random_p95=float(np.percentile(rc, 95)), above_random_p95=bool(u.sum() > np.percentile(rc, 95)))
        rows.append(row)
        tw = dict(rule=nm)
        tw.update(tails_wins(base_usd, u, cut))
        tw_rows.append(tw)
    RULES = pd.DataFrame(rows)
    TW = pd.DataFrame(tw_rows)
    RULES.to_csv(f"{out}/rules.csv", index=False)
    TW.to_csv(f"{out}/tails-and-wins-per-rule.csv", index=False)
    print(RULES[["rule", "fills_cut", "usd", "change_vs_base", "coins_up", "coins_down", "episodes_up", "episodes_down"]].to_string(), flush=True)
    # ---- walk-forward
    fams = {"all 24 rules": list(range(len(names))), "clock rules only (control)": [0] + [i + 1 for i, (_, g, _) in enumerate(fam) if g == "clock"],
            "signal rules only": [0] + [i + 1 for i, (_, g, _) in enumerate(fam) if g != "clock"]}
    wf_rows = []
    keep = {}
    for fn_, cols in fams.items():
        for mg in MARGINS:
            ch, u, ne = walk_forward(coin, t_in, t_out, NR[:, cols], NMIN, mg)
            cutf = CUT[np.arange(n), np.array(cols)[ch]] >= 0
            cu, cd, cf_, _ = up_down(coin, base_usd, u)
            eu, ed, ef, _ = up_down(ep, base_usd, u)
            # permutation null: the condition matrices permuted among the fills of the coin
            nulls = []
            if fn_ != "clock rules only (control)":
                for r in range(N_PERM):
                    NRp = NR.copy()
                    perm = np.arange(n)
                    for c in np.unique(coin):
                        ix = np.nonzero(coin == c)[0]
                        perm[ix] = rng.permutation(ix)
                    for k in cols[1:]:
                        if groups[k] == "clock":
                            continue
                        nb, _ = rule_net(conds[k - 1][perm], OP, NT, base_bps)
                        NRp[:, k] = nb * POS / 1e4
                    nulls.append(walk_forward(coin, t_in, t_out, NRp[:, cols], NMIN, mg)[1].sum())
            row = dict(family=fn_, margin_usd=mg, usd=float(u.sum()), change_vs_base=float(u.sum() - base_usd.sum()), fills_cut=int(cutf.sum()), fills_with_a_choice=int((ch > 0).sum()), coins_up=cu, coins_down=cd, coins_flat=cf_,
                       episodes_up=eu, episodes_down=ed, episodes_flat=ef, fills_with_no_history=int((ne < NMIN).sum()))
            if nulls:
                row.update(null_p5=float(np.percentile(nulls, 5)), null_p50=float(np.percentile(nulls, 50)), null_p95=float(np.percentile(nulls, 95)), above_null_p95=bool(u.sum() > np.percentile(nulls, 95)))
            wf_rows.append(row)
            keep[(fn_, mg)] = (ch, u, cols, cutf)
            print(row, flush=True)
    WF = pd.DataFrame(wf_rows)
    WF.to_csv(f"{out}/walkforward.csv", index=False)
    # ---- the cases of the walk-forward over all rules, margin 0: per coin, per episode, per fill
    ch, u, cols, cutf = keep[("all 24 rules", 0.0)]
    fl = fl.copy()
    fl["base_usd"] = base_usd
    fl["wf_usd"] = u
    fl["wf_rule"] = [names[cols[c]] for c in ch]
    fl["wf_cut"] = cutf
    fl["wf_vessel_base"] = vessel(base_usd)
    fl["wf_vessel"] = vessel(u)
    pc = fl.groupby("sym").agg(fills=("usd", "size"), base_usd=("base_usd", "sum"), wf_usd=("wf_usd", "sum"), cut=("wf_cut", "sum"),
                               base_tails=("wf_vessel_base", lambda s: int((s == "tail").sum())), wf_tails=("wf_vessel", lambda s: int((s == "tail").sum())),
                               base_wins=("wf_vessel_base", lambda s: int((s == "win").sum())), wf_wins=("wf_vessel", lambda s: int((s == "win").sum())))
    pc["change"] = pc["wf_usd"] - pc["base_usd"]
    pc.sort_values("change").to_csv(f"{out}/per-coin-walkforward.csv")
    pe = fl.groupby(["sym", "ep", "ep_start"]).agg(fills=("usd", "size"), base_usd=("base_usd", "sum"), wf_usd=("wf_usd", "sum"), cut=("wf_cut", "sum"),
                                                    base_tails=("wf_vessel_base", lambda s: int((s == "tail").sum())), wf_tails=("wf_vessel", lambda s: int((s == "tail").sum())),
                                                    base_wins=("wf_vessel_base", lambda s: int((s == "win").sum())), wf_wins=("wf_vessel", lambda s: int((s == "win").sum()))).reset_index()
    pe["change"] = pe["wf_usd"] - pe["base_usd"]
    pe.sort_values("change").to_csv(f"{out}/per-episode-walkforward.csv", index=False)
    cols_out = ["sym", "ep", "ep_start", "cls", "sd", "rung", "vid", "t_in", "t_out", "how", "p_in", "p_out", "base_usd", "wf_usd", "wf_rule", "wf_cut", "wf_vessel_base", "wf_vessel"]
    fl[cols_out].to_csv(f"{out}/fills-walkforward.csv.gz", index=False)
    # vessel table of the walk-forward and the burst class (ex post)
    vt = pd.crosstab(fl["wf_vessel_base"], fl["wf_vessel"])
    vt.to_csv(f"{out}/walkforward-vessel-transition.csv")
    ct = fl.groupby(["cls", "wf_vessel_base"]).agg(n=("usd", "size"), base_usd=("base_usd", "sum"), wf_usd=("wf_usd", "sum"), cut=("wf_cut", "sum")).reset_index()
    ct.to_csv(f"{out}/walkforward-by-burst-class.csv", index=False)
    tw = dict(rule="walk-forward, all 24 rules, margin 0")
    tw.update(tails_wins(base_usd, u, cutf))
    pd.DataFrame([tw]).to_csv(f"{out}/tails-and-wins-walkforward.csv", index=False)
    # which rules the walk-forward chose, per coin count
    rc = fl[fl["wf_rule"] != "hold"].groupby("wf_rule").agg(fills=("usd", "size"), coins=("sym", "nunique"), base_usd=("base_usd", "sum"), wf_usd=("wf_usd", "sum")).reset_index().sort_values("fills", ascending=False)
    rc.to_csv(f"{out}/walkforward-rules-chosen.csv", index=False)
    # base vessels by the burst class, the clock-time table for the reading
    bt = fl.groupby(["cls", "wf_vessel_base"]).agg(n=("usd", "size"), usd=("base_usd", "sum")).reset_index()
    bt.to_csv(f"{out}/base-vessels-by-burst-class.csv", index=False)
    print("per coin up/down", int((pc["change"] > 1e-9).sum()), int((pc["change"] < -1e-9).sum()), "per episode up/down", int((pe["change"] > 1e-9).sum()), int((pe["change"] < -1e-9).sum()), flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "fills":
        stage_fills(*sys.argv[2:7])
    elif cmd == "feat":
        stage_feat(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 4)
    elif cmd == "agg":
        stage_agg(sys.argv[2])
    else:
        raise SystemExit(f"unknown command {cmd}")
