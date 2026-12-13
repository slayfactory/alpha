#!/usr/bin/env python3
"""TK-1036 stage M (protocol PS-1378 + amendment): the bracket MODEL of arm B on ticks - 20 readings x 2 entry lines (maker limit / taker band entry), with twins T0 / T2 / N3.
Real events = the 615 base setups of the TK-1029 scan, the R pool (the entry FILL at / after our exit `ext`, decided at the fill moment): break = first print <= L x (1 - D) within 60 min of the lot-0 fill;
the limit L' = floor(L x (1 - d)) sits from break + 4 ms for W min and fills on the first print STRICTLY above L' (maker; engine mk=2 rule) / the taker line sells at the first print >= L' (entry = print x 0.9999, 1 bp slip).
Exit (as the TK-1028 kernel `fp_kernel`): stop trigger = first print >= the stop level (L x 1.005 or L x (1 + NATR)), fill = first EXIT-SIDE print >= trigger + 4 ms (+ 1 bp slip, taker fee); take = limit at entry x (1 - T),
fills on the first print STRICTLY below (maker fee); cap 24 h after the fill (last exit-side print, taker); cutoff Bx = exit at market X s after the fill when the last print is still > entry x 0.997. Stop wins a tie.
Fees VIP 3: maker 1.4 bps, taker 3.5 bps per leg, no rebate; funding NOT included (<= 3 stamps in 24 h). Money: net per unit position x 100 = % of the deposit with position = deposit, no leverage.
Twins on every reading: T0 = month twin (same coin, same month, first print at / after a random moment, 3 draws per R-pool setup, seed 10361); T2 = 25-72 h before the setup (seed 10362); N3 = the shape twin
(`n3.py`, draws stored in n3.json). A twin enters at the first print (maker line: no slip) with the stop distance S and the take of the cell (S from the cell's own L / entry geometry).
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python model.py <retests.csv> <n3.json> <batch1 run root> <out.json> [--smoke N]
"""
import csv
import json
import sys

import numpy as np

import collect as C
import lib as L
import n3 as N3

BP, LAT, H24, H1 = 10_000, 4, 86_400_000, 3_600_000
MAKER, TAKER, SLIP = 1.4e-4, 3.5e-4, 1e-4
INF = 1 << 60
MONTHS = {"2025": 5.0, "2026": 11.0, "all": 16.0}
D_LIST = (30, 100, 200)


def cells():
    out = []
    for nm, d, z in (("B1", 30, 50), ("B2", 30, None), ("B3", 0, 50), ("B4", 0, None)):
        for T in (100, 200, 400):
            out.append(dict(id=f"{nm}x{T // 100}", d=d, W=15, z=z, T=T, cut=None, D=100))
    for X in (30, 60):
        for T in (100, 200, 400):
            out.append(dict(id=f"Bx{X}x{T // 100}", d=30, W=15, z=50, T=T, cut=X, D=100))
    for D in (30, 200):
        out.append(dict(id=f"MDd{D}", d=30, W=15, z=50, T=200, cut=None, D=D))
    return out


