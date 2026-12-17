#!/usr/bin/env python3
"""TK-1125 wick page export (srv): every trade of one LAYER (an exit set) of the current base -> the data of the page /data/pages/ml/wick/ (:8090).

Seen data only (a day after 13.11.2026 is never read); a DESCRIPTION of trades already counted, no new run, no engine. Nothing is averaged; a sum exists only per coin and per episode.

Input (the schema of `kb/task/TK-1125/data/levers/casebook-fills.csv`; ANOTHER exit set = another csv of the same columns, e.g. the trailing-stop fills, with `--layer <name>`):
  coin, episode_start, side (buy|sell), rung, price_in, exit_kind, price_out, usd, t_in_ms, t_out_ms, sd, window_ms (+ c0, sg0, r0..r4, tick of the window of the fill)
Per ARMED EPISODE with a fill (a chain of catalogue wicks of one coin, each within 24 h of the previous one; the key = coin + episode_start) one tape decode serves all its fills:
  data/ep/<coin>_<episode start ms>.bin.gz   the series of the episode (shared by all layers; rewritten only when a layer needs a wider span):
      per second of the 1-s grid (x = t0 + s * 1000 ms): last print, high - last, last - low (nothing hidden: every second keeps its high / low / last), the Kalman centre and the MAD sigma of the kernel
      (coin_fit.grid_filter, the function of the kernel: the live level of the second; checked against the filter of every window the way the kernel started it), the armed intervals and the ladder of every window with
      fills (the page draws centre -/+ r_k x sigma, rounded to the tick, exactly like levers.machines2), the catalogue wicks with their class (A / B / C of coin_fit, a hindsight label).
  data/<layer>/index.json                   months, coins, episodes (time order), every fill of the layer with: entry / exit time / price / kind / $, the best price while it was open (mfe_bps / mae_bps vs the entry,
      before fees), «at the wick» = a same-side catalogue wick whose extreme is within 2 s of the entry (+ its class A / B / C, the signed distance in ms to the nearest same-side wick within 1 h), and the check columns.
  data/layers.json                          the list of layers (the page shows the layer switch when there is more than one).
Months (GMT+4): `--months 2026-10,2026-09` = 14.10 - 13.11 and 14.09 - 13.10 (the 14th 00:00 to the next 14th 00:00); an episode belongs to the month of its FIRST fill (its later fills stay with it).
Checks printed at the end (the numbers go to the report): $ recomputed from the two prices and the fees (to the cent), the tape has a print at the exact ms of every entry / exit, the kernel filter against the series.
Usage (srv, nice): PYTHONPATH=<code dir> python wick_page_export.py --out /data/pages/ml/wick/data --layer base [--fills <csv>] [--months 2026-10,2026-09] [--procs 8] [--limit N]

RUN LAYERS (`--run <id>`, ids and settings in `wick_page_layers.json`, the adapter in `wick_page_runs.py`): a wick-only run (v1 .. v3) with ITS OWN entries, episodes and windows instead of the stored base fills. Fills = the headline setting of the
run's fills.csv.gz (the exit columns of the rule), entries 14.09.2026 00:00 UTC .. 13.11.2026 23:59 UTC (the period of the run's per-coin-last-2-months.csv: the per-coin $ must equal that csv to the cent, else nothing is written);
episodes = the chains of the base's wicks that hold the entries (+ the armed episodes without a fill of the coins shown); the series file of an episode is the layer's own (`ep/<layer>/...`), it carries the run's windows: the
selector's armed seconds (`armed`), the run's own armed seconds (`act`: selector AND the gate / trigger of the setting, recomputed from the tape and checked against the run's per-window counts) and the rung levels of the setting
(ladder A in sigma, or the burst rungs from the per-second excursion arrays `ub`, `us`). Extra fill columns: lvl (the run's rung level), cen (the live centre at the decision), mul (the multiple), ok_arm / ok_lvl / ok_cen.
Usage: ... wick_page_export.py --out /data/pages/ml/wick/data --run v3rung --run-root /data/tk1125/wick-layers/src [--procs 8] [--limit N]"""
import argparse
import datetime as dt
import glob
import gzip
import hashlib
import json
import multiprocessing as mp
import os
import struct
import sys
import time

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
from coin_fit import AI, MK, POS, STEP, TK, WARM

EP0 = dt.datetime(1970, 1, 1)
GM4 = 4 * 3600 * 1000
H24_MS = 24 * 3600 * 1000
MAIN_SEL = 1                                    # the selector of the base: top 20, armed 24 h (levers.SELECTORS[1])
AT_WICK_MS = 2000                               # «at the wick»: the entry within 2 s of the extreme of a same-side catalogue wick
NEAR_MS = 3_600_000                             # the nearest wick is told when within 1 h
PAD_BEFORE = 30 * 60_000                        # the chart starts 30 min before the first fill (or at the first window, the earlier of the two) ...
PAD_AFTER = 5 * 60_000                          # ... and ends 5 min after the last exit / the last armed second of a window with fills
KINDS = ["maker at the target", "taker at arming", "time-out taker", "end of tape", "cancel-and-exit taker", "hard stop taker"]
# levers.WCOLS (the first columns the shards hold); a test compares them with levers.py
WCOLS = ("coin", "fam", "id", "D", "wend", "status", "nk", "tick", "c0", "sg0", "r0", "r1", "r2", "r3", "r4", "t_first", "t_last", "n_ev", "pred", "armed_n", "tc50", "tc90")
FILL_COLS = ["ep", "side", "rung", "t_in", "p_in", "t_out", "p_out", "kind", "usd", "pct", "mfe", "mae", "wick", "wcls", "dtw", "wk", "win", "ok_usd", "ok_t"]
RUN_COLS = ["lvl", "cen", "mul", "ok_arm", "ok_lvl", "ok_cen"]       # a run layer: the run's rung level, the live centre at the decision, the multiple; checks (-1 = not checkable: a virtual-rung entry)
LAT_MS = 4
EP_COLS = ["coin", "start", "month", "hours", "wicks", "fills", "usd", "file", "t0", "t1"]


