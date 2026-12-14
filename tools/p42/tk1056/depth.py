#!/usr/bin/env python3
"""TK-1056 D0 descriptive count (a description, not a trial; seen rows, entries <= 13.11.2026, no engine run): where does the price come back to after the break of the level.

Real = the 615 first-come base trades (cell `x_e25_cn`, shorts on a support level L, TK-1024 reader). Twin = pseudo-levels on the SAME coin and the SAME calendar month (3 draws per real trade, seed 1056): H = the highest
print of the 60 completed minutes before a minute k, pseudo-break = the first print <= H x (1 - b) (no condition on a return: the twin of TK-1036 `n3.py` was conditioned on a band return and cannot null a reach curve).
Break (real) = the first print <= L x (1 - b) within 60 min of the lot-0 fill `ent`; b = 1.0 % (main, as TK-1029 / `rre` rrb) and 0.3 % (side). Raw price path, NO stop, NO take, NO engine exit.
Per break: window W after the break print (60 min main, 15 min side = the `rrw` default); max return Rmax = the highest print in [break, break + W]; depth = (L - Rmax) / L, % and in NATR
(NATR = mean true range of the 30 closed 1-min bars before the break minute / last close, as `data.rs natr_of` rebuilt from ticks: an approximation of the engine's number, not the engine's candles).
Reach curve S(d) = share of breaks whose Rmax >= L x (1 - d), d on a % grid and an NATR grid (d < b only: a deeper anchor is below the break print). First touch of A_d (a print strictly above) = a re-sell limit filled there;
forward 60 min: MFE / MAE of that short, first-passage stop-first shares (stop s above the fill, take t below, and the stop at L x 1.005). Swing chain: zigzag turn 0.3 % after the break, peaks H1, H2, H3.
Part 1 (blind, no engine row read): `depth_blind.md`. Part 2 (join with the stored engine rows of the base and A8 L1): `depth_join.md`, written by the same pass but read after the anchor grid is fixed.
Gate: the raw 4 h max / min of `ent` equals kb/task/TK-1026/data/trades.csv (h4_pmax / h4_pmin) on every trade.

  srv: PYTHONPATH=/data/tk1056/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python depth.py <rows root> <out dir> <TK-1026 trades.csv> [N_LIMIT]   (one process, systemd-run)
"""
import collections
import csv
import datetime as dt
import json
import sys
import time

import numpy as np

import collect as C
import lib as L

MIN, H1, H4 = 60_000, 3_600_000, 4 * 3_600_000
ROOT, OUT, REF = sys.argv[1], sys.argv[2], sys.argv[3]
NLIM = int(sys.argv[4]) if len(sys.argv) > 4 else 0
BREAKS = ("1.0", "0.3", "2N")      # break depth: 1.0 % (main), 0.3 % (side), 2 NATR of the 30 min before the fill (volatility-matched; real and twin)
WINS = (60, 15)
DRAWS, TRIES, SEED = 3, 6, 1056
TAU = 0.003
GRID = (-0.5, -0.2, 0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.75, 0.9)           # depth below the level, %; negative = above the level
NGRID = (0.0, 0.1, 0.25, 0.5, 0.75, 1.0, 1.5)                                  # NATR multiples
DBINS = ((-1e9, 0.0), (0.0, 0.1), (0.1, 0.2), (0.2, 0.3), (0.3, 0.5), (0.5, 0.75), (0.75, 1.0), (1.0, 1e9))   # Rmax depth bins, % of the level
PAIRS = ((0.5, 1.0), (0.5, 2.0), (1.0, 1.0), (1.0, 2.0))                     # (stop % above the fill, take % below)
FWD = 60
HG = (0.1, 0.2, 0.3, 0.5, 0.75, 1.0)                                         # action H anchors: fixed depth below the level, %
HN = (0.5, 1.0)                                                                # NATR multiples
ARM = (0.0, 0.003)                                                             # action H arming: the price must first print this fraction below the anchor (0 = any print below = tick flicker counts)
RT_FEE = 0.06                                                                  # round trip, % of the position (model: maker 1.4 in + taker 3.5 out + slip 1 bp, rounded up)
assert L.LAST_DAY == "2026-11-13", L.LAST_DAY


def per_of(mo):
    return "2025" if mo < "2026" else "2026"


