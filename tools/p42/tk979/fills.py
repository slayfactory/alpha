#!/usr/bin/env python3
"""TK-979 critic G1: the print fills of v2.py vs a book walk at 2 500 $ on the TK-956 stores (price differences only, no outcome).

  fills.py <n coin-days> <out.json> [x_star $]

Coin-days: a seeded sample of the TK-977 coin-days that have a TK-956 store (book + own prints; `/box/alpha/tk956/store/<sym>/<day>.t956`)
and ≥ 30 minutes at NATR(30) ≥ 1 % (bars only).
Moments: the v2.py decision moments of the coin-day at NATR(30) ≥ 1 % — V2 primary (W 60, Z 100), tape triggers at X* inside the zone,
pool moments — each traded by `v2.trade` exactly as in the batch (cell P), then
  entry   print fill = v2's E250 price; book = walk 2 500 $ (notional) on the print-adjusted book at t0 + 250 ms (`tk977/book_q.queries`,
          mode 0); not enough depth / crossed book → «no depth» (counted, not in the mean).
  exit    stop / time exit of cell P (take = maker limit, not walked): print fill = v2's exit print; book = walk the entry quantity on the
          other side at the time of that print (mode 1; remainder priced at the worst stored level / worst print of 10 s, as TK-977).
bias bps (adverse > 0, q-space): entry = d · (book − print) / print · 1e4; exit = d · (print − book) / print · 1e4.
Out: per NATR band (1–2 / ≥ 2 %) × tick band (TICK_B edges, bps) × moment kind: n, mean, p90, no-depth share (+ raw rows .npy); the reader's
adjustment json (make_adj: mean and p90 per band with the H2 fallback; read.py subtracts «in» always, «out» on stop / sharp / time exits).
"""
import datetime as dt
import json
import os
import sys
import zlib

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
sys.path.insert(0, os.path.join(HERE, "..", "tk977"))
import pack  # noqa: E402
import v2 as V  # noqa: E402
from book_q import queries  # noqa: E402
from ticks import Ticks  # noqa: E402

STORE = os.environ.get("TK979_STORE", "/box/alpha/tk956/store")
CDS = os.environ.get("TK979_CD", "/data/tk979/tk977-cd.txt")
TICK_B = (1.0, 2.0, 5.0)          # tick bands, bps: < 1 / 1–2 / 2–5 / ≥ 5 (read.py uses the same edges for the adjustment)
NATR_B = (2.0,)
H = 3_600_000
TAKERS = tuple(i for i, e in enumerate(V.ENTS) if not e[2])     # taker entries (a limit fills at its own price: no book walk)


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def store_arrays(path):
    """As tk977/run.py store_arrays (book rows, anchors, own prints) + the unverified spans / trade-id holes."""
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
        bad.append((d0 - H, d0 + 25 * H))
    return A, dict(d0=d0, t_hi=d0 + 24 * H, bad=bad)


def clean(a, b, S):
    if a < S["d0"] or b > S["t_hi"]:
        return False
    return not any(a <= y and b >= x for x, y in S["bad"])


def moments(sym, P, tk, a, xi):
    """(t_from, src, m, d, lq_abs) of the coin-day a: V2 primary, tape triggers at X*, pool — as v2.cmd_run (NATR ≥ 1 % only)."""
    m0, o, h, l, c, ok, nat, LV, m_lo, m_hi = P
    out = []
    lo, hi = a * V.D - m0, (a + 1) * V.D - m0
    for m, d, w, z, lp, _li in V.v2_events(c, h, l, ok, nat, LV, max(m_lo, lo), min(m_hi, hi)).tolist():
        if w == 60 and z == 100 and nat[m] >= V.HV:
            out.append(((m + m0) * 60_000, 0, m, d, lp))
    v = tk.day(int(a))
    if v is None:
        return out
    t, p, ag, usd, _tick = v
    mins = t // 60_000 - m0
    CM = V.cand_minutes(h, l, ok, nat, LV, max(m_lo, lo), min(m_hi, hi))
    for d in (1, -1):
        lq, _idx, _valid = LV[60][d]
        q = p * d
        agd = (ag * d).astype(np.int8)
        cm = CM[d]
        for k in V.tape(t, q, agd, usd, V.XS[xi], V.TAPE_WIN, V.TAPE_GAP):
            m = int(mins[k])
            if 0 <= m < len(cm) and cm[m] and V.ZLO <= (q[k] - lq[m]) / abs(lq[m]) * 1e4 <= V.BEYOND:
                out.append((int(t[k]), 1, m, d, int(round(abs(lq[m])))))
        rng = np.random.default_rng(zlib.crc32(f"{sym}|{a}|{d}".encode()))
        for m in np.flatnonzero(cm[lo:hi]) + lo:
            if zlib.crc32(f"{sym}|{m + m0}|{d}".encode()) % V.SUB_POOL:
                continue
            out.append((int((m + m0) * 60_000 + rng.integers(0, 60_000)), 2, int(m), d, int(round(abs(lq[m])))))
    out.sort()
    return out


