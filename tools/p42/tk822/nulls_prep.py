#!/usr/bin/env python3
"""TK-822 T6 (PS-1117): entry files of the nulls N1-N3 for `breakout tick --ext-entries` (header id,sym,sig_ms,side,lp_e8).

Every null entry keeps the geometry of its R2 trade: r = (p0 - L) / L, p0 = the accepted proxy price of lot 1 (order log, e1 place),
L = the level (short-setup.csv zone_near). The null signal sits on a print of the entry side (so the 5 ms `Stale` rule of the
engine sees the same thing as at a real signal) and the pseudo-level is at the same relative distance from that print.
  N1  same coin, signal moved by D in {-60,-30,-15,+15,+30,+60} min -> first seller print at or after the moved moment (<= 10 min);
      one file per D (n1_0 .. n1_5): entries of one file do not compete in the portfolio with the other shifts of the same trade.
  N2  same moment, another coin of the window list that passes the R2 sensors on minute t-1 (NATR(30) >= 0.4 %, turnover 1 h >= 0.6 M$,
      24 h >= 20 M$, raw 1 m klines), 12 coins per trade drawn equiprobably (seed 822) among those with a seller print within 60 s;
      one file per draw slot (n2_0 .. n2_11).
  N3  same coin and moment, side long: first buyer print at or after the signal (<= 60 s), level mirrored above the price.
Output: /data/p42-tk822/nulls/<win>/{n1_k,n2_j,n3}.csv and /data/p42-tk822/nulls/map.csv (id -> trade, slot). id = trade index * 100 + slot.
"""
import collections
import os
import sys
from multiprocessing import Pool

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(__file__))
sys.path.insert(0, "/data/p42-tk816/code")
import lib822 as L
import lots as LT
import tape as tape_mod  # noqa: E402

BASE = "/data/p42-tk822/base"
OUT = "/data/p42-tk822/nulls"
KL = "/data/p42-tk621"
DAY, MIN = 86_400_000, 60_000
SHIFTS = [-60, -30, -15, 15, 30, 60]
N2_K = 12
SY = {**{f"m0{i}": f"/data/p42-tk700/universe/m0{i}.txt" for i in range(1, 7)}, "wa": f"{KL}/wa/symbols-crypto.txt", "wb": f"{KL}/wb/symbols-crypto.txt",
      "wc": "/data/p42-tk790/syms-wc.txt", "n1": "/data/p42-tk790/syms-n1.txt"}


