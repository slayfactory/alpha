#!/usr/bin/env python3
"""TK-979 amendment 3: the READER of the event-driven pass (`ev.py` records) — rows E1–E4 × triggers T0–T3 (16 cells).

  read_ev.py <ev_out_dir> <dst.md> [bysrc.npz] [tk977-cd.txt]      (csv tables are written beside dst: -cells / -coin / -coinmonth / -episodes)

Binding spec: kb/task/TK-979/prereg-v2.md « Amendment 3 » + « critic review 7 (M1–M7) » (the M section rules where they differ), and
docs/research/reviews/tk979-fable-audit-2026-12-10.md § A (money lines) and § C (C1–C4). Engine / record schema: ev.py.

What this reader fixes (each is one reading of the spec, stated in the md header):
  • bursts of a cell = its row's records (E1 / E2: full trigger X* at the cell latency; E3 / E4: half trigger, 4 ms); T value is a function of the burst only:
    T1 = t1 ≥ 1 (N units), T2 = t2 ≥ 5 (nan = off), T3 = ≥ 2 of the last 3 FINISHED E1 4-ms full-trigger paper trades of the coin · side (all of them, no one-position,
    exit < t0 − 4 ms, exit ≥ t0 − 60 min; fewer than 3 → off) reached +0,5 N before −0,25 N (race cell [3]).
  • episode (C1) = a maximal run of consecutive bursts of one coin · side that are all T-on with gaps ≤ 15 min (a T-off burst breaks it); in-episode trade = a trade of a T-on burst.
  • one position per coin (M6): inside each cell's own stream (row × latency × trigger) — T filter first, then per coin by fill time (entry at / after the previous taken exit);
    the T-off bursts are sequenced the same way in their own stream (the coin's out-of-episode trades). Everything is sequenced inside the read period.
  • net: print = gross − fee in (taker 3,5 for E1 / E2; maker 1,4 for E3 / E4) − fee out (maker 1,4 at the take, taker 3,5 at every market exit); book = print − G1 entry bias
    (taker entries only) − G1 market-exit bias (same latency, event type: tape burst = src 1, pool = src 2); W5 floors 100 moments / 20 coin-days.
  • read period that counts 01.07 – 06.12.2026 GMT+4 (burst time t0); earlier = context. Fresh = not a TK-977 coin-day (UTC day of t0).
  • shift null (M2): per coin · side the T labels are shifted circularly along the BURST SEQUENCE of the period by a random offset that moves every label ≥ 6 h of clock where the
    sequence allows (else the offset with the largest minimum move); statistic = in-episode Σ net $ − n_in × the coin's out-of-episode mean net (coin without out trades: the pooled mean),
    print model, 1 000 draws, the same draw = the same uniform per coin · side in every cell; M1: min-p over the 12 T1–T3 cells (Westfall–Young), adjusted p per cell.
  • review 9: the lost-event shares (short / noentry / kind −1) per event type × latency × row are printed (a selection by later activity; the bound row «closed at the last
    available print» cannot be built from the ev.py records — they carry no last print for those events); T3 uses only trades with exit < t0 − 4 ms (asserted for every query +
    brute-force re-computation); «pool rows E1 / E2: the stop is behind the decision print, not behind a wall» is printed beside the pool base.
  • intervals: day-cluster bootstrap (calendar day GMT+4, all days of the period, 2 000 draws); the book interval also draws the G1 bias (2 000 draws, coin-day bootstrap).
"""
import csv
import datetime as dt
import glob
import json
import os
import sys
import time

import numba
import numpy as np

POS = 2500.0
TAKER, MAKER = 3.5, 1.4
BOOK_N, BOOK_CD = 100, 20
NB = 2000                       # day bootstrap draws
NSHIFT = 1000                   # shift null draws
EP_GAP = 15 * 60_000
SHIFT_MIN = 6 * 3_600_000
TZ = 4 * 3_600_000
DAY = 86_400_000
XFULL, XHALF = 2, 1
RA = (0.25, 0.5, 1.0)
RAC = 4                         # race[3 * 1 + 1]: a = b = 0,5 N
RAC_T3 = 3                      # race[3 * 1 + 0]: +0,5 N before −0,25 N
LATK = {4: 2, 50: 1, 250: 0}    # fills4-bysrc entry index of the latency
T3_WIN = 3_600_000
T3_KEY = 1 << 42
MIN_EP, MIN_COINS = 30, 10      # K8
HALF_W = 5.0                    # M7 half-width of «not above»
TLAB = ("T0 every burst", "T1 разгон (t1 ≥ 1 N)", "T2 толпа (t2 ≥ 5)", "T3 табло (≥ 2 of 3 paid)")
ROWN = {1: "E1", 2: "E2", 3: "E3", 4: "E4"}


def ms_gmt4(y, m, d):
    return int(dt.datetime(y, m, d, tzinfo=dt.timezone.utc).timestamp() * 1000) - TZ


