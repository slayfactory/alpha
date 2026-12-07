#!/usr/bin/env python3
"""TK-932 books (PS-1202 «Books»): spot + futures full L2 (CryptoHFTData) around the spot закол and the futures entry.

  CRYPTOHFTDATA_API_KEY=… python3 books.py <events.csv of report.py> <rawdir> <outdir>

Per event (entries from 2025-06-28): t_w = the ms of the lowest spot trade of the episode (spot tick store; A: minutes [m, m2],
E1: minutes [m − 4, m]); t_e = the futures entry ms (engine). Books: futures replayed from the hour start of (t − 60 min)
(hour snapshots reset the book, `l2.Book`), spot from the hour start of (t − 120 min) (spot files carry only diffs → a «warm»
book: a level never changed since the replay start is missing; chain U = previous u + 1 checked, a break is logged).
States at t − 5 s and t + 60 s for t ∈ {t_w, t_e}, both markets; band 1 % of the level (spot L_s, futures L) on each side.
Wall = one level with $ ≥ 3 × the mean $ of the band side's levels and ≥ 10 % of the side's $. Wick hit a wall = a spot bid wall
at t_w − 5 s priced in [spot wick low × (1 − 5 bp), L_s]. Emptiness = no bid wall and bid / (bid + ask) < 0,4.
Raw hour files are deleted after each coin. Output: <outdir>/books.csv, <outdir>/series/<event>.npz (2-s depth series ±60 s around t_w).
"""
import collections
import csv
import datetime as dt
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
sys.path.insert(0, os.path.join(HERE, "..", "tk911"))
import chft  # noqa: E402
import l2  # noqa: E402
import nested as N  # noqa: E402
import tick as TK  # noqa: E402

H = 3_600_000
BAND = 0.01
START = "2025-06-28"
MAP = "/data/spot/list/map.tsv"


def spot_map():
    mp = {}
    for line in open(MAP):
        f, s, how = line.rstrip("\n").split("\t")
        if s != "-":
            mp[f] = (s, 1000 if how == "prefix" else 1)
    return mp


def hname(t):
    x = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc)
    return x.date().isoformat(), x.hour


class Replay:
    """one market of one coin: hour files downloaded on demand, book replayed forward; states queried in increasing time."""

    def __init__(self, mk, sym, raw, start):
        self.mk, self.sym, self.raw = mk, sym, raw
        self.book = l2.Book()
        self.h = start // H * H
        self.cur = None
        self.missing, self.chain_breaks, self.bytes, self.paths = [], 0, 0, []
        self.last_u = None

    def _load(self, h):
        d, hh = hname(h)
        p = f"{self.raw}/{self.mk}-{self.sym}-{d}-{hh:02d}.pq"
        if not os.path.exists(p):
            st, n = chft.fetch(self.sym, d, hh, "orderbook", p, mk=self.mk)
            if st != "ok":
                self.missing.append(f"{d}-{hh:02d}:{st}")
                return None
            self.bytes += n
        self.paths.append(p)
        x = l2.load(p)
        if self.mk == "binance_spot":
            t = chft.read(p, ["first_update_id", "final_update_id"])
            U = t.column("first_update_id").to_numpy(zero_copy_only=False)
            u = t.column("final_update_id").to_numpy(zero_copy_only=False)
            starts = np.r_[True, u[1:] != u[:-1]]
            Us, us = U[starts], u[starts]
            if self.last_u is not None and len(Us) and Us[0] != self.last_u + 1:
                self.chain_breaks += 1
            self.chain_breaks += int(np.sum(Us[1:] != us[:-1] + 1))
            if len(us):
                self.last_u = int(us[-1])
        return x

    def at(self, t):
        """book state just before ms t."""
        while True:
            if self.cur is None:
                if self.h > t:
                    break
                self.cur = self._load(self.h)
                if self.cur is None:
                    self.book = l2.Book()  # a missing hour: the book restarts empty (flagged)
                    self.h += H
                    continue
            self.book.run(self.cur, until=t)
            if self.cur["_i"] < len(self.cur["t"]) or self.h + H > t:
                break
            self.cur = None
            self.h += H
        return self.book

    def cleanup(self):
        for p in set(self.paths):
            if os.path.exists(p):
                os.remove(p)