class TapeLRU:
    def __init__(self, cap=300):
        self.d, self.cap = collections.OrderedDict(), cap

    def day(self, sym, d):
        k = (sym, d)
        if k in self.d:
            self.d.move_to_end(k)
            return self.d[k]
        v = tape_mod.read_day(sym, d)
        if v is None:
            v = tape_mod.read_day_zip(sym, d)
        if v is not None:
            v = (v[0], v[1], np.asarray(v[3], bool))
        self.d[k] = v
        while len(self.d) > self.cap:
            self.d.popitem(last=False)
        return v

    def first_print(self, sym, t_abs, seller, wait_ms):
        """First print of the aggressor side (seller: bm = True) with t_abs <= time <= t_abs + wait_ms -> (ms, px_e8) or None."""
        end = t_abs + wait_ms
        for d in range(t_abs // DAY, end // DAY + 1):
            v = self.day(sym, d)
            if v is None:
                continue
            t, px, bm = v
            i0, i1 = np.searchsorted(t, t_abs, "left"), np.searchsorted(t, end, "right")
            m = np.flatnonzero(bm[i0:i1] == seller)
            if len(m):
                return int(t[i0 + m[0]]), int(px[i0 + m[0]])
        return None


def load_kday(a):
    """One UTC day of raw 1 m klines of the window coins -> (h, l, c, qv) float64 [n, 1440], zeros = no bar."""
    w, date, syms = a
    n = len(syms)
    h, lo, c, qv = (np.zeros((n, 1440)) for _ in range(4))
    base = pd.Timestamp(date).value // 1_000_000
    for i, s in enumerate(syms):
        p = f"{KL}/{w}/klines/{s}/{date}.csv"
        if not os.path.exists(p):
            continue
        with open(p, "rb") as f:
            head = f.read(1)
        df = pd.read_csv(p, header=None if head.isdigit() else 0, usecols=[0, 2, 3, 4, 7])
        df.columns = ["t", "h", "l", "c", "qv"]
        m = ((df.t.values.astype("int64") - base) // MIN).astype(int)
        ok = (m >= 0) & (m < 1440)
        m = m[ok]
        h[i, m], lo[i, m], c[i, m], qv[i, m] = df.h.values[ok], df.l.values[ok], df.c.values[ok], df.qv.values[ok]
    return w, date, (h, lo, c, qv)


def sensors(prev, cur, j):
    """R2 sensors on the closed minute with index j of the 2-day array (prev day + day): eligible mask over the coins."""
    h, lo, c, qv = (np.concatenate([a, b], axis=1)[:, : j + 1] for a, b in zip(prev, cur))
    pres = c > 0
    idx = np.where(pres, np.arange(j + 1)[None, :], -1)
    last = np.maximum.accumulate(idx, axis=1)
    prev_i = np.concatenate([np.full((len(c), 1), -1), last[:, :-1]], axis=1)
    pc = np.where(prev_i >= 0, np.take_along_axis(c, np.maximum(prev_i, 0), axis=1), 0.0)
    a, b = j - 29, j + 1
    tr = (h - lo)[:, a:b]
    pcw = pc[:, a:b]
    tr = np.where(pcw > 0, np.maximum(tr, np.maximum(np.abs(h[:, a:b] - pcw), np.abs(lo[:, a:b] - pcw))), tr)
    tr = np.where(pres[:, a:b], tr, 0.0)
    k = pres[:, a:b].sum(axis=1)
    with np.errstate(divide="ignore", invalid="ignore"):
        natr = np.where((k * 2 >= 30) & pres[:, j], tr.sum(axis=1) / (k * c[:, j]), -1.0)
    t1h = qv[:, j - 59: b].sum(axis=1)
    t24 = qv[:, j - 1439: b].sum(axis=1)
    return (natr >= 0.004) & (t1h >= 0.6e6) & (t24 >= 20e6), natr, t1h, t24


def main():
    trades = L.load_trades(BASE)
    order = {w: i for i, w in enumerate(L.WIN)}
    trades["wo"] = trades.win.map(order)
    trades = trades.sort_values(["wo", "sig_ms", "sym"], kind="stable").reset_index(drop=True)
    fr = []
    for w in L.WIN:
        df = pd.read_csv(f"{BASE}/{w}/r2/short-orders.csv", keep_default_na=False)
        df["win"] = w
        fr.append(df)
    orders = pd.concat(fr, ignore_index=True)
    e1 = orders[(orders.role == "e1") & (orders.event == "place")].drop_duplicates(LT.KEY).set_index(LT.KEY).px_e8.astype("int64")
    setup = LT.load_setup(BASE)
    lvl = setup[setup.role == "zone_near"].drop_duplicates(LT.KEY).set_index(LT.KEY).px_e8.astype("int64")
    tp = TapeLRU()
    rng = np.random.default_rng(822)
    rows = []  # null, slot, id, win, trade, sym, sig_ms, side, lp_e8, p_e8, r
    stat = collections.Counter()
    own_ok = []
    n_elig = []
    for w in L.WIN:
        tw = trades[trades.win == w]
        if tw.empty:
            continue
        z = L.t0_ms(w)
        syms = open(SY[w]).read().strip().split(",")
        si = {s: i for i, s in enumerate(syms)}
        days = sorted({d for a in tw.sig_ms_ep for d in (a // DAY - 1, a // DAY)})
        with Pool(6) as pool:
            kd = {date: v for _, date, v in pool.imap_unordered(load_kday, [(w, tape_mod.day_date(d), syms) for d in days], chunksize=2)}
        for tr in tw.itertuples():
            ti = tr.Index
            k = (tr.win, tr.sym, tr.sig_ms)
            lp, p0, sig = int(lvl.loc[k]), int(e1.loc[k]), int(tr.sig_ms_ep)
            r = (p0 - lp) / lp
            # N1
            for s, dm in enumerate(SHIFTS):
                hit = tp.first_print(tr.sym, sig + dm * MIN, True, 600_000)
                if hit is None:
                    stat["n1_no_print"] += 1
                    continue
                rows.append(("n1", s, ti * 100 + s, w, ti, tr.sym, hit[0] - z, "short", int(round(hit[1] / (1 + r))), hit[1], r))
            # N3
            hit = tp.first_print(tr.sym, sig, False, 60_000)
            if hit is None:
                stat["n3_no_print"] += 1
            else:
                rows.append(("n3", 0, ti * 100 + 50, w, ti, tr.sym, hit[0] - z, "long", int(round(hit[1] / (1 - r))), hit[1], r))
            # N2
            d, j = sig // DAY, 1440 + (sig % DAY) // MIN - 1
            el, natr, t1h, t24 = sensors(kd[tape_mod.day_date(d - 1)], kd[tape_mod.day_date(d)], j)
            if tr.sym in si:
                own_ok.append(bool(el[si[tr.sym]]))
                if not el[si[tr.sym]]:
                    stat["own_coin_fails_my_sensors"] += 1
                    if stat["own_coin_fails_my_sensors"] <= 8:
                        i = si[tr.sym]
                        print("own coin fails:", w, tr.sym, tr.sig_ms, "natr", round(float(natr[i]) * 100, 4), "t1h M$", round(t1h[i] / 1e6, 3), "t24 M$", round(t24[i] / 1e6, 2), flush=True)
            cand = [s for s in np.asarray(syms)[el] if s != tr.sym]
            n_elig.append(len(cand))
            got = 0
            for ci in rng.permutation(len(cand)):
                hit = tp.first_print(cand[ci], sig, True, 60_000)
                if hit is None:
                    stat["n2_candidate_no_print"] += 1
                    continue
                rows.append(("n2", got, ti * 100 + 10 + got, w, ti, cand[ci], hit[0] - z, "short", int(round(hit[1] / (1 + r))), hit[1], r))
                got += 1
                if got == N2_K:
                    break
            if got < N2_K:
                stat["n2_short_of_12"] += 1
        print(w, "trades", len(tw), "rows", len(rows), dict(stat), flush=True)
    m = pd.DataFrame(rows, columns=["null", "slot", "id", "win", "trade", "sym", "sig_ms", "side", "lp_e8", "p_e8", "r"])
    m = m.merge(trades[["sym", "sig_ms", "period", "win"]].rename(columns={"sym": "sym_orig", "sig_ms": "sig_ms_orig"}).assign(trade=trades.index), on=["trade", "win"])
    os.makedirs(OUT, exist_ok=True)
    m.to_csv(f"{OUT}/map.csv", index=False)
    for (w, null, slot), g in m.groupby(["win", "null", "slot"]):
        os.makedirs(f"{OUT}/{w}", exist_ok=True)
        name = "n3" if null == "n3" else f"{null}_{slot}"
        g.sort_values(["sig_ms", "id"])[["id", "sym", "sig_ms", "side", "lp_e8"]].to_csv(f"{OUT}/{w}/{name}.csv", index=False)
    print("rows per null:", m.groupby("null").size().to_dict(), "| trades", len(trades), "| own coin passes my sensors:", sum(own_ok), "of", len(own_ok))
    print("eligible coins per trade: median", float(np.median(n_elig)), "min", int(np.min(n_elig)), "max", int(np.max(n_elig)), "|", dict(stat))


if __name__ == "__main__":
    main()