P0 = ms_gmt4(2026, 7, 1)        # 01.07.2026 00:00 GMT+4
P1 = ms_gmt4(2026, 12, 7)       # 07.12.2026 00:00 GMT+4 (exclusive: the period ends with 06.12)
L3 = ms_gmt4(2026, 9, 7)        # the last 3 months: from 07.09.2026
D0 = (P0 + TZ) // DAY
NDAYS = int((P1 - P0) // DAY)


def day_of(t0):
    return (np.asarray(t0, np.int64) + TZ) // DAY - D0


def stamp(ms):
    return dt.datetime.fromtimestamp(ms / 1000 + 4 * 3600, dt.timezone.utc).strftime("%Y-%m-%d %H:%M")


def month_of_ms(ms):
    return dt.datetime.fromtimestamp(ms / 1000 + 4 * 3600, dt.timezone.utc).strftime("%Y-%m")


def fm(x, f="{:+.1f}"):
    return "—" if x is None or (isinstance(x, (float, np.floating)) and not np.isfinite(x)) else f.format(x)


def usd(x):
    if x is None or (isinstance(x, (float, np.floating)) and not np.isfinite(x)):
        return "—"
    return "{:+,.0f}".format(int(round(float(x))))


# ---------------------------------------------------------------- load

NEED = ("src", "xi", "d", "row", "lat", "t0", "natr", "t1", "t2", "t_e", "slip", "filled", "take_fb", "kind", "t_exit", "gross", "mpp_x", "mpp_c", "adv_x",
        "adv_c", "tmpp_x", "burst_x", "race", "dprev")


def load(src_dir):
    acc, syms, lost = {}, [], {}
    for p in sorted(glob.glob(f"{src_dir}/*.npz")):
        z = np.load(p)
        for k, v in json.loads(str(z["lost"])).items():
            lost[k] = lost.get(k, 0) + v
        syms.append(os.path.basename(p)[:-4])
        for k in NEED:
            acc.setdefault(k, []).append(z[k])
        acc.setdefault("coin", []).append(np.full(len(z["src"]), len(syms) - 1, np.int32))
    A = {k: np.concatenate(v) for k, v in acc.items()}
    return A, syms, lost


def load_by(path):
    if not path or not os.path.exists(path):
        return None
    z = np.load(path)
    return {k: z[k] for k in z.files}


def fresh_mask(A, syms, cd_path):
    """Not a TK-977 coin-day (coin, UTC day of the burst)."""
    n = len(A["coin"])
    if not cd_path or not os.path.exists(cd_path):
        return np.ones(n, bool)
    ix = {s: i for i, s in enumerate(syms)}
    keys = []
    for ln in open(cd_path).read().split():
        s, d_ = ln.split("/")
        if s in ix:
            keys.append(ix[s] * 1_000_000 + (dt.date.fromisoformat(d_) - dt.date(1970, 1, 1)).days)
    if not keys:
        return np.ones(n, bool)
    return ~np.isin(A["coin"].astype(np.int64) * 1_000_000 + (A["t0"] // DAY).astype(np.int64), np.array(keys, np.int64))


def bias(BY, lat, src):
    """G1 bias of the entry index of the latency, event type src (0 approach, 1 tape burst, 2 pool) → dict or None. Draws = rows 1…."""
    key = f"e{LATK.get(lat, 2)}_s{src}"
    if BY is None or key not in BY:
        return None
    arr = np.nan_to_num(BY[key])
    nk = BY.get("n_" + key)
    return dict(b_in=float(arr[0, 0]), b_out=float(arr[0, 1]), d_in=arr[1:, 0], d_out=arr[1:, 1], n=[int(x) for x in nk] if nk is not None else [0, 0, 0, 0])


def floor_ok(by, taker):
    if by is None:
        return False
    n = by["n"]
    return (not taker or (n[0] >= BOOK_N and n[1] >= BOOK_CD)) and n[2] >= BOOK_N and n[3] >= BOOK_CD


# ---------------------------------------------------------------- bursts of one cell stream (two rows of the same events)

class Grp:
    """The bursts (records of src / xi / lat) with the two rows that share them, sorted by (coin, side, t0). R[0] / R[1] = the row arrays (kind, t_e, t_exit, …, net, netb)."""

    def __init__(self, A, src, xi, lat, rows, fresh, BY, taker):
        m = (A["src"] == src) & (A["lat"] == lat)
        if xi is not None:
            m &= (A["xi"] == xi)
        i1 = np.flatnonzero(m & (A["row"] == rows[0]))
        i2 = np.flatnonzero(m & (A["row"] == rows[1]))
        self.n, self.lat, self.src, self.xi, self.rows, self.taker = 0, lat, src, xi, rows, taker
        if len(i1) == 0 or len(i1) != len(i2):
            return
        o = np.lexsort((i1, A["t0"][i1], A["d"][i1], A["coin"][i1]))
        i1, i2 = i1[o], i2[o]
        assert (A["t0"][i1] == A["t0"][i2]).all() and (A["coin"][i1] == A["coin"][i2]).all(), "rows of one event are not aligned"
        self.n = len(i1)
        self.coin = A["coin"][i1].astype(np.int64)
        self.d = A["d"][i1].astype(np.int8)
        self.cs = self.coin * 2 + (self.d > 0)
        self.t0 = A["t0"][i1].astype(np.int64)
        self.t1, self.t2, self.natr = A["t1"][i1], A["t2"][i1], A["natr"][i1]
        self.race = A["race"][i1].astype(np.int8)
        self.burst_x = A["burst_x"][i1]
        self.dprev = A["dprev"][i1]
        self.fresh = fresh[i1]
        self.by = bias(BY, lat, 1 if src == 1 else 2)
        self.floor = floor_ok(self.by, taker)
        self.R = []
        for ii in (i1, i2):
            r = {k: A[k][ii] for k in ("kind", "t_e", "t_exit", "gross", "mpp_x", "mpp_c", "adv_x", "adv_c", "tmpp_x", "take_fb", "slip", "filled")}
            r["kind"] = np.nan_to_num(r["kind"], nan=-1).astype(np.int64)
            tr = r["kind"] > 0
            fee_in = TAKER if taker else MAKER
            net = np.where(tr, r["gross"] - fee_in - np.where(r["kind"] == 1, MAKER, TAKER), np.nan)
            r["tr"], r["net"] = tr, net
            r["mkt"] = tr & (r["kind"] >= 2)
            r["netb"] = (net - (self.by["b_in"] if taker else 0.0) - np.where(r["mkt"], self.by["b_out"], 0.0)) if self.by is not None else np.full(len(net), np.nan)
            self.R.append(r)
        self.t3n = np.full(self.n, -1, np.int64)
        self.sel = np.zeros(self.n, bool)

    def labels(self):
        return (np.ones(self.n, bool), np.nan_to_num(self.t1, nan=-9) >= 1.0, np.nan_to_num(self.t2, nan=-9) >= 5.0, self.t3n >= 2)


def t3_hist(G):
    """E1 4-ms full-trigger paper trades of every coin · side (all, no one-position): sorted composite key (cs, exit ms), race-cell flag."""
    r = G.R[0]
    ok = r["tr"] & np.isfinite(r["t_exit"])
    tx = r["t_exit"][ok].astype(np.int64)
    key = G.cs[ok] * T3_KEY + tx
    o = np.argsort(key, kind="stable")
    return dict(key=key[o], tx=tx[o], rc=(G.race[ok][:, RAC_T3] == 1).astype(np.int64)[o])


def t3_query(H, cs, t0, gate=None):
    """Reached-count (0…3) of the last 3 finished trades within 60 min before t0 (exit < t0 − 4 ms), −1 if fewer than 3.
    GATE (review 9, item 2): every trade used must have exit < t0 − 4 ms and exit ≥ t0 − 60 min and the same coin · side — asserted for every query;
    `gate` (dict) accumulates the counts printed in the md."""
    hi = np.searchsorted(H["key"], cs * T3_KEY + (t0 - 4), "left")
    lo = np.searchsorted(H["key"], cs * T3_KEY + (t0 - T3_WIN), "left")
    have = (hi - lo) >= 3
    cr = np.r_[0, np.cumsum(H["rc"])]
    out = np.where(have, cr[hi] - cr[np.maximum(hi - 3, 0)], -1)
    n_used = viol = 0
    if have.any():
        h = np.flatnonzero(have)
        for j in (1, 2, 3):                                  # the three trades used by every query
            tx = H["tx"][hi[h] - j]
            c_ = H["key"][hi[h] - j] // T3_KEY
            viol += int(((tx >= t0[h] - 4) | (tx < t0[h] - T3_WIN) | (c_ != cs[h])).sum())
            n_used += len(h)
    if gate is not None:
        gate["queries"] = gate.get("queries", 0) + len(cs)
        gate["with_history"] = gate.get("with_history", 0) + int(have.sum())
        gate["used"] = gate.get("used", 0) + n_used
        gate["violations"] = gate.get("violations", 0) + viol
    assert viol == 0, "T3 uses a trade that is not finished before t0 − 4 ms (or outside 60 min / another coin · side)"
    return out


def t3_brute(H, cs, t0, n=400, seed=1):
    """Independent re-computation of T3 by a plain scan of the history for a sample of queries → (n checked, mismatches)."""
    rng = np.random.default_rng(seed)
    cs_h = H["key"] // T3_KEY
    qi = rng.choice(len(cs), min(n, len(cs)), replace=False) if len(cs) else np.zeros(0, int)
    got = t3_query(H, cs[qi], t0[qi])
    bad = 0
    for g, c, t in zip(got, cs[qi], t0[qi]):
        m = (cs_h == c) & (H["tx"] < t - 4) & (H["tx"] >= t - T3_WIN)
        w = np.flatnonzero(m)
        want = int(H["rc"][w[-3:]].sum()) if len(w) >= 3 else -1
        bad += int(want != g)
    return len(qi), bad


# ---------------------------------------------------------------- numba kernels

@numba.njit(cache=True)
def seq_kernel(coin, te, tx, taken, skip):
    """One position per coin: arrays sorted by (coin, te); entry at / after the previous taken exit."""
    last_c = -1
    last_x = -1.0
    for j in range(len(coin)):
        if coin[j] != last_c:
            last_c = coin[j]
            last_x = -1.0
        if te[j] >= last_x:
            taken[j] = True
            last_x = tx[j]
        else:
            skip[j] = True


def one_position(coin, te, tx, ix):
    """ix = indices (into the arrays) of the candidate trades → (taken, skipped) index arrays."""
    if len(ix) == 0:
        return ix, ix
    o = np.lexsort((te[ix], coin[ix]))
    ixs = ix[o]
    taken = np.zeros(len(ixs), np.bool_)
    skip = np.zeros(len(ixs), np.bool_)
    seq_kernel(coin[ixs].astype(np.int64), te[ixs].astype(np.float64), tx[ixs].astype(np.float64), taken, skip)
    return ixs[taken], ixs[skip]


@numba.njit(cache=True)
def min_gaps(t):
    n = len(t)
    out = np.zeros(n)
    for o in range(1, n):
        m = 1e30
        for j in range(n):
            d = j + o
            if d >= n:
                d -= n
            g = abs(t[d] - t[j])
            if g < m:
                m = g
        out[o] = m
    return out


@numba.njit(cache=True)
def stat_draws(OFF, st, ln, cs_loc, pos, lab, ordi, coin_loc, te, tx, net, ncoin):
    """The null statistic for every row of OFF (per compact coin · side offset; zeros = the real labels): in-episode Σ − n_in × the coin's out-of-episode mean (pooled mean for a coin
    with no out trade). ordi = trade bursts sorted by (coin, te). → (S[B], n_in[B])."""
    B = OFF.shape[0]
    S = np.zeros(B)
    NIN = np.zeros(B)
    in_n = np.zeros(ncoin)
    in_s = np.zeros(ncoin)
    out_n = np.zeros(ncoin)
    out_s = np.zeros(ncoin)
    last_in = np.zeros(ncoin)
    last_out = np.zeros(ncoin)
    for b in range(B):
        for co in range(ncoin):
            in_n[co] = 0.0
            in_s[co] = 0.0
            out_n[co] = 0.0
            out_s[co] = 0.0
            last_in[co] = -1.0
            last_out[co] = -1.0
        for jj in range(len(ordi)):
            i = ordi[jj]
            c = cs_loc[i]
            lc = ln[c]
            k = st[c] + (((pos[i] - OFF[b, c]) % lc) + lc) % lc
            co = coin_loc[i]
            if lab[k]:
                if te[i] >= last_in[co]:
                    in_n[co] += 1.0
                    in_s[co] += net[i]
                    last_in[co] = tx[i]
            else:
                if te[i] >= last_out[co]:
                    out_n[co] += 1.0
                    out_s[co] += net[i]
                    last_out[co] = tx[i]
        tos = 0.0
        ton = 0.0
        for co in range(ncoin):
            tos += out_s[co]
            ton += out_n[co]
        mu_pool = tos / ton if ton > 0 else 0.0
        s = 0.0
        ni = 0.0
        for co in range(ncoin):
            if in_n[co] > 0:
                mu = out_s[co] / out_n[co] if out_n[co] > 0 else mu_pool
                s += in_s[co] - in_n[co] * mu
                ni += in_n[co]
        S[b] = s
        NIN[b] = ni
    return S, NIN


class Null:
    """Compact stream of one group (selected bursts) + the allowed shift offsets per coin · side."""

    def __init__(self, G, sel):
        ix = np.flatnonzero(sel)
        self.ix, self.G = ix, G
        self.n = len(ix)
        if self.n == 0:
            return
        cs = G.cs[ix]
        self.cs_u, st, ln = np.unique(cs, return_index=True, return_counts=True)
        self.st, self.ln = st.astype(np.int64), ln.astype(np.int64)
        nc = len(self.cs_u)
        self.cs_loc = np.repeat(np.arange(nc), ln).astype(np.int64)
        self.pos = (np.arange(self.n) - self.st[self.cs_loc]).astype(np.int64)
        cu, self.coin_loc = np.unique(G.coin[ix], return_inverse=True)
        self.coin_loc = self.coin_loc.astype(np.int64)
        self.ncoin = len(cu)
        t = G.t0[ix].astype(np.float64)
        self.ptr = np.zeros(nc + 1, np.int64)
        vals = []
        self.n_fallback = self.n_single = 0
        for c in range(nc):
            tc = t[self.st[c]:self.st[c] + self.ln[c]]
            if len(tc) < 2:
                ch = np.array([0], np.int64)
                self.n_single += 1
            else:
                mg = min_gaps(tc)
                ch = np.flatnonzero(mg[1:] >= SHIFT_MIN) + 1
                if not len(ch):
                    self.n_fallback += 1
                    ch = np.array([int(np.argmax(mg[1:])) + 1], np.int64)
            vals.append(ch.astype(np.int64))
            self.ptr[c + 1] = self.ptr[c] + len(ch)
        self.vals = np.concatenate(vals)
        self.n_allowed = np.diff(self.ptr)

    def offsets(self, U):
        """U[b, global cs id] uniform → OFF[b, compact c]."""
        g = self.cs_u
        idx = (U[:, g] * self.n_allowed[None, :]).astype(np.int64)
        idx = np.minimum(idx, self.n_allowed[None, :] - 1)
        return self.vals[self.ptr[:-1][None, :] + idx]

    def prep_row(self, ri):
        r = self.G.R[ri]
        ix = self.ix
        tr = r["tr"][ix]
        te, tx = r["t_e"][ix], r["t_exit"][ix]
        net = np.nan_to_num(r["net"][ix]) * POS / 1e4
        cand = np.flatnonzero(tr)
        o = np.lexsort((te[cand], self.coin_loc[cand]))
        return cand[o].astype(np.int64), te.astype(np.float64), tx.astype(np.float64), net

    def draws(self, ri, lab_sel, OFF):
        ordi, te, tx, net = self.prep_row(ri)
        return stat_draws(OFF, self.st, self.ln, self.cs_loc, self.pos, lab_sel, ordi, self.coin_loc, te, tx, net, self.ncoin)


def make_U(rng, ncoin, B=NSHIFT):
    return rng.random((B, 2 * ncoin))


def minp(S_real, S_draw):
    """Westfall–Young min-p over cells. S_real[c], S_draw[c][b] → p_c, p_adj_c, family p (the best cell's adjusted p)."""
    C, B = len(S_real), len(S_draw[0])
    p = np.array([(1 + np.sum(S_draw[c] >= S_real[c])) / (B + 1) for c in range(C)])
    pb = np.zeros((C, B))
    for c in range(C):
        srt = np.sort(S_draw[c])
        pb[c] = (B - np.searchsorted(srt, S_draw[c], "left")) / (B + 1)       # (1 + #{other draws with S ≥ S_b}) / (B + 1)
    P = pb.min(0)
    padj = np.array([(1 + np.sum(P <= p[c] + 1e-12)) / (B + 1) for c in range(C)])
    return p, padj, float(padj[np.argmin(p)])


# ---------------------------------------------------------------- statistics of a set of trades

def money(v, kind):
    """Audit § A money lines on the net bps v of the trades (kind = exit kind): wins (net > 0), stops (kind 2), small minuses (kinds 3 / 4 / 5 with net ≤ 0), the rest."""
    n = len(v)
    d = dict(n=n)
    if n == 0 or np.isnan(v).any():
        return d
    u = v * POS / 1e4
    wn = v > 0
    st = (kind == 2) & ~wn
    sm = (kind >= 3) & ~wn
    ot = ~wn & ~st & ~sm
    d.update(usd=float(u.sum()), win_n=int(wn.sum()), win_usd=float(u[wn].sum()), stop_n=int(st.sum()), stop_usd=float(u[st].sum()), small_n=int(sm.sum()),
             small_usd=float(u[sm].sum()), oth_n=int(ot.sum()), oth_usd=float(u[ot].sum()), act=float(wn.mean()))
    d["win_avg"] = float(u[wn].mean()) if wn.any() else np.nan
    d["stop_avg"] = float(u[st].mean()) if st.any() else np.nan
    aw, al = (v[wn].mean() if wn.any() else np.nan), (-v[~wn].mean() if (~wn).any() else np.nan)
    d["need"] = float(al / (aw + al)) if np.isfinite(aw) and np.isfinite(al) and aw + al > 0 else (0.0 if (~wn).sum() == 0 else np.nan)
    kt = max(int(np.ceil(0.01 * n)), 1)
    srt = np.sort(v)[::-1][:kt]
    d["top1"] = float(srt[srt > 0].sum() / v[wn].sum()) if wn.any() else np.nan
    return d


def mline(name, d):
    if d.get("n", 0) == 0 or "usd" not in d:
        return f"| {name} | {d.get('n', 0)} |" + " — |" * 7
    return (f"| {name} | {d['n']} | {usd(d['usd'])} | {d['win_n']} · {usd(d['win_usd'])} ({fm(d['win_avg'], '{:+,.1f}')}) | {d['stop_n']} · {usd(d['stop_usd'])} "
            f"({fm(d['stop_avg'], '{:+,.1f}')}) | {d['small_n']} · {usd(d['small_usd'])} | {d['oth_n']} · {usd(d['oth_usd'])} | "
            f"{fm(100 * d['need'], '{:.0f}')} / {fm(100 * d['act'], '{:.0f}')} | {fm(100 * d['top1'], '{:.0f}')} % |")


MHEAD = ("| {} | trades | Σ net $ | wins n · $ (avg) | stops n · $ (avg) | small minuses n · $ | other minuses n · $ | win rate needed / actual % | "
         "top 1 % of trades, share of the win $ |\n|" + "---|" * 9)


def mpp_stats(r, ix, natr):
    out = {}
    for key, col in (("x", "mpp_x"), ("c", "mpp_c")):
        m = r[col][ix].astype(np.float64)
        ok = np.isfinite(m)
        if not ok.any():
            out[key] = None
            continue
        out[key] = dict(usd=float(m[ok].sum() * POS / 1e4), mean=float(m[ok].mean()), best=float(m[ok].max()),
                        saw=[100 * float((m[ok] >= f * natr[ix][ok]).mean()) for f in RA])
    adv = r["adv_x"][ix]
    out["adv"] = float(np.nanmean(adv)) if np.isfinite(adv).any() else np.nan
    return out


def run_len(flags):
    best = cur = 0
    for b in flags:
        cur = cur + 1 if b else 0
        best = max(best, cur)
    return best


def boot_sum(rng, day, v, flag_in, flag_mk, by, B=NB):
    """Day-cluster bootstrap (all days of the period) of Σ $ — print, and book (the G1 bias draws added). v = $ per trade."""
    if len(v) == 0:
        return dict(p=(np.nan, np.nan), b=(np.nan, np.nan))
    ds = np.bincount(day, v, NDAYS)
    pick = rng.integers(0, NDAYS, (B, NDAYS))
    sp = ds[pick].sum(1)
    out = dict(p=(float(np.percentile(sp, 2.5)), float(np.percentile(sp, 97.5))), b=(np.nan, np.nan))
    if by is not None:
        di, dm = np.bincount(day, flag_in, NDAYS), np.bincount(day, flag_mk, NDAYS)
        k = np.arange(B) % len(by["d_in"])
        sb = sp - (di[pick].sum(1) * by["d_in"][k] + dm[pick].sum(1) * by["d_out"][k]) * POS / 1e4
        out["b"] = (float(np.percentile(sb, 2.5)), float(np.percentile(sb, 97.5)))
    return out


def without_best(key, v):
    """Σ − the largest group sum (groups by key)."""
    if len(v) == 0:
        return np.nan, None
    u, inv = np.unique(key, return_inverse=True)
    s = np.bincount(inv, v, len(u))
    j = int(np.argmax(s))
    return float(v.sum() - s[j]), u[j]


# ---------------------------------------------------------------- race tests (M3 / M7)

def race_diff(rng, cA, dA, wA, cB, dB, wB, ncoin, B=NB):
    """Δ of the win share, A − B with B's per-coin shares re-weighted to A's coin mix (coins with both), ×100; day-cluster bootstrap → dict."""
    if len(cA) == 0 or len(cB) == 0:
        return None

    def mats(c, d, w):
        n = np.zeros((NDAYS, ncoin))
        k = np.zeros((NDAYS, ncoin))
        np.add.at(n, (d, c), 1.0)
        np.add.at(k, (d, c), w.astype(np.float64))
        return n, k
    nA, kA = mats(cA, dA, wA)
    nB, kB = mats(cB, dB, wB)

    def est(cnt):
        NA, KA, NB_, KB = cnt @ nA, cnt @ kA, cnt @ nB, cnt @ kB
        val = (NA > 0) & (NB_ > 0)
        rb = np.where(NB_ > 0, KB / np.maximum(NB_, 1), 0.0)
        den = (NA * val).sum(1)
        num = ((KA - NA * rb) * val).sum(1)
        a = np.where(den > 0, (KA * val).sum(1) / np.maximum(den, 1), np.nan)
        return 100 * np.where(den > 0, num / np.maximum(den, 1), np.nan), 100 * a, 100 * np.where(den > 0, ((NA * rb) * val).sum(1) / np.maximum(den, 1), np.nan)
    d0, a0, b0 = est(np.ones((1, NDAYS)))
    cnt = rng.multinomial(NDAYS, np.ones(NDAYS) / NDAYS, size=B).astype(np.float64)
    db = est(cnt)[0]
    db = db[np.isfinite(db)]
    if not np.isfinite(d0[0]) or len(db) < B // 2:
        return None
    lo, hi = float(np.percentile(db, 2.5)), float(np.percentile(db, 97.5))
    return dict(d=float(d0[0]), lo=lo, hi=hi, hw=(hi - lo) / 2, a=float(a0[0]), b=float(b0[0]), nA=len(cA), nB=len(cB), cls=race_class(lo, hi))


def race_class(lo, hi):
    if lo > 0:
        return "above"
    return "not above" if (hi - lo) / 2 <= HALF_W else "проверка слепа"


def race_txt(r):
    if r is None:
        return "не измерено"
    return (f"burst {r['a']:.1f} − pool {r['b']:.1f} = Δ {r['d']:+.1f} [{r['lo']:+.1f}; {r['hi']:+.1f}] of 100 (n {r['nA']} / {r['nB']}) → "
            f"{'**above the pool**' if r['cls'] == 'above' else ('**not above the pool**' if r['cls'] == 'not above' else '**проверка слепа** (half-width ' + f'{r['hw']:.1f} > {HALF_W:g})')}")


def race3x3(race):
    """3 × 3 table of one set: rows a = +0,25 / 0,5 / 1 N, columns b = −0,25 / 0,5 / 1 N; cell «of 100: + before − / − first / neither»."""
    n = len(race)
    if n == 0:
        return ["(no moments)"]
    out = ["| a \\ b | b 0,25 N | b 0,5 N | b 1 N |", "|---|---|---|---|"]
    for i, a in enumerate(RA):
        cells = []
        for j in range(3):
            x = race[:, 3 * i + j]
            cells.append(f"{100 * (x == 1).mean():.0f} / {100 * (x == 0).mean():.0f} / {100 * (x == -1).mean():.0f}")
        out.append(f"| +{a:g} N | " + " | ".join(cells) + " |")
    return out


# ---------------------------------------------------------------- cells

def eps_of(G, sel_ix, lab):
    """C1 episodes on the selected bursts (group order): the id per burst of G (−1 off) and the number of episodes."""
    if len(sel_ix) == 0:
        return np.full(G.n, -1, np.int64), 0
    on = lab[sel_ix]
    cs, t = G.cs[sel_ix], G.t0[sel_ix]
    ok_prev = np.r_[False, on[:-1] & (cs[1:] == cs[:-1]) & ((t[1:] - t[:-1]) <= EP_GAP)]
    new = on & ~ok_prev
    ep = np.where(on, np.cumsum(new) - 1, -1)
    full = np.full(G.n, -1, np.int64)
    full[sel_ix] = ep
    return full, int(new.sum())


def eval_cell(G, ri, T, sel, lab, rng, with_boot=True):
    """One cell (row ri of group G, trigger label lab) on the selection sel: the taken trades, episodes, money lines on both fill models, intervals, Σ without best."""
    r = G.R[ri]
    sel_ix = np.flatnonzero(sel)
    on, off = sel & lab, sel & ~lab
    trade_on = np.flatnonzero(on & r["tr"])
    tin, skip = one_position(G.coin, r["t_e"], r["t_exit"], trade_on)
    tout, _ = one_position(G.coin, r["t_e"], r["t_exit"], np.flatnonzero(off & r["tr"]))
    ep, n_ep_all = eps_of(G, sel_ix, lab)
    C = dict(G=G, ri=ri, T=T, tin=np.sort(tin), tout=np.sort(tout), n_skip=len(skip), n_on=int(on.sum()), n_off=int(off.sum()), n_ep_all=n_ep_all, ep=ep,
             n_notrade=int((on & ~r["tr"]).sum()), n_unfilled=int((on & (r["kind"] == -2)).sum()))
    ix = C["tin"]
    kind = r["kind"][ix]
    C["p"] = money(r["net"][ix], kind)
    C["b"] = money(r["netb"][ix], kind)
    C["mpp"] = mpp_stats(r, ix, G.natr) if len(ix) else None
    eps_t = ep[ix]
    C["n_ep"] = int(len(np.unique(eps_t))) if len(ix) else 0
    C["n_coin"] = int(len(np.unique(G.coin[ix]))) if len(ix) else 0
    C["months"] = len(set(month_of_ms(x) for x in G.t0[ix])) if len(ix) else 0
    up = r["net"][ix] * POS / 1e4
    ub = r["netb"][ix] * POS / 1e4
    day = day_of(G.t0[ix])
    C["wo"] = {}
    for nm, key in (("episode", eps_t), ("coin", G.coin[ix]), ("day", day)):
        C["wo"][nm] = (without_best(key, up)[0], without_best(key, ub)[0] if np.isfinite(ub).all() else np.nan)
    if with_boot:
        C["ci"] = boot_sum(rng, day, np.nan_to_num(up), np.full(len(ix), 1.0 if G.taker else 0.0), r["mkt"][ix].astype(np.float64), G.by)
    # in vs out inside the coin (print net)
    both = k_better = 0
    if len(ix) and len(tout):
        ci_, co_ = G.coin[ix], G.coin[tout]
        for c in np.intersect1d(np.unique(ci_), np.unique(co_)):
            both += 1
            k_better += int(r["net"][ix][ci_ == c].mean() > r["net"][tout][co_ == c].mean())
    C["inout"] = (k_better, both)
    C["out_usd"] = float(r["net"][tout].sum() * POS / 1e4) if len(tout) else 0.0
    # last 3 months, take_fb
    m3 = G.t0[ix] >= L3
    C["last3"] = (float(up[m3].sum()), float(ub[m3].sum()) if np.isfinite(ub).all() else np.nan, int(m3.sum()))
    fb = r["take_fb"][ix] == 1
    C["fb"] = (int(fb.sum()), float(up[fb].sum()))
    return C


def verdict_cell(C, row_n, T, null_p, fam, cand_ok, lat_info=None):
    """The reading of a cell by the amendment-3 rules → (label, notes)."""
    p, b = C["p"], C["b"]
    G = C["G"]
    if T == 0:
        return "base only (T0, K3)"
    if p.get("n", 0) == 0:
        return "не измерено (0 trades)"
    if C["n_ep"] < MIN_EP or C["n_coin"] < MIN_COINS:
        return f"не измерено (K8: {C['n_ep']} episodes on {C['n_coin']} coins)"
    if "usd" not in b:
        return "не ясно (fill model: book not measured)"
    pos_p, pos_b = p["usd"] > 0, b["usd"] > 0
    if not pos_p and not pos_b:
        return "≤ 0 on both fill models (K7: absolute X* = 12 500 $ only)"
    if not (pos_p and pos_b):
        return f"не ясно (fill model: print {usd(p['usd'])} $, book {usd(b['usd'])} $)"
    ci = C["ci"]
    low_p, low_b = ci["p"][0], ci["b"][0]
    if not G.floor:
        return "не ясно (W5: book bias measured on too few moments / coin-days)"
    if not (low_p > 0 and low_b > 0):
        return f"не ясно (K5: lower bound print {usd(low_p)} / book {usd(low_b)} $ ≤ 0)"
    if not cand_ok:                     # E3 / E4 (K1), T1 / T3 (K4)
        why = "K1: tape fill" if row_n in (3, 4) else "K4: seen → forward days only"
        return f"лид ({'fill model' if row_n in (3, 4) else 'seen → forward days only'}) — {why}"
    pw = null_p["padj"]
    wo_ok = all(v[0] > 0 and v[1] > 0 for v in C["wo"].values())
    if not (pw < 0.05):
        return f"не ясно (M1: shift null adjusted p {pw:.3f} ≥ 0,05)"
    if not wo_ok:
        return "не ясно (Σ ≤ 0 without the best episode / coin / day)"
    if C["last3"][0] <= 0 or C["last3"][1] <= 0:
        return "было, сейчас нет (the last 3 months Σ ≤ 0)"
    return "кандидат"


def tmark(x):
    return "yes" if x else "no"


# ---------------------------------------------------------------- the analysis

def analyze(A, syms, BY, fresh, B=NSHIFT, seed=979, ctx=True, fast=False):
    """All groups, cells, nulls, tests → dict R. `fast` skips the per-cell bootstrap of the latency / context rows."""
    rng = np.random.default_rng(seed)
    t_ = time.time()
    ncoin = len(syms)
    GF = {lat: Grp(A, 1, XFULL, lat, (1, 2), fresh, BY, True) for lat in (4, 50, 250)}
    GF = {k: g for k, g in GF.items() if g.n}
    GH = Grp(A, 1, XHALF, 4, (3, 4), fresh, BY, False)
    PL = Grp(A, 2, None, 4, (1, 2), fresh, BY, True)
    R = dict(syms=syms, GF=GF, GH=GH, PL=PL, ncoin=ncoin, B=B, tm={})
    H = t3_hist(GF[4]) if 4 in GF else None
    allg = list(GF.values()) + ([GH] if GH.n else []) + ([PL] if PL.n else [])
    R["t3_gate"] = {}
    for g in allg:
        if H is not None:
            g.t3n = t3_query(H, g.cs, g.t0, R["t3_gate"])
        g.sel = g.fresh & (g.t0 >= P0) & (g.t0 < P1)
        g.pre = g.fresh & (g.t0 < P0)
    if H is not None and GF[4].n:
        nchk, nbad = t3_brute(H, GF[4].cs, GF[4].t0)
        R["t3_gate"].update(brute_checked=nchk, brute_mismatch=nbad)
        assert nbad == 0, "T3 brute-force check failed"
    PL_ok = PL.n > 0
    if PL_ok:
        PL.nb_full = PL.dprev[:, 1] > 10_000          # causal «no burst in the last 10 s» at X*
        PL.nb_half = PL.dprev[:, 0] > 10_000
    R["tm"]["prep"] = time.time() - t_
    # ---- cells (the period)
    cells = {}
    for key, G in [(("F", lat), g) for lat, g in GF.items()] + ([(("H", 4), GH)] if GH.n else []):
        labs = G.labels()
        for ri in (0, 1):
            for T in range(4):
                cells[(key, ri, T)] = eval_cell(G, ri, T, G.sel, labs[T], rng, with_boot=(not fast) or key == ("F", 4) or key == ("H", 4))
    R["cells"] = cells
    R["tm"]["cells"] = time.time() - t_
    # ---- the shift null over the 12 T1–T3 cells at 4 ms (M1 / M2)
    U = make_U(rng, ncoin, B)
    nulls, S_real, S_draw, names = {}, [], [], []
    for key, G in (("F", GF.get(4)), ("H", GH if GH.n else None)):
        if G is None or not G.sel.any():
            continue
        nl = Null(G, G.sel)
        OFF = nl.offsets(U)
        OFF0 = np.zeros((1, len(nl.st)), np.int64)
        nulls[key] = nl
        labs = G.labels()
        for ri in (0, 1):
            for T in (1, 2, 3):
                lab = labs[T][nl.ix]
                s0, n0 = nl.draws(ri, lab, OFF0)
                sd, nd = nl.draws(ri, lab, OFF)
                C = cells[((key, 4), ri, T)]
                ui = C["tin"]
                # the real statistic from the cell itself (consistency of the two code paths)
                rr = G.R[ri]
                chk = float(rr["net"][ui].sum() * POS / 1e4)
                oc = C["tout"]
                mu_pool = float(rr["net"][oc].mean()) if len(oc) else 0.0
                tot = 0.0
                for c in np.unique(G.coin[ui]) if len(ui) else []:
                    o = rr["net"][oc][G.coin[oc] == c]
                    tot += float(rr["net"][ui][G.coin[ui] == c].sum() - (G.coin[ui] == c).sum() * (o.mean() if len(o) else mu_pool)) * POS / 1e4
                assert abs(tot - s0[0]) < 1e-6 * max(1.0, abs(tot)) + 1e-6, f"null statistic mismatch {key} row {ri} T{T}: {tot} vs {s0[0]}"
                C["S_real"], C["n_in_real"], C["chk"] = float(s0[0]), int(n0[0]), chk
                C["S_draws"] = sd
                S_real.append(float(s0[0]))
                S_draw.append(sd)
                names.append(((key, 4), ri, T))
    R["tm"]["null"] = time.time() - t_
    if S_real:
        p, padj, fam = minp(np.array(S_real), S_draw)
        for nm, pc, pa, s in zip(names, p, padj, S_real):
            cells[nm]["null"] = dict(p=float(pc), padj=float(pa))
        R["fam"] = dict(p=fam, best=names[int(np.argmin(p))], p_min=float(p.min()), n=len(names))
    else:
        R["fam"] = None
    R["nulls"] = {k: dict(nc=len(v.st), allowed=len(v.st) - v.n_fallback - v.n_single, fallback=v.n_fallback, single=v.n_single) for k, v in nulls.items()}
    # ---- race tests (M3 / M7)
    R["race"] = race_block(R, rng)
    R["tm"]["race"] = time.time() - t_
    # ---- verdict per cell
    for (key, ri, T), C in cells.items():
        G = C["G"]
        row_n = G.rows[ri]
        cand_ok = key == ("F", 4) and T == 2 and row_n in (1, 2)
        C["null"] = C.get("null", dict(p=np.nan, padj=np.nan))
        if key == ("F", 4) or key == ("H", 4):
            C["verdict"] = verdict_cell(C, row_n, T, C["null"], R["fam"], cand_ok)
    # the latency curve decides «кандидат (гонка)»
    for ri in (0, 1):
        C = cells.get((("F", 4), ri, 2))
        if C is None or C["verdict"] != "кандидат":
            continue
        c50 = cells.get((("F", 50), ri, 2))
        ok50 = c50 is not None and c50["p"].get("usd", -1) > 0 and c50["b"].get("usd", -1) > 0
        if not ok50:
            C["verdict"] = "кандидат (гонка)"
    # K9 / idea
    R["idea"] = idea_verdict(R)
    # ---- context: the period before 01.07.2026
    if ctx:
        pre = {}
        for key, G in [(("F", 4), GF.get(4)), (("H", 4), GH if GH.n else None)]:
            if G is None:
                continue
            labs = G.labels()
            for ri in (0, 1):
                for T in range(4):
                    pre[(key, ri, T)] = eval_cell(G, ri, T, G.pre, labs[T], rng, with_boot=False)
        R["pre"] = pre
    R["tm"]["all"] = time.time() - t_
    return R


def shift_p_single(A, syms, fresh, ri, T, B=NSHIFT, seed=1):
    """The M2 shift-null p of ONE cell (row ri of the full group at 4 ms, trigger T) — the same kernels as `analyze`, no bootstrap / no table (synthetic gate)."""
    rng = np.random.default_rng(seed)
    G = Grp(A, 1, XFULL, 4, (1, 2), fresh, None, True)
    if not G.n:
        return None
    G.sel = G.fresh & (G.t0 >= P0) & (G.t0 < P1)
    if not G.sel.any():
        return None
    nl = Null(G, G.sel)
    OFF = nl.offsets(make_U(rng, len(syms), B))
    lab = G.labels()[T][nl.ix]
    s0, n0 = nl.draws(ri, lab, np.zeros((1, len(nl.st)), np.int64))
    sd, nd = nl.draws(ri, lab, OFF)
    return dict(p=float((1 + np.sum(sd >= s0[0])) / (B + 1)), S=float(s0[0]), n_in=int(n0[0]), draws=sd, null=nl)


def race_block(R, rng):
    """M7 (burst vs the same coin's pool, a = b = 0,5 N) and M3 (pool split by T on / off) for the full and half groups at 4 ms."""
    out = {}
    PL, ncoin = R["PL"], R["ncoin"]
    if not PL.n:
        return out
    psel = PL.sel & PL.nb_full & (PL.race[:, RAC] > -2)
    plab = PL.labels()
    out["pool"] = dict(n=int(psel.sum()), table={T: (PL.race[psel & plab[T]], PL.race[psel & ~plab[T]]) for T in (1, 2, 3)}, all=PL.race[psel])
    for key, G in (("F", R["GF"].get(4)), ("H", R["GH"] if R["GH"].n else None)):
        if G is None:
            continue
        gsel = G.sel & (G.race[:, RAC] > -2)
        labs = G.labels()
        for T in range(4):
            bs = gsel & labs[T]
            pm = psel
            res = {}
            if bs.any() and pm.any():
                res["vs_pool"] = race_diff(rng, G.coin[bs], day_of(G.t0[bs]), G.race[bs, RAC] == 1, PL.coin[pm], day_of(PL.t0[pm]), PL.race[pm, RAC] == 1, ncoin)
            if T > 0:
                pon, poff = psel & plab[T], psel & ~plab[T]
                if bs.any() and pon.any():
                    res["vs_pool_on"] = race_diff(rng, G.coin[bs], day_of(G.t0[bs]), G.race[bs, RAC] == 1, PL.coin[pon], day_of(PL.t0[pon]), PL.race[pon, RAC] == 1, ncoin)
                if pon.any() and poff.any():
                    res["pool_on_off"] = race_diff(rng, PL.coin[pon], day_of(PL.t0[pon]), PL.race[pon, RAC] == 1, PL.coin[poff], day_of(PL.t0[poff]), PL.race[poff, RAC] == 1, ncoin)
            res["n_burst"] = int(bs.sum())
            res["table"] = G.race[bs]
            out[(key, T)] = res
    return out


def attribution(res):
    """M3 sentence by rule from the pool T-on vs T-off and the burst vs pool-T-on tests."""
    po, bo = res.get("pool_on_off"), res.get("vs_pool_on")
    if po is None or bo is None:
        return "M3: не измерено (no T-on pool moments or no bursts)"
    pt = f"{po['d']:+.1f} [{po['lo']:+.1f}; {po['hi']:+.1f}] of 100"
    bt = f"{bo['d']:+.1f} [{bo['lo']:+.1f}; {bo['hi']:+.1f}]"
    if po["cls"] == "above":
        if bo["cls"] == "above":
            return f"M3: T-on pool moments (no burst) show a race edge over T-off ({pt}) AND the burst adds on top ({bt}): the edge is partly «T (a run / a crowd)», partly the burst."
        if bo["cls"] == "not above":
            return f"M3: T-on pool moments (no burst) show the SAME race edge ({pt}) and the burst does not add ({bt}): the claim is «T (a run / a crowd)», not the wall."
        return f"M3: T-on pool moments (no burst) show a race edge ({pt}); whether the burst adds on top is проверка слепа ({bt}): the claim is at least «T (a run / a crowd)»."
    if po["cls"] == "not above":
        return f"M3: no race edge at T-on pool moments ({pt}): the edge, if any, is not T alone (burst vs T-on pool {bt})."
    return f"M3: проверка слепа (pool T-on vs T-off half-width {po['hw']:.1f} > {HALF_W:g} of 100): T cannot be separated from the wall."


def idea_verdict(R):
    """«Не работает» for the idea: every cell ≤ 0 on both fill models AND the race table (E1, T0, 4 ms) not above the pool (M7); else K9 / blind / lead."""
    cells = R["cells"]
    keys = [k for k in cells if k[0] in (("F", 4), ("H", 4))]
    if not keys:
        return dict(label="не измерено", why="no cells")
    allnp = True
    cand = [(k, c["verdict"]) for k, c in cells.items() if k[0] == ("F", 4) and k[2] == 2 and c["verdict"].startswith("кандидат")]
    for k in keys:
        p, b = cells[k]["p"], cells[k]["b"]
        if not p.get("n", 0):
            continue                                     # an empty cell has Σ = 0 ≤ 0
        if "usd" not in b:                               # the book model is not available for this cell
            allnp = False
            continue
        if p.get("usd", 0) > 0 or b["usd"] > 0:
            allnp = False
    rt = R["race"].get((("F"), 0), {}).get("vs_pool") if R.get("race") else None
    label = ""
    if cand:
        label = "кандидат: " + ", ".join(f"{ROWN[cells[k]['G'].rows[k[1]]]} × T2 → {v}" for k, v in cand)
    elif allnp:
        if rt is None:
            label = "не ясно (race table not measured)"
        elif rt["cls"] == "not above":
            label = "не работает (every cell ≤ 0 on both fill models; the race table from the fill is not above the pool) · K7: absolute X* = 12 500 $ only; a coin-relative X not tested"
        elif rt["cls"] == "above":
            label = "выходы плохие, не «идеи нет» (every cell ≤ 0, but the race table from the fill is above the same coin's pool moments, K9)"
        else:
            label = "не ясно · проверка слепа (every cell ≤ 0, but the race test is too wide — «не работает» for the idea cannot be written, M7)"
    else:
        pos = [f"{ROWN[cells[k]['G'].rows[k[1]]]} × T{k[2]}" for k in keys if cells[k]["p"].get("usd", 0) > 0 and cells[k]["b"].get("usd", 0) > 0]
        label = "не ясно · лид: " + (", ".join(pos) if pos else "some cell is > 0 on one fill model only") + " (no cell passes the «кандидат» gate)"
    return dict(label=label, all_np=allnp, race=rt)


# ---------------------------------------------------------------- rendering

def cell_name(C):
    G = C["G"]
    return f"{ROWN[G.rows[C['ri']]]} × T{C['T']}" + (f" · {G.lat} ms" if G.xi == XFULL and G.lat != 4 else "")


def episode_rows(C):
    """One dict per episode with ≥ 1 trade (taken, in-episode): coin, start, length, trigger value, trades, Σ $ print / book, money lines, МПП Σ / best, stops in a row."""
    G, ri = C["G"], C["ri"]
    r = G.R[ri]
    ix = C["tin"]
    if not len(ix):
        return []
    bi = np.flatnonzero(C["ep"] >= 0)                      # on-bursts of the selection, ascending; one episode = one contiguous run of them
    eu, first_i, cnt = np.unique(C["ep"][bi], return_index=True, return_counts=True)
    where = {int(e): (int(f), int(c)) for e, f, c in zip(eu, first_i, cnt)}
    ept = C["ep"][ix]
    o = np.argsort(ept, kind="stable")
    ixs, epts = ix[o], ept[o]
    cuts = np.flatnonzero(np.r_[True, epts[1:] != epts[:-1], True])
    rows = []
    for a, b in zip(cuts[:-1], cuts[1:]):
        e = int(epts[a])
        ii = ixs[a:b]
        ii = ii[np.argsort(r["t_e"][ii], kind="stable")]
        v, vb, kd = r["net"][ii], r["netb"][ii], r["kind"][ii]
        u, ub = v * POS / 1e4, vb * POS / 1e4
        wn = v > 0
        st = (kd == 2) & ~wn
        sm = (kd >= 3) & ~wn
        f0, cn = where[e]
        first, last = bi[f0], bi[f0 + cn - 1]
        tv = {0: G.burst_x[first], 1: G.t1[first], 2: G.t2[first], 3: float(G.t3n[first])}[C["T"]]
        mpp = r["mpp_x"][ii] * POS / 1e4
        rows.append(dict(coin=int(G.coin[first]), start=int(G.t0[first]), length_min=(G.t0[last] - G.t0[first]) / 60000.0, tval=float(tv), n=len(ii),
                         usd=float(u.sum()), usd_b=float(ub.sum()) if np.isfinite(ub).all() else np.nan, win_n=int(wn.sum()), win_usd=float(u[wn].sum()),
                         stop_n=int(st.sum()), stop_usd=float(u[st].sum()), small_n=int(sm.sum()), small_usd=float(u[sm].sum()), mpp_usd=float(np.nansum(mpp)),
                         mpp_best=float(np.nanmax(r["mpp_x"][ii])), stops_row=run_len(kd == 2), idx=ii, ep=e))
    return rows


def md_cells_table(R, key, rows_, model, title):
    cells = R["cells"]
    out = [f"\n**{title}**\n", MHEAD.format("cell")]
    for ri in rows_:
        for T in range(4):
            C = cells.get((key, ri, T))
            if C is not None:
                out.append(mline(cell_name(C), C["p" if model == "p" else "b"]))
    return out


POOL_SENT = "pool rows E1 / E2: the stop is behind the decision print, not behind a wall"


def lost_table(R):
    """Review 9 (1): events lost by the engine (short / noentry / tick …) and kind −1 records (no exit-side print after the stop / cap) are a SELECTION BY LATER ACTIVITY.
    Share per event type × latency × row = (lost at that latency + kind −1 records) / events that reached the evaluation. A row above 1 % needs a bound row with those trades
    closed at their last available print — the ev.py records do not carry it (a `short` event writes no record, a kind −1 record has no exit price) → the share only."""
    lost = R.get("lost") or {}
    rows = []
    GF, GH, PL = R["GF"], R["GH"], R["PL"]

    def one(typ, G, lat, keys, ri_rows):
        if not G.n:
            return
        nl = sum(lost.get(k, 0) for k in keys)
        surv = G.n + nl
        for ri in ri_rows:
            r = G.R[ri]
            k1 = int((r["kind"] == -1).sum())
            k1p = int(((r["kind"] == -1) & G.sel).sum())
            share = (nl + k1) / surv if surv else np.nan
            rows.append(dict(typ=typ, lat=lat, row=ROWN[G.rows[ri]], surv=surv, lost=nl, k1=k1, k1_period=k1p, n_period=int(G.sel.sum()), share=share, flag=bool(share > 0.01),
                             bound=False))
    for lat, G in GF.items():
        one("tape burst, full trigger X* (E1 / E2)", G, lat, (f"1:noentry:{lat}", f"1:short:{lat}"), (0, 1))
    if GH.n:
        one("tape burst, half trigger (E3 / E4)", GH, 4, ("1:short:e3",), (0, 1))
    if PL.n:
        one("pool moment (E1 / E2 base)", PL, 4, ("2:noentry:4", "2:short:4"), (0, 1))
    pre = {k: v for k, v in lost.items() if not any(x in k for x in (":noentry:", ":short:"))}
    return rows, pre


def render(R, dst, src_label=""):
    syms, cells = R["syms"], R["cells"]
    GF, GH, PL = R["GF"], R["GH"], R["PL"]
    base = dst[:-3] if dst.endswith(".md") else dst
    out = [f"# TK-979 event pass — read (read_ev.py): rows E1–E4 × triggers T0–T3\n"]
    nb = sum(int(g.sel.sum()) for g in GF.values())
    out.append(f"Source `{src_label}`: coins {len(syms)}; read period 01.07 – 06.12.2026 GMT+4 (burst time t0; {NDAYS} days), earlier = context. Fresh = not a TK-977 coin-day. "
               f"Money 2 500 $ a trade, VIP 3: taker 3,5 / maker 1,4 bps. Print = gross − fees (maker in for E3 / E4, maker take, taker market exits); "
               f"book = minus the G1 bias of the same latency by event type (entry bias on taker entries only, exit bias on market exits; W5 floors 100 moments / 20 coin-days) — "
               f"{'measured' if GF.get(4) is not None and GF[4].by is not None else 'NOT available: «кандидат» cannot be written'}. "
               f"One position per coin inside each cell's own stream (M6). Intervals: day-cluster bootstrap (calendar day GMT+4), {NB} draws; shift null {R['B']} draws.")
    out.append("Readings of the spec (stated, not assumed): T3 needs ≥ 3 finished E1 4-ms trades of the coin · side inside 60 min (exit < t0 − 4 ms) — fewer → off; the race-cell outcome of "
               "a paper trade is stored without its resolution time, so it may resolve after the exit (a tiny look-ahead possible only for T3, which reads «seen → forward days only» anyway); "
               "an episode = a run of consecutive T-on bursts of one coin · side with gaps ≤ 15 min; the null statistic is on the print model; «кандидат» needs print AND book Σ > 0 with the "
               "lower bound > 0 on both, W5 floors, adjusted shift-null p < 0,05, Σ > 0 without the best episode / coin / day on both models, the last 3 months > 0; "
               "«кандидат (гонка)» when the 50-ms row of the same cell is not above zero on both models; E3 / E4 never above «лид (fill model)» (K1: the tape fill is a model; the "
               "truth-fill check on TK-956 book days is not part of this reader).")
    tg = R.get("t3_gate", {})
    out.append(f"T3 gate (review 9): {tg.get('queries', 0)} burst queries, {tg.get('with_history', 0)} with ≥ 3 finished trades; {tg.get('used', 0)} trades used, "
               f"{tg.get('violations', 'n/a')} with exit ≥ t0 − 4 ms (or older than 60 min / another coin · side) — asserted for every query; brute-force re-computation of "
               f"{tg.get('brute_checked', 0)} sampled queries: {tg.get('brute_mismatch', 'n/a')} mismatches.")
    out.append("")
    # ---------------- verdict
    out.append("## 0. Verdicts\n")
    out.append(f"**Idea (H-368): {R['idea']['label']}**. H-368 stays «не решено» until the forward days; every line below is «найдено на этих данных» unless it carries its own gate.")
    if R["fam"]:
        f = R["fam"]
        key, ri, T = f["best"]
        cb = cells[f['best']]
        out.append(f"\nM1 family null (min-p over the {f['n']} T1–T3 cells at 4 ms, shift {R['B']} draws): best cell {ROWN[cb['G'].rows[ri]]} × T{T} (own p {f['p_min']:.3f}; "
                   f"{cb['n_ep']} episodes on {cb['n_coin']} coins — K8 {'met' if cb['n_ep'] >= MIN_EP and cb['n_coin'] >= MIN_COINS else 'NOT met: a cell below K8 can only inform the family, never read «кандидат»'}), "
                   f"family p = **{f['p']:.3f}** ({'< 0,05' if f['p'] < 0.05 else '≥ 0,05'}); a cell is judged by its own adjusted p. Shift offsets: " + "; ".join(
                       f"{k}: {v['allowed']} of {v['nc']} coin · sides have an offset moving every label ≥ 6 h, {v['fallback']} use the largest-move fallback, {v['single']} have one burst (no shift possible)" for k, v in R["nulls"].items()) + ".")
    out.append("\n| cell (4 ms, read period) | reading | trades | Σ net $ print | Σ net $ book | Σ $ print [95 %] | Σ $ book [95 %] | episodes · coins | own shift p | adjusted p (M1) |")
    out.append("|---|---|---|---|---|---|---|---|---|---|")
    for key in (("F", 4), ("H", 4)):
        for ri in (0, 1):
            for T in range(4):
                C = cells.get((key, ri, T))
                if C is None:
                    continue
                ci = C.get("ci")
                n = C["null"]
                out.append(f"| {cell_name(C)} | {C['verdict']} | {C['p'].get('n', 0)} | {usd(C['p'].get('usd'))} | {usd(C['b'].get('usd'))} | "
                           + (f"[{usd(ci['p'][0])}; {usd(ci['p'][1])}]" if ci else "—") + " | " + (f"[{usd(ci['b'][0])}; {usd(ci['b'][1])}]" if ci else "—")
                           + f" | {C['n_ep']} · {C['n_coin']} | {fm(n['p'], '{:.3f}')} | {fm(n['padj'], '{:.3f}')} |")
    out.append("")
    for ri in (0, 1):
        C = cells.get((("F", 4), ri, 2))
        if C is not None and C["verdict"].startswith("кандидат"):
            out.append(f"- {cell_name(C)}: **{C['verdict']}** — " + attribution(R["race"].get((("F"), 2), {})) if R.get("race") else f"- {cell_name(C)}: **{C['verdict']}**")
    rt = R["idea"].get("race")
    out.append("\n**Race table from the fill against the same coin's pool moments (M7; of 100 reaching +0,5 N before −0,5 N, coin-mix weighted, day-bootstrap):**\n")
    for key, nm in (("F", "E1 / E2 bursts (taker 4 ms)"), ("H", "E3 / E4 bursts (IOC at P*; not like-for-like — a different entry)")):
        for T in range(4):
            res = R["race"].get((key, T), {}).get("vs_pool") if R.get("race") else None
            if R.get("race") and (key, T) in R["race"]:
                out.append(f"- {nm} · {TLAB[T]} — vs pool (no burst): {race_txt(res)}")
    # K9 per cell
    k9 = []
    for (key, ri, T), C in cells.items():
        if key not in (("F", 4), ("H", 4)) or "usd" not in C["b"]:
            continue
        if C["p"].get("usd", 1) <= 0 and C["b"]["usd"] <= 0:
            rr = R["race"].get((key[0], T), {}).get("vs_pool") if R.get("race") else None
            if rr is not None and rr["cls"] == "above":
                k9.append(cell_name(C))
    out.append("\nK9 (by rule): " + (("cells ≤ 0 on both fill models while the race table from the fill is above the pool → «выходы плохие, не \"идеи нет\"»: " + ", ".join(k9)) if k9
                                     else "no cell is ≤ 0 on both fill models with the race table above the pool."))
    out.append("K7: any negative verdict above is for «absolute X* = 12 500 $ only; a coin-relative X not tested».")
    # ---------------- lost events
    lrows, lpre = lost_table(R)
    R["lost_rows"] = lrows
    out.append("\n## 0b. Lost events — a selection by LATER ACTIVITY (critic review 9)\n")
    out.append("An event is lost when its tape ends before entry + 30 min + 5 s (`short`), when no own-side print follows the entry (`noentry`), or when a record has no exit-side print "
               "after the exit trigger (kind −1): all three need the coin to keep trading afterwards, so the surviving trades are conditioned on later activity. Shares are over ALL days "
               "(the engine's lost counters are not split by date); the kind −1 count of the read period is beside.\n")
    out.append("| event type | latency | row | events that reached the evaluation | lost (short / noentry) n | kind −1 records n (read period) | lost share % | > 1 % |")
    out.append("|---|---|---|---|---|---|---|---|")
    for x in lrows:
        out.append(f"| {x['typ']} | {x['lat']} ms | {x['row']} | {x['surv']} | {x['lost']} | {x['k1']} ({x['k1_period']}) | {100 * x['share']:.2f} | "
                   + ("**yes** — bound row NOT built" if x["flag"] else "no") + " |")
    if any(x["flag"] for x in lrows):
        out.append("\nRows above 1 %: the bound row (those trades closed at their last available print) cannot be built from the ev.py records — a `short` event writes no record and a "
                   "kind −1 record carries no exit price (nor the last print); only the share is printed. The engine would have to store the last print (price, time) of such events.")
    out.append("\nEngine losses before the evaluation (counts, all days): " + (json.dumps(lpre) if lpre else "none") + ".")
    # ---------------- cells
    out.append("\n## 1. The 16 cells (read period, 4 ms) — money lines, per fill model\n")
    out.append("Wins = net > 0; stops = the stop rule (net ≤ 0); small minuses = flow / stall / 30-min exits with net ≤ 0; other = the rest (so the lines add to Σ). Win rate needed = L / (W + L) "
               "with W the mean win and L the mean non-win.")
    for key, nm, rr in ((("F", 4), "E1 / E2 — full trigger, taker 4 ms", (0, 1)), (("H", 4), "E3 / E4 — half trigger, IOC at P* (tape fill = «модель», K1)", (0, 1))):
        if (key, 0, 0) not in cells:
            continue
        out += md_cells_table(R, key, rr, "p", f"{nm} — print fills")
        out += md_cells_table(R, key, rr, "b", f"{nm} — book fills (G1)")
        G = cells[(key, 0, 0)]["G"]
        out.append(f"\nBursts in the period: {int(G.sel.sum())}; T-on bursts / not trades / skipped because a position of the cell was open (M6) / unfilled (E3 / E4) per cell:\n")
        out.append("| cell | T-on bursts | not trades (no exit-side print / take ≤ entry / unfilled) | T-on trades skipped (position open, M6) | taken | take_fb trades n · Σ $ (M5) | episodes (opened / with trades) |")
        out.append("|---|---|---|---|---|---|---|")
        for ri in rr:
            for T in range(4):
                C = cells[(key, ri, T)]
                out.append(f"| {cell_name(C)} | {C['n_on']} | {C['n_notrade']}" + (f" (unfilled {C['n_unfilled']})" if G.rows[ri] in (3, 4) else "") + f" | {C['n_skip']} | "
                           f"{C['p'].get('n', 0)} | " + (f"{C['fb'][0]} ({100 * C['fb'][0] / max(C['p'].get('n', 0), 1):.0f} %) · {usd(C['fb'][1])}" if G.rows[ri] in (1, 3) else "—") + f" | {C['n_ep_all']} / {C['n_ep']} |")
        out.append("\n**МПП (owner 10.12: the alpha apart from the exit rule; gross bps from the fill, Σ in $ at 2 500 $) — until the exit and until the idea is cancelled**\n")
        out.append("| cell | МПП until exit: Σ $ · mean bps · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | МПП until cancel: Σ $ · mean bps · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | adverse move before the МПП, mean bps |")
        out.append("|---|---|---|---|---|---|")
        for ri in rr:
            for T in range(4):
                C = cells[(key, ri, T)]
                m = C["mpp"]
                if not m or not m["x"]:
                    out.append(f"| {cell_name(C)} | — | — | — | — | — |")
                    continue
                x, c = m["x"], m["c"]
                out.append(f"| {cell_name(C)} | {usd(x['usd'])} · {fm(x['mean'])} · {fm(x['best'])} | {' / '.join(f'{s:.0f}' for s in x['saw'])} | "
                           f"{usd(c['usd'])} · {fm(c['mean'])} · {fm(c['best'])} | {' / '.join(f'{s:.0f}' for s in c['saw'])} | {fm(m['adv'])} |")
    # owner wording
    out.append("\n## 2. Owner wording — «из 100 сигналов: N до цели, N стоп, N мелкий минус» (print fills; the base rate beside)\n")
    out.append("N до цели = trades with net > 0; N стоп = the stop rule; N мелкий минус = flow / stall / 30-min exits with net ≤ 0 (the rest of the 100 = other minuses). "
               "Base = T0 of the same row and, for E1 / E2, the pool moments of the same coin with a taker 4-ms entry and the same exits (no burst in the last 10 s; every pool moment a sample, no one-position).\n")
    out.append(f"**{POOL_SENT}.**\n")
    out.append("| cell | из 100 сигналов (T-on): до цели / стоп / мелкий минус | T0 base | pool base (E1 / E2) |")
    out.append("|---|---|---|---|")

    def o100(d):
        return "—" if d.get("n", 0) == 0 or "usd" not in d else f"{100 * d['win_n'] / d['n']:.0f} / {100 * d['stop_n'] / d['n']:.0f} / {100 * d['small_n'] / d['n']:.0f}"
    for key in (("F", 4), ("H", 4)):
        for ri in (0, 1):
            for T in range(4):
                C = cells.get((key, ri, T))
                if C is None:
                    continue
                pb = "—"
                if key == ("F", 4) and PL.n:
                    pm = np.flatnonzero(PL.sel & PL.nb_full & PL.R[ri]["tr"])
                    pb = o100(money(PL.R[ri]["net"][pm], PL.R[ri]["kind"][pm])) + f" (n {len(pm)})"
                out.append(f"| {cell_name(C)} | {o100(C['p'])} (n {C['p'].get('n', 0)}) | {o100(cells[(key, ri, 0)]['p'])} | {pb if T == 0 else ''} |")
    # ---------------- gate
    out.append("\n## 3. Gate table (4 ms, read period): in-episode Σ without the best episode / coin / day, in vs out, the last 3 months, the shift null\n")
    out.append("| cell | episodes · coins · months | Σ print (print / book): without the best episode | without the best coin | without the best day | in vs out inside the coin (of N coins with both, K better inside) | "
               "out-of-episode trades n · Σ $ (print) | last 3 months Σ $ print / book (n) | shift p · adj. p · Σ − n_in·μ_out | capacity: T-on bursts / trades a month · Σ $ a month (book) |")
    out.append("|---|---|---|---|---|---|---|---|---|---|")
    months = NDAYS / 30.4375
    for key in (("F", 4), ("H", 4)):
        for ri in (0, 1):
            for T in range(4):
                C = cells.get((key, ri, T))
                if C is None:
                    continue
                wo = C["wo"]
                k, nboth = C["inout"]
                n_ = C["null"]
                out.append(f"| {cell_name(C)} | {C['n_ep']} · {C['n_coin']} · {C['months']} | {usd(wo['episode'][0])} / {usd(wo['episode'][1])} | {usd(wo['coin'][0])} / {usd(wo['coin'][1])} | "
                           f"{usd(wo['day'][0])} / {usd(wo['day'][1])} | of {nboth} coins with both, {k} better inside | {len(C['tout'])} · {usd(C['out_usd'])} | "
                           f"{usd(C['last3'][0])} / {usd(C['last3'][1])} ({C['last3'][2]}) | " + (f"{fm(n_['p'], '{:.3f}')} · {fm(n_['padj'], '{:.3f}')} · {usd(C.get('S_real'))}" if 'S_real' in C else "—")
                           + f" | {C['n_on'] / months:.0f} / {C['p'].get('n', 0) / months:.0f} · {usd(C['b'].get('usd', np.nan) / months if 'usd' in C['b'] else np.nan)} |")
    # ---------------- latency
    out.append("\n## 4. Latency table E1 / E2 — the same events at taker 4 / 50 / 250 ms (read period; each (row, latency, trigger) stream sequenced on its own exits)\n")
    out.append("| cell | latency | trades | slip vs the decision print mean / median bps | Σ net $ print | Σ net $ book | Σ $ print [95 %] | Σ $ book [95 %] |")
    out.append("|---|---|---|---|---|---|---|---|")
    for ri in (0, 1):
        for T in range(4):
            for lat in (4, 50, 250):
                C = cells.get((("F", lat), ri, T))
                if C is None:
                    continue
                sl = GF[lat].R[ri]["slip"][C["tin"]]
                ci = C.get("ci")
                out.append(f"| {ROWN[GF[lat].rows[ri]]} × T{T} | {lat} ms | {C['p'].get('n', 0)} | " + (f"{np.mean(sl):+.1f} / {np.median(sl):+.1f}" if len(sl) else "—")
                           + f" | {usd(C['p'].get('usd'))} | {usd(C['b'].get('usd'))} | " + (f"[{usd(ci['p'][0])}; {usd(ci['p'][1])}]" if ci else "—") + " | " + (f"[{usd(ci['b'][0])}; {usd(ci['b'][1])}]" if ci else "—") + " |")
    # ---------------- race
    out.append("\n## 5. Race table from the fill (3 × 3, of 100: +a before −b / −b first / neither within 30 min) and the pool base, split by T on / off (M3)\n")
    rc = R.get("race", {})
    if rc.get("pool"):
        out.append(f"**Pool moments of the same coins, taker 4 ms, no burst in the last 10 s (n {rc['pool']['n']})** — {POOL_SENT}. All:\n")
        out += race3x3(rc["pool"]["all"])
        for T in (1, 2, 3):
            on, off = rc["pool"]["table"][T]
            out.append(f"\nPool · {TLAB[T]} ON (n {len(on)}):\n")
            out += race3x3(on)
            out.append(f"\nPool · {TLAB[T]} OFF (n {len(off)}):\n")
            out += race3x3(off)
    for key, nm in (("F", "E1 / E2 bursts (taker 4 ms)"), ("H", "E3 / E4 bursts (IOC at P*)")):
        for T in range(4):
            res = rc.get((key, T))
            if res is None:
                continue
            out.append(f"\n{nm} · {TLAB[T]} (n {res['n_burst']}):\n")
            out += race3x3(res["table"])
            if T > 0:
                out.append("\n" + attribution(res))
                if res.get("pool_on_off"):
                    out.append(f"- pool T-on minus pool T-off (a = b = 0,5 N): {race_txt(res['pool_on_off']).replace('burst', 'T-on pool').replace('− pool', '− T-off pool')}")
                if res.get("vs_pool_on"):
                    out.append(f"- bursts T-on minus pool T-on: {race_txt(res['vs_pool_on'])}")
    # ---------------- context
    if R.get("pre"):
        out.append("\n## 6. Context — before 01.07.2026 (28.06.2025 – 30.06.2026; does not count, «найдено на этих данных»)\n")
        out.append("| cell | trades | Σ net $ print | Σ net $ book | episodes · coins |")
        out.append("|---|---|---|---|---|")
        for k, C in R["pre"].items():
            out.append(f"| {cell_name(C)} | {C['p'].get('n', 0)} | {usd(C['p'].get('usd'))} | {usd(C['b'].get('usd'))} | {C['n_ep']} · {C['n_coin']} |")
    # ---------------- inside the coin
    out.append("\n## 7. Inside the coin — per coin, per coin × month, per coin × episode (read period, 4 ms; full tables in the csv beside this file)\n")
    tabs = write_tables(R, base)
    for (key, ri, T), C in cells.items():
        if key not in (("F", 4), ("H", 4)):
            continue
        out += render_inside(R, C, tabs)
    out.append("\n## 8. Fixed facts\n")
    out.append(f"Lost events (engine): {R.get('lost')}.")
    out.append(f"Runtime of the analysis: " + ", ".join(f"{k} {v:.0f} s" for k, v in R["tm"].items()) + ".")
    open(dst, "w").write("\n".join(out) + "\n")


def write_tables(R, base):
    """csv beside dst: -cells (the 16 cells), -coin, -coinmonth, -episodes (all cells at 4 ms, read period). → dict cell → (coin rows, coin × month rows, episode rows)."""
    syms, cells = R["syms"], R["cells"]
    tabs = {}
    with open(base + "-cells.csv", "w", newline="") as fc, open(base + "-coin.csv", "w", newline="") as f1, open(base + "-coinmonth.csv", "w", newline="") as f2, \
            open(base + "-episodes.csv", "w", newline="") as f3:
        wc, w1, w2, w3 = csv.writer(fc), csv.writer(f1), csv.writer(f2), csv.writer(f3)
        wc.writerow(["cell", "lat_ms", "trades", "sum_usd_print", "sum_usd_book", "wins_n", "wins_usd", "stops_n", "stops_usd", "small_n", "small_usd", "episodes", "coins", "skipped_pos_open", "verdict"])
        hdr = ["trades", "sum_usd_print", "sum_usd_book", "wins_n", "wins_usd", "stops_n", "stops_usd", "small_n", "small_usd"]
        w1.writerow(["cell", "coin"] + hdr + ["episodes", "out_bursts", "out_trades", "out_usd_print"])
        w2.writerow(["cell", "coin", "month"] + hdr)
        w3.writerow(["cell", "coin", "start_gmt4", "length_min", "trigger_value", "trades", "sum_usd_print", "sum_usd_book", "wins_n", "wins_usd", "stops_n", "stops_usd", "small_n", "small_usd",
                     "mpp_sum_usd", "mpp_best_bps", "stops_in_a_row"])
        for (key, ri, T), C in cells.items():
            if key not in (("F", 4), ("H", 4)):
                continue
            G, r = C["G"], C["G"].R[C["ri"]]
            nm = cell_name(C)
            p, b = C["p"], C["b"]
            wc.writerow([nm, G.lat, p.get("n", 0), p.get("usd", ""), b.get("usd", ""), p.get("win_n", ""), p.get("win_usd", ""), p.get("stop_n", ""), p.get("stop_usd", ""), p.get("small_n", ""),
                         p.get("small_usd", ""), C["n_ep"], C["n_coin"], C["n_skip"], C["verdict"]])
            ix = C["tin"]
            coin_rows, cm_rows = [], []
            if len(ix):
                v, vb, kd = r["net"][ix] * POS / 1e4, r["netb"][ix] * POS / 1e4, r["kind"][ix]
                mon = np.array([month_of_ms(x) for x in r["t_e"][ix]])
                for lab, keyv in (("coin", G.coin[ix].astype(np.int64)), ("cm", np.char.add(np.char.add(G.coin[ix].astype(str), "|"), mon))):
                    u, inv = np.unique(keyv, return_inverse=True)
                    inv = inv.ravel()
                    nu = len(u)
                    wn = v > 0
                    st = (kd == 2) & ~wn
                    sm = (kd >= 3) & ~wn
                    cols = [np.bincount(inv, None, nu), np.bincount(inv, v, nu), np.bincount(inv, np.nan_to_num(vb), nu), np.bincount(inv, wn.astype(float), nu),
                            np.bincount(inv, np.where(wn, v, 0.0), nu), np.bincount(inv, st.astype(float), nu), np.bincount(inv, np.where(st, v, 0.0), nu),
                            np.bincount(inv, sm.astype(float), nu), np.bincount(inv, np.where(sm, v, 0.0), nu)]
                    for j in np.argsort(-cols[1]):
                        row = [float(c[j]) if i not in (0, 3, 5, 7) else int(c[j]) for i, c in enumerate(cols)]
                        if lab == "coin":
                            c_ = int(u[j])
                            ne = len(set(C["ep"][ix][G.coin[ix] == c_]))
                            offm = (G.sel & ~(C["ep"] >= 0) & (G.coin == c_))
                            otr = C["tout"][G.coin[C["tout"]] == c_]
                            coin_rows.append([syms[c_]] + row + [ne, int(offm.sum()), len(otr), float(r["net"][otr].sum() * POS / 1e4) if len(otr) else 0.0])
                        else:
                            cc, mm = str(u[j]).split("|")
                            cm_rows.append([syms[int(cc)], mm] + row)
            ep_rows = episode_rows(C)
            for rr in coin_rows:
                w1.writerow([nm] + rr)
            for rr in cm_rows:
                w2.writerow([nm] + rr)
            for e in ep_rows:
                w3.writerow([nm, syms[e["coin"]], stamp(e["start"]), f"{e['length_min']:.1f}", f"{e['tval']:.3f}", e["n"], f"{e['usd']:.2f}", f"{e['usd_b']:.2f}", e["win_n"],
                             f"{e['win_usd']:.2f}", e["stop_n"], f"{e['stop_usd']:.2f}", e["small_n"], f"{e['small_usd']:.2f}", f"{e['mpp_usd']:.2f}", f"{e['mpp_best']:.1f}", e["stops_row"]])
            tabs[(key, ri, T)] = (coin_rows, cm_rows, ep_rows)
    return tabs


MD_COIN, MD_EP, MD_EP_CAND = 12, 30, 120


def render_inside(R, C, tabs):
    syms = R["syms"]
    G, ri = C["G"], C["ri"]
    r = G.R[ri]
    key = (("F", 4) if G.xi == XFULL else ("H", 4), ri, C["T"])
    coin_rows, cm_rows, ep_rows = tabs[key]
    nm = cell_name(C)
    cand = G.xi == XFULL and C["T"] == 2
    out = [f"\n### {nm}\n"]
    if not len(C["tin"]):
        return out + ["(no in-episode trades)"]
    cu = np.array([x[1 + 1] for x in coin_rows])
    out.append(f"Coins with Σ $ > 0: {int((cu > 0).sum())} of {len(cu)}; Σ $ of the positive {usd(cu[cu > 0].sum())}, of the negative {usd(cu[cu <= 0].sum())}. "
               f"Coin × months with Σ $ > 0: {sum(1 for x in cm_rows if x[3] > 0)} of {len(cm_rows)}.\n")
    out.append("| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |")
    out.append("|---|---|---|---|---|---|---|---|---|")
    for x in coin_rows[:MD_COIN] + coin_rows[-4:] if len(coin_rows) > MD_COIN + 4 else coin_rows:
        out.append(f"| {x[0]} | {x[1]} | {usd(x[2])} | {usd(x[3])} | {x[4]} · {usd(x[5])} | {x[6]} · {usd(x[7])} | {x[8]} · {usd(x[9])} | {x[10]} | {x[11]} · {x[12]} · {usd(x[13])} |")
    out.append("\n| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |")
    out.append("|---|---|---|---|---|---|---|")
    for x in cm_rows[:MD_COIN] + cm_rows[-4:] if len(cm_rows) > MD_COIN + 4 else cm_rows:
        out.append(f"| {x[0]} · {x[1]} | {x[2]} | {usd(x[3])} | {usd(x[4])} | {x[5]} · {usd(x[6])} | {x[7]} · {usd(x[8])} | {x[9]} · {usd(x[10])} |")
    # episodes
    eu = np.array([e["usd"] for e in ep_rows])
    cu2 = {}
    for e in ep_rows:
        cu2[e["coin"]] = cu2.get(e["coin"], 0.0) + e["usd"]
    wo_e, wo_c = C["wo"]["episode"][0], C["wo"]["coin"][0]
    out.append(f"\nEpisodes with trades {len(ep_rows)} on {len(cu2)} coins; of 100 episodes {100 * (eu > 0).mean():.0f} positive; Σ $ {usd(eu.sum())}; Σ without the best episode {usd(wo_e)}, "
               f"without the best coin {usd(wo_c)}; months with ≥ 1 episode: {C['months']}. Episode table: coin groups by Σ $, episodes in time order; full table → csv.\n")
    out.append("| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |")
    out.append("|---|---|---|---|---|---|---|---|---|---|")
    cap = MD_EP_CAND if cand else MD_EP
    shown = 0
    for c in sorted(cu2, key=lambda c: -cu2[c]):
        eps = sorted([e for e in ep_rows if e["coin"] == c], key=lambda e: e["start"])
        offb = int((G.sel & (C["ep"] < 0) & (G.coin == c)).sum())
        otr = C["tout"][G.coin[C["tout"]] == c]
        out.append(f"| **{syms[c]}**: {len(eps)} episodes, {sum(e['usd'] > 0 for e in eps)} positive, Σ $ {usd(cu2[c])}; out-of-episode bursts {offb} · trades {len(otr)} · Σ $ "
                   f"{usd(r['net'][otr].sum() * POS / 1e4 if len(otr) else 0.0)} | | | | | | | | | |")
        for e in eps:
            if shown >= cap:
                break
            out.append(f"| {stamp(e['start'])} | {e['length_min']:.0f} | {fm(e['tval'], '{:.2f}')} | {e['n']} | {usd(e['usd'])} | {e['win_n']} · {usd(e['win_usd'])} | {e['stop_n']} · {usd(e['stop_usd'])} | "
                       f"{e['small_n']} · {usd(e['small_usd'])} | {usd(e['mpp_usd'])} · {fm(e['mpp_best'])} | {e['stops_row']} |")
            shown += 1
        if shown >= cap:
            out.append(f"| … {len(ep_rows) - shown} more episodes in the csv | | | | | | | | | |")
            break
    # 5 best / 5 worst trade by trade
    srt = sorted(ep_rows, key=lambda e: -e["usd"])
    best5 = srt[:5]
    worst5 = [e for e in srt[::-1][:5] if e not in best5]
    for lab, es in (("best", best5), ("worst", worst5)):
        for rank, e in enumerate(es, 1):
            out.append(f"\n**{lab} episode {rank} — {syms[e['coin']]} {stamp(e['start'])}, {e['n']} trades, Σ $ print {usd(e['usd'])}**\n")
            out.append("| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |")
            out.append("|---|---|---|---|---|---|---|")
            for i in e["idx"][:10]:
                out.append(f"| {stamp(r['t_e'][i])}:{int(r['t_e'][i] // 1000 % 60):02d} | {'long' if G.d[i] > 0 else 'short'} | {('take', 'stop', 'opp. burst', 'stall', 'cap 30 min')[int(r['kind'][i]) - 1]} | "
                           f"{fm(r['gross'][i])} | {fm(r['net'][i])} | {fm(r['mpp_x'][i])} · {fm(r['tmpp_x'][i], '{:.0f}')} | {usd(r['net'][i] * POS / 1e4)} |")
            if e["n"] > 10:
                out.append(f"| … {e['n'] - 10} more trades | | | | | | |")
    return out


def main(src, dst, bysrc="/data/tk979/fills4-bysrc.npz", cd="/data/tk979/tk977-cd.txt"):
    t0 = time.time()
    A, syms, lost = load(src)
    BY = load_by(bysrc)
    fresh = fresh_mask(A, syms, cd)
    R = analyze(A, syms, BY, fresh)
    R["lost"] = lost
    render(R, dst, src)
    print(f"read_ev: {len(syms)} coins, {len(A['src'])} records, md → {dst}, {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], *a[3:5])