def bysrc(R, path, nb_=2000):
    """Critic review 4 S1: the book − print bias per entry variant × event type (src) — mean entry bias, mean market-exit bias — and
    their bootstrap over the G1 coin-days (the same draws for every src of a variant, so Δ src 1 − src 2 keeps the correlation).
    → npz: keys e<k>_s<src> = array (nb_ + 1, 2): row 0 the point estimate, rows 1… the draws (b_in, b_out);
    n_e<k>_s<src> = [entry moments, entry coin-days, market-exit moments, market-exit coin-days] (review 5 W5)."""
    rng = np.random.default_rng(97904)
    cd = np.unique(R[:, 9].astype(np.int64), return_inverse=True)[1].ravel() if len(R) else np.zeros(0, np.int64)  # review 5 nit: 0-based
    ncd = int(cd.max()) + 1 if len(cd) else 0
    W = np.vstack([np.ones(ncd)] + [np.bincount(rng.integers(0, ncd, ncd), None, ncd) for _ in range(nb_)])
    out = {}
    for e in np.unique(R[:, 8]).astype(int):
        for sc in (0, 1, 2):
            res = np.full((nb_ + 1, 2), np.nan)
            cnt = np.zeros(4, np.int64)                       # review 5 W5: measured moments / coin-days, entry then market exit
            for col, sel in ((0, (R[:, 8] == e) & (R[:, 0] == sc) & np.isfinite(R[:, 5])),
                             (1, (R[:, 8] == e) & (R[:, 0] == sc) & (R[:, 4] >= 2) & np.isfinite(R[:, 6]))):
                if not sel.any():
                    continue
                v = R[sel, 5 + col]
                cnt[2 * col], cnt[2 * col + 1] = int(np.isfinite(v).sum()), len(np.unique(cd[sel]))
                sv = np.bincount(cd[sel], v, ncd)
                cv = np.bincount(cd[sel], None, ncd)
                res[:, col] = (W @ sv) / np.maximum(W @ cv, 1e-9)
            out[f"e{e}_s{sc}"] = res
            out[f"n_e{e}_s{sc}"] = cnt
    np.savez(path, **out)


def make_adj(R, nb, tb):
    """Reader adjustment (critic G1 + H2): per NATR band × tick band the mean (and p90 = the pessimistic row) of the entry bias and of
    the market-exit bias; a band with < 30 measured moments → its NATR band pooled over tick bands → the overall value; `lvl` says which."""
    adj = {"tick_edges": TICK_B, "natr_edges": NATR_B}
    for side, col, sel in (("in", 5, np.ones(len(R), bool)), ("out", 6, R[:, 4] >= 2)):
        for stat in ("", "_p90"):
            adj[side + stat] = {}
        adj[side + "_lvl"] = {}
        for b1 in range(len(NATR_B) + 1):
            for b2 in range(len(TICK_B) + 1):
                for lvl, m in (("band", (nb == b1) & (tb == b2)), ("natr band", nb == b1), ("overall", np.ones(len(R), bool))):
                    x = R[m & sel, col]
                    x = x[np.isfinite(x)]
                    if len(x) >= 30 or lvl == "overall":
                        k = f"{b1}|{b2}"
                        adj[side][k] = float(x.mean()) if len(x) else None
                        adj[side + "_p90"][k] = float(np.percentile(x, 90)) if len(x) else None
                        adj[side + "_lvl"][k] = f"{lvl} (n {len(x)})"
                        break
    return adj


