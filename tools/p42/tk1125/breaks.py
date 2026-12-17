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
    # the distance (s) of the fill to the nearest catalogue wick extreme of the coin (the turbo-critic's split: within 2 s = at the wick; 272 fills, +3 533 $ expected)
    txs = {s_: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s_, g in df.groupby("sym")}
    dws = np.full(len(fl), np.nan)
    for s_, g in fl.groupby("sym"):
        a = txs.get(s_)
        if a is None or not len(a):
            continue
        ti = g["t_in"].to_numpy()
        k = np.searchsorted(a, ti)
        dws[g.index] = np.minimum(np.abs(ti - a[np.clip(k - 1, 0, len(a) - 1)]), np.abs(a[np.clip(k, 0, len(a) - 1)] - ti)) / 1000.0
    fl["d_wick_s"] = dws
    # the start of the episode (GMT+4) for the case tables
    st, en_ = {}, {}
    for s, tk in EV.items():
        a, b_ = la.chains(tk, Wms)
        st[s], en_[s] = a, b_
    fl["ep_start"] = [la.hms4(st[ep.split("|")[0]][int(ep.split("|")[1])]) if ep else "" for ep in fl["ep"]]
    fl["ep_end"] = [float(en_[ep.split("|")[0]][int(ep.split("|")[1])]) if ep else np.nan for ep in fl["ep"]]       # the last wick known + 24 h = the end of the armed episode
    fl["usd"] = fl["net"] * POS / 1e4
    os.makedirs(out, exist_ok=True)
    fl.to_pickle(f"{out}/fills.pkl")
    bk_ = bucket_of(fl["d_wick_s"].to_numpy())
    print("wick distance: " + "; ".join(f"{BN[b]} {int((bk_ == b).sum())} fills {fl['usd'].to_numpy()[bk_ == b].sum():.0f} $" for b in range(4)), flush=True)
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


# ---------------------------------------------------------------------------------------------- when a fill is known (the walk-forward may use a fill only after its close)
def option_close_times(t_out, cut_m, TX, t_nt, p_cut, p_tex, p_part):
    """When the $ of every option of every fill is known (ms), the columns of NR: 0 hold = the base exit; a tape rule = the exit print of its cut (cut_m the checkpoint, -1 = none; TX the exit time per checkpoint), else the base exit;
    no time-out = its own exit (t_nt, up to days after the base exit); a breakeven / trailing stop = its cut print (p_cut, p_tex), else the base exit; a partial take = the base exit (the other half closes there, p_part).
    -> (n, 1 + len(cut_m) + 1 + len(p_part))."""
    n = len(t_out)
    rows = np.arange(n)
    t_out = np.asarray(t_out, float)
    cols = [t_out]
    for m in cut_m:
        cols.append(np.where(m >= 0, TX[rows, np.maximum(m, 0)], t_out))
    cols.append(np.asarray(t_nt, float))
    for j, part in enumerate(p_part):
        cols.append(t_out if part else np.where(p_cut[:, j], p_tex[:, j], t_out))
    return np.column_stack(cols)


def known_at(TC, cols):
    """The instant a fill may enter the fit of a family: when every option of the family has closed it (the largest close time over the family's columns). The hold column is the base exit, every other option closes at or before it
    except the no time-out one, so a family without no time-out is known at the base exit, and one with it at the no time-out close (up to 5.6 days later)."""
    return TC[:, cols].max(axis=1)


# ---------------------------------------------------------------------------------------------- the walk-forward
def walk_forward(coin, t_in, t_known, NR, nmin=NMIN, margin=0.0):
    """NR (n, K1) the $ of every fill under every option (column 0 = hold). For each fill the option with the highest sum of $ over the coin's earlier fills (known at or before the fill's time: t_known = the close of the last option of the family,
    `known_at`, NOT the base exit); fewer than nmin of them, or a gain over hold below margin -> hold. -> (chosen (n,), usd (n,), nearlier (n,))."""
    n, K1 = NR.shape
    chosen = np.zeros(n, int)
    nearl = np.zeros(n, int)
    for c in np.unique(coin):
        ix = np.nonzero(coin == c)[0]
        order = ix[np.argsort(t_known[ix], kind="stable")]
        cs = np.vstack([np.zeros(K1), np.cumsum(NR[order], axis=0)])
        to = t_known[order]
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
BN = ("within 2 s of a wick extreme", "2-60 s from one", "1-10 min from one", "farther than 10 min")