def parse_ms(s):
    """'dd.mm.yyyy hh:mm:ss' GMT+4 -> epoch ms."""
    return int(round((dt.datetime.strptime(s, "%d.%m.%Y %H:%M:%S") - EP0).total_seconds() * 1000)) - GM4


def month_ms(date):
    """'2026-10' -> (from, to) ms of the 14th 00:00 GMT+4 to the next 14th 00:00 GMT+4."""
    y, m = int(date[:4]), int(date[5:7])
    a = dt.datetime(y, m, 14)
    b = dt.datetime(y + (m == 12), m % 12 + 1, 14)
    return int((a - EP0).total_seconds() * 1000) - GM4, int((b - EP0).total_seconds() * 1000) - GM4


def month_label(date):
    a = dt.datetime(int(date[:4]), int(date[5:7]), 14)
    b = dt.datetime(a.year + (a.month == 12), a.month % 12 + 1, 14) - dt.timedelta(days=1)
    return f"{a:%d.%m} – {b:%d.%m.%Y}"


def chains(tk, wms):
    """As levers_agg.chains: (starts, ends) of the armed episodes of one coin from the wick-known times tk (sorted)."""
    if not len(tk):
        return np.zeros(0), np.zeros(0)
    br = np.nonzero(np.diff(tk) > wms)[0]
    st = np.concatenate([[0], br + 1])
    en = np.concatenate([br, [len(tk) - 1]])
    return tk[st].astype(np.float64), (tk[en] + wms).astype(np.float64)