def main(n_cd, out_path, x_star=12500.0):
    xi = V.XS.index(x_star)
    cds = sorted(tuple(ln.split("/")) for ln in open(CDS).read().split())
    elig = []                                   # coin-days with a store and ≥ 30 minutes at NATR(30) ≥ 1 % (bars only, no outcome)
    for sym in sorted({s for s, _ in cds}):
        days = [d for s, d in cds if s == sym and os.path.exists(f"{STORE}/{s}/{d}.t956")]
        if not days:
            continue
        P = V.prep(sym)
        m0, nat = P[0], P[6]
        for d in days:
            a = V.aday(dt.date.fromisoformat(d))
            seg = nat[max(a * V.D - m0, 0):max((a + 1) * V.D - m0, 0)]
            if np.sum(seg >= V.HV) >= 30:
                elig.append((sym, d))
    rng = np.random.default_rng(9791)
    pick = sorted(elig[i] for i in rng.choice(len(elig), size=min(n_cd, len(elig)), replace=False))
    print(f"eligible coin-days {len(elig)} of {len(cds)}; picked {len(pick)}", flush=True)
    rows = []          # src, natr, tick_bps, d, kind, bias_in, bias_out, flag_out
    used, skipped = 0, {}
    prep = {}
    for sym, day in pick:
        sp = f"{STORE}/{sym}/{day}.t956"
        if not os.path.exists(sp):
            skipped["no store"] = skipped.get("no store", 0) + 1
            continue
        if sym not in prep:
            prep.clear()
            prep[sym] = V.prep(sym)
        P = prep[sym]
        a = V.aday(dt.date.fromisoformat(day))
        tk = Ticks(sym, keep=2)
        mo = moments(sym, P, tk, a, xi)
        if not mo:
            skipped["no NATR ≥ 1 % moment"] = skipped.get("no NATR ≥ 1 % moment", 0) + 1
            continue
        A, S = store_arrays(sp)
        nat = P[6]
        tr = []
        for t_from, src, m, d, lp in mo:
            nt = float(nat[m])
            rl = V.trade(tk, t_from, d, lp, nt * 100, zone_z=100 if src == 0 else None, t_to=t_from + 60_000 if src == 0 else None,
                         ents=TAKERS)
            if isinstance(rl, str):
                continue
            for r in rl:
                if isinstance(r, str):
                    continue
                e, r = r
                if src == 2 and not (V.ZLO <= r["dist0"] <= V.BEYOND and r["t0"] - t_from <= 60_000):
                    continue
                kind = int(r["kind"][0])
                # kind ≤ 0 (take limit ≤ entry / path too short): the entry is still measured (critic review 3 R1), no exit
                t_x = r["t_e"] + int(r["off"][0]) if kind > 0 else r["t_e"]
                if not clean(r["t0"], t_x + 1, S):
                    skipped["store span"] = skipped.get("store span", 0) + 1
                    continue
                pe = abs(r["qe"]) / 1e8
                px_x = abs(r["qe"] + r["g"][0] * abs(r["qe"]) / 1e4) / 1e8
                tr.append((r["t0"] + V.ENTS[e][1], t_x, d, pe, px_x, kind, src, nt, r["tick_bps"], e))
        if not tr:
            continue
        used += 1
        T = np.array(tr, np.float64)
        n = len(T)
        qty = 2500.0 / T[:, 3]
        ex = (T[:, 5] >= 2)                                       # stop / sharp / time: a market exit
        qt = np.r_[T[:, 0], T[ex, 1]].astype(np.int64)
        qdir = np.r_[T[:, 2], -T[ex, 2]].astype(np.int64)
        qmode = np.r_[np.zeros(n), np.ones(ex.sum())].astype(np.int64)
        qamt = np.r_[np.full(n, 2500.0), qty[ex]].reshape(-1, 1)
        o = np.argsort(qt, kind="stable")
        res = queries(A["bt"], A["bk"], A["bq"], A["bbid"], A["rs"], A["at"], A["alo"], A["ahi"], A["px"], A["koff"], A["tr_t"],
                      A["tr_k"], A["tr_q"], A["tr_sell"], A["tr_p"], qt[o], qdir[o], qmode[o], np.ascontiguousarray(qamt[o]),
                      np.full(len(qt), -1, np.int64), np.zeros(len(qt), np.int64))
        inv = np.empty_like(o)
        inv[o] = np.arange(len(o))
        avg, flag = res[3][inv, 0], res[4][inv, 0]
        b_in = T[:, 2] * (avg[:n] - T[:, 3]) / T[:, 3] * 1e4
        b_out = np.full(n, np.nan)
        f_out = np.full(n, -1)
        b_out[ex] = T[ex, 2] * (T[ex, 4] - avg[n:]) / T[ex, 4] * 1e4
        f_out[ex] = flag[n:]
        for i in range(n):
            rows.append((T[i, 6], T[i, 7], T[i, 8], T[i, 2], T[i, 5], b_in[i], b_out[i], f_out[i], T[i, 9], used))
        print(f"{sym} {day}: moments {n}", flush=True)
    R = np.array(rows, np.float64).reshape(-1, 10)        # … col 8 entry variant, col 9 coin-day id
    nb = np.digitize(R[:, 1], NATR_B)
    tb = np.digitize(R[:, 2], TICK_B)
    np.save(out_path.replace(".json", "-rows.npy"), R)
    bysrc(R, out_path.replace(".json", "-bysrc.npz"))
    tab = []

    def summ(x):
        f = x[np.isfinite(x)]
        return dict(n=int(len(x)), n_ok=int(len(f)), mean=float(f.mean()) if len(f) else None,
                    median=float(np.median(f)) if len(f) else None,
                    p90=float(np.percentile(f, 90)) if len(f) else None, no_depth=float(1 - len(f) / max(len(x), 1)))
    for b1 in range(len(NATR_B) + 1):
        for b2 in range(len(TICK_B) + 1):
            m = (nb == b1) & (tb == b2) & (R[:, 8] == 0)            # the band table: the 250-ms entry (the read's verdict rows)
            for src in (None, 0, 1, 2):
                mm = m & ((R[:, 0] == src) if src is not None else True)
                e_in = summ(R[mm, 5])
                xo = mm & (R[:, 4] >= 2)
                e_out = summ(R[xo, 6])
                e_out["remainder_priced"] = float((R[xo, 7] >= 1).mean()) if xo.any() else None
                tab.append(dict(natr_band=b1, tick_band=b2, src=src, entry=e_in, exit=e_out))
    adj = make_adj(R[R[:, 8] == 0], nb[R[:, 8] == 0], tb[R[:, 8] == 0])
    for e in TAKERS:                                              # per entry variant: fills-adj-e<k>.json for read.py with TK979_ENT=k
        me = R[:, 8] == e
        if me.any():
            json.dump(make_adj(R[me], nb[me], tb[me]), open(out_path.replace(".json", f"-adj-e{e}.json"), "w"), indent=1)
    json.dump(dict(coin_days=used, skipped=skipped, x_star=x_star, rows=tab, adj=adj), open(out_path, "w"), indent=1)
    json.dump(adj, open(out_path.replace(".json", "-adj.json"), "w"), indent=1)
    lab_n = ("NATR 1–2 %", "NATR ≥ 2 %")
    lab_t = ("tick < 1 bps", "1–2", "2–5", "≥ 5")
    print(f"coin-days used {used}; skipped {skipped}")
    for (src, nm), ei in ((x, e_) for x in ((0, "V2 primary moments"), (1, "tape triggers at X*"), (2, "pool moments")) for e_ in TAKERS):
        for b1 in (None, 0, 1):
            m = (R[:, 0] == src) & (R[:, 8] == ei) & ((nb == b1) if b1 is not None else True)
            e, x = summ(R[m, 5]), summ(R[m & (R[:, 4] >= 2), 6])
            print(f"BY SRC {nm} · {V.ENTS[ei][0]} · {'all NATR' if b1 is None else lab_n[b1]}: entry n {e['n']} mean {e['mean']} median {e['median']} "
                  f"p90 {e['p90']} no-depth {e['no_depth']:.3f} | exit n {x['n']} mean {x['mean']} median {x['median']} p90 {x['p90']}")
    for r in tab:
        if r["src"] is None and r["entry"]["n"]:
            e, x = r["entry"], r["exit"]
            print(f"{lab_n[r['natr_band']]:>10} · {lab_t[r['tick_band']]:>12}: entry n {e['n']} mean {e['mean']} p90 {e['p90']} no-depth "
                  f"{e['no_depth']:.3f} | exit n {x['n']} mean {x['mean']} p90 {x['p90']} remainder {x['remainder_priced']}")


if __name__ == "__main__":
    if sys.argv[1] == "bysrc":                                    # fills.py bysrc <rows.npy> <out.npz>: rebuild from saved rows
        bysrc(np.load(sys.argv[2]), sys.argv[3])
        sys.exit(0)
    main(int(sys.argv[1]), sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else 12500.0)