def natr30(t, p, tb):
    """NATR % of the 30 closed minutes before the minute of tb (>= 15 bars with data), or nan."""
    m1 = (tb // MIN) * MIN
    m0 = m1 - 30 * MIN
    bd = np.searchsorted(t, m0 + np.arange(31) * MIN, "left")
    prev, trs, last = None, [], None
    for j in range(30):
        a, b = int(bd[j]), int(bd[j + 1])
        if b <= a:
            continue
        q = p[a:b]
        h, lo, c = int(q.max()), int(q.min()), int(q[-1])
        tr = h - lo if prev is None else max(h - lo, abs(h - prev), abs(lo - prev))
        trs.append(tr)
        prev = last = c
    if len(trs) < 15:
        return float("nan")
    return 100.0 * (sum(trs) / len(trs)) / last


def peaks(q, ts, tau=TAU, kmax=3):
    """zigzag turn tau on the compressed path q (prices): up to kmax peaks (price, confirmed, time ms of the peak print)."""
    keep = np.r_[True, np.diff(q) != 0]
    q, ts = q[keep], ts[keep]
    if len(q) < 3:
        return []
    s = np.sign(np.diff(q))
    pts = np.r_[0, np.flatnonzero(s[1:] != s[:-1]) + 1, len(q) - 1]
    lo, hi, th, up, res = int(q[0]), 0, 0, False, []
    for v, tv in zip(q[pts].tolist(), ts[pts].tolist()):
        if not up:
            if v < lo:
                lo = v
            elif v >= lo * (1 + tau):
                up, hi, th = True, v, tv
        else:
            if v > hi:
                hi, th = v, tv
            elif v <= hi * (1 - tau):
                res.append((hi, True, th))
                up, lo = False, v
                if len(res) >= kmax:
                    return res
    if up:
        res.append((hi, False, th))
    return res


def fp(cmx, cmn, A, lv):
    """first passage of a short filled at A: running max / min of the forward prints; stop s % above the fill and take t % below, and the stop at L x 1.005 (take t)."""
    n = len(cmx)
    i_t = {tk: int(np.searchsorted(-cmn, -int(round(A * (1 - tk / 100.0))), "left")) for tk in (1.0, 2.0)}
    out = {}
    for s_, tk in PAIRS:
        i_s = int(np.searchsorted(cmx, int(round(A * (1 + s_ / 100.0))), "left"))
        out[f"{s_}_{tk}"] = "stop" if i_s < i_t[tk] else "take" if i_t[tk] < i_s else "open"
    i_s = int(np.searchsorted(cmx, int(round(lv * 1.005)), "left"))
    for tk in (1.0, 2.0):
        out[f"L5_{tk}"] = "stop" if i_s < i_t[tk] else "take" if i_t[tk] < i_s else "open"
    return out


FANCH = (("p", 0.0), ("p", 0.1), ("p", 0.3), ("p", 0.5), ("p", 0.75), ("n", 0.5), ("n", 1.0))      # TK-1056 v3 anchors: % below the level / NATR multiples (the draft's A0-A4, N1-N2)
FLINES = (("touch", 0, 0.0), ("through2", 0, 0.0002), ("lat1", 1, 0.0), ("lat5", 5, 0.0))              # name, placement latency after the break print (s), through margin (2 bps)
PAIR_KEYS = tuple(f"{s_}_{tk}" for s_, tk in PAIRS)                                                       # 0.5_1.0, 0.5_2.0, 1.0_1.0, 1.0_2.0 (the draft's P2, P4, P1, P3)


def fills(t, p, lv, ib, b, natr):
    """TK-1056 v3: a re-sell limit at every anchor under four fill lines, after the break print ib. touch = the first print strictly above the anchor; through2 = strictly above anchor x (1 + 2 bps);
    lat1 / lat5 = the same touch rule but the order exists only from 1 s / 5 s after the break print (a limit placed below the market fills at the first print at / after the placement, at that print's price).
    Forward 60 min from the fill: first passage of the four stop / take pairs, MFE, MAE, the 60-min close. Returns one record per (anchor, line), filled or not."""
    i1 = int(np.searchsorted(t, t[ib] + 60 * MIN, "right"))
    seg, ts, t0 = p[ib:i1], t[ib:i1], int(t[ib])
    out = []
    for kind, d in FANCH:
        if kind == "n" and not (natr == natr and natr > 0):
            continue
        dpct = d if kind == "p" else d * natr
        A = int(round(lv * (1 - dpct / 100.0)))
        if dpct >= b or A <= int(p[ib]):
            continue
        for name, lat, thr in FLINES:
            il = int(np.searchsorted(ts, t0 + lat * 1000, "left")) if lat else 0
            lim = int(round(A * (1 + thr))) if thr else A
            hit = np.flatnonzero(seg[il:] > lim)
            rec = dict(anchor=f"{kind}{d:g}", line=name, filled=0)
            if len(hit):
                j = il + int(hit[0])
                jf = ib + j
                px = max(A, int(p[jf])) if lat else A
                je = int(np.searchsorted(t, t[jf] + FWD * MIN, "right"))
                f = p[jf:je]
                cmx, cmn = np.maximum.accumulate(f), np.minimum.accumulate(f)
                o = fp(cmx, cmn, px, lv)
                rec.update(filled=1, tfill=(int(t[jf]) - t0) / 1000.0, dep=1e4 * (lv - px) / lv, mfe=100.0 * (px - int(cmn[-1])) / px, mae=100.0 * (int(cmx[-1]) - px) / px, term=100.0 * (px - int(f[-1])) / px,
                           **{f"o{k}": o[k] for k in PAIR_KEYS})
            out.append(rec)
    return out


def shift_null(t, p, lv, ib, w_min, rng, k=5):
    """N5: k entries at random times uniform in [break, break + W] on the SAME path (fill = the print at / after the time), forward 60 min, the same first-passage outcomes; depth of the fill below the level."""
    t0 = int(t[ib])
    i1 = int(np.searchsorted(t, t0 + w_min * MIN, "right"))
    out = []
    for x in rng.integers(t0, t0 + w_min * MIN, size=k):
        i = int(np.searchsorted(t, x, "left"))
        if i >= i1:
            continue
        A = int(p[i])
        j = int(np.searchsorted(t, t[i] + FWD * MIN, "right"))
        f = p[i:j]
        o = dict(dep=100.0 * (lv - A) / lv)
        o.update(fp(np.maximum.accumulate(f), np.minimum.accumulate(f), A, lv))
        out.append(o)
    return out


def scan(t, p, lv, ib, b, w_min, natr):
    """one break: ib = index of the break print. Returns the record (blind part)."""
    i1 = int(np.searchsorted(t, t[ib] + w_min * MIN, "right"))
    seg = p[ib:i1]
    rm = np.maximum.accumulate(seg)
    jx = int(seg.argmax())
    rmax = int(rm[-1])
    rec = dict(tb=int(t[ib]), pb=int(p[ib]), natr=natr, rmax_dep=100.0 * (lv - rmax) / lv, tmax_s=(int(t[ib + jx]) - int(t[ib])) / 1000.0, n_ticks=len(seg))
    rec["rmax_dep_n"] = rec["rmax_dep"] / natr if natr == natr and natr > 0 else float("nan")
    # after the max return, the next 60 min (raw): the further fall / the rise above the peak
    ip = ib + jx
    j2 = int(np.searchsorted(t, t[ip] + FWD * MIN, "right"))
    q = p[ip:j2]
    rec["post_fall"] = 100.0 * (rmax - int(q.min())) / rmax
    rec["post_rise"] = 100.0 * (int(q.max()) - rmax) / rmax
    pk = peaks(seg, t[ib:i1])
    for k in range(3):
        rec[f"h{k + 1}_dep"] = 100.0 * (lv - pk[k][0]) / lv if k < len(pk) else float("nan")
        rec[f"h{k + 1}_conf"] = int(pk[k][1]) if k < len(pk) else -1
        rec[f"th{k + 1}_s"] = (pk[k][2] - int(t[ib])) / 1000.0 if k < len(pk) else float("nan")
    # touches: anchors in % and in NATR
    anchors = [("p", d, int(round(lv * (1 - d / 100.0)))) for d in GRID]
    if natr == natr and natr > 0:
        anchors += [("n", k, int(round(lv * (1 - k * natr / 100.0)))) for k in NGRID]
    tch = {}
    for kind, d, A in anchors:
        dpct = d if kind == "p" else d * natr
        if dpct >= b or A <= int(p[ib]):
            tch[(kind, d)] = None                      # at / deeper than the break depth: undefined
            continue
        j = int(np.searchsorted(rm, A, "right"))       # first index with a print strictly above A
        if j >= len(seg):
            tch[(kind, d)] = False
            continue
        jf = ib + j
        je = int(np.searchsorted(t, t[jf] + FWD * MIN, "right"))
        f = p[jf:je]
        cmx, cmn = np.maximum.accumulate(f), np.minimum.accumulate(f)
        out = dict(mfe=100.0 * (A - int(cmn[-1])) / A, mae=100.0 * (int(cmx[-1]) - A) / A, n=len(f), tt=(int(t[jf]) - int(t[ib])) / 1000.0)
        out.update(fp(cmx, cmn, A, lv))
        tch[(kind, d)] = out
    rec["touch"] = tch
    return rec


def find_break(t, p, lv, a, b):
    """first print <= lv x (1 - b %) at / after index a (the caller bounds the time)."""
    thr = lv * (1 - b / 100.0)
    hit = np.flatnonzero(p[a:] <= thr)
    return None if not len(hit) else a + int(hit[0])


def month_range(ms):
    d = dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc)
    m0 = dt.datetime(d.year, d.month, 1, tzinfo=dt.timezone.utc)
    m1 = dt.datetime(d.year + (d.month == 12), 1 if d.month == 12 else d.month + 1, 1, tzinfo=dt.timezone.utc)
    return int(m0.timestamp() * 1000), int(m1.timestamp() * 1000)