# ------------------------------------------------------------------ series
def second_series(t, pe8, x0, n):
    """High / low / last print of every second [x0 + s 1000, x0 + (s+1) 1000), s < n -> three int64 arrays (price x 1e8). An empty second carries the last print of the earlier ones."""
    i0 = int(np.searchsorted(t, x0, side="left"))
    i1 = int(np.searchsorted(t, x0 + n * 1000, side="left"))
    tt, pp = t[i0:i1], pe8[i0:i1]
    last = np.full(n, -1, np.int64)
    hi = np.full(n, -1, np.int64)
    lo = np.full(n, -1, np.int64)
    if len(tt):
        b = ((tt - x0) // 1000).astype(np.int64)
        st = np.flatnonzero(np.concatenate([[True], b[1:] != b[:-1]]))
        en = np.concatenate([st[1:], [len(b)]])
        bs = b[st]
        hi[bs] = np.maximum.reduceat(pp, st)
        lo[bs] = np.minimum.reduceat(pp, st)
        last[bs] = pp[en - 1]
    has = last >= 0
    ix = np.where(has, np.arange(n), 0)
    np.maximum.accumulate(ix, out=ix)
    first = int(pe8[i0 - 1]) if i0 > 0 else (int(pp[0]) if len(pp) else 0)
    lead = ~has & (np.cumsum(has) == 0)
    last_f = np.where(has[ix], last[ix], first)
    last_f[lead] = first
    hi = np.where(has, hi, last_f)
    lo = np.where(has, lo, last_f)
    return hi, lo, last_f


def enc(a):
    """Delta-coded ints; int32 when it fits, else int64 -> (bytes, dtype name)."""
    d = np.diff(a.astype(np.int64), prepend=0)
    if d.size and (d.max() > 2 ** 31 - 1 or d.min() < -2 ** 31):
        return d.astype("<i8").tobytes(), "i8"
    return d.astype("<i4").tobytes(), "i4"


def pack_episode(meta, arrays):
    """gzip( u32 json length | json | pad to 4 | the arrays one after another ); meta['arrays'] = [[name, dtype, n], ...]."""
    meta = dict(meta)
    meta["arrays"] = []
    blobs = []
    for name, a, delta in arrays:
        if delta:
            b, dtn = enc(a)
        else:
            dtn = "i4" if (a.size == 0 or (a.max() <= 2 ** 31 - 1 and a.min() >= -2 ** 31)) else "i8"
            b = a.astype("<" + dtn).tobytes()
        meta["arrays"].append([name, dtn, int(a.size), bool(delta)])
        blobs.append(b)
    js = json.dumps(meta, separators=(",", ":")).encode("utf-8")
    pad = (-(4 + len(js))) % 8
    raw = struct.pack("<I", len(js)) + js + b"\0" * pad + b"".join(blobs)
    return gzip.compress(raw, 6)


def unpack_episode(buf):
    """The inverse of pack_episode (for the test and the check): -> (meta, {name: int64 array, deltas summed})."""
    raw = gzip.decompress(buf)
    (n,) = struct.unpack("<I", raw[:4])
    meta = json.loads(raw[4:4 + n].decode("utf-8"))
    pos = 4 + n + ((-(4 + n)) % 8)
    out = {}
    for name, dtn, cnt, delta in meta["arrays"]:
        w = 8 if dtn == "i8" else 4
        a = np.frombuffer(raw[pos:pos + cnt * w], dtype="<" + dtn).astype(np.int64)
        pos += cnt * w
        out[name] = np.cumsum(a) if delta else a
    return meta, out


# ------------------------------------------------------------------ wicks
def wick_class_of(attrs, coin_id, side, tx):
    """The class (0 A / 1 B / 2 C) of the burst of attrs (coin_fit.ACOLS rows) of this coin and side that holds the wick at tx; -1 when none / not classified."""
    m = attrs[(attrs[:, AI["coin"]] == coin_id) & (attrs[:, AI["side"]] == side) & (attrs[:, AI["t_first"]] <= tx + 1) & (attrs[:, AI["t_last"]] >= tx - 1)]
    if not len(m):
        return -1
    c = m[0, AI["cls"]]
    return int(c) if c == c else -1


def nearest_wick(wt, t):
    """(index, signed ms t - wick) of the wick time in the sorted array wt nearest to t; (-1, None) when empty."""
    if not len(wt):
        return -1, None
    j = int(np.searchsorted(wt, t))
    best = -1
    for k in (j - 1, j):
        if 0 <= k < len(wt) and (best < 0 or abs(t - wt[k]) < abs(t - wt[best])):
            best = k
    return best, float(t - wt[best])


def clean(x):
    return float(f"{x:.12g}")


def usd_check(sd, p_in, p_out, kind):
    """The $ of a 500 $ position from the two prices and the fees: the exit leg maker (1.4 bps) for the target, taker (3.5) for the others; the entry leg maker (resting) or taker (virtual) - the closer one of the two."""
    gross = sd * (p_out - p_in) / p_in * POS
    fo = MK if kind == 0 else TK
    a = gross - (MK + fo) * POS / 1e4
    b = gross - (TK + fo) * POS / 1e4
    return a, b


# ------------------------------------------------------------------ one coin
def coin_job(job):
    os.nice(19)
    sym, eps, kinds, outd, rewrite, rx = job
    tape = cf.CoinTape(sym)
    res_eps, res_fills = [], []
    t_job = time.time()
    for ep in eps:
        res = one_episode(sym, ep, kinds, tape, outd, rewrite, rx)
        res_eps.append(res[0])
        res_fills.extend(res[1])
    return sym, res_eps, res_fills, time.time() - t_job


def one_episode(sym, ep, kinds, tape, outd, rewrite, rx=None):
    """ep = dict(start, fills (DataFrame), wins = list of dict(D, wend, tick, c0, sg0, lad, armed=[(t0, t1)], traded), wicks_df). -> (episode record, fill records).
    rx = None for the base; for a run layer dict(spec, layer, cid, wref): the series file is the layer's own and carries the run's armed seconds / rung arrays (wick_page_runs)."""
    F = ep["fills"]
    t_in, t_out = F["t_in_ms"].to_numpy(np.float64), F["t_out_ms"].to_numpy(np.float64)
    wins = ep["wins"]
    wt = [w for w in wins if w["traded"]]
    x0_want = min(float(t_in.min()) - PAD_BEFORE, min(w["D"] for w in wt))
    x1_want = max(float(t_out.max()), float(t_in.max()) + 700_000) + PAD_AFTER
    arms = [a[1] for w in wt for a in w["armed"]]
    if arms:
        x1_want = max(x1_want, max(arms))
    x0 = int(x0_want // 1000) * 1000
    n = int((x1_want - x0) // 1000) + 2
    a_t = x0 - WARM
    t, pe8, ok = tape.slice(a_t, x0 + n * 1000 + 1000, need_a=x0)
    if not len(t):
        raise RuntimeError(f"{sym}: no tape for the episode {ep['start']}")
    ek = f"{sym}_{int(ep['start'])}"
    fn = f"ep/{rx['layer']}/{ek}.bin.gz" if rx else f"ep/{ek}.bin.gz"
    path = os.path.join(outd, fn)
    if rx:
        rewrite = True
        act_s = np.zeros(n, np.int8)
        eb_s, es_s = np.zeros(n), np.zeros(n)
        wchk = [0, 0, 0, 0]                                             # windows checked, n_sel equal to the run's, armed seconds equal to the run's, armed seconds of the run known
    diff_max = 0.0
    wicks = ep["wicks"]
    # the filter of the kernel over the whole span, from WARM before the first second (the kernel starts each window WARM before it, the init is forgotten long before: checked below)
    w0 = int(a_t // STEP) * STEP
    ns = (x0 + n * 1000 - w0) // STEP + 1
    y, c, sg = cf.grid_filter(t, pe8.astype(np.float64) / 1e8, w0, ns)
    s_first = (x0 - w0) // STEP
    c_s, sg_s = c[s_first:s_first + n].copy(), sg[s_first:s_first + n].copy()
    if len(c_s) < n:
        c_s = np.concatenate([c_s, np.full(n - len(c_s), c_s[-1])])
        sg_s = np.concatenate([sg_s, np.full(n - len(sg_s), sg_s[-1])])
    # the filter exactly as the kernel started it, window by window: the max |difference| of the centre in ticks and of sigma in % on the armed seconds
    for w in wt:
        wk0 = (int(w["D"] - WARM) // STEP) * STEP
        nsk = (int(w["wend"]) - wk0) // STEP + 1
        ia, ib = np.searchsorted(t, [w["D"] - WARM, w["wend"] + 1000])
        tk_, pk_ = t[ia:ib], pe8[ia:ib].astype(np.float64) / 1e8
        if len(tk_) < 10:
            continue
        yk, ck, sk = cf.grid_filter(tk_, pk_, wk0, nsk)
        if rx:
            import wick_page_runs as runs
            ov = runs.window_overlay(rx["spec"], tk_, pk_, wk0, nsk, yk, ck, sk, w["armed"], w["tick"], w["D"], w["wend"])
            w["act"] = runs.intervals(ov["act"], wk0)
            wchk[0] += 1
            try:
                ref = rx["wref"].loc[(rx["cid"], w["D"])]
            except KeyError:
                ref = None
            if ref is not None:
                wchk[1] += int(ov["n_sel"] == int(ref["n_sel"]))
                if ref["_arm"] == ref["_arm"]:
                    wchk[3] += 1
                    wchk[2] += int(ov["n_act"] == int(ref["_arm"]))
        for (a0, a1) in w["armed"]:
            sa, sb = int((a0 - wk0) // STEP), int((a1 - wk0) // STEP)
            ga = int((a0 - w0) // STEP)
            m = min(sb - sa, len(ck) - sa, len(c) - ga)
            if m > 0:
                diff_max = max(diff_max, float(np.nanmax(np.abs(ck[sa:sa + m] - c[ga:ga + m])) / w["tick"]))
                ca = int((a0 - x0) // 1000)                      # the chart takes the window's OWN filter on its armed seconds (what the kernel used)
                m2 = min(m, n - ca)
                if ca >= 0 and m2 > 0:
                    c_s[ca:ca + m2] = ck[sa:sa + m2]
                    sg_s[ca:ca + m2] = sk[sa:sa + m2]
                    if rx:
                        act_s[ca:ca + m2] = ov["act"][sa:sa + m2]
                        if ov["eb"] is not None:
                            eb_s[ca:ca + m2], es_s[ca:ca + m2] = ov["eb"][sa:sa + m2], ov["es"][sa:sa + m2]
    if rewrite or not os.path.exists(path) or _span_short(path, x0, n):
        hi, lo, last = second_series(t, pe8, x0, n)
        tick = min(w["tick"] for w in wt)
        g = int(np.gcd.reduce(np.concatenate([hi, lo, last, [int(round(tick * 1e8))]])))
        g = max(g, 1)
        unit = g / 1e8
        cu = unit / 16.0
        ci = np.rint(c_s / cu).astype(np.int64)
        okv = np.isfinite(sg_s) & (sg_s > 0)
        su = float(np.min(sg_s[okv]) / (16384.0 if rx else 256.0)) if okv.any() else unit / 16.0
        si = np.where(okv, np.rint(np.nan_to_num(sg_s) / su), 0).astype(np.int64)
        wl = []
        for w in wins:
            wl.append(dict(D=int(w["D"]), wend=int(w["wend"]), tick=w["tick"], lad=[float(v) for v in (rx["spec"]["rungs"]["mult"] if rx else w["lad"])], armed=[[int(a), int(b)] for a, b in w["armed"]],
                           traded=bool(w["traded"]), c0=float(w["c0"]), sg0=float(w["sg0"])))
            if rx and w["traded"]:
                wl[-1]["armed"] = [[int(a), int(b)] for a, b in w.get("act", [])]      # the page draws the armed bar and the rungs on `armed`: for a run layer these are the run's own armed seconds
        wl_x = [dict(t=int(r["tx_ms"]), px=float(r["px"]), side=int(r["side"]), depth=None if r["depth_c"] != r["depth_c"] else round(float(r["depth_c"]), 3),
                     half=None if r["half_s"] != r["half_s"] else round(float(r["half_s"]), 2), cls=int(r["cls"])) for _, r in wicks.iterrows()]
        meta = dict(coin=sym, start=int(ep["start"]), t0=x0, step=1000, n=n, unit=unit, cu=cu, su=su, tick=tick, windows=wl, wicks=wl_x, kernel_filter_max_diff_ticks=round(diff_max, 6))
        arrs = [("last", last // g, True), ("up", (hi - last) // g, False), ("dn", (last - lo) // g, False), ("c", ci, True), ("sg", si, False)]
        if rx:
            rg = rx["spec"]["rungs"]
            meta["rungs"] = dict(kind=rg["kind"], dfloor=float(rg.get("dfloor", 0.0)))
            meta["dfloor"] = float(rg.get("dfloor", 0.0))
            if rg["kind"] == "burst":
                uq = tick / 256.0
                ubi, usi = np.rint(eb_s / uq).astype(np.int64), np.rint(es_s / uq).astype(np.int64)
                meta["uq"] = uq
                arrs += [("ub", ubi, False), ("us", usi, False)]
        buf = pack_episode(meta, arrs)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        tmp = path + ".tmp"
        open(tmp, "wb").write(buf)
        os.replace(tmp, path)
        size = len(buf)
    else:
        size = os.path.getsize(path)
    # the fills
    recs = []
    for k, (_, r) in enumerate(F.sort_values("t_in_ms").iterrows()):
        sd = int(r["sd"])
        ti, to = float(r["t_in_ms"]), float(r["t_out_ms"])
        i, j = np.searchsorted(t, [ti, to], side="left")[0], np.searchsorted(t, to, side="right")
        seg = pe8[i:j].astype(np.float64) / 1e8
        pin, pout = float(r["price_in"]), float(r["price_out"])
        if len(seg):
            best = seg.max() if sd > 0 else seg.min()
            worst = seg.min() if sd > 0 else seg.max()
            mfe = max(0.0, sd * (best - pin) / pin * 1e4)
            mae = max(0.0, -sd * (worst - pin) / pin * 1e4)
        else:
            mfe = mae = float("nan")
        kind = kinds.index(r["exit_kind"])
        ia, ib = np.searchsorted(t, [ti, ti + 1], side="left")
        oa, ob = np.searchsorted(t, [to, to + 1], side="left")
        ok_t = int(ib > ia) + 2 * int(ob > oa)                           # bit 1 = a print at the exact ms of the entry, bit 2 = of the exit
        ua, ub = usd_check(sd, pin, pout, 0 if r["exit_kind"] == KINDS[0] else 2)
        usd = float(r["usd"])
        ok_usd = int(min(abs(ua - usd), abs(ub - usd)) < 0.005 + 1e-9)
        # the nearest same-side wick
        side_ev = sd                                                     # buy fills sit under a down wick; the encoding of the events is checked in main (side = +1 down)
        mask = (wicks["side"].to_numpy() == side_ev)
        wts = wicks["tx_ms"].to_numpy(np.float64)[mask]
        order = np.argsort(wts)
        wix = np.flatnonzero(mask)[order]
        jn, dtw = nearest_wick(wts[order], ti)
        at = int(jn >= 0 and abs(dtw) <= AT_WICK_MS)
        wcls = int(wicks.iloc[wix[jn]]["cls"]) if at else -2             # -2 = off the wick, -1 = at a wick the fit did not classify
        wk = int(wix[jn]) if jn >= 0 else -1                                # the index in the wicks list of the episode file (time order)
        win = -1
        for q, w in enumerate(wins):
            if abs(w["D"] - float(r["window_ms"])) < 1:
                win = q
        rcols = []
        if rx:
            import wick_page_runs as runs
            s_i = int((ti - LAT_MS - x0) // 1000)
            m0 = int(r["vid"]) < 2                                       # a resting rung filled at its own decision second; the virtual rungs (vid 2, 3) decide at the touch, earlier
            wtick = float(wins[win]["tick"])
            rg = rx["spec"]["rungs"]
            ok_arm = ok_lvl = ok_cen = -1
            if m0 and 0 <= s_i < n:
                ok_arm = int(act_s[s_i])
                cq = float(ci[s_i]) * cu
                ok_cen = int(abs(cq - float(r["centre"])) <= 0.5 * cu + 1e-12 * cq)
                if rg["kind"] == "burst":
                    un = float((ubi if sd > 0 else usi)[s_i]) * uq
                else:
                    un = float(si[s_i]) * su
                Lc = runs.level_at(sd, float(r["mult"]), cq, un, float(si[s_i]) * su, wtick, float(rg.get("dfloor", 0.0)))
                d_t = abs(Lc - float(r["level"])) / wtick if Lc == Lc else float("inf")
                ok_lvl = 2 if d_t < 1e-6 else (1 if d_t <= 1.0 + 1e-6 else 0)
            rcols = [clean(float(r["level"])), clean(float(r["centre"])), clean(float(r["mult"])), ok_arm, ok_lvl, ok_cen]
        recs.append([None, sd, int(r["rung"]), int(ti), clean(pin), int(to), clean(pout), kind, usd, round(float(r["pct_from_centre"]), 3), None if mfe != mfe else round(mfe, 2), None if mae != mae else round(mae, 2),
                     at, wcls, None if (dtw is None or abs(dtw) > NEAR_MS) else int(dtw), wk, win, ok_usd, ok_t] + rcols)
    ep_rec = dict(coin=sym, start=int(ep["start"]), file=fn, t0=x0, t1=x0 + n * 1000, size=size, filter_diff=diff_max, hours=float(ep["hours"]), wicks=len(wicks))
    if rx:
        ep_rec["wchk"] = wchk
    return ep_rec, recs


def _span_short(path, x0, n):
    """True when the stored series does not cover [x0, x0 + n s) (a later layer with a wider span)."""
    try:
        meta, _ = unpack_episode(open(path, "rb").read())
    except Exception:
        return True
    return meta["t0"] > x0 or meta["t0"] + meta["n"] * 1000 < x0 + n * 1000


# ------------------------------------------------------------------ main
def load_windows(shard_dir):
    """W, I of the shards (the window rows, the armed intervals) as levers_agg.load does it, without the trades."""
    Ws, Is, off = [], [], 0
    for f in sorted(glob.glob(f"{shard_dir}/shard*.npz")):
        s = np.load(f, allow_pickle=True)
        W, I = s["W"], s["I"].copy()
        if len(I):
            I[:, 0] += off
        off += len(W)
        Ws.append(W)
        Is.append(I)
    W = pd.DataFrame(np.concatenate(Ws), columns=list(WCOLS[:Ws[0].shape[1]]))
    I = pd.DataFrame(np.concatenate(Is), columns=["w", "sel", "t0", "t1"])
    for c in ("coin", "fam", "id", "status", "nk"):
        W[c] = W[c].astype(int)
    I["w"], I["sel"] = I["w"].astype(int), I["sel"].astype(int)
    return W, I


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--layer", default="base")
    ap.add_argument("--title", default="")
    ap.add_argument("--fills", default="/data/tk1125/levers/rep/casebook-fills.csv")
    ap.add_argument("--episodes", default="/data/tk1125/levers/rep/casebook-episodes.csv")
    ap.add_argument("--shards", default="/data/tk1125/levers/s2")
    ap.add_argument("--events", default="/data/tk1125/setups/tape/events.npz")
    ap.add_argument("--attrs", default="/data/tk1125/coin-fit/s1/attrs.npz")
    ap.add_argument("--months", default="2026-10,2026-09")
    ap.add_argument("--procs", type=int, default=8)
    ap.add_argument("--limit", type=int, default=0, help="only the first N episodes (smoke)")
    ap.add_argument("--only-coin", default="")
    ap.add_argument("--rewrite-series", action="store_true")
    ap.add_argument("--run", default="", help="a run layer of wick_page_layers.json (v1, v2a, v2c2, v3rung, v3exit, v3trig) instead of the stored base fills")
    ap.add_argument("--run-root", default="/data/tk1125/wick-layers/src", help="the directory with <run dir>/fills.csv.gz, windows.csv.gz, per-coin-last-2-months.csv")
    ap.add_argument("--spec-file", default="")
    a = ap.parse_args()
    t_all = time.time()
    import setups
    z = np.load(a.attrs, allow_pickle=True)
    attrs, asyms = z["M"], [str(s) for s in z["syms"]]
    cid_of = {s: i for i, s in enumerate(asyms)}
    ev = setups.load_events(a.events)
    ev = ev[ev["tx_ms"].notna()].copy()
    ev["tk"] = (ev["minute"].astype(np.int64) + 1) * 60_000
    W, I = load_windows(a.shards)
    W["sym"] = W["coin"].map({i: s for i, s in enumerate(asyms)})
    spec = runs = None
    if a.run:
        import wick_page_runs as runs
        spec = runs.spec_of(a.run, a.spec_file or None)
        a.layer, a.title = a.run, (a.title or spec["title"])
        a.fills = os.path.join(a.run_root, spec["dir"], "fills.csv.gz")
        F = runs.run_fills(spec, a.run_root)
    else:
        F = pd.read_csv(a.fills, float_precision="round_trip")
    fills_md5 = hashlib.md5(open(a.fills, "rb").read()).hexdigest()
    E = pd.read_csv(a.episodes, float_precision="round_trip") if os.path.exists(a.episodes) else None
    if E is not None:
        E["ep_ms"] = [parse_ms(s) for s in E["episode_start"]]
    if not spec:
        F["ep_ms"] = [parse_ms(s) for s in F["episode_start"]]
    months = [(m, *month_ms(m)) for m in a.months.split(",")]
    lo_all, hi_all = min(m[1] for m in months), max(m[2] for m in months)
    # the side encoding of the events: +1 = a down wick (the price below the centre), a buy fill sits under it
    dn = ev[ev["side"] == 1]
    assert (dn["px"] < dn["centre"]).mean() > 0.95, "events side +1 is not a down wick"
    up = ev[ev["side"] == -1]
    assert (up["px"] > up["centre"]).mean() > 0.95, "events side -1 is not an up wick"
    # classes of the wicks: the burst of attrs that holds the wick
    cls_of = np.full(len(ev), -1)
    for sym, g in ev.groupby("sym"):
        cid = cid_of.get(sym)
        if cid is None:
            continue
        for ix, (side, tx) in zip(g.index, zip(g["side"], g["tx_ms"])):
            cls_of[ev.index.get_loc(ix)] = wick_class_of(attrs, cid, side, tx)
    ev["cls"] = cls_of
    wms = H24_MS
    if spec:
        starts = {s: chains(ev[ev["sym"] == s].sort_values("tk")["tk"].to_numpy(np.int64), wms)[0] for s in sorted(set(F["coin"]))}
        F = runs.assign_episodes(F, starts)
    # the episodes with fills of the months
    groups = []
    for (sym, st), g in F.groupby(["coin", "ep_ms"]):
        first = float(g["t_in_ms"].min())
        mi = next((i for i, m in enumerate(months) if m[1] <= first < m[2]), None)
        if mi is None and spec and first >= months[-1][2]:
            mi = len(months) - 1                         # a run layer's period ends at 13.11 23:59 UTC, four hours after the GMT+4 edge of the last month: those entries stay in the last month
        if mi is None:
            continue
        groups.append((sym, int(st), g.copy(), mi))
    groups.sort(key=lambda x: (x[0], x[1]))
    if a.only_coin:
        groups = [g for g in groups if g[0] == a.only_coin]
    if a.limit:
        groups = groups[:a.limit]
    print(f"layer {a.layer}: {len(F)} fills in the csv, {len(groups)} episodes with a fill in the months {a.months}; {sum(len(g[2]) for g in groups)} fills", flush=True)
    Wm = W[(W["fam"] == 1) & (W["status"] == 0)]
    kinds = list(KINDS) + sorted(set(F["exit_kind"]) - set(KINDS))
    wref = runs.windows_of_run(spec, a.run_root) if spec else None
    jobs, by_coin = [], {}
    for sym, st, g, mi in groups:
        cid = cid_of[sym]
        evc = ev[ev["sym"] == sym].sort_values("tk")
        tk = evc["tk"].to_numpy(np.int64)
        s_, e_ = chains(tk, wms)
        k = int(np.argmin(np.abs(s_ - st)))
        assert abs(s_[k] - st) < 1, f"{sym}: the episode start {st} is not a chain start"
        evw = evc[(evc["tk"] >= s_[k] - 1) & (evc["tk"] <= e_[k] - wms + 1)].sort_values("tx_ms").reset_index(drop=True)
        Wc = Wm[Wm["coin"] == cid]
        Ic = I[(I["sel"] == MAIN_SEL) & I["w"].isin(Wc.index)]
        ep_of = np.searchsorted(s_, Ic["t0"].to_numpy(), side="right") - 1
        Ik = Ic[ep_of == k]
        wset = sorted(set(Ik["w"]) | set(Wc.index[np.isin(Wc["D"].to_numpy(), g["window_ms"].to_numpy())]))
        wins = []
        for w in wset:
            r = W.loc[w]
            arm = [(float(x.t0), float(x.t1)) for x in Ik[Ik["w"] == w].itertuples()]
            wins.append(dict(D=float(r["D"]), wend=float(r["wend"]), tick=float(r["tick"]), c0=float(r["c0"]), sg0=float(r["sg0"]), lad=[r[f"r{q}"] for q in range(5)],
                             armed=arm, traded=bool(np.any(np.abs(g["window_ms"].to_numpy() - r["D"]) < 1)), w=int(w)))
        wins.sort(key=lambda x: x["D"])
        missing = [d for d in g["window_ms"].unique() if not any(abs(w["D"] - d) < 1 for w in wins)]
        assert not missing, f"{sym} {st}: windows of the fills not found in the shards: {missing[:3]}"
        hh = E[(E["coin"] == sym) & (E["ep_ms"] == st)]["hours_on_list"] if E is not None else []
        hours = float(hh.iloc[0]) if len(hh) else float("nan")
        by_coin.setdefault(sym, []).append(dict(start=st, fills=g, wins=wins, wicks=evw, hours=hours, month=mi))
    for sym, eps in by_coin.items():
        rx = dict(spec=spec, layer=a.layer, cid=int(cid_of[sym]), wref=wref) if spec else None
        jobs.append((sym, eps, kinds, a.out, a.rewrite_series, rx))
    jobs.sort(key=lambda j: -sum(len(e["fills"]) for e in j[1]))
    os.makedirs(os.path.join(a.out, "ep"), exist_ok=True)
    os.makedirs(os.path.join(a.out, a.layer), exist_ok=True)
    out = []
    if a.procs > 1:
        with mp.Pool(a.procs) as pool:
            for r in pool.imap_unordered(coin_job, jobs):
                print(f"  {r[0]}: {len(r[1])} episodes, {len(r[2])} fills, {r[3]:.0f} s", flush=True)
                out.append(r)
    else:
        for j in jobs:
            r = coin_job(j)
            print(f"  {r[0]}: {len(r[1])} episodes, {len(r[2])} fills, {r[3]:.0f} s", flush=True)
            out.append(r)
    # the index
    coins = sorted({r[0] for r in out})
    eps_rows, fill_rows = [], []
    rec_by = {r[0]: r for r in out}
    ep_meta_by = {}
    for sym in coins:                       # coin_job returns the fills in the order of its episodes (time order), each episode's fills by entry time
        _, ereps, freps, _ = rec_by[sym]
        pos = 0
        for e, er in zip(by_coin[sym], ereps):
            nf = len(e["fills"])
            ep_meta_by[(sym, e["start"])] = (e, er, freps[pos:pos + nf])
            pos += nf
    n_ok_usd = n_ok_t_in = n_ok_t_out = n_fill = 0
    for (sym, st) in sorted(ep_meta_by):
        e, er, rows = ep_meta_by[(sym, st)]
        eix = len(eps_rows)
        usd = round(sum(r[8] for r in rows), 6)
        eps_rows.append([coins.index(sym), st, e["month"], round(e["hours"], 2) if e["hours"] == e["hours"] else None, er["wicks"], len(rows), usd, er["file"], er["t0"], er["t1"]])
        for r in rows:
            r[0] = eix
            fill_rows.append(r)
            n_fill += 1
            n_ok_usd += r[17]
            n_ok_t_in += r[18] & 1
            n_ok_t_out += (r[18] >> 1) & 1
    if spec and not a.limit and not a.only_coin:
        # a run layer: the armed episodes of the coins shown that the run did not fill (a row each, no chart): the chains that hold selector seconds of the run's windows inside its period
        have = {(sym, st) for (sym, st) in ep_meta_by}
        wr = wref.reset_index()
        for sym in coins:
            cid = cid_of[sym]
            evc = ev[ev["sym"] == sym].sort_values("tk")
            s_, e_ = chains(evc["tk"].to_numpy(np.int64), wms)
            Wc = Wm[Wm["coin"] == cid]
            ix = Wc.index[np.isin(Wc["D"].to_numpy(), wr[wr["coin"] == cid]["D"].to_numpy())]
            Ic = I[(I["sel"] == MAIN_SEL) & I["w"].isin(ix)]
            Ic = Ic[(Ic["t1"] > runs.ENTRY_FROM_MS) & (Ic["t0"] < runs.ENTRY_TO_MS)]
            if not len(Ic):
                continue
            ep_of = np.searchsorted(s_, Ic["t0"].to_numpy(), side="right") - 1
            for k in sorted(set(ep_of[ep_of >= 0].tolist())):
                st = int(s_[k])
                if (sym, st) in have:
                    continue
                first = max(float(Ic["t0"].to_numpy()[ep_of == k].min()), runs.ENTRY_FROM_MS)
                mi = next((i for i, m in enumerate(months) if m[1] <= first < m[2]), len(months) - 1 if first >= months[-1][2] else None)
                if mi is None:
                    continue
                hh = E[(E["coin"] == sym) & (E["ep_ms"] == st)]["hours_on_list"] if E is not None else []
                nw = int(((evc["tk"] >= s_[k] - 1) & (evc["tk"] <= e_[k] - wms + 1)).sum())
                eps_rows.append([coins.index(sym), st, mi, round(float(hh.iloc[0]), 2) if len(hh) else None, nw, 0, 0.0, None, None, None])
    # episodes without a fill (a row each, no chart): from the episodes csv, in the months by their start
    if E is not None and not a.limit and not a.only_coin and not spec:
        have = {(sym, st) for (sym, st) in ep_meta_by}
        coin_set = set(coins)
        for _, r in E[E["fills"] == 0].iterrows():
            st = parse_ms(r["episode_start"])
            mi = next((i for i, m in enumerate(months) if m[1] <= st < m[2]), None)
            if mi is None or r["coin"] not in coin_set:
                continue
            eps_rows.append([coins.index(r["coin"]), st, mi, round(float(r["hours_on_list"]), 2), int(r["wicks"]), 0, 0.0, None, None, None])
    diffs = [er["filter_diff"] for (_, er, _) in ep_meta_by.values()]
    extra = {}
    if spec:
        col = lambda k: [r[len(FILL_COLS) + RUN_COLS.index(k)] for r in fill_rows]
        oa, ol, oc = col("ok_arm"), col("ok_lvl"), col("ok_cen")
        wc = np.sum([er["wchk"] for (_, er, _) in ep_meta_by.values()], axis=0) if ep_meta_by else np.zeros(4, int)
        Fx = F[F["t_in_ms"].notna()]
        ok_r, rrows, worst = runs.reconcile(spec, a.run_root, Fx)
        print(f"reconcile {spec['recon']['col']}: {len(rrows)} coins, max |page $ - csv $| = {worst:.9f}; fills exported {n_fill} of {len(F)}", flush=True)
        partial = bool(a.limit or a.only_coin)                      # a smoke run on a few episodes cannot reconcile; it is written but marked
        if not partial and (n_fill != len(F) or not ok_r):
            print("FAIL: the per-coin $ of the layer do not reconcile with the run's csv: nothing written", flush=True)
            for c_, pg_, cs_ in rrows:
                if abs(pg_ - cs_) >= 0.005:
                    print(f"  {c_}: page {pg_:.4f} csv {cs_:.4f}", flush=True)
            sys.exit(3)
        extra = dict(partial=partial, run=dict(dir=spec["dir"], setting=spec["setting"], exit=spec.get("exit", ""), gate=spec["gate"], rungs=spec["rungs"]), note=spec["note"],
                     period=dict(entry_from=runs.ENTRY_FROM_MS, entry_to=runs.ENTRY_TO_MS, label="входы 14.09.2026 00:00 UTC – 13.11.2026 23:59 UTC (период самого прогона)"))
        extra_checks = dict(reconcile=dict(file=spec["recon"]["file"], col=spec["recon"]["col"], coins=len(rrows), max_abs_usd=round(worst, 9)),
                            fills_at_armed_second=[int(sum(1 for v in oa if v == 1)), int(sum(1 for v in oa if v >= 0))],
                            rung_level_exact_within1tick_checked=[int(sum(1 for v in ol if v == 2)), int(sum(1 for v in ol if v >= 1)), int(sum(1 for v in ol if v >= 0))],
                            centre_at_decision=[int(sum(1 for v in oc if v == 1)), int(sum(1 for v in oc if v >= 0))],
                            windows_checked=int(wc[0]), windows_n_sel_equal=int(wc[1]), windows_armed_equal=[int(wc[2]), int(wc[3])])
    else:
        extra_checks = {}
    idx = dict(v=1, layer=a.layer, title=a.title or a.layer, built=dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%MZ"), tz="GMT+4",
               source=dict(fills=os.path.basename(a.fills), md5=fills_md5, rows=int(len(F))),
               months=[dict(id=m[0], label=month_label(m[0]), t_from=m[1], t_to=m[2]) for m in months], coins=coins, kinds=kinds,
               ep_cols=EP_COLS, eps=eps_rows, fill_cols=FILL_COLS + (RUN_COLS if spec else []), fills=fill_rows, class_names=["A", "B", "C"], **extra,
               checks=dict(fills=n_fill, usd_to_the_cent=n_ok_usd, tape_print_at_entry_ms=n_ok_t_in, tape_print_at_exit_ms=n_ok_t_out, kernel_filter_max_diff_ticks=round(max(diffs), 9) if diffs else None,
                           episodes_with_fills=len(ep_meta_by), series_bytes=int(sum(er["size"] for (_, er, _) in ep_meta_by.values())), **extra_checks))
    path = os.path.join(a.out, a.layer, "index.json")
    tmp = path + ".tmp"
    json.dump(idx, open(tmp, "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
    os.replace(tmp, path)
    lp = os.path.join(a.out, "layers.json")
    layers = json.load(open(lp, encoding="utf-8")) if os.path.exists(lp) else []
    layers = [x for x in layers if x["id"] != a.layer] + [dict(id=a.layer, title=a.title or a.layer, index=f"{a.layer}/index.json", built=idx["built"])]
    order = {k: i for i, k in enumerate(("v1", "v2a", "v2c2", "v3rung", "v3exit", "v3trig", "h2", "h3"))}
    layers.sort(key=lambda x: (x["id"] != "base", order.get(x["id"], 99), x["id"]))
    json.dump(layers, open(lp + ".tmp", "w", encoding="utf-8"), ensure_ascii=False)
    os.replace(lp + ".tmp", lp)
    print("checks", json.dumps(idx["checks"]), flush=True)
    print(f"WALL {time.time() - t_all:.0f} s, index {os.path.getsize(path)} bytes", flush=True)


if __name__ == "__main__":
    main()