def bucket_of(d):
    """0 = within 2 s of a catalogue wick extreme of the coin, 1 = 2-60 s, 2 = 1-10 min, 3 = farther (or the coin has no wick)."""
    d = np.asarray(d, dtype=float)
    return np.where(d <= 2.0, 0, np.where(d <= 60.0, 1, np.where(d <= 600.0, 2, 3)))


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
    F, NT, OP, A, OK, TX = z["F"], z["NT"], z["OP"], z["A"], z["OK"], z["TX"]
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
    # ---- the direct rules: no time-out (hold stage) and the profit-protecting exits (protect stage); the same fills, the variant frozen
    HD = pd.read_pickle(f"{out}/hold.pkl")
    PZ = np.load(f"{out}/protect.npz")
    direct = [(NOLIMIT, "nolimit", HD["usd_nt"].to_numpy(), (HD["kind"] != "unchanged").to_numpy())]
    for j, nm in enumerate(prot_names()):
        direct.append((nm, "protect", np.where(PZ["CUT"][:, j], PZ["NET"][:, j], base_bps) * POS / 1e4, PZ["CUT"][:, j]))
    for nm, gr, u_, c_ in direct:
        NR = np.column_stack([NR, u_])
        CUT = np.column_stack([CUT, np.where(c_, 0, -1)])
        names.append(nm)
        groups.append(gr)
    # ---- when the $ of every option of a fill is known (its own close): the walk-forward uses a fill only after the close of every option of the family (the verifier's look-ahead: no time-out closes up to 5.6 days after the base exit)
    TC = option_close_times(t_out, [m_ for m_ in cuts], TX, HD["t_exit_nt"].to_numpy(), PZ["CUT"], PZ["TEX"], [r_[0] == "part" for r_ in PROT])
    assert TC.shape == NR.shape
    d_nt = (TC[:, 1 + len(fam)] - t_out) / 86_400_000.0
    print(f"close time: no time-out later than the base exit for {int((d_nt > 0).sum())} fills, longest delay {d_nt.max():.2f} days; any other option later than the base exit {int((np.delete(TC, 1 + len(fam), axis=1) > t_out[:, None]).sum())}", flush=True)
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
    for nm, gr, u, cut in direct:
        cu, cd, cf_, _ = up_down(coin, base_usd, u)
        eu, ed, ef, _ = up_down(ep, base_usd, u)
        rows.append(dict(rule=nm, group=gr, fills_cut=int(cut.sum()), usd=float(u.sum()), change_vs_base=float(u.sum() - base_usd.sum()), coins_up=cu, coins_down=cd, coins_flat=cf_, episodes_up=eu, episodes_down=ed, episodes_flat=ef))
        tw = dict(rule=nm)
        tw.update(tails_wins(base_usd, u, cut))
        tw_rows.append(tw)
    RULES = pd.DataFrame(rows)
    TW = pd.DataFrame(tw_rows)
    RULES.to_csv(f"{out}/rules.csv", index=False)
    TW.to_csv(f"{out}/tails-and-wins-per-rule.csv", index=False)
    print(RULES[["rule", "fills_cut", "usd", "change_vs_base", "coins_up", "coins_down", "episodes_up", "episodes_down"]].to_string(), flush=True)
    # ---- walk-forward
    ix_clock = [i for i, g in enumerate(groups) if g == "clock"]
    ix_sig = [i for i, g in enumerate(groups) if g not in ("hold", "clock", "nolimit", "protect")]
    ix_prot = [i for i, g in enumerate(groups) if g == "protect"]
    ix_nl = [i for i, g in enumerate(groups) if g == "nolimit"]
    fams = {"all 24 rules": [0] + ix_clock + ix_sig, "clock rules only (control)": [0] + ix_clock, "signal rules only": [0] + ix_sig,
            "hold 600 s vs no time-out": [0] + ix_nl, "profit-protecting exits only (13)": [0] + ix_prot, "everything (24 + no time-out + 13)": list(range(len(names)))}
    NULL_FAMS = ("all 24 rules", "signal rules only")
    wf_rows = []
    keep = {}
    for fn_, cols in fams.items():
        for mg in MARGINS:
            tk_ = known_at(TC, cols)
            ch, u, ne = walk_forward(coin, t_in, tk_, NR[:, cols], NMIN, mg)
            cutf = CUT[np.arange(n), np.array(cols)[ch]] >= 0
            cu, cd, cf_, _ = up_down(coin, base_usd, u)
            eu, ed, ef, _ = up_down(ep, base_usd, u)
            # permutation null: the condition matrices permuted among the fills of the coin
            nulls = []
            if fn_ in NULL_FAMS:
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
                    nulls.append(walk_forward(coin, t_in, tk_, NRp[:, cols], NMIN, mg)[1].sum())
            row = dict(family=fn_, margin_usd=mg, usd=float(u.sum()), change_vs_base=float(u.sum() - base_usd.sum()), fills_cut=int(cutf.sum()), fills_with_a_choice=int((ch > 0).sum()), coins_up=cu, coins_down=cd, coins_flat=cf_,
                       episodes_up=eu, episodes_down=ed, episodes_flat=ef, fills_with_no_history=int((ne < NMIN).sum()), fills_known_after_base_exit=int((tk_ > t_out).sum()))
            if nulls:
                row.update(null_p5=float(np.percentile(nulls, 5)), null_p50=float(np.percentile(nulls, 50)), null_p95=float(np.percentile(nulls, 95)), above_null_p95=bool(u.sum() > np.percentile(nulls, 95)))
            wf_rows.append(row)
            keep[(fn_, mg)] = (ch, u, cols, cutf)
            print(row, flush=True)
    WF = pd.DataFrame(wf_rows)
    WF.to_csv(f"{out}/walkforward.csv", index=False)
    # ---- the same readings split by the distance of the fill to a catalogue wick extreme (the turbo-critic's split: the wick part is the owner's object)
    BKT = bucket_of(fl["d_wick_s"].to_numpy())
    brow = []

    def add_bucket_rows(label, group, u_, cut_, cutm_):
        for b in range(4):
            m = BKT == b
            if not m.any():
                continue
            cu_, cd_, _, _ = up_down(coin[m], base_usd[m], u_[m])
            eu_, ed_, _, _ = up_down(ep[m], base_usd[m], u_[m])
            tw_ = tails_wins(base_usd[m], u_[m], cut_[m])
            r = dict(rule=label, bucket=BN[b], fills=int(m.sum()), base_usd=float(base_usd[m].sum()), usd=float(u_[m].sum()), change=float(u_[m].sum() - base_usd[m].sum()), fills_cut=int(cut_[m].sum()), coins_up=cu_, coins_down=cd_,
                     episodes_up=eu_, episodes_down=ed_, base_tails=tw_["base tail n"], base_tails_usd=tw_["base tail $"], tails_cut_not_tail=tw_["tails cut, now not a tail n"], tails_cut_not_tail_usd=tw_["tails cut, now not a tail $ change"],
                     base_wins=tw_["base win n"], base_wins_usd=tw_["base win $"], wins_cut_to_le0=tw_["wins cut, now <= 0 n"], wins_cut_to_le0_usd=tw_["wins cut, now <= 0 $ change"],
                     wins_cut_short=tw_["wins cut, still a win (cut short) n"], wins_cut_short_usd=tw_["wins cut, still a win $ change"])
            if group not in ("clock", "wf") and cutm_ is not None and cut_[m].any():
                counts = np.bincount(cutm_[m][cut_[m]], minlength=NC)
                rc = random_cut(OP[m], NT[m], base_bps[m], counts, rng, N_RAND)
                r.update(random_p5=float(np.percentile(rc, 5)), random_p50=float(np.percentile(rc, 50)), random_p95=float(np.percentile(rc, 95)))
                r["above_random_p95"] = bool(u_[m].sum() > r["random_p95"])
            brow.append(r)

    for k, (nm, gr, _) in enumerate(fam, start=1):
        add_bucket_rows(nm, gr, NR[:, k], cuts[k - 1] >= 0, cuts[k - 1])
    for nm, gr, u_, c_ in direct:
        add_bucket_rows(nm, gr, u_, c_, None)
    for fn_ in fams:
        ch_, u_, cols_, cutf_ = keep[(fn_, 0.0)]
        add_bucket_rows(f"walk-forward, {fn_}, margin 0", "wf", u_, cutf_, None)
    BUCK = pd.DataFrame(brow)
    BUCK.to_csv(f"{out}/by-wick-distance.csv", index=False)
    base_b = pd.DataFrame([dict(bucket=BN[b], fills=int((BKT == b).sum()), usd=float(base_usd[BKT == b].sum()), wins=int((vessel(base_usd[BKT == b]) == "win").sum()), wins_usd=float(base_usd[(BKT == b) & (base_usd > 0)].sum()),
                                small_minus=int((vessel(base_usd[BKT == b]) == "small minus").sum()), tails=int((vessel(base_usd[BKT == b]) == "tail").sum()), tails_usd=float(base_usd[(BKT == b) & (base_usd < TAIL_USD)].sum()),
                                coins=int(len(np.unique(coin[BKT == b]))), episodes=int(len(np.unique(ep[BKT == b])))) for b in range(4)])
    base_b.to_csv(f"{out}/base-by-wick-distance.csv", index=False)
    print(base_b.round(0).to_string(), flush=True)
    # ---- the named episodes of the levers card (their base $ must equal the card's numbers)
    named = [("BRUSDT", 21, 963.73), ("SIRENUSDT", 10, 757.14), ("TRADOORUSDT", 6, 577.30), ("POWERUSDT", 6, -577.59), ("ESPORTSUSDT", 9, -490.83), ("UAIUSDT", 32, -388.60)]
    ep_usd = {nm: pd.Series(NR[:, k], index=fl.index).groupby(fl["ep"]).sum() for k, nm in enumerate(names)}
    show = ["clock 10 s", "clock 60 s", "price only: new extreme >= 0.5 rung depths", "tape not decaying: no progress and D >= 1.0", "flow against: no progress and share >= 0.85", "tape died, no progress (D <= 0.1, from 10 s)", NOLIMIT,
            "breakeven stop after +30 bps open profit", "trailing stop: armed at +20 bps, 50 % of the best profit given back", "partial take: half at 50 % of the way to the target, the rest as the base"]
    ch0, u0, cols0, cutf0 = keep[("all 24 rules", 0.0)]
    wf_ep = pd.Series(u0, index=fl.index).groupby(fl["ep"]).sum()
    nrows = []
    for sym_, k_, card in named:
        e_ = f"{sym_}|{k_}"
        if e_ not in ep_usd["hold"].index:
            nrows.append(dict(episode=e_, card_usd=card, note="no fill"))
            continue
        r = dict(episode=e_, start=fl.loc[fl["ep"] == e_, "ep_start"].iloc[0], card_usd=card, base_usd=float(ep_usd["hold"][e_]), fills=int((fl["ep"] == e_).sum()))
        for nm in show:
            r[nm] = float(ep_usd[nm][e_])
        r["walk-forward all 24"] = float(wf_ep[e_])
        nrows.append(r)
    pd.DataFrame(nrows).to_csv(f"{out}/named-episodes.csv", index=False)
    print(pd.DataFrame(nrows).round(1).to_string(), flush=True)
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
    # ---- every fixed rule per coin and per episode next to the base (wide tables), and the cases of two more walk-forward families
    wide = pd.DataFrame(NR, columns=names, index=fl.index)
    wide.groupby(fl["sym"]).sum().to_csv(f"{out}/per-coin-all-rules.csv")
    ew = wide.groupby(fl["ep"]).sum()
    ew.insert(0, "start", fl.groupby("ep")["ep_start"].first())
    ew.to_csv(f"{out}/per-episode-all-rules.csv")
    for tag, fn_ in (("protect", "profit-protecting exits only (13)"), ("nolimit", "hold 600 s vs no time-out"), ("everything", "everything (24 + no time-out + 13)")):
        ch_, u_, cols_, cutf_ = keep[(fn_, 0.0)]
        fx = fl[["sym", "ep", "ep_start"]].copy()
        fx["base_usd"], fx["wf_usd"], fx["wf_cut"], fx["wf_rule"] = base_usd, u_, cutf_, [names[cols_[c]] for c in ch_]
        fx["vessel_base"], fx["vessel_wf"] = vessel(base_usd), vessel(u_)
        g1 = fx.groupby("sym").agg(fills=("base_usd", "size"), base_usd=("base_usd", "sum"), wf_usd=("wf_usd", "sum"), cut=("wf_cut", "sum"), base_tails=("vessel_base", lambda x: int((x == "tail").sum())), wf_tails=("vessel_wf", lambda x: int((x == "tail").sum())),
                                    base_wins=("vessel_base", lambda x: int((x == "win").sum())), wf_wins=("vessel_wf", lambda x: int((x == "win").sum())))
        g1["change"] = g1["wf_usd"] - g1["base_usd"]
        g1.sort_values("change").to_csv(f"{out}/per-coin-walkforward-{tag}.csv")
        g2 = fx.groupby(["sym", "ep", "ep_start"]).agg(fills=("base_usd", "size"), base_usd=("base_usd", "sum"), wf_usd=("wf_usd", "sum"), cut=("wf_cut", "sum"), base_tails=("vessel_base", lambda x: int((x == "tail").sum())),
                                                       wf_tails=("vessel_wf", lambda x: int((x == "tail").sum())), base_wins=("vessel_base", lambda x: int((x == "win").sum())), wf_wins=("vessel_wf", lambda x: int((x == "win").sum()))).reset_index()
        g2["change"] = g2["wf_usd"] - g2["base_usd"]
        g2.sort_values("change").to_csv(f"{out}/per-episode-walkforward-{tag}.csv", index=False)
        tw_ = dict(rule=f"walk-forward, {fn_}, margin 0")
        tw_.update(tails_wins(base_usd, u_, cutf_))
        pd.DataFrame([tw_]).to_csv(f"{out}/tails-and-wins-walkforward-{tag}.csv", index=False)
    # ---- the open profit (MFE) of every fill before its base exit and what it closed at (owner: «уходят в плюс и потом обратно в минус»)
    mfe = PZ["MFE"]
    fee_in = fl["fee_in"].to_numpy()
    after = mfe - fee_in - TK
    minus = base_usd < 0
    mrows, bmrows = [], []
    for basis, v in (("after fees (closed as a taker at the best print)", after), ("before fees (the price only)", mfe)):
        for T in (10, 30, 50):
            reach = v >= T
            m = reach & minus
            mrows.append(dict(basis=basis, threshold_bps=T, fills_reached=int(reach.sum()), reached_and_closed_in_minus=int(m.sum()), usd_lost=float(base_usd[m].sum()), of_them_tails=int((m & (base_usd < TAIL_USD)).sum()), tails_usd=float(base_usd[m & (base_usd < TAIL_USD)].sum()),
                              of_them_small_minus=int((m & (base_usd >= TAIL_USD)).sum()), of_them_time_out=int((m & (fl["how"].to_numpy() == 2)).sum()), coins=int(len(np.unique(coin[m]))), episodes=int(len(np.unique(ep[m]))),
                              base_fills_in_minus=int(minus.sum()), base_minus_usd=float(base_usd[minus].sum())))
            for b in range(4):
                mb = m & (BKT == b)
                bmrows.append(dict(basis=basis, threshold_bps=T, bucket=BN[b], fills=int((BKT == b).sum()), fills_reached=int((reach & (BKT == b)).sum()), reached_and_closed_in_minus=int(mb.sum()), usd_lost=float(base_usd[mb].sum())))
    pd.DataFrame(mrows).to_csv(f"{out}/mfe-summary.csv", index=False)
    pd.DataFrame(bmrows).to_csv(f"{out}/mfe-by-wick-distance.csv", index=False)
    print(pd.DataFrame(mrows)[["basis", "threshold_bps", "fills_reached", "reached_and_closed_in_minus", "usd_lost", "of_them_tails", "tails_usd"]].to_string(), flush=True)
    mf = fl[["sym", "ep", "ep_start", "t_in", "sd", "vid", "how", "d_wick_s"]].copy()
    mf["mfe_before_fees_bps"], mf["mfe_after_fees_bps"], mf["mfe_time_s"] = mfe, after, PZ["MFT"] / 1000.0
    mf["base_usd"], mf["base_close"] = base_usd, np.where(base_usd > 0, "plus", "minus")
    mf.to_csv(f"{out}/mfe-per-fill.csv.gz", index=False)
    for tag, key in (("coin", "sym"), ("episode", "ep")):
        d = pd.DataFrame({key: fl[key], "fills": 1, "base_usd": base_usd})
        for T in (10, 30, 50):
            d[f"reached_{T}_bps_closed_minus_n"] = ((after >= T) & minus).astype(int)
            d[f"reached_{T}_bps_closed_minus_usd"] = np.where((after >= T) & minus, base_usd, 0.0)
        agg = d.groupby(key).sum()
        if tag == "episode":
            agg.insert(0, "start", fl.groupby("ep")["ep_start"].first())
        agg.sort_values("reached_10_bps_closed_minus_usd").to_csv(f"{out}/mfe-per-{tag}.csv")
    # ---- the hold: the longest hold and the deepest open loss per fill, the base against no time-out
    h_b, h_n = (t_out - t_in) / 1000.0, (HD["t_exit_nt"].to_numpy() - t_in) / 1000.0
    m_b, m_n = HD["mae_base"].to_numpy() * POS, HD["mae_nt"].to_numpy() * POS
    hrows = []
    for lab, h, mm, u_, tex in (("600-s hold (the base)", h_b, m_b, base_usd, t_out), (NOLIMIT, h_n, m_n, HD["usd_nt"].to_numpy(), HD["t_exit_nt"].to_numpy())):
        kinds = HD["kind"].to_numpy() if lab == NOLIMIT else np.full(n, "base")
        hrows.append(dict(row=lab, fills=n, usd=float(u_.sum()), hold_p50_s=float(np.percentile(h, 50)), hold_p90_s=float(np.percentile(h, 90)), hold_p99_s=float(np.percentile(h, 99)), hold_max_s=float(h.max()), hold_max_days=float(h.max() / 86400.0),
                          fills_held_over_1h=int((h > 3600).sum()), fills_held_over_1d=int((h > 86400).sum()), fills_held_over_7d=int((h > 7 * 86400).sum()), open_loss_p50_usd=float(np.percentile(mm, 50)), open_loss_p90_usd=float(np.percentile(mm, 90)),
                          open_loss_p99_usd=float(np.percentile(mm, 99)), open_loss_max_usd=float(mm.max()), fills_open_loss_ge_25_usd=int((mm >= 25).sum()), fills_open_loss_ge_50_usd=int((mm >= 50).sum()), fills_open_loss_ge_100_usd=int((mm >= 100).sum()),
                          fills_open_loss_ge_200_usd=int((mm >= 200).sum()), marked_at_episode_end=int((kinds == "episode end").sum()), marked_at_episode_end_usd=float(u_[kinds == "episode end"].sum()), marked_at_tape_end=int((kinds == "tape end").sum()),
                          marked_at_tape_end_usd=float(u_[kinds == "tape end"].sum()), peak_positions_open_at_once=peak_open(t_in, tex), peak_open_one_coin=max(peak_open(t_in[coin == c], tex[coin == c]) for c in np.unique(coin))))
    pd.DataFrame(hrows).to_csv(f"{out}/hold-summary.csv", index=False)
    hp = fl[["sym", "ep", "ep_start", "t_in", "sd", "vid", "how"]].copy()
    hp["hold_s_base"], hp["hold_s_no_timeout"], hp["open_loss_usd_base"], hp["open_loss_usd_no_timeout"] = h_b, h_n, m_b, m_n
    hp["usd_base"], hp["usd_no_timeout"], hp["no_timeout_exit"] = base_usd, HD["usd_nt"].to_numpy(), HD["kind"].to_numpy()
    hp.to_csv(f"{out}/hold-per-fill.csv.gz", index=False)
    top = pd.concat([hp.sort_values("hold_s_no_timeout", ascending=False).head(15).assign(list="longest hold"), hp.sort_values("open_loss_usd_no_timeout", ascending=False).head(15).assign(list="deepest open loss")])
    top.to_csv(f"{out}/hold-top-fills.csv", index=False)
    print(pd.DataFrame(hrows).round(0).T.to_string(), flush=True)
    print("per coin up/down", int((pc["change"] > 1e-9).sum()), int((pc["change"] < -1e-9).sum()), "per episode up/down", int((pe["change"] > 1e-9).sum()), int((pe["change"] < -1e-9).sum()), flush=True)