def twin_level(t, p, a):
    """pseudo-level at the first minute k >= a with a print <= H_k x (1 - 0.3 %): H_k = max print of the 60 completed minutes before minute k (ticks start at a - 60 min). Returns (H, k_ms) or None."""
    t0 = a - H1
    bd = np.searchsorted(t, t0 + np.arange(0, 60 + 181) * MIN, "left")
    mx = [int(p[bd[j]:bd[j + 1]].max()) if bd[j + 1] > bd[j] else 0 for j in range(60 + 180)]
    for k in range(60, 60 + 180):
        H = max(mx[k - 60:k])
        if H and bd[k + 1] > bd[k] and int(p[bd[k]:bd[k + 1]].min()) <= H * (1 - 0.003):
            return H, t0 + k * MIN
    return None


def pct(x, q):
    x = [v for v in x if v == v]
    return float("nan") if not x else float(np.percentile(x, q))


def main():
    t_start = time.time()
    rows = [r for r in L.rows(ROOT, "x_e25_cn") if r["level_e8"]]
    a8 = {L.skey(r): r for r in L.rows(ROOT, "a8_l1")}
    if NLIM:
        rows = rows[:NLIM]
    ref = {(r["sym"], int(r["ent"])): r for r in csv.DictReader(open(REF, encoding="utf-8"))}
    rng = np.random.default_rng(SEED)
    rng5 = np.random.default_rng(SEED + 1)
    real, twin, gate_bad, dropped, lifes = [], [], [], 0, []
    for n, r in enumerate(rows):
        per = per_of(r["mo"])
        lv, ent = r["level_e8"], r["ent"]
        t, p, okd = C.path(per, r["sym"], ent - 31 * MIN, ent + H4 + MIN)
        if not C.full(okd, ent - 31 * MIN, ent + H4 + MIN) or len(t) < 50:
            dropped += 1
            continue
        x = C.ext(t, p, ent, ent + H4, 0)
        g = ref.get((r["sym"], ent))
        if g is not None and x is not None and g["h4_full"] == "1" and (int(float(g["h4_pmax"])) != x[0] or int(float(g["h4_pmin"])) != x[1]):
            gate_bad.append((r["sym"], ent))
        ie = int(np.searchsorted(t, ent, "left"))
        i60 = int(np.searchsorted(t, ent + 60 * MIN, "right"))
        nat_e = natr30(t, p, ent)
        ix = int(np.searchsorted(t, min(r["ext"], ent + H4), "right"))     # own life (cut at 4 h)
        seg_l = p[ie:ix]
        life = dict(r=r, cut=int(r["ext"] > ent + H4), touch={})
        if len(seg_l) > 1:
            rmn = np.minimum.accumulate(seg_l)
            for kind, keys in (("p", HG), ("n", HN)):
                for d in keys:
                    if kind == "n" and nat_e != nat_e:
                        continue
                    A = int(round(lv * (1 - (d if kind == "p" else d * nat_e) / 100.0)))
                    for tau in ARM:
                        m = (seg_l >= A) & (rmn < A * (1 - tau))
                        if m.any():
                            life["touch"][(kind, d, tau)] = (int(t[ie + int(m.argmax())]) - ent) / 1000.0, 100.0 * (r["ent_px"] - A) / r["ent_px"]
        lifes.append(life)
        for lab in BREAKS:
            b = float(lab) if lab != "2N" else (min(2.0 * nat_e, 5.0) if nat_e == nat_e else None)
            hit = find_break(t[:i60], p[:i60], lv, ie, b) if b else None
            if hit is None:
                real.append(dict(r=r, b=lab, bn=b, w=None))
                continue
            nat = natr30(t, p, int(t[hit]))
            for w in (WINS if lab != "2N" else (60,)):
                rec = scan(t, p, lv, hit, b, w, nat)
                rec.update(r=r, b=lab, bn=b, w=w)
                if lab in ("1.0", "2N") and w == 60:
                    rec["fills"] = fills(t, p, lv, hit, b, nat)
                if lab == "1.0" and w == 60:
                    rec["n5"] = shift_null(t, p, lv, hit, 60, rng5)
                real.append(rec)
        # twins: 3 draws, the same coin and month
        m0, m1 = month_range(ent)
        hi = min(m1, C.T.LAST_MS - 3 * H1 - H1)
        for k in range(DRAWS):
            for _try in range(TRIES):
                a = int(rng.integers(m0, hi))
                t2, p2, okd2 = C.path(per, r["sym"], a - 91 * MIN, a + 4 * H1)
                if not C.full(okd2, a - 91 * MIN, a + 4 * H1) or len(t2) < 100:
                    continue
                tl = twin_level(t2, p2, a)
                if tl is None:
                    continue
                H, tk = tl
                got, buf = False, []
                nat_e = natr30(t2, p2, tk)
                for lab in BREAKS:
                    b = float(lab) if lab != "2N" else (min(2.0 * nat_e, 5.0) if nat_e == nat_e else None)
                    hit = find_break(t2, p2, H, int(np.searchsorted(t2, tk, "left")), b) if b else None
                    if hit is None or int(t2[hit]) > tk + 90 * MIN:
                        continue
                    nat = natr30(t2, p2, int(t2[hit]))
                    for w in (WINS if lab != "2N" else (60,)):
                        rec = scan(t2, p2, H, hit, b, w, nat)
                        rec.update(r=r, b=lab, bn=b, w=w, draw=k)
                        if lab in ("1.0", "2N") and w == 60:
                            rec["fills"] = fills(t2, p2, H, hit, b, nat)
                        if lab == "1.0" and w == 60:
                            rec["n5"] = shift_null(t2, p2, H, hit, 60, rng5)
                        buf.append(rec)
                    got = got or lab != "2N"          # a try is accepted by the 1.0 / 0.3 % breaks only (keeps the draws of the first run); 2N records ride along
                if got:
                    twin.extend(buf)
                    break
        if (n + 1) % 100 == 0:
            print(f"{n + 1} / {len(rows)} trades, {time.time() - t_start:.0f} s", file=sys.stderr, flush=True)
    wall = time.time() - t_start
    write(real, twin, a8, gate_bad, dropped, len(rows), wall, lifes)