def sides(book, P):
    b = [(p, q * p) for p, q in book.b.items() if P * (1 - BAND) <= p <= P]
    a = [(p, q * p) for p, q in book.a.items() if P <= p <= P * (1 + BAND)]
    return b, a


def wall(levels):
    if not levels:
        return None
    tot = sum(v for _, v in levels)
    mean = tot / len(levels)
    p, v = max(levels, key=lambda x: x[1])
    return (p, v) if v >= 3 * mean and v >= 0.1 * tot else None


def walls(levels):
    """every level that qualifies as a wall (not only the largest)."""
    if not levels:
        return []
    tot = sum(v for _, v in levels)
    mean = tot / len(levels)
    return [(p, v) for p, v in levels if v >= 3 * mean and v >= 0.1 * tot]


def metrics(book, P):
    b, a = sides(book, P)
    bs, as_ = sum(v for _, v in b), sum(v for _, v in a)
    bb, ba = book.best()
    wb, wa = wall(b), wall(a)
    wl = walls(b)
    return dict(walls_b=";".join(f"{p:.10g}:{v:.0f}" for p, v in wl), bid=bs, ask=as_, imb=bs / (bs + as_) if bs + as_ > 0 else float("nan"), nb=len(b), na=len(a),
                wall_b_px=wb[0] if wb else "", wall_b_usd=wb[1] if wb else "", wall_a_px=wa[0] if wa else "", wall_a_usd=wa[1] if wa else "",
                best_bid=bb or "", best_ask=ba or "")


def grid(book, P):
    """$ per 5-bp bucket from −100 to +100 bp of P: bids negative side, asks positive side."""
    g = np.zeros(40)
    for p, q in book.b.items():
        k = int(np.floor((p / P - 1) * 1e4 / 5)) + 20
        if 0 <= k < 40:
            g[k] += p * q
    for p, q in book.a.items():
        k = int(np.floor((p / P - 1) * 1e4 / 5)) + 20
        if 0 <= k < 40:
            g[k] -= p * q
    return g