def stage_spot(out, n=25):
    """An independent check of the stored features and cut exits: n random (fill, checkpoint) pairs recomputed by plain loops over a freshly read tape."""
    fl = pd.read_pickle(f"{out}/fills-sorted.pkl")
    z = np.load(f"{out}/feat.npz")
    F, NT, OP, A = z["F"], z["NT"], z["OP"], z["A"]
    rng = np.random.default_rng(7)
    pairs = np.argwhere(OP)
    pick = pairs[rng.choice(len(pairs), n, replace=False)]
    tapes = {}
    bad = 0
    for i, m in pick:
        r = fl.iloc[i]
        tape = tapes.setdefault(r["sym"], cf.CoinTape(r["sym"]))
        te, a = float(r["t_in"]), float(A[i, m])
        tt = te + a * 1000.0
        t, p, nv, tb = slice4(tape, te - 1500.0, tt + 31_000.0)
        sd, p_in, d0 = float(r["sd"]), float(r["p_in"]), float(r["d0"])
        jx = next(k for k in range(len(t)) if t[k] >= tt + LAT)
        net_c = sd * (p[jx] - p_in) / p_in * 1e4 - float(r["fee_in"]) - TK
        last = max(k for k in range(len(t)) if t[k] <= tt)
        x = sd * (p[last] - p_in) / d0
        e = max([0.0] + [sd * (p_in - p[k]) / d0 for k in range(len(t)) if te < t[k] <= tt])
        w = min(a * 1000.0, 1000.0)
        pre = sum(nv[k] for k in range(len(t)) if te - w < t[k] <= te)
        rec = sum(nv[k] for k in range(len(t)) if tt - w < t[k] <= tt)
        D = rec / pre if pre > 0 else float("nan")
        ok = abs(net_c - NT[i, m]) < 1e-6 and abs(x - F[i, m, FI["x"]]) < 1e-9 and abs(e - F[i, m, FI["e"]]) < 1e-9 and (abs(D - F[i, m, FI["D"]]) < 1e-9 or (D != D and F[i, m, FI["D"]] != F[i, m, FI["D"]]))
        bad += 0 if ok else 1
        if not ok:
            print("MISMATCH", r["sym"], i, m, net_c, NT[i, m], x, F[i, m, FI["x"]], e, F[i, m, FI["e"]], D, F[i, m, FI["D"]], flush=True)
    print(f"spot-check: {n} (fill, checkpoint) pairs recomputed by plain loops, mismatches {bad}", flush=True)