def stop_level(L8, z, natr):
    return -(-(L8 * (BP + z)) // BP) if z is not None else L8 + int(np.ceil(L8 * natr))


_memo = {"t": None, "k": {}}


def _pre(t, p, bf, i0, tf):
    """the arrays of the window after the fill (one memo per path and fill index: the 40 cell lines of a path share a handful of fills)."""
    if _memo["t"] is not t:
        _memo["t"], _memo["k"] = t, {}
    if i0 not in _memo["k"]:
        j1 = int(np.searchsorted(t, tf + H24, "left"))
        a = i0 + 1
        if j1 <= a:
            _memo["k"][i0] = None
        else:
            tt, pp, bb = t[a:j1], p[a:j1], bf[a:j1]
            xi = np.flatnonzero(bb)
            _memo["k"][i0] = (tt, pp, bb, np.maximum.accumulate(pp), -np.minimum.accumulate(pp), xi, tt[xi])
    return _memo["k"][i0]


def exit_sim(t, p, bf, i0, e8, stop8, T, cut, fee_in):
    """one short filled at index i0 (price e8): exits on the prints strictly after i0, window = fill + 24 h. Returns (kind, net fraction, offset ms) or None (no print after the fill)."""
    tf = int(t[i0])
    pre = _pre(t, p, bf, i0, tf)
    if pre is None:
        return None
    tt, pp, bb, cmax, ncmin, xi, tx = pre
    iS = int(np.searchsorted(cmax, stop8, "left"))
    tS = int(tt[iS]) if iS < len(tt) else INF
    lvl = (e8 * (BP - T) - 1) // BP
    iT = int(np.searchsorted(ncmin, -lvl, "left"))
    tT = int(tt[iT]) if iT < len(tt) else INF
    tC = INF
    if cut:
        ic = int(np.searchsorted(tt, tf + cut * 1000, "left")) - 1
        if ic >= 0 and pp[ic] > e8 * (BP - 30) // BP:
            tC = tf + cut * 1000

    def market(ts):
        k = int(np.searchsorted(tx, ts + LAT, "left"))
        j = int(xi[k]) if k < len(xi) else len(tt) - 1
        return int(tt[j]), int(pp[j])

    first = min(tS, tT, tC)
    if first >= INF:
        j = int(xi[-1]) if len(xi) else len(tt) - 1
        kind, (to, px) = "time", (int(tt[j]), int(pp[j]))
    elif tS == first:
        kind, (to, px) = "stop", market(tS)
    elif tT == first:
        Tf = T / BP
        return "take", Tf - fee_in - MAKER * (1 - Tf), tT - tf
    else:
        kind, (to, px) = "cut", market(tC)
    c1 = px / e8 * (1 + SLIP)
    return kind, 1 - c1 - fee_in - TAKER * c1, to - tf


def fill_event(t, p, tb, L8, d, W, line):
    """the entry of the retest cell: (index, e8, limit price) or None."""
    Lp = L8 * (BP - d) // BP
    i0 = int(np.searchsorted(t, tb + LAT, "left"))
    i1 = int(np.searchsorted(t, tb + W * 60_000, "right"))
    if i1 <= i0:
        return None
    q = p[i0:i1]
    hit = np.flatnonzero(q > Lp if line == "maker" else q >= Lp)
    if not len(hit):
        return None
    i = i0 + int(hit[0])
    return i, (Lp if line == "maker" else int(p[i]) * (BP - 1) // BP)


def break_of(t, p, ent, L8, D):
    """first print > ent within 60 min of ent with p x BP <= L x (BP - D): its index or None; then the band entry index (first later print >= L x (1 - 30 bp))."""
    i0 = int(np.searchsorted(t, ent, "right"))
    i1 = int(np.searchsorted(t, ent + H1, "right"))
    q = p[i0:i1]
    hit = np.flatnonzero(q * BP <= L8 * (BP - D))
    if not len(hit):
        return None
    ib = i0 + int(hit[0])
    ii = np.flatnonzero(p[ib + 1:] >= L8 * (BP - 30) // BP)
    return ib, (ib + 1 + int(ii[0]) if len(ii) else None)


def eval_real(t, p, bf, tb, L8, natr, c, line, ext):
    f = fill_event(t, p, tb, L8, c["d"], c["W"], line)
    if f is None:
        return None
    i, e8 = f
    if int(t[i]) < ext:
        return ("notpool",)
    r = exit_sim(t, p, bf, i, e8, stop_level(L8, c["z"], natr), c["T"], c["cut"], MAKER if line == "maker" else TAKER)
    return r


def twin_S(c, natr):
    d, z = c["d"] / BP, c["z"]
    return ((1 + (z / BP if z is not None else natr)) / (1 - d)) - 1


def eval_twin(t, p, bf, c, line, natr):
    e8 = int(p[0]) if line == "maker" else int(p[0]) * (BP - 1) // BP
    stop8 = int(np.ceil(e8 * (1 + twin_S(c, natr))))
    return exit_sim(t, p, bf, 0, e8, stop8, c["T"], c["cut"], MAKER if line == "maker" else TAKER)


def natr_map(root):
    """{(w, sym, sig_abs): natr fraction} from the orders of the base cell: (e1 fill - take1 place) / e1 fill / t_low (L1: t_low = 1)."""
    out = {}
    for w, (t0, _lo, _hi) in L.T.WINDOWS.items():
        b = L.T.ms_of(t0)
        fn = f"{root}/{w}/x_e25_cn/short-orders.csv"
        try:
            rows = list(csv.DictReader(open(fn, encoding="utf-8")))
        except FileNotFoundError:
            continue
        fill, tk = {}, {}
        for r in rows:
            k = (r["sym"], r["level"], r["sig_ms"])
            if r["lot"] == "0" and r["role"] == "e1" and r["event"] == "fill":
                fill[k] = int(r["px_e8"])
            elif r["lot"] == "0" and r["role"] == "take1" and r["event"] == "place":
                tk[k] = int(r["px_e8"])
        for k, e in fill.items():
            if k in tk and e > 0:
                out[(w, k[0], b + int(k[2]))] = (e - tk[k]) / e
    return out


def agg(res, months, n_ref=None):
    """res = list of (kind, net, per) ; per-period aggregate."""
    out = {}
    for per in ("2025", "2026", "all"):
        x = [r for r in res if per == "all" or r[2] == per]
        nets = np.array([r[1] for r in x]) * 100.0
        wins, loss = nets[nets > 0], nets[nets <= 0]
        o = dict(n=len(x), mean=float(nets.mean()) if len(x) else None, sum=float(nets.sum()), pp=float(nets.sum() / MONTHS[per]),
                 kinds={k: (sum(1 for r in x if r[0] == k), float(sum(r[1] for r in x if r[0] == k) * 100.0)) for k in ("take", "stop", "time", "cut")},
                 win=(len(wins), float(wins.mean()) if len(wins) else None), loss=(len(loss), float(loss.mean()) if len(loss) else None))
        out[per] = o
    return out


def boot(a, b, seed, draws=2000):
    """90 % interval of mean(a) - mean(b), independent resampling of the two samples."""
    a, b = np.asarray(a), np.asarray(b)
    if len(a) < 5 or len(b) < 5:
        return None
    rng = np.random.default_rng(seed)
    d = a[rng.integers(0, len(a), (draws, len(a)))].mean(1) - b[rng.integers(0, len(b), (draws, len(b)))].mean(1)
    return float(np.percentile(d, 5)), float(np.percentile(d, 95))


def main(csv_path, n3_path, root, out, smoke=0):
    cl = cells()
    nm = natr_map(root)
    base = []
    for r in csv.DictReader(open(csv_path)):
        k = (r["w"], r["sym"], int(r["sig"]))
        base.append(dict(per=r["period"], w=r["w"], sym=r["sym"], sig=int(r["sig"]), ent=int(r["ent"]), ext=int(r["ext"]), L8=int(r["level_e8"]), t_break=int(r["t_break"]) if r["t_break"] else 0,
                         t_in=int(r["t_in"]) if r["t_in"] else 0, natr=nm.get(k), mo=C.T.day_str(int(r["ent"]))[:7] if hasattr(C.T, "day_str") else ""))
    if smoke:
        base = base[:smoke]
    natr_of = {(b["sym"], b["t_in"]): b["natr"] for b in base if b["t_in"]}
    gate = dict(setups=len(base), natr_found=sum(1 for b in base if b["natr"]), natr_med=float(np.median([b["natr"] for b in base if b["natr"]])), break_match={}, skipped=0)
    res = {c["id"] + "|" + ln: {s: [] for s in ("real", "T0", "T2", "N3")} for c in cl for ln in ("maker", "taker")}
    pool_n = {c["id"] + "|" + ln: dict(fills_pool_R=0, fills_any=0) for c in cl for ln in ("maker", "taker")}
    rng0, rng2 = np.random.default_rng(10361), np.random.default_rng(10362)
    rp = {D: dict(match=0, both=0, rpool=0) for D in D_LIST}
    for bi, b in enumerate(base):
        per = b["per"]
        t, p, _v, bf, okd = C.STORES[per].span(b["sym"], b["ent"], b["ent"] + 27 * 3_600_000)
        if not C.full(okd, b["ent"], b["ent"] + 27 * 3_600_000) or len(t) == 0:
            gate["skipped"] += 1
            continue
        for D in D_LIST:
            br = break_of(t, p, b["ent"], b["L8"], D)
            if D == 100 and b["t_break"]:
                rp[D]["both"] += 1
                rp[D]["match"] += int(br is not None and int(t[br[0]]) == b["t_break"])
            b[f"tb{D}"] = int(t[br[0]]) if br else None
        pool_any = False
        for c in cl:
            tb = b[f"tb{c['D']}"]
            for ln in ("maker", "taker"):
                key = c["id"] + "|" + ln
                if tb is None or b["natr"] is None:
                    continue
                r = eval_real(t, p, bf, tb, b["L8"], b["natr"], c, ln, b["ext"])
                if r is None:
                    continue
                pool_n[key]["fills_any"] += 1
                if r[0] == "notpool":
                    continue
                pool_n[key]["fills_pool_R"] += 1
                res[key]["real"].append((r[0], r[1], per))
        # twins: 3 draws each, same set of draws for every cell
        mo = C.T.day_str(b["ent"])[:7]
        tw = []
        m0 = C.T.ms_of(mo + "-01")
        y, m = int(mo[:4]), int(mo[5:])
        m1 = C.T.ms_of(f"{y + (m == 12)}-{1 if m == 12 else m + 1:02d}-01")
        hi = min(m1, C.T.LAST_MS - H24)
        for name, rng, lo_, hi_ in (("T0", rng0, m0, hi), ("T2", rng2, b["ent"] - 72 * 3_600_000, b["ent"] - 25 * 3_600_000)):
            for _d in range(3):
                for _try in range(6):
                    a = int(rng.integers(lo_, hi_))
                    t2, p2, _v2, bf2, okd2 = C.STORES[per].span(b["sym"], a, a + H24)
                    if not C.full(okd2, a, a + H24) or len(t2) == 0 or int(t2[0]) - a > 600_000:
                        continue
                    tw.append((name, t2, p2, bf2))
                    break
        if b["natr"] is not None and b["t_in"] and b["t_in"] >= b["ext"]:      # twins per R-pool setup of the scan (3 draws each)
            for name, t2, p2, bf2 in tw:
                for c in cl:
                    for ln in ("maker", "taker"):
                        r = eval_twin(t2, p2, bf2, c, ln, b["natr"])
                        if r:
                            res[c["id"] + "|" + ln][name].append((r[0], r[1], per))
        if smoke and bi >= smoke:
            break
    # N3: the pseudo-events of n3.json (D = 100) and n3_d30 / n3_d200 (MD readings); every cell applies its own fill rule from the pseudo-break
    for D, pth in ((100, n3_path), (30, n3_path[:-5] + "_d30.json"), (200, n3_path[:-5] + "_d200.json")):
        try:
            draws = json.load(open(pth))["draws"]
        except FileNotFoundError:
            continue
        for dr in draws:
            per = dr["period"]
            natr = natr_of.get((dr["sym"], dr["ev"]))
            if natr is None:
                continue
            t, p, _v, bf, okd = C.STORES[per].span(dr["sym"], dr["tb"] - 1000, dr["tb"] + 16 * 60_000 + H24 + 60_000)
            if not C.full(okd, dr["tb"] - 1000, dr["tb"] + 16 * 60_000 + H24 + 60_000) or len(t) == 0:
                continue
            for c in cl:
                if c["D"] != D:
                    continue
                for ln in ("maker", "taker"):
                    r = eval_real(t, p, bf, dr["tb"], dr["H"], natr, c, ln, 0)
                    if r and r[0] != "notpool":
                        res[c["id"] + "|" + ln]["N3"].append((r[0], r[1], per))
    gate["break_match_D100"] = rp[100]
    outj = dict(gate=gate, pool=pool_n, readings={})
    for key, sets in res.items():
        o = {s: agg(v, MONTHS) for s, v in sets.items()}
        real = [r[1] * 100.0 for r in sets["real"]]
        o["vs"] = {s: boot(real, [r[1] * 100.0 for r in sets[s]], 7 + len(key)) for s in ("T0", "T2", "N3")}
        outj["readings"][key] = o
    json.dump(outj, open(out, "w"), indent=1, default=float)
    print(json.dumps(gate, default=float))


if __name__ == "__main__":
    sm = int(sys.argv[sys.argv.index("--smoke") + 1]) if "--smoke" in sys.argv else 0
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sm)
