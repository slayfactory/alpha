#!/usr/bin/env python3
"""TK-989 leg pass: per market leg of every covered TK-984 trade at S = 500 / 2 500 $ — the engine price, the prereg book-line price (sim984,
unchanged) and the real same-side prints of the PUBLIC tape (.tk store) after the arrival A; plus the control moments (T5).

  python3 legs989.py <trades-p1.jsonl> <bookdir> <cap-p1.csv> <outdir> [--only SYM,SYM] [--limit N] [--sizes 500] [--plant LAMBDA] [--every K]     (srv; numpy, numba, pyarrow)

Out: <outdir>/legs.csv (one row per leg), <outdir>/anch.csv (one row per anchored real-taker group of a leg: real top / VWAP_N, E-rule, B-rule, B'-rule),
<outdir>/ctrl.csv (control moments), <outdir>/gates.txt (G2 identity vs cap-p1, G3 tape coverage).
G2 (prereg): the replay at S = 500 / 2 500 reproduces `net` of cap-p1.csv to 1e-5 $ for every covered trade, else exit 2.
--plant LAMBDA (prereg § 3 G-plant): the public tape of every leg is replaced by a synthetic one (row at A - 200 ms at the engine price, a group of N $ at
A + 10 ms priced (1 - LAMBDA) * engine + LAMBDA * the book walk); same pipeline, no control moments; read by `report989.py --plant`.
"""
import csv
import json
import os
import sys
import time

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
for d in (HERE, os.path.join(HERE, "..", "tk984"), os.path.join(HERE, "..", "tk986")):
    sys.path.insert(0, d)
import cap984 as C  # noqa: E402
import ev_tape as ET  # noqa: E402
import lib989 as L  # noqa: E402
import sim984 as S  # noqa: E402

ET.LAST_MS = 4_000_000_000_000  # prereg: the reader without the TK-985 isolation line (no forward-date rule is read here)
SIZES = (500, 2500)
CTRL_N = 5
PRE_CTRL = 30 * 60_000
DAY_MIN, DAY_MAX = "2025-08-01", "2026-11-30"
LEG_COLS = ["sym", "sig", "day", "k0n", "k5n", "kind", "size", "cls", "ms", "n_usd", "qty", "p_e", "p_b", "top_b", "age", "spread", "bb",
            "p_last", "p_r0", "g", "p_r1", "f_r1", "p_r2", "f_r2", "p_r3", "f_r3", "p_r1v", "tape_n", "era", "tick_e8", "a_e", "tb", "n_grp", "p_bu", "p_bpu"]
ANCH_COLS = ["sym", "sig", "day", "era", "k0n", "k5n", "size", "cls", "ms", "kind", "n_usd", "p_e", "tick_e8", "tb", "t", "dt", "G", "top", "vwap", "e_a", "e_a_t",
             "b_vwap", "b_top", "b_exh", "bp_vwap", "bp_top", "bp_exh", "t_tb"]
CTRL_COLS = ["sym", "sig", "day", "size", "side", "m", "n_usd", "p_last", "p_r1", "f_r1"]


def classes(t):
    """engine market exit fills of a trade -> {ms: class}, the class from role / note (stop role + note 'trail' = trail)."""
    out = {}
    for lot, oid, role, typ, ev, ms, px, su, note in t["orders"]:
        if ev == "fill" and typ != "limit" and role not in ("e1", "e2"):
            out.setdefault(ms, "rt" if role == "rt" else ("trail" if note == "trail" else "stop"))
    return out


def raw_cap(z, i):
    """the stored capture i of a book npz: (bids, asks, tb) before any freshening."""
    ob, oa = z["cap_off_b"], z["cap_off_a"]
    bids = list(zip(z["bp"][ob[i]:ob[i + 1]].tolist(), z["bq"][ob[i]:ob[i + 1]].tolist()))
    asks = list(zip(z["ap"][oa[i]:oa[i + 1]].tolist(), z["aq"][oa[i]:oa[i + 1]].tolist()))
    return bids, asks, int(z["cap_tb"][i])


def fx(x, f=".1f"):
    return "" if x != x else format(x, f)