def auc_of(v, y):
    """P(feature of a tail > feature of a win) with ties at half (the Mann-Whitney U / (n1 n0)); NaN when a class is empty."""
    m = np.isfinite(v)
    v, y = v[m], y[m]
    n1, n0 = int(y.sum()), int((~y).sum())
    if n1 == 0 or n0 == 0:
        return np.nan, n1, n0
    r = pd.Series(v).rank().to_numpy()
    return float((r[y].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)), n1, n0


def stage_auc(out):
    """At every checkpoint, among the fills still open there (so the wins are the slow wins): how well each feature separates the tails (base $ < -5) from the wins (> 0). AUC 0.5 = none; the break hypothesis says > 0.5 for e, D, sh, sc, R and < 0.5 for x, b."""
    fl = pd.read_pickle(f"{out}/fills-sorted.pkl")
    z = np.load(f"{out}/feat.npz")
    F, OP, A = z["F"], z["OP"], z["A"]
    u = fl["net"].to_numpy() * POS / 1e4
    BKT = bucket_of(fl["d_wick_s"].to_numpy())
    rows = []
    for sub, msk in (("all fills", np.ones(len(fl), bool)), ("at a wick (within 60 s)", BKT <= 1), ("far from a wick (> 10 min)", BKT == 3)):
        for m in (CK.index(1.0), CK.index(3.0), CK.index(10.0), CK.index(30.0), CK.index(60.0), CK.index(120.0)):
            o = OP[:, m] & msk & ((u > 0) | (u < TAIL_USD))
            for f in ("x", "b", "e", "D", "sh", "sc", "R"):
                a, n1, n0 = auc_of(F[o, m, FI[f]], u[o] < TAIL_USD)
                rows.append(dict(subset=sub, checkpoint_s=CK[m], feature=f, tails=n1, slow_wins=n0, auc_tail_above_win=a))
    pd.DataFrame(rows).to_csv(f"{out}/auc.csv", index=False)
    print(f"auc table {len(rows)} rows", flush=True)