def main(evf, raw, out):
    os.makedirs(raw, exist_ok=True)
    os.makedirs(f"{out}/series", exist_ok=True)
    mp = spot_map()
    t0 = {w: t for _, w, t, *_ in N.windows()}
    wins = {w: (lo, hi, d) for _, w, _, lo, hi, d, _ in N.windows()}
    ev, seen = [], set()
    for r in csv.DictReader(open(evf)):
        k = (r["kind"], r["sym"], r["w"], r["sig_min"])
        if r["sig_utc"][:10] < START or k in seen:
            continue
        seen.add(k)
        ev.append(r)
    eng = {}
    rows = []
    for r in sorted(ev, key=lambda r: (r["sym"], r["sig_utc"])):
        sym, w = r["sym"], r["w"]
        base = N.ms(t0[w])
        if (w, r["cell"]) not in eng:
            lo, hi, d = wins[w]
            eng[(w, r["cell"])] = {(t["sym"], t["sig_min"]): t for t, _ in N.trades_of(d, r["cell"], base, lo, hi, w)}
        t = eng[(w, r["cell"])][(sym, r["sig_min"])]
        te = base + int(t["entry_ms"])
        sp, mult = mp[sym]
        a, b = (int(r["m"]), int(r["m2"])) if r["kind"] == "A" else (int(r["m"]) - 4, int(r["m"]))
        ta, tb = base + a * 60000, base + (b + 1) * 60000
        tape = TK.Tape("spot", sp)
        tw = low = None
        for dd in sorted({ta // 86_400_000, (tb - 1) // 86_400_000}):
            x = tape.day(dd)
            if x is None:
                continue
            ts, ps = x[0], x[1]
            sel = (ts >= ta) & (ts < tb)
            if sel.any():
                i = np.argmin(np.where(sel, ps, np.iinfo(np.int64).max))
                if low is None or ps[i] < low:
                    low, tw = int(ps[i]), int(ts[i])
        Ls = float(r["Ls"]) / mult / 1e8
        L = float(r["L"]) / 1e8
        o = dict(kind=r["kind"], D=r["D"], cell=r["cell"], sym=sym, spot=sp, sig_utc=r["sig_utc"], line=r["line"], usd=r["usd"],
                 t_w=tw or "", t_e=te, wick_low=(low / 1e8) if low else "", Ls=Ls, L=L)
        if tw is None:
            o["status"] = "no spot tick"
            rows.append(o)
            continue
        qs = sorted({tw - 5000, tw + 60000, te - 5000, te + 60000})
        series_t = list(range(tw - 60000, tw + 60001, 2000))
        res = {}
        for mk, s_, P, back in (("binance_spot", sp, Ls, 120), ("binance_futures", sym, L, 60)):
            rp = Replay(mk, s_, raw, min(qs[0], series_t[0]) - back * 60000)
            snaps, ser = {}, []
            for q in sorted(set(qs) | set(series_t)):
                bk = rp.at(q)
                if q in qs:
                    snaps[q] = metrics(bk, P)
                if q in series_t:
                    bb, ba = bk.best()
                    ser.append((grid(bk, P), bb or 0.0, ba or 0.0))
            res[mk] = (snaps, ser, rp.missing, rp.chain_breaks + len(rp.book.gaps), rp.bytes)
            rp.cleanup()
        tag = f"{r['kind']}-{sym}-{r['sig_utc'][:10]}"
        np.savez_compressed(f"{out}/series/{tag}.npz", t=np.array(series_t) - tw,
                            spot=np.array([g for g, _, _ in res["binance_spot"][1]]), fut=np.array([g for g, _, _ in res["binance_futures"][1]]),
                            spot_bbo=np.array([(b_, a_) for _, b_, a_ in res["binance_spot"][1]]) / Ls - 1,
                            fut_bbo=np.array([(b_, a_) for _, b_, a_ in res["binance_futures"][1]]) / L - 1, wick=(low / 1e8) / Ls - 1)
        for mk, nm in (("binance_spot", "s"), ("binance_futures", "f")):
            snaps, _, miss, gaps, nb = res[mk]
            o[f"{nm}_missing"], o[f"{nm}_gaps"], o[f"{nm}_bytes"] = ";".join(miss), gaps, nb
            for q, lab in ((tw - 5000, "w_pre"), (tw + 60000, "w_post"), (te - 5000, "e_pre"), (te + 60000, "e_post")):
                for kk, v in snaps[q].items():
                    o[f"{nm}_{lab}_{kk}"] = v
        wl = [tuple(map(float, x.split(":"))) for x in o["s_w_pre_walls_b"].split(";") if x]
        hit = [x for x in wl if (low / 1e8) * (1 - 5e-4) <= x[0] <= Ls]
        o["wall_hit"] = int(bool(hit))
        o["wall_hit_px_bp"] = f"{(hit[0][0] / Ls - 1) * 1e4:+.1f}" if hit else ""
        o["wall_hit_usd"] = f"{max(v for _, v in hit):.0f}" if hit else ""
        o["empty"] = int(not wl and o["s_w_pre_imb"] == o["s_w_pre_imb"] and o["s_w_pre_imb"] < 0.4)
        o["status"] = "ok" if not o["s_missing"] and not o["f_missing"] else "missing hour"
        rows.append(o)
        print(tag, o["status"], "wall_hit", o["wall_hit"], "empty", o["empty"], flush=True)
    keys = []
    for r in rows:
        keys += [c for c in r if c not in keys]
    with open(f"{out}/books.csv", "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=keys)
        wr.writeheader()
        wr.writerows(rows)
    print("events", len(rows))


if __name__ == "__main__":
    main(*sys.argv[1:])