def fmt(x, w=2):
    return "—" if x != x else f"{x:.{w}f}"


def bin_of(d):
    for lo, hi in DBINS:
        if lo <= d < hi:
            return (lo, hi)


def blab(lo, hi):
    return "< 0 (back above the level)" if lo < -1e8 else f">= {lo:g}" if hi > 1e8 else f"[{lo:g}, {hi:g})"


def write(real, twin, a8, gate_bad, dropped, nrows, wall, lifes):
    L1 = []
    # ---------------- blind part
    o = [f"# TK-1056 D0 descriptive count, part 1 (blind: raw price only, no engine row)\n",
         f"Source: base `x_e25_cn` first-come rows, {nrows} trades, entries 01.08.2025–13.11.2026; dropped (path incomplete) {dropped}; gate vs TK-1026 h4 max / min: {'PASS' if not gate_bad else 'FAIL ' + str(gate_bad[:5])}. Wall {wall:.0f} s, one process.",
         "Break = first print ≤ L × (1 − b) within 60 min of the fill (twin: pseudo-level H = highest print of the previous 60 min, first break within 90 min of a random start). Raw path, no stop / take / exit. Depth = (L − Rmax)/L, % (negative = back above the level).",
         "Twin = 3 draws per real trade, same coin and calendar month, seed 1056 (measured; the pseudo-level is a recent high, not a pivot level).\n"]
    for lab in BREAKS:
        for w in (WINS if lab != "2N" else (60,)):
            bnum = float(lab) if lab != "2N" else None
            R = [x for x in real if x["b"] == lab and x.get("w") == w]
            Tw = [x for x in twin if x["b"] == lab and x["w"] == w]
            nb = sum(1 for x in real if x["b"] == lab and x.get("w") is None)
            tag = "main" if (lab, w) == ("1.0", 60) else "side"
            ttl = f"b = {lab} %" if bnum else "b = 2 NATR (min(2 × NATR of the 30 min before the fill, 5 %); the twin: before the pseudo-level start)"
            o.append(f"## {ttl}, W = {w} min ({tag}): real breaks {len(R)} (no break within 60 min: {nb}), twin breaks {len(Tw)}\n")
            if not R:
                continue
            o.append("Distribution of the max return depth (percentiles over breaks; % of the level, and in NATR):\n")
            o.append("| group | n | p10 | p25 | p50 | p75 | p90 | p50 in NATR | p25 in NATR | p75 in NATR | NATR p50 % |\n|---|---|---|---|---|---|---|---|---|---|---|")
            for nm, grp in (("real 2025", [x for x in R if per_of(x["r"]["mo"]) == "2025"]), ("real 2026", [x for x in R if per_of(x["r"]["mo"]) == "2026"]), ("real pooled", R), ("twin pooled", Tw)):
                d = [x["rmax_dep"] for x in grp]
                dn = [x["rmax_dep_n"] for x in grp]
                o.append(f"| {nm} | {len(grp)} | {fmt(pct(d, 10))} | {fmt(pct(d, 25))} | {fmt(pct(d, 50))} | {fmt(pct(d, 75))} | {fmt(pct(d, 90))} | {fmt(pct(dn, 50))} | {fmt(pct(dn, 25))} | {fmt(pct(dn, 75))} | {fmt(pct([x['natr'] for x in grp], 50))} |")
            if bnum:
                o.append("\nReach curve S(d) = share of breaks whose max return got to depth d (L × (1 − d)) or above, % of breaks (d < b only; real 2025 / real 2026 / real pooled / twin) and the density in the step:\n")
                o.append("| d % below the level | real 2025 | real 2026 | real pooled | twin | real pooled − twin pp | real step mass % of breaks (S(d) − S(d_prev)) | twin step mass |\n|---|---|---|---|---|---|---|---|")
                ds = [d for d in GRID if d < bnum]
                sv = {}
                for d in ds:
                    def S(grp):
                        ok = [x for x in grp if x["touch"].get(("p", d)) is not None]
                        return (100.0 * sum(1 for x in ok if x["touch"][("p", d)] is not False) / len(ok), len(ok)) if ok else (float("nan"), 0)
                    sv[d] = (S([x for x in R if per_of(x["r"]["mo"]) == "2025"]), S([x for x in R if per_of(x["r"]["mo"]) == "2026"]), S(R), S(Tw))
                for i, d in enumerate(ds):
                    a25, a26, ap, at = sv[d]
                    prev = sv[ds[i - 1]] if i else None
                    dens = f"{fmt(ap[0] - prev[2][0], 1)}" if prev else "—"
                    densT = f"{fmt(at[0] - prev[3][0], 1)}" if prev else "—"
                    o.append(f"| {d:g} | {fmt(a25[0], 1)} ({a25[1]}) | {fmt(a26[0], 1)} ({a26[1]}) | {fmt(ap[0], 1)} ({ap[1]}) | {fmt(at[0], 1)} ({at[1]}) | {fmt(ap[0] - at[0], 1)} | {dens} | {densT} |")
            o.append("\nReach in NATR multiples (depth = k × NATR below the level; defined where k × NATR < b):\n")
            o.append("| k NATR | real pooled S % (n defined) | twin S % (n) | real − twin pp |\n|---|---|---|---|")
            for k in NGRID:
                def SN(grp):
                    ok = [x for x in grp if x["touch"].get(("n", k)) is not None]
                    return (100.0 * sum(1 for x in ok if x["touch"][("n", k)] is not False) / len(ok), len(ok)) if ok else (float("nan"), 0)
                ar, at = SN(R), SN(Tw)
                o.append(f"| {k:g} | {fmt(ar[0], 1)} ({ar[1]}) | {fmt(at[0], 1)} ({at[1]}) | {fmt(ar[0] - at[0], 1)} |")
            o.append("\nSwing chain (zigzag turn 0.3 % after the break; peaks of the bounces): share with a first peak, depth of H1 and the lower-high gap H1 − H2 (% of the level), share of the second peaks at or above H1 − 0.1 % and above H1:\n")
            o.append("| group | breaks | with H1 % | H1 depth p25 / p50 / p75 | with H2 % | H1 − H2 gap p25 / p50 / p75 | H2 ≥ H1 − 0.1 % of the H2 | H2 above H1 % of the H2 |\n|---|---|---|---|---|---|---|---|")
            for nm, grp in (("real", R), ("twin", Tw)):
                h1 = [x["h1_dep"] for x in grp if x["h1_dep"] == x["h1_dep"]]
                h2 = [(x["h1_dep"], x["h2_dep"]) for x in grp if x["h2_dep"] == x["h2_dep"]]
                gap = [b2 - a1 for a1, b2 in h2]
                near = sum(1 for a1, b2 in h2 if b2 <= a1 + 0.1)
                above = sum(1 for a1, b2 in h2 if b2 < a1)
                o.append(f"| {nm} | {len(grp)} | {fmt(100.0 * len(h1) / len(grp), 1)} | {fmt(pct(h1, 25))} / {fmt(pct(h1, 50))} / {fmt(pct(h1, 75))} | {fmt(100.0 * len(h2) / len(grp), 1)} | {fmt(pct(gap, 25))} / {fmt(pct(gap, 50))} / {fmt(pct(gap, 75))} | {fmt(100.0 * near / len(h2), 1) if h2 else '—'} | {fmt(100.0 * above / len(h2), 1) if h2 else '—'} |")
            o.append("\nRe-sell at first touch of the anchor (fill at the anchor on the first print strictly above it; raw 60 min forward; MAE / MFE in % of the fill; stop-first share of the resolved = stop / (stop + take) for stop s above the fill, take t below; a driftless walk gives t / (s + t) = 67 / 80 / 50 / 67 %; «L5» = the stop at L × 1.005):\n")
            hdr = "| anchor | group | n filled | mean MAE | mean MFE | MAE ≥ 1 % share | MFE ≥ 1 % share | " + " | ".join(f"stop-first s{s} t{tk} (open)" for s, tk in PAIRS) + " | L5 t1 stop-first (open) |"
            o.append(hdr + "\n|" + "---|" * (hdr.count("|") - 1))
            for kd in ([("p", d) for d in GRID if 0.0 <= d < bnum] if bnum else [("n", k) for k in NGRID]):
                for nm, grp in (("real", R), ("twin", Tw)):
                    f = [x["touch"][kd] for x in grp if isinstance(x["touch"].get(kd), dict)]
                    if not f:
                        continue
                    cells = []
                    for key in [f"{s}_{tk}" for s, tk in PAIRS] + ["L5_1.0"]:
                        st = sum(1 for z in f if z[key] == "stop")
                        tk_ = sum(1 for z in f if z[key] == "take")
                        op = sum(1 for z in f if z[key] == "open")
                        cells.append(f"{fmt(100.0 * st / (st + tk_), 0) if st + tk_ else '—'} % ({op})")
                    o.append(f"| {kd[1]:g}{' %' if kd[0] == 'p' else ' NATR'} | {nm} | {len(f)} | {fmt(np.mean([z['mae'] for z in f]))} | {fmt(np.mean([z['mfe'] for z in f]))} | {fmt(100.0 * np.mean([z['mae'] >= 1 for z in f]), 0)} % | {fmt(100.0 * np.mean([z['mfe'] >= 1 for z in f]), 0)} % | " + " | ".join(cells) + " |")
            if (lab, w) == ("1.0", 60):
                o.append("\nN5 = the time-shift null on the SAME setups: 5 entries per break at random times uniform in [break, break + 60 min] (fill = the print at that time, no bounce condition, the same 60 min forward and the same first-passage rules), grouped by the depth of the fill below the level (± 0.1 % around the anchor). The first-touch rows above are the entries that ARRIVE from below at that depth; N5 is any time at that depth after the break:\n")
                hdr = "| depth of the fill % | group | n fills | " + " | ".join(f"stop-first s{s} t{tk} (open)" for s, tk in PAIRS) + " | L5 t1 stop-first (open) |"
                o.append(hdr + "\n|" + "---|" * (hdr.count("|") - 1))
                for c in (0.1, 0.3, 0.5, 0.75):
                    for nm, grp in (("real N5", R), ("twin N5", Tw)):
                        f = [z for x in grp for z in x.get("n5", []) if abs(z["dep"] - c) <= (0.1 if c < 0.7 else 0.15)]
                        if not f:
                            continue
                        cells = []
                        for key in [f"{s}_{tk}" for s, tk in PAIRS] + ["L5_1.0"]:
                            st = sum(1 for z in f if z[key] == "stop")
                            tk_ = sum(1 for z in f if z[key] == "take")
                            op = sum(1 for z in f if z[key] == "open")
                            cells.append(f"{fmt(100.0 * st / (st + tk_), 0) if st + tk_ else '—'} % ({op})")
                        o.append(f"| {c:g} ± {0.1 if c < 0.7 else 0.15:g} | {nm} | {len(f)} | " + " | ".join(cells) + " |")
            o.append("\nAfter the max return (60 min raw forward from the peak; the peak is the maximum of the window, so this is hindsight): further fall share ≥ 1 % / ≥ 2.5 % and rise above the peak share ≥ 1 %, by depth bin (real / twin):\n")
            o.append("| depth bin of Rmax % | group | n | fall ≥ 1 % | fall ≥ 2.5 % | rise ≥ 1 % |\n|---|---|---|---|---|---|")
            for lo, hi in DBINS:
                for nm, grp in (("real", R), ("twin", Tw)):
                    z = [x for x in grp if lo <= x["rmax_dep"] < hi]
                    if z:
                        o.append(f"| {blab(lo, hi)} | {nm} | {len(z)} | {fmt(100.0 * np.mean([x['post_fall'] >= 1 for x in z]), 0)} % | {fmt(100.0 * np.mean([x['post_fall'] >= 2.5 for x in z]), 0)} % | {fmt(100.0 * np.mean([x['post_rise'] >= 1 for x in z]), 0)} % |")
            o.append("")
    open(f"{OUT}/depth_blind.md", "w", encoding="utf-8").write("\n".join(o))
    # ---------------- join part: engine rows of the base and A8 L1 by the depth bin of the main reading
    j = ["# TK-1056 D0 descriptive count, part 2 (join with the stored engine rows; pp = % of the deposit, Σ over the 16 months, position = deposit, no leverage; long wins = non-stop, non-rt/be, P&L > 0; small wins = rt/be > 0; small minuses = non-stop ≤ 0; stops)\n"]

    def vessel(rr):
        out = {}
        for nm, f in (("long wins", lambda r: r["kind"] != "stop" and r["kind"] not in ("rt", "be") and r["pnl"] > 0),
                      ("small wins", lambda r: r["kind"] in ("rt", "be") and r["pnl"] > 0),
                      ("small minuses", lambda r: r["kind"] != "stop" and r["pnl"] <= 0),
                      ("stops", lambda r: r["kind"] == "stop")):
            s = [r for r in rr if f(r)]
            out[nm] = (len(s), sum(r["pnl"] for r in s) / 25.0)
        return out
    for b in ("1.0", "0.3"):
        w = 60
        R = [x for x in real if x["b"] == b and x.get("w") == w]
        nobrk = [x["r"] for x in real if x["b"] == b and x.get("w") is None]
        j.append(f"## b = {b} %, W = {w} min: base and A8 L1 by the depth bin of the max return (the same 615 setups; no-break row = no print ≤ L × (1 − b) within 60 min of the fill)\n")
        j.append("| depth bin of Rmax % | n | base long wins n / pp | base small wins | base small minuses | base stops | base NET pp | A8 L1 long wins | A8 L1 small minuses | A8 L1 stops | A8 L1 NET pp | share of base long-win pp % | share of base stops pp % |\n|" + "---|" * 13)
        tot = vessel([x["r"] for x in R] + nobrk)
        for lo, hi in DBINS + (("nobreak", None),):
            if lo == "nobreak":
                rr, lab = nobrk, "no break ≤ 60 min"
            else:
                rr, lab = [x["r"] for x in R if lo <= x["rmax_dep"] < hi], blab(lo, hi)
            v = vessel(rr)
            va = vessel([a8[L.skey(r)] for r in rr if L.skey(r) in a8])
            net = sum(v[k][1] for k in v)
            neta = sum(va[k][1] for k in va)
            lw = tot["long wins"][1] or 1.0
            st = tot["stops"][1] or 1.0
            j.append(f"| {lab} | {len(rr)} | {v['long wins'][0]} / {v['long wins'][1]:+.2f} | {v['small wins'][0]} / {v['small wins'][1]:+.2f} | {v['small minuses'][0]} / {v['small minuses'][1]:+.2f} | {v['stops'][0]} / {v['stops'][1]:+.2f} | {net:+.2f} | {va['long wins'][0]} / {va['long wins'][1]:+.2f} | {va['small minuses'][0]} / {va['small minuses'][1]:+.2f} | {va['stops'][0]} / {va['stops'][1]:+.2f} | {neta:+.2f} | {100.0 * v['long wins'][1] / lw:.0f} | {100.0 * v['stops'][1] / st:.0f} |")
        j.append("")
    j.append("## Action H, hold through to the depth and then stop: the touched set by base class (own life of the base trade, cut at 4 h; touched = the price rises through the anchor after a print below it by the arm margin (0 = any print below, tick flicker counts; 0.3 % = a real bounce from a low 0.3 % under the anchor), before the base exit)\n")
    j.append(f"Model line: the whole position leaves at the anchor, banked = (fill − anchor)/fill % less {RT_FEE} % round trip; it ignores the ladder lots the engine already took (so for long wins the model cost is an upper bound). Σ in pp of the deposit over 16 months, position = deposit. base = the stored base cell, A8 = the stored A8 L1 rows of the same setups.\n")
    j.append("| anchor | class | n in class | n touched | touched Σ base pp | touched Σ A8 L1 pp | mean banked at the anchor % (gross) | model Σ pp if it exits at the anchor | model − base Σ pp |\n|---|---|---|---|---|---|---|---|---|")
    clsf = (("long wins", lambda r: r["kind"] != "stop" and r["kind"] not in ("rt", "be") and r["pnl"] > 0), ("small wins", lambda r: r["kind"] in ("rt", "be") and r["pnl"] > 0),
            ("small minuses", lambda r: r["kind"] != "stop" and r["pnl"] <= 0), ("stops", lambda r: r["kind"] == "stop"))
    for kd in [("p", d, tau) for tau in ARM for d in HG] + [("n", d, tau) for tau in ARM for d in HN]:
        tot = [0, 0.0, 0.0, 0.0]
        kl = f"{kd[1]:g}{' %' if kd[0] == 'p' else ' NATR'}, arm {kd[2] * 100:g} %"
        for nm, f in clsf:
            grp = [x for x in lifes if f(x["r"])]
            tc = [x for x in grp if kd in x["touch"]]
            sb = sum(x["r"]["pnl"] for x in tc) / 25.0
            sa = sum(a8[L.skey(x["r"])]["pnl"] for x in tc if L.skey(x["r"]) in a8) / 25.0
            bk = [x["touch"][kd][1] for x in tc]
            ms = sum(b_ - RT_FEE for b_ in bk)
            j.append(f"| {kl} | {nm} | {len(grp)} | {len(tc)} | {sb:+.2f} | {sa:+.2f} | {fmt(float(np.mean(bk)) if bk else float('nan'))} | {ms:+.2f} | {ms - sb:+.2f} |")
            tot = [tot[0] + len(tc), tot[1] + sb, tot[2] + ms, tot[3] + sa]
        j.append(f"| {kl} | all | {len(lifes)} | {tot[0]} | {tot[1]:+.2f} | {tot[3]:+.2f} | | {tot[2]:+.2f} | {tot[2] - tot[1]:+.2f} |")
    j.append(f"\nLives cut at 4 h: {sum(x['cut'] for x in lifes)} of {len(lifes)}; first up-touch time after the fill, p25 / p50 / p75 min at 0.3 %: " + " / ".join(fmt(pct([x['touch'][('p', 0.3, 0.0)][0] / 60.0 for x in lifes if ('p', 0.3, 0.0) in x['touch']], q), 1) for q in (25, 50, 75)) + "; arm 0.3 %: " + " / ".join(fmt(pct([x['touch'][('p', 0.3, 0.003)][0] / 60.0 for x in lifes if ('p', 0.3, 0.003) in x['touch']], q), 1) for q in (25, 50, 75)) + "\n")
    open(f"{OUT}/depth_join.md", "w", encoding="utf-8").write("\n".join(j))
    # per-break rows (real and twin) for the next steps
    with open(f"{OUT}/depth_rows.csv", "w", encoding="utf-8", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow(["kind", "sym", "ent", "per", "b", "w", "natr", "rmax_dep", "rmax_dep_n", "tmax_s", "h1_dep", "h2_dep", "h3_dep", "th1_s", "th2_s", "th3_s", "base_kind", "base_pnl_pp", "a8_kind", "a8_pnl_pp"] + [f"tt_{d:g}" for d in GRID])
        for kind, grp in (("real", real), ("twin", twin)):
            for x in grp:
                r = x["r"]
                if x.get("w") is None:        # no print <= L x (1 - b) within 60 min of the fill: a row with blank depth columns (the denominator of every share)
                    if kind == "real":
                        wr.writerow([kind, r["sym"], r["ent"], per_of(r["mo"]), x["b"], "", "", "", "", "", "", "", "", "", "", "", r["kind"], f"{r['pnl'] / 25.0:.4f}", "", ""] + [""] * len(GRID))
                    continue
                ar = a8.get(L.skey(r)) if kind == "real" else None
                wr.writerow([kind, r["sym"], r["ent"], per_of(r["mo"]), x["b"], x["w"], f"{x['natr']:.4f}", f"{x['rmax_dep']:.4f}", f"{x['rmax_dep_n']:.4f}", f"{x['tmax_s']:.1f}", f"{x['h1_dep']:.4f}", f"{x['h2_dep']:.4f}", f"{x['h3_dep']:.4f}", f"{x['th1_s']:.1f}", f"{x['th2_s']:.1f}", f"{x['th3_s']:.1f}",
                             r["kind"] if kind == "real" else "", f"{r['pnl'] / 25.0:.4f}" if kind == "real" else "", ar["kind"] if ar else "", f"{ar['pnl'] / 25.0:.4f}" if ar else ""] + [("" if x["touch"].get(("p", d)) is None else "-1" if x["touch"][("p", d)] is False else f"{x['touch'][('p', d)]['tt']:.1f}") for d in GRID])
    with open(f"{OUT}/fills_rows.csv", "w", encoding="utf-8", newline="") as fh:
        wr = csv.writer(fh)
        cols = ["tfill", "dep", "mfe", "mae", "term"] + [f"o{k}" for k in PAIR_KEYS]
        wr.writerow(["kind", "sym", "ent", "b", "tb", "base_ext", "base_kind", "anchor", "line", "filled"] + cols)
        for kind, grp in (("real", real), ("twin", twin)):
            for x in grp:
                if x.get("fills") is None:
                    continue
                r = x["r"]
                for f in x["fills"]:
                    wr.writerow([kind, r["sym"], r["ent"], x["b"], x["tb"], r["ext"] if kind == "real" else "", r["kind"] if kind == "real" else "", f["anchor"], f["line"], f["filled"]]
                                + [(f"{f[c]:.4f}" if isinstance(f.get(c), float) else f.get(c, "")) for c in cols])
    print(f"done: wall {wall:.0f} s; real records {len(real)}, twin records {len(twin)}; gate bad {len(gate_bad)}; dropped {dropped}")


if __name__ == "__main__":
    main()