def md_table(df, fmt=None):
    """A DataFrame as a markdown table; floats with 0 decimals unless fmt gives a format per column."""
    fmt = fmt or {}
    cols = list(df.columns)
    out = ["| " + " | ".join(str(c) for c in cols) + " |", "|" + "---|" * len(cols)]
    for _, r in df.iterrows():
        cells = []
        for c in cols:
            v = r[c]
            if isinstance(v, (float, np.floating)):
                cells.append("" if v != v else (fmt[c].format(v) if c in fmt else f"{v:,.0f}".replace(",", " ")))
            elif isinstance(v, (int, np.integer)) and not isinstance(v, bool):
                cells.append(f"{int(v):,}".replace(",", " "))
            else:
                cells.append(str(v))
        out.append("| " + " | ".join(cells) + " |")
    return "\n".join(out)


def stage_report(out):
    """breaks-report.md: every table of the card section, generated from the CSVs of the agg stage."""
    R = pd.read_csv(f"{out}/rules.csv")
    TW = pd.read_csv(f"{out}/tails-and-wins-per-rule.csv")
    WF = pd.read_csv(f"{out}/walkforward.csv")
    BU = pd.read_csv(f"{out}/by-wick-distance.csv")
    BB = pd.read_csv(f"{out}/base-by-wick-distance.csv")
    NE = pd.read_csv(f"{out}/named-episodes.csv")
    PC = pd.read_csv(f"{out}/per-coin-walkforward.csv")
    PE = pd.read_csv(f"{out}/per-episode-walkforward.csv")
    AU = pd.read_csv(f"{out}/auc.csv")
    L = ["# Break signal at the return: the tables (generated by `breaks.py report`; seen data 12.12.2025 - 13.11.2026, descriptive, nothing registered)", ""]
    L += ["## Base: the 8 533 fills of the levers base (top 20, armed 24 h, the 600-s hold, the variant frozen as chosen), by the distance of the fill to a catalogue wick extreme", "", md_table(BB), ""]
    t = R.merge(TW[["rule", "tails cut, now not a tail n", "tails cut, now not a tail $ change", "wins cut, now <= 0 n", "wins cut, now <= 0 $ change", "wins cut, still a win (cut short) n", "wins cut, still a win $ change"]], on="rule")
    t = t.rename(columns={"tails cut, now not a tail n": "tails cut n", "tails cut, now not a tail $ change": "tails cut $", "wins cut, now <= 0 n": "wins lost n", "wins cut, now <= 0 $ change": "wins lost $", "wins cut, still a win (cut short) n": "wins cut short n", "wins cut, still a win $ change": "wins cut short $"})
    t["random cut p5 .. p95 $"] = [("" if r != r else f"{r:,.0f} .. {q:,.0f}".replace(",", " ")) for r, q in zip(t["random_p5"], t["random_p95"])]
    t["vs base $"] = t["change_vs_base"]
    t["coins up / down"] = [f"{a} / {b}" for a, b in zip(t["coins_up"], t["coins_down"])]
    t["episodes up / down"] = [f"{a} / {b}" for a, b in zip(t["episodes_up"], t["episodes_down"])]
    L += ["## Fixed rules on the same fills (all 8 533): $ at 500 $, the base is +16 766 $", "", md_table(t[["rule", "fills_cut", "usd", "vs base $", "random cut p5 .. p95 $", "coins up / down", "episodes up / down", "tails cut n", "tails cut $", "wins lost n", "wins lost $", "wins cut short n", "wins cut short $"]]), ""]
    pv = BU[~BU["rule"].str.startswith("walk-forward")].pivot(index="rule", columns="bucket", values="change").reindex(R["rule"])[list(BN)].reset_index()
    L += ["## The change against the base by the distance of the fill to a wick extreme ($, same fills)", "", md_table(pv), ""]
    for b in BN:
        x = BU[(BU["bucket"] == b) & ~BU["rule"].str.startswith("walk-forward")][["rule", "fills_cut", "base_usd", "usd", "change", "coins_up", "coins_down", "episodes_up", "episodes_down", "tails_cut_not_tail", "tails_cut_not_tail_usd", "wins_cut_to_le0", "wins_cut_to_le0_usd", "random_p5", "random_p95"]]
        L += [f"### {b}", "", md_table(x), ""]
    L += ["## Walk-forward per coin (the coin's own earlier fills choose the rule)", "", md_table(WF), ""]
    wb = BU[BU["rule"].str.startswith("walk-forward")][["rule", "bucket", "fills", "base_usd", "usd", "change", "fills_cut", "coins_up", "coins_down", "episodes_up", "episodes_down", "tails_cut_not_tail", "tails_cut_not_tail_usd", "wins_cut_to_le0", "wins_cut_to_le0_usd"]]
    L += ["### Walk-forward by the distance of the fill to a wick extreme", "", md_table(wb), ""]
    L += ["## The named episodes of the levers card (base $ must equal the card's)", "", md_table(NE, {c: "{:,.2f}" for c in NE.columns if c not in ("episode", "start", "note")}), ""]
    L += ["## Walk-forward (all 24 rules, margin 0): per coin, the 10 coins it helps most and the 10 it hurts most", "", md_table(PC.sort_values("change", ascending=False).head(10).reset_index()), "", md_table(PC.sort_values("change").head(10).reset_index()), ""]
    L += ["## Walk-forward: per episode, the 10 it helps most and the 10 it hurts most", "", md_table(PE.sort_values("change", ascending=False).head(10)), "", md_table(PE.sort_values("change").head(10)), ""]
    au = AU.pivot_table(index=["subset", "feature"], columns="checkpoint_s", values="auc_tail_above_win").round(2).reset_index()
    nn = AU[(AU["feature"] == "x")][["subset", "checkpoint_s", "tails", "slow_wins"]]
    L += ["## AUC: P(feature of a tail fill > feature of a slow win) among the fills still open at the checkpoint (0.5 = no separation)", "", md_table(au, {c: "{:.2f}" for c in au.columns if c not in ("subset", "feature")}), "", md_table(nn), ""]
    # ---- the open profit (MFE) and the hold: the tables of items 1 and 2 of the card section (the CSVs of the agg stage)
    MS = pd.read_csv(f"{out}/mfe-summary.csv")
    MW = pd.read_csv(f"{out}/mfe-by-wick-distance.csv")
    MC = pd.read_csv(f"{out}/mfe-per-coin.csv")
    ME = pd.read_csv(f"{out}/mfe-per-episode.csv")
    HS = pd.read_csv(f"{out}/hold-summary.csv")
    HT = pd.read_csv(f"{out}/hold-top-fills.csv")
    L += ["## The open profit (MFE) of the 8 533 base fills before their base exit: how many reached +10 / +30 / +50 bps and closed in minus (owner: «уходят в плюс и потом обратно в минус»)", "",
          "after fees = the best print at or after which a taker exit would have netted that many bps; before fees = the price only; `usd_lost` = the base $ of those fills (500 $ a position).", "", md_table(MS), ""]
    L += ["### By the distance of the fill to a wick extreme (the same counts)", "", md_table(MW), ""]
    fm = {c: "{:,.0f}" for c in ("reached_10_bps_closed_minus_usd", "reached_30_bps_closed_minus_usd", "reached_50_bps_closed_minus_usd", "base_usd")}
    L += [f"### Per coin: the 15 coins that lost most on fills that reached +10 bps (after fees) and closed in minus ({int((MC['reached_10_bps_closed_minus_n'] > 0).sum())} of {len(MC)} coins have at least one; all coins in `mfe-per-coin.csv`)", "", md_table(MC.head(15), fm), ""]
    L += [f"### Per episode: the 15 episodes that lost most the same way ({int((ME['reached_10_bps_closed_minus_n'] > 0).sum())} of {len(ME)} episodes have at least one; all in `mfe-per-episode.csv`)", "", md_table(ME.head(15), fm), ""]

    def hs_cell(metric, v):
        if metric == "hold_max_days":
            return f"{v:.2f}"
        if metric.startswith("open_loss") and metric.endswith("usd"):
            return f"{v:,.1f}".replace(",", " ")
        return f"{v:,.0f}".replace(",", " ")

    hs = pd.DataFrame({"metric": [c for c in HS.columns if c != "row"], HS["row"].iloc[0]: [hs_cell(c, HS[c].iloc[0]) for c in HS.columns if c != "row"], HS["row"].iloc[1]: [hs_cell(c, HS[c].iloc[1]) for c in HS.columns if c != "row"]})
    L += ["## The hold: the 600-s base against no time-out (hold in s, open loss = the deepest price move against the position before fees, on a 500 $ position, hold_max_days in days)", "", md_table(hs), ""]
    ht = HT[["list", "sym", "ep_start", "sd", "hold_s_no_timeout", "open_loss_usd_no_timeout", "usd_base", "usd_no_timeout", "no_timeout_exit"]]
    L += ["### The 15 longest holds and the 15 deepest open losses under no time-out (sd +1 a buy, -1 a sell; $ on a 500 $ position)", "", md_table(ht, {"open_loss_usd_no_timeout": "{:,.0f}", "usd_base": "{:,.1f}", "usd_no_timeout": "{:,.1f}", "hold_s_no_timeout": "{:,.0f}", "sd": "{:+.0f}"}), ""]
    open(f"{out}/breaks-report.md", "w", encoding="utf-8").write("\n".join(L) + "\n")
    print(f"report written, {len(L)} blocks", flush=True)