def vendor_arrays(z):
    if "tt" not in z:
        e = np.empty(0)
        return e.astype(np.int64), e.astype(np.int64), e, e.astype(bool)
    t, p, q, bm = z["tt"], z["tp"], z["tq"], z["tbm"]
    return t.astype(np.int64), p.astype(np.int64), p / 1e8 * (q / 1e3), ~bm.astype(bool)


def main(src, bookdir, capcsv, outdir, only=None, limit=None, sizes=SIZES, plant=None, every=1):
    os.makedirs(outdir, exist_ok=True)
    meta = {}
    for ln in open(f"{bookdir}/meta.jsonl"):
        m = json.loads(ln)
        meta[(m["sym"], m["sig"])] = m
    trades, cells = {}, {}
    for ln in open(src):
        t = json.loads(ln)
        key = (t["sym"], t["sig"])
        trades.setdefault(key, t)
        cells.setdefault(key, set()).add(t["cell"])
    capnet = {}
    for r in csv.DictReader(open(capcsv)):
        if r["status"] == "ok" and r["size"]:
            capnet[(r["sym"], int(r["sig"]), int(r["size"]))] = float(r["net"])
    stores = {"25": ET.Store(ET.ROOT25, ET.ROOT26), "26": ET.Store(ET.ROOT26, ET.ROOT25)}
    tick_cache = {}
    todo = [(k, t) for k, t in sorted(trades.items(), key=lambda kv: kv[1]["ent"])
            if meta.get(k, {}).get("status") == "ok" and DAY_MIN <= t["day"] <= DAY_MAX and (not only or k[0] in only)]
    todo = todo[::every]
    if limit:
        todo = todo[:limit]
    n_g2_bad, n_notape, rows_n, ngr_n, t0 = 0, [], 0, 0, time.time()
    with open(f"{outdir}/legs.csv", "w", newline="") as fl, open(f"{outdir}/ctrl.csv", "w", newline="") as fc, open(f"{outdir}/anch.csv", "w", newline="") as fa:
        wl, wc, wa = csv.writer(fl), csv.writer(fc), csv.writer(fa)
        wl.writerow(LEG_COLS)
        wc.writerow(CTRL_COLS)
        wa.writerow(ANCH_COLS)
        for i, (key, t) in enumerate(todo):
            lots = S.parse(t["orders"])
            z = np.load(f"{bookdir}/b/{t['sym']}-{t['sig']}.npz")
            vt, vp, vv, vtb = vendor_arrays(z)
            vtape = list(zip(z["tt"].tolist(), z["tp"].tolist(), z["tq"].tolist(), z["tbm"].tolist())) if "tt" in z else []
            book_at = C.book_fn(z, vtape)
            capidx = {int(x): j for j, x in enumerate(z["cap_t"])}
            vt_end = int(z["cap_t"].max()) + L.VT_EDGE
            cls_at = classes(t)
            st = stores["25" if t["day"] < "2026-01-01" else "26"]
            tt, tp, tv, ttb, okd = st.span(t["sym"], t["ent"] - PRE_CTRL - 5000, t["ext"] + 5000)
            if not all(okd.values()) or len(tt) == 0:
                n_notape.append((key, sorted(d for d, ok in okd.items() if not ok)))
                continue
            ssd = {True: np.flatnonzero(ttb), False: np.flatnonzero(~ttb)}
            fills = sorted({o[5] for o in t["orders"] if o[4] == "fill"})
            rng = np.random.default_rng(989 + int(t["sig"]) % (2**31))
            k0, k5 = int("K0N+e" in cells[key]), int("K5N+e" in cells[key])
            for size in sizes:
                k = size / 500
                r = S.simulate(lots, book_at, vtape, k)
                net = r["gross"] - r["fees"] + t["funding"] * k
                if abs(net - capnet[(key[0], key[1], size)]) > 1e-5:
                    n_g2_bad += 1
                    print(f"G2 MISMATCH {key} S={size}: {net:.6f} vs {capnet[(key[0], key[1], size)]:.6f}", file=sys.stderr)
                legs_n = {"ent": [], "buy": []}
                for kind, ms, qty_or_usd, vw in r["legs"]:
                    buy = kind == "buy"
                    if buy:
                        ls = [(L_, m) for L_ in lots.values() for m in L_.mkt if m[0] == ms]
                        w = np.array([m[2] / L_.ent_px for L_, m in ls]) if ls else np.array([1.0])
                        pe = float(np.average([m[1] for L_, m in ls], weights=w)) if ls else float("nan")
                        bb = int(not ls or any(True for L_ in lots.values() if L_.end_ms == ms and any(tk[3] is None or tk[3] < ms for tk in L_.takes)))
                        qty = qty_or_usd
                        n_usd = qty * pe / S.PX if pe == pe else qty * vw / S.PX
                        cls = cls_at.get(ms, "bbonly")
                    else:
                        ls = [L_ for L_ in lots.values() if L_.ent_ms == ms]
                        pe = float(np.average([L_.ent_px for L_ in ls], weights=[L_.ent_u for L_ in ls]))
                        n_usd = qty_or_usd
                        qty = n_usd / (pe / S.PX)
                        cls = "e12" if len(ls) > 1 else ("e1" if ls[0].lot == min(lots) else "e2")
                        bb = 0
                    bids, asks = book_at(ms)
                    top = (asks[0][0] if buy else bids[0][0]) if (asks if buy else bids) else float("nan")
                    spread = (asks[0][0] - bids[0][0]) / ((asks[0][0] + bids[0][0]) / 2) * 1e4 if bids and asks else float("nan")
                    bids_r, asks_r, tb_ = raw_cap(z, capidx[ms])
                    age = ms - tb_
                    era_ = L.era(ET.day_str(ms))
                    W = L.W_ERA[era_]
                    dk = (t["sym"], ms // ET.DAY_MS)
                    if dk not in tick_cache:
                        x = st.day(t["sym"], dk[1])
                        tick_cache[dk] = L.tick_e8(x[1]) if x is not None else 0
                    tick = tick_cache[dk]
                    if plant is None:
                        gt, gp, gv, gb, ss = tt, tp, tv, ttb, ssd[buy]
                    else:
                        i0, i1 = int(np.searchsorted(vt, tb_, "left")), int(np.searchsorted(vt, ms + 10, "left"))
                        b2, a2 = S.freshen(bids_r, asks_r, vtape[i0:i1], tb_, ms + 10)
                        lv = a2 if buy else b2
                        if not lv or pe != pe:
                            continue
                        gt, gp, gv, gb = L.plant_tape(ms, n_usd, buy, pe, lv, plant)
                        ss = None
                    pr = L.leg_prices(gt, gp, gv, gb, ms, n_usd, buy)
                    prv = L.leg_prices(vt, vp, vv, vtb, ms, n_usd, buy) if len(vt) else {"p_r1": float("nan")}
                    a_e = ms - L.last_print_ms(gt, gb, ms, buy)
                    # B / B' line price at A by the SAME walk (N $ of the freshened book): the B' line = the B line + (p_bpu - p_bu) per leg
                    p_bu = p_bpu = float("nan")
                    if vtape:
                        p_bu = L.book_rule(bids_r, asks_r, vtape, vt, tb_, ms, n_usd, buy, 0, S.freshen, S.walk_usd)[0]
                        p_bpu = L.book_rule(bids_r, asks_r, vtape, vt, tb_, ms, n_usd, buy, W, S.freshen, S.walk_usd)[0]
                    groups = L.find_groups(gt, gp, gv, gb, ms, n_usd, buy, ss=ss) if len(gt) else []
                    ngr_n += len(groups)
                    for g in groups:
                        bv = bt = bpv = bpt = float("nan")
                        bex = bpex = ""
                        if g["t"] >= ms and g["t"] <= vt_end and vtape:
                            bv, bt, bex = L.book_rule(bids_r, asks_r, vtape, vt, tb_, g["t"], n_usd, buy, 0, S.freshen, S.walk_usd)
                            bpv, bpt, bpex = L.book_rule(bids_r, asks_r, vtape, vt, tb_, g["t"], n_usd, buy, W, S.freshen, S.walk_usd)
                        wa.writerow([t["sym"], t["sig"], t["day"], era_, k0, k5, size, cls, ms, "buy" if buy else "sell", f"{n_usd:.2f}", f"{pe:.1f}", tick, tb_, g["t"], g["dt"],
                                     f"{g['G']:.2f}", f"{g['top']:.1f}", f"{g['vwap']:.2f}", fx(g["e_price"]), fx(g["e_t"], ".0f"), fx(bv, ".2f"), fx(bt), int(bex) if bex != "" else "",
                                     fx(bpv, ".2f"), fx(bpt), int(bpex) if bpex != "" else "", g["t"] - tb_ if g["t"] >= ms else ""])
                    wl.writerow([t["sym"], t["sig"], t["day"], k0, k5, "buy" if buy else "sell", size, cls, ms, f"{n_usd:.2f}", f"{qty:.6g}", f"{pe:.1f}", f"{vw:.1f}",
                                 f"{top:.1f}", age, f"{spread:.3f}", bb, f"{pr['p_last']:.1f}", f"{pr['p_r0']:.1f}", f"{pr['g']:.0f}", f"{pr['p_r1']:.1f}", f"{pr['f_r1']:.1f}",
                                 f"{pr['p_r2']:.1f}", f"{pr['f_r2']:.1f}", f"{pr['p_r3']:.1f}", f"{pr['f_r3']:.1f}", f"{prv['p_r1']:.1f}", len(gt), era_, tick, fx(a_e, ".0f"), tb_,
                                 len(groups), fx(p_bu), fx(p_bpu)])
                    rows_n += 1
                    legs_n["buy" if buy else "ent"].append(n_usd)
                # T5 control moments: exits (buy side) inside [ent, ext], entries (sell side) in the 30 min before the signal
                for side, lo, hi, ns in (("exit", t["ent"], t["ext"], legs_n["buy"]), ("entry", t["ent"] - PRE_CTRL, t["ent"] - 5000, legs_n["ent"])):
                    if plant is not None or not ns or hi - lo < 5000:
                        continue
                    n_usd = float(np.mean(ns))
                    for _ in range(CTRL_N):
                        for _try in range(20):
                            m = int(rng.integers(lo, hi))
                            if side == "entry" or all(abs(m - f) > 1000 for f in fills):
                                break
                        else:
                            continue
                        pr = L.leg_prices(tt, tp, tv, ttb, m, n_usd, side == "exit")
                        wc.writerow([t["sym"], t["sig"], t["day"], size, side, m, f"{n_usd:.2f}", f"{pr['p_last']:.1f}", f"{pr['p_r1']:.1f}", f"{pr['f_r1']:.1f}"])
            if (i + 1) % 50 == 0:
                print(f"{i + 1}/{len(todo)} trades, {rows_n} legs, {ngr_n} groups, {time.time() - t0:.0f} s", flush=True)
    with open(f"{outdir}/gates.txt", "w") as f:
        f.write(f"G2 identity: {len(todo) - len(n_notape)} trades x {len(sizes)} sizes replayed, mismatches > 1e-5 $: {n_g2_bad}\n")
        f.write(f"G3 coverage: trades planned {len(todo)}, without a readable public tape: {len(n_notape)}; legs {rows_n}, anchored groups {ngr_n}\n")
        for key, days in n_notape:
            f.write(f"  {key[0]} {key[1]} missing day indices {days}\n")
    print(open(f"{outdir}/gates.txt").read())
    sys.exit(2 if n_g2_bad else 0)


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = lambda k: a[a.index(k) + 1] if k in a else None  # noqa: E731
    pos = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] not in ("--only", "--limit", "--sizes", "--plant", "--every"))]
    main(pos[0], pos[1], pos[2], pos[3], set(opt("--only").split(",")) if opt("--only") else None, int(opt("--limit")) if opt("--limit") else None,
         tuple(int(x) for x in opt("--sizes").split(",")) if opt("--sizes") else SIZES, float(opt("--plant")) if opt("--plant") is not None else None,
         int(opt("--every")) if opt("--every") else 1)