# ---------------------------------------------------------------------------------------------- no time-out: hold to the target or to the end of the armed episode
FS_VID = (1.0, 0.5, 1.0, 0.5)                   # the exit fraction of the variants (levers.FS_BASE)
T_END_MS = float((cf.DAY1 + 1) * DAY_MS - 1)    # the last instant of the seen tape


def tick_round_py(x, sd, tick):
    """levers.tick_round: the target rounded in favour of the passive side."""
    return np.ceil(x / tick - 1e-9) * tick if sd > 0 else np.floor(x / tick + 1e-9) * tick


def scan_items(tape, items):
    """Open positions (those the 600-s time-out closed) followed forward day by day (every day of the tape read once for all of them): each item = dict(start, end, sd, p_in, tgt, half, mae) with start = the base exit time
    (nothing crossed the target up to and including it), end = where the hold stops (ms). The exit is the first print with sd (p - tgt) > half (a maker at the target), else the last print at or before `end` (a taker mark: the episode end),
    or the last print of the tape. Adds kind ('target' / 'episode end' / 'tape end'), t_exit, p_exit, mae (the deepest open loss as a fraction of the entry price, gross of fees, over the whole hold). Missing days are skipped (counted in `gaps`)."""
    if not items:
        return
    d0 = int(min(it["start"] for it in items) // DAY_MS)
    d1 = int(max(min(it["end"], T_END_MS) for it in items) // DAY_MS)
    for it in items:
        it["done"] = False
        it["last"] = None
        it["gaps"] = 0
    for d in range(d0, d1 + 1):
        act = [it for it in items if not it["done"] and it["start"] < (d + 1) * DAY_MS and it["end"] >= d * DAY_MS]
        if not act:
            continue
        r = tape.day(d)
        if r is None:
            for it in act:
                it["gaps"] += 1
            continue
        t, p = r[0], r[1].astype(np.float64) / 1e8
        for it in act:
            a = int(np.searchsorted(t, it["start"], side="right"))
            b = int(np.searchsorted(t, it["end"], side="right"))
            if a >= b:
                continue
            seg = p[a:b]
            hit = it["sd"] * (seg - it["tgt"]) > it["half"]
            if hit.any():
                kh = int(hit.argmax())
                if kh > 0:
                    it["mae"] = max(it["mae"], float((-it["sd"] * (seg[:kh] - it["p_in"]) / it["p_in"]).max()))
                it.update(done=True, kind="target", t_exit=float(t[a + kh]), p_exit=float(it["tgt"]))
            else:
                it["mae"] = max(it["mae"], float((-it["sd"] * (seg - it["p_in"]) / it["p_in"]).max()))
                it["last"] = (float(t[b - 1]), float(seg[-1]))
    for it in items:
        if not it["done"]:
            tl, pl = it["last"] if it["last"] is not None else (it["start"], it["p_base"])
            it.update(kind="episode end" if it["end"] <= T_END_MS else "tape end", t_exit=tl, p_exit=pl)


def coin_hold(job):
    sym, fl = job
    tape = cf.CoinTape(sym)
    n = len(fl)
    res = dict(usd_nt=np.full(n, np.nan), t_exit_nt=np.full(n, np.nan), kind=np.array(["unchanged"] * n, dtype=object), mae_base=np.zeros(n), mae_nt=np.zeros(n), tgt=np.zeros(n), tgt_ok=np.zeros(n, bool), gaps=np.zeros(n, int))
    items = []
    for i, r in enumerate(fl.itertuples(index=False)):
        sd, p_in, te, tout = float(r.sd), float(r.p_in), float(r.t_in), float(r.t_out)
        t, p, _, _ = slice4(tape, te, tout + 1.0)
        m = t > te
        res["mae_base"][i] = max(0.0, float((-sd * (p[m] - p_in) / p_in).max())) if m.any() else 0.0
        tgt = tick_round_py(float(r.level) + FS_VID[int(r.vid)] * (float(r.centre) - float(r.level)), sd, float(r.tick))
        res["tgt"][i] = tgt
        if int(r.how) == 0:
            res["tgt_ok"][i] = abs(float(r.p_out) - tgt) <= 1e-9 * abs(tgt) + 1e-9
        res["mae_nt"][i] = res["mae_base"][i]
        res["usd_nt"][i] = float(r.net) * POS / 1e4
        res["t_exit_nt"][i] = tout
        if int(r.how) in (2, 3):
            items.append(dict(i=i, start=tout, end=max(float(r.ep_end), tout), sd=sd, p_in=p_in, tgt=tgt, half=0.5 * float(r.tick), mae=res["mae_base"][i], p_base=float(r.p_out), fee_in=float(r.fee_in)))
    scan_items(tape, items)
    for it in items:
        i = it["i"]
        fee = MK if it["kind"] == "target" else TK
        res["usd_nt"][i] = (it["sd"] * (it["p_exit"] - it["p_in"]) / it["p_in"] * 1e4 - it["fee_in"] - fee) * POS / 1e4
        res["t_exit_nt"][i] = it["t_exit"]
        res["kind"][i] = it["kind"]
        res["mae_nt"][i] = it["mae"]
        res["gaps"][i] = it["gaps"]
    return sym, res


def stage_hold(out, nproc):
    fl = pd.read_pickle(f"{out}/fills-sorted.pkl")
    jobs = [(s, g) for s, g in fl.groupby("sym")]
    jobs.sort(key=lambda j: -len(j[1]))
    t0 = time.time()
    got = {}
    with mp.Pool(nproc) as pool:
        for k, (s, r) in enumerate(pool.imap_unordered(coin_hold, jobs)):
            got[s] = r
            if k % 10 == 0:
                print(f"hold {k + 1} / {len(jobs)} coins, {time.time() - t0:.0f} s", flush=True)
    H = pd.DataFrame(index=fl.index, columns=["usd_nt", "t_exit_nt", "kind", "mae_base", "mae_nt", "tgt", "tgt_ok", "gaps"])
    for s, g in fl.groupby("sym"):
        r = got[s]
        for c in H.columns:
            H.loc[g.index, c] = r[{"mae_base": "mae_base", "mae_nt": "mae_nt"}.get(c, c)]
    for c in ("usd_nt", "t_exit_nt", "mae_base", "mae_nt", "tgt", "gaps"):
        H[c] = H[c].astype(float)
    H["tgt_ok"] = H["tgt_ok"].astype(bool)
    H.to_pickle(f"{out}/hold.pkl")
    tgt_n = int((fl["how"] == 0).sum())
    print(f"hold done: fills {len(fl)}, targets reconstructed equal to the stored maker exit price {int(H['tgt_ok'][fl['how'] == 0].sum())} of {tgt_n}, kinds {H['kind'].value_counts().to_dict()}, wall {time.time() - t0:.0f} s", flush=True)


def peak_open(t_in, t_exit):
    """The largest number of positions open at once (a close at the same ms as an open frees first)."""
    ev = np.concatenate([np.column_stack([t_in, np.ones(len(t_in))]), np.column_stack([t_exit, -np.ones(len(t_exit))])])
    ev = ev[np.lexsort((ev[:, 1], ev[:, 0]))]
    return int(np.cumsum(ev[:, 1]).max())


# ---------------------------------------------------------------------------------------------- the open profit (MFE) and the profit-protecting exits
# (owner, looking at the fill charts of the 600-s base: «некоторые открывают сделки, уходят в плюс и потом обратно в минус. это хуета какая то»; written before the run)
PROT = [("be", x) for x in (10, 20, 30, 50, 100)] + [("trail", x, y) for x in (20, 50) for y in (0.25, 0.5, 0.75)] + [("part", q) for q in (0.25, 0.5)]
NOLIMIT = "no time-out: hold to the target or to the end of the armed episode (mark to the last print)"


def prot_names():
    out = []
    for r in PROT:
        if r[0] == "be":
            out.append(f"breakeven stop after +{r[1]} bps open profit")
        elif r[0] == "trail":
            out.append(f"trailing stop: armed at +{r[1]} bps, {int(r[2] * 100)} % of the best profit given back")
        else:
            out.append(f"partial take: half at {int(r[1] * 100)} % of the way to the target, the rest as the base")
    return out


def protect_fill(t, p, te, t_out, sd, p_in, tgt, tick, fee_in, net_base_bps):
    """The path of one fill from the fill to its base exit (prints with te < t <= t_out) -> (mfe gross bps, time to it ms, NET (KP,) bps, CUT (KP,), TEX (KP,)).
    g = sd (p - p_in) / p_in in bps = the open profit before fees; M = its running maximum. Breakeven X: once M >= X (before this print) the first print with g <= fee_in + taker (the price at which a taker exit nets zero) is the decision;
    trailing (X, Y): once M >= X the first print with g <= (1 - Y) M; both close as a taker at the first print >= decision + 4 ms, only if that print is before the base exit. Partial q: half at p_in + q (target - p_in) as a maker
    limit resting from the fill (filled by the first print through it by half a tick), the other half keeps the base exit; its net = 0.5 (partial net) + 0.5 (base net)."""
    KP = len(PROT)
    net = np.full(KP, np.nan)
    cut = np.zeros(KP, bool)
    tex = np.full(KP, np.nan)
    m = t > te
    t, p = t[m], p[m]
    n = len(t)
    if n == 0:
        return 0.0, np.nan, net, cut, tex
    g = sd * (p - p_in) / p_in * 1e4
    M = np.maximum.accumulate(g)
    Mp = np.concatenate([[-np.inf], M[:-1]])
    kmax = int(np.argmax(g))
    mfe = max(0.0, float(g[kmax]))
    mfe_t = float(t[kmax] - te) if g[kmax] > 0 else np.nan
    be = fee_in + TK
    for j, r in enumerate(PROT):
        if r[0] in ("be", "trail"):
            c = (Mp >= r[1]) & (g <= (be if r[0] == "be" else (1.0 - r[2]) * Mp))
            if not c.any():
                continue
            k = int(c.argmax())
            jx = int(np.searchsorted(t, t[k] + LAT, side="left"))
            if jx >= n or t[jx] >= t_out:
                continue
            net[j], cut[j], tex[j] = g[jx] - fee_in - TK, True, t[jx]
        else:
            if not (sd * (tgt - p_in) > 0):
                continue
            pl = p_in + r[1] * (tgt - p_in)
            hit = sd * (p - pl) > 0.5 * tick
            if hit.any():
                k = int(hit.argmax())
                half = sd * (pl - p_in) / p_in * 1e4 - fee_in - MK
                net[j], cut[j], tex[j] = 0.5 * half + 0.5 * net_base_bps, True, t[k]
    return mfe, mfe_t, net, cut, tex


def coin_protect(job):
    sym, fl, tg = job
    tape = cf.CoinTape(sym)
    n = len(fl)
    KP = len(PROT)
    MFE, MFT = np.zeros(n), np.full(n, np.nan)
    NET, CUT, TEX = np.full((n, KP), np.nan), np.zeros((n, KP), bool), np.full((n, KP), np.nan)
    for i, r in enumerate(fl.itertuples(index=False)):
        te, tout = float(r.t_in), float(r.t_out)
        t, p, _, _ = slice4(tape, te, tout + 1.0)
        if len(t) == 0:
            continue
        MFE[i], MFT[i], NET[i], CUT[i], TEX[i] = protect_fill(t, p, te, tout, float(r.sd), float(r.p_in), float(tg[i]), float(r.tick), float(r.fee_in), float(r.net))
    return sym, MFE, MFT, NET, CUT, TEX


def stage_protect(out, nproc):
    fl = pd.read_pickle(f"{out}/fills-sorted.pkl")
    H = pd.read_pickle(f"{out}/hold.pkl")                                   # the reconstructed target of every fill
    jobs = [(s, g, H.loc[g.index, "tgt"].to_numpy()) for s, g in fl.groupby("sym")]
    jobs.sort(key=lambda j: -len(j[1]))
    t0 = time.time()
    got = {}
    with mp.Pool(nproc) as pool:
        for k, r in enumerate(pool.imap_unordered(coin_protect, jobs)):
            got[r[0]] = r
    n, KP = len(fl), len(PROT)
    MFE, MFT, NET, CUT, TEX = np.zeros(n), np.full(n, np.nan), np.full((n, KP), np.nan), np.zeros((n, KP), bool), np.full((n, KP), np.nan)
    for s, g in fl.groupby("sym"):
        _, a, b, c, d, e = got[s]
        ix = g.index.to_numpy()
        MFE[ix], MFT[ix], NET[ix], CUT[ix], TEX[ix] = a, b, c, d, e
    np.savez_compressed(f"{out}/protect.npz", MFE=MFE, MFT=MFT, NET=NET, CUT=CUT, TEX=TEX)
    print(f"protect done: fills {n}, rules {KP}, cut per rule {CUT.sum(axis=0).tolist()}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "fills":
        stage_fills(*sys.argv[2:7])
    elif cmd == "feat":
        stage_feat(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 4)
    elif cmd == "agg":
        stage_agg(sys.argv[2])
    elif cmd == "protect":
        stage_protect(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 4)
    elif cmd == "hold":
        stage_hold(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 4)
    elif cmd == "spot":
        stage_spot(sys.argv[2])
    elif cmd == "auc":
        stage_auc(sys.argv[2])
    elif cmd == "report":
        stage_report(sys.argv[2])
    else:
        raise SystemExit(f"unknown command {cmd}")
