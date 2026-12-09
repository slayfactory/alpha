#!/usr/bin/env python3
"""TK-976 (H-364 = I-02 + I-03): funding stamp capture — the receiving side held across a Binance USDT-M stamp.
Prereg = Chronicle P-TK976 PS-1309 (+ A1 PS-1310). Steps (srv, nice 15):

  python3 stamp.py table <fund_dir> <out.npz>              merged funding rows (m42 + REST + vision interval), overlap check, liquidity
  python3 stamp.py premlist <table.npz> <out.tsv>          coin-months of the tick era with any |rate| ≥ 30 bps (+ previous month if needed)
  python3 stamp.py pred <table.npz> <prem_dir> <out.npz>   PRED signal per stamp: Binance formula on premium 1m closes ≤ T − 2 min (A1: uncapped)
  python3 stamp.py events <table.npz> <pred.npz> <SYM> <out_dir>   tick-era paths of one coin → <out_dir>/<SYM>.npz
  python3 stamp.py bars <table.npz> <out.npz>              bar-era (2025) proxy rows, PREV signal
  python3 stamp.py fill <table.npz> <pred.npz> <SYM> <out_dir>     handoff 10.12: size-aware tape fills (1,5 / 10 k$), latency 0 / 4 / 250 ms
Report: report.py.

Prices int e8. Side d = +1 long / −1 short; move bps = d · (exit / entry − 1) · 1e4. Receiver of rate r: d = −sign(r).
"""
import csv
import datetime as dt
import glob
import io
import json
import os
import sys
import zipfile

import numba
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bars42 as B  # noqa: E402

M42 = os.environ.get("TK976_M42", "/data/bars/m42")
D = 1440
MIN = 60_000
TICK0, TICK1 = dt.date(2025, 12, 12), dt.date(2026, 12, 7)
BAR0, BAR1 = dt.date(2025, 1, 1), dt.date(2025, 12, 11)
THR = 30.0                                   # bps, event floor
ENTRIES = np.array([-60_000, -10_000, -2_000], np.int64)
EXITS = ["X16", "X60", "X300", "M60", "M300", "S60", "S300"]
ANCH = np.array([0, -30 * MIN, 30 * MIN], np.int64)     # stamp, placebo − 30 min, placebo + 30 min
STOP_BPS = 100.0
# leg prices (last print ≤ A + off): 0..3 = the I-03 legs, 4.. = the path across the stamp
LEG_OFF = np.array([-1_800_000, -60_000, 16_000, 300_000, -10_000, -2_000, -1_000, 0, 1_000, 2_000, 5_000, 10_000], np.int64)
KIND_TAKER, KIND_MAKER, KIND_STOP = 0, 1, 2


def aday(d):
    return (d - dt.date(1970, 1, 1)).days


def mday(m):
    return m // D


# ---------------------------------------------------------------- table

def cmd_table(fdir, out):
    syms = sorted({os.path.basename(f)[:-4] for f in glob.glob(f"{M42}/*.m42")} |
                  {os.path.basename(f)[:-5] for f in glob.glob(f"{fdir}/rest/*.json")})
    S, T, R, K, IV, SRC = [], [], [], [], [], []
    liq = {}
    chk = {"overlap": 0, "rate_eq": 0, "mark_eq": 0, "rest_only": 0, "m42_only": 0, "coins": len(syms), "rest_err": 0}
    bad = []
    for si, s in enumerate(syms):
        rows = {}
        p = f"{M42}/{s}.m42"
        if os.path.exists(p):
            b, days, fund = B.read_store(p)
            for m, r, k in fund:
                rows[int(m)] = [int(r), int(k), 1]
            # liquidity: median daily quote volume per calendar month (qv ×1e5 per minute)
            dq = {}
            for d, off, ln in days:
                q = B.decode_day(b[off:off + ln])[4]
                ds = dt.date(1970, 1, 1) + dt.timedelta(days=int(d))
                dq.setdefault((ds.year, ds.month), []).append(q.sum() / 1e5)
            liq[s] = {f"{y}-{m:02d}": float(np.median(v)) for (y, m), v in dq.items()}
        for rp in (f"{fdir}/rest/{s}.json", f"{fdir}/rest2/{s}.json"):
            if not os.path.exists(rp):
                continue
            js = json.load(open(rp))
            if js["status"] not in (200, 0) and not js["rows"]:
                chk["rest_err"] += 1
            for x in js["rows"]:
                m = int(round(x["fundingTime"] / MIN))
                r = int(round(float(x["fundingRate"]) * 1e8))
                k = int(round(float(x["markPrice"]) * 1e8)) if x.get("markPrice") not in (None, "") else 0
                if m in rows:
                    chk["overlap"] += 1
                    chk["rate_eq"] += rows[m][0] == r
                    chk["mark_eq"] += abs(rows[m][1] - k) <= max(1, abs(k) // 10**6)
                    if rows[m][0] != r and len(bad) < 30:
                        bad.append((s, m, rows[m][0], r))
                else:
                    rows[m] = [r, k, 2]
        iv = {}
        for z in glob.glob(f"{fdir}/vision/{s}-fundingRate-*.zip"):
            with zipfile.ZipFile(z) as zf:
                for nm in zf.namelist():
                    for row in csv.reader(io.TextIOWrapper(zf.open(nm))):
                        if not row or not row[0].isdigit():
                            continue
                        iv[int(round(int(row[0]) / MIN))] = int(row[1])
        prev = None
        for m in sorted(rows):
            r, k, src = rows[m]
            h = iv.get(m)
            if h is None:
                h = 0 if prev is None else (1 if m - prev <= 70 else (4 if m - prev <= 250 else 8))
            prev = m
            S.append(si); T.append(m); R.append(r); K.append(k); IV.append(h); SRC.append(src)
        chk["rest_only"] += sum(1 for v in rows.values() if v[2] == 2)
    np.savez_compressed(out, syms=np.array(syms), s=np.array(S, np.int32), t=np.array(T, np.int64), r=np.array(R, np.int64),
                        k=np.array(K, np.int64), iv=np.array(IV, np.int8), src=np.array(SRC, np.int8),
                        liq=np.array(json.dumps(liq)), chk=np.array(json.dumps({**chk, "bad": bad})))
    t = np.array(T, np.int64)
    mon = {}
    for m in t:
        d = dt.date(1970, 1, 1) + dt.timedelta(days=int(m // D))
        mon[f"{d.year}-{d.month:02d}"] = mon.get(f"{d.year}-{d.month:02d}", 0) + 1
    print(json.dumps(chk), flush=True)
    print(json.dumps(dict(sorted(mon.items()))), flush=True)
    print("bad", bad[:10])


def load_table(p):
    z = np.load(p)
    return z["syms"], z["s"], z["t"], z["r"], z["k"], z["iv"], json.loads(str(z["liq"]))


def prev_rate(s, r):
    """previous stamp's rate of the same coin (rows are sorted by coin then time); first row of a coin → 0."""
    pr = np.zeros_like(r)
    pr[1:] = r[:-1]
    first = np.ones(len(s), bool)
    first[1:] = s[1:] != s[:-1]
    pr[first] = 0
    return pr


def ym_of_min(m):
    d = dt.date(1970, 1, 1) + dt.timedelta(days=int(m // D))
    return f"{d.year}-{d.month:02d}"


# ---------------------------------------------------------------- premium

def cmd_premlist(tp, out):
    syms, s, t, r, k, iv, _ = load_table(tp)
    a0, a1 = aday(TICK0) * D, (aday(TICK1) + 1) * D
    pr = prev_rate(s, r)
    sel = (t >= a0) & (t < a1) & ((np.abs(r) >= THR * 1e4) | (np.abs(pr) >= THR * 1e4))
    need = set()
    for i in np.nonzero(sel)[0]:
        need.add((syms[s[i]], ym_of_min(t[i])))
        need.add((syms[s[i]], ym_of_min(t[i] - 8 * 60)))   # the interval may start in the previous month
    with open(out, "w") as f:
        for a, b in sorted(need):
            f.write(f"{a}\t{b}\n")
    print("coin-months", len(need), "stamps", int(sel.sum()))


def read_premium(pdir, sym):
    """{open_minute: close} from every premium zip of the coin."""
    out = {}
    for z in sorted(glob.glob(f"{pdir}/{sym}-1m-*.zip")):
        with zipfile.ZipFile(z) as zf:
            for nm in zf.namelist():
                for row in csv.reader(io.TextIOWrapper(zf.open(nm))):
                    if not row or not row[0].isdigit():
                        continue
                    out[int(row[0]) // MIN] = float(row[4])
    return out


def cmd_pred(tp, pdir, out):
    syms, s, t, r, k, iv, _ = load_table(tp)
    a0, a1 = aday(TICK0) * D, (aday(TICK1) + 1) * D
    pr = prev_rate(s, r)
    sel = np.nonzero((t >= a0) & (t < a1))[0]
    pred = np.full(len(t), np.nan)
    cov = np.zeros(len(t), np.float32)
    cur, prem = None, None
    for i in sel:
        if abs(r[i]) < THR * 1e4 and abs(pr[i]) < THR * 1e4:
            continue
        sym = syms[s[i]]
        if sym != cur:
            cur, prem = sym, read_premium(pdir, sym)
        h = int(iv[i]) or 8
        m0, m1 = t[i] - h * 60, t[i] - 2                  # minutes with open ≤ T − 2 min
        xs = [prem[m] for m in range(m0, m1 + 1) if m in prem]
        cov[i] = len(xs) / max(1, m1 - m0 + 1)
        if not xs:
            continue
        w = np.arange(1, len(xs) + 1, dtype=float)
        P = float(np.dot(w, xs) / w.sum())
        I = 0.0001                                         # A2: Binance scales the 8-h formula by interval / 8 (pred / realized = 1,00 / 2,0 / 7,9 at 8 / 4 / 1 h before)
        F = (P + min(max(I - P, -0.0005), 0.0005)) * h / 8
        pred[i] = F * 1e8
    np.savez_compressed(out, pred=pred, cov=cov)
    ok = ~np.isnan(pred)
    big = ok & (np.abs(r) >= THR * 1e4)
    print("pred rows", int(ok.sum()), "coverage mean", float(cov[ok].mean()) if ok.any() else 0,
          "sign agree on |r|≥30", float((np.sign(pred[big]) == np.sign(r[big])).mean()) if big.any() else 0)


# ---------------------------------------------------------------- tick paths

@numba.njit(cache=True)
def _first(t, sd, t0, side, i0):
    """first index ≥ i0 with t ≥ t0 and (side == 0 or sd == side); −1 if none."""
    n = t.shape[0]
    i = i0
    while i < n and t[i] < t0:
        i += 1
    while i < n:
        if side == 0 or sd[i] == side:
            return i
        i += 1
    return -1


@numba.njit(cache=True)
def _last_le(t, t0):
    """last index with t ≤ t0, −1 if none."""
    lo, hi = 0, t.shape[0]
    while lo < hi:
        mid = (lo + hi) // 2
        if t[mid] <= t0:
            lo = mid + 1
        else:
            hi = mid
    return lo - 1


@numba.njit(cache=True)
def _paths(t, p, sd, tick, A, entries, out_mv, out_kind, out_ent, out_leg, out_ep, out_xt):
    """One anchor A, both sides: out_mv[side(2), entry(3), exit(7)] move bps (nan = no fill), out_kind same shape,
    out_ent[side, entry] = entry delay ms (−1 = no entry before A); out_leg[12] = price (last print ≤) at LEG_OFF; out_xt = exit time − A, ms."""
    for q in range(LEG_OFF.shape[0]):
        j = _last_le(t, A + LEG_OFF[q])
        out_leg[q] = p[j] if j >= 0 else np.nan
    for si in range(2):
        d = 1 if si == 0 else -1
        for ei in range(entries.shape[0]):
            i = _first(t, sd, A + entries[ei], d, 0)
            if i < 0 or t[i] >= A:
                out_ent[si, ei] = -1
                for x in range(7):
                    out_mv[si, ei, x] = np.nan
                continue
            pe = p[i]
            out_ep[si, ei] = pe
            out_ent[si, ei] = t[i] - (A + entries[ei])
            # taker exits
            for x, X in enumerate((16_000, 60_000, 300_000)):
                j = _first(t, sd, A + X, -d, i + 1)
                out_mv[si, ei, x] = np.nan if j < 0 else d * (p[j] / pe - 1.0) * 1e4
                out_xt[si, ei, x] = 0 if j < 0 else t[j] - A
                out_kind[si, ei, x] = 0
            # maker exits: limit at the entry price posted at A + 16 s
            for x, H in ((3, 60_000), (4, 300_000)):
                j0 = _first(t, sd, A + 16_000, 0, i + 1)
                out_mv[si, ei, x] = np.nan
                if j0 < 0:
                    continue
                if d * (p[j0] - pe) >= tick:                  # marketable: taker at the book
                    j = _first(t, sd, A + 16_000, -d, i + 1)
                    if j >= 0:
                        out_mv[si, ei, x] = d * (p[j] / pe - 1.0) * 1e4
                        out_xt[si, ei, x] = t[j] - A
                        out_kind[si, ei, x] = 0
                    continue
                filled = False
                j = j0 + 1
                while j < t.shape[0] and t[j] < A + H:
                    if d * (p[j] - pe) >= tick:
                        filled = True
                        break
                    j += 1
                if filled:
                    out_mv[si, ei, x] = 0.0
                    out_xt[si, ei, x] = t[j] - A
                    out_kind[si, ei, x] = 1
                else:
                    j = _first(t, sd, A + H, -d, i + 1)
                    if j >= 0:
                        out_mv[si, ei, x] = d * (p[j] / pe - 1.0) * 1e4
                        out_xt[si, ei, x] = t[j] - A
                        out_kind[si, ei, x] = 0
            # stop 100 bps, time exit H
            for x, H in ((5, 60_000), (6, 300_000)):
                out_mv[si, ei, x] = np.nan
                j = i + 1
                trig = -1
                while j < t.shape[0] and t[j] < A + H:
                    if d * (p[j] / pe - 1.0) * 1e4 <= -100.0:
                        trig = j
                        break
                    j += 1
                if trig >= 0:
                    k = _first(t, sd, t[trig], -d, trig)
                    if k >= 0:
                        out_mv[si, ei, x] = d * (p[k] / pe - 1.0) * 1e4
                        out_xt[si, ei, x] = t[k] - A
                        out_kind[si, ei, x] = 2
                else:
                    k = _first(t, sd, A + H, -d, i + 1)
                    if k >= 0:
                        out_mv[si, ei, x] = d * (p[k] / pe - 1.0) * 1e4
                        out_xt[si, ei, x] = t[k] - A
                        out_kind[si, ei, x] = 0


def cmd_events(tp, predp, sym, outd):
    import ticks as TK
    syms, s, t, r, k, iv, _ = load_table(tp)
    pred = np.load(predp)["pred"]
    pr = prev_rate(s, r)
    a0, a1 = aday(TICK0) * D, (aday(TICK1) + 1) * D
    si = list(syms).index(sym)
    idx = np.nonzero((s == si) & (t >= a0) & (t < a1))[0]
    big = (np.abs(r[idx]) >= THR * 1e4) | (np.abs(pr[idx]) >= THR * 1e4) | (np.nan_to_num(np.abs(pred[idx])) >= THR * 1e4)
    idx = idx[big]
    tk = TK.Ticks(sym, keep=3)
    n = len(idx)
    MV = np.full((n, 3, 2, 3, 7), np.nan, np.float32)
    KD = np.zeros((n, 3, 2, 3, 7), np.int8)
    EN = np.full((n, 3, 2, 3), -1, np.int32)
    LG = np.full((n, 3, len(LEG_OFF)), np.nan)
    XT = np.zeros((n, 3, 2, 3, 7), np.int32)
    EP = np.zeros((n, 3, 2, 3), np.int64)
    ok = np.zeros(n, bool)
    tks = np.zeros(n, np.int64)
    for q, i in enumerate(idx):
        T = int(t[i]) * MIN
        sp = tk.span(T - 32 * MIN, T + 36 * MIN)
        if sp is None or len(sp[0]) == 0:
            continue
        tt, pp, ss, g = sp
        ok[q] = True
        tks[q] = g
        for a, off in enumerate(ANCH):
            mv = np.full((2, 3, 7), np.nan)
            kd = np.zeros((2, 3, 7), np.int8)
            en = np.full((2, 3), -1, np.int64)
            lg = np.full(len(LEG_OFF), np.nan)
            ep = np.zeros((2, 3), np.int64)
            xt = np.zeros((2, 3, 7), np.int64)
            _paths(tt, pp, ss, np.int64(g), np.int64(T + off), ENTRIES, mv, kd, en, lg, ep, xt)
            MV[q, a], KD[q, a], EN[q, a], LG[q, a], EP[q, a], XT[q, a] = mv, kd, en, lg, ep, xt
    os.makedirs(outd, exist_ok=True)
    np.savez_compressed(f"{outd}/{sym}.npz", row=idx, ok=ok, tick=tks, mv=MV, kind=KD, ent=EN, leg=LG, ep=EP, xt=XT)
    print(sym, "stamps", n, "with ticks", int(ok.sum()), "bad days", tk.bad, flush=True)


# ---------------------------------------------------------------- bar era

def cmd_bars(tp, out):
    syms, s, t, r, k, iv, _ = load_table(tp)
    pr = prev_rate(s, r)
    a0, a1 = aday(BAR0) * D, (aday(BAR1) + 1) * D
    sel = np.nonzero((t >= a0) & (t < a1) & (np.abs(pr) >= THR * 1e4))[0]
    rows = []
    cur = None
    for i in sel:
        sym = syms[s[i]]
        if sym != cur:
            cur = sym
            p = f"{M42}/{sym}.m42"
            closes = {}
            if os.path.exists(p):
                b, days, _ = B.read_store(p)
                for d, off, ln in days:
                    if not (a0 // D - 1 <= d <= a1 // D + 1):
                        continue
                    o, h, l, c, q = B.decode_day(b[off:off + ln])
                    closes[d] = (c, h > 0)
        m = int(t[i])

        def close(mm):
            v = closes.get(mm // D)
            if v is None or not v[1][mm % D]:
                return np.nan
            return float(v[0][mm % D])
        c = [close(m - 2), close(m - 1), close(m), close(m + 4)]   # last price before T−60 s, T, T+60 s, T+300 s
        rows.append([i, *c])
    np.savez_compressed(out, rows=np.array(rows, float))
    print("bar rows", len(rows))


LAT_STOPS = np.array([50.0, 100.0, 150.0, 200.0])
LAT_MS = np.array([0, 50, 250], np.int64)
FINE = np.array([100, 250, 500, 1_000], np.int64)


@numba.njit(cache=True)
def _lat(t, p, sd, A, d, e_off, stops, lats, out, out_xt, out_fine):
    """Development (after the first read): entry as in _paths at A + e_off; stop S (bps) × latency L (ms): fill = first opposite-aggressor
    print at/after trigger + L (L = −1 row: worst print within [trigger, trigger + 250 ms]); no trigger → taker at A + 60 s.
    out[s, l] = move bps, out_xt[s] = trigger time − A (−10**9 = no trigger); out_fine[q] = last print ≤ A + FINE[q] vs entry, bps."""
    i = _first(t, sd, A + e_off, d, 0)
    if i < 0 or t[i] >= A:
        return False
    pe = p[i]
    for si in range(stops.shape[0]):
        j = i + 1
        trig = -1
        while j < t.shape[0] and t[j] < A + 60_000:
            if d * (p[j] / pe - 1.0) * 1e4 <= -stops[si]:
                trig = j
                break
            j += 1
        if trig < 0:
            out_xt[si] = -10**9
            k = _first(t, sd, A + 60_000, -d, i + 1)
            for li in range(lats.shape[0] + 1):
                out[si, li] = np.nan if k < 0 else d * (p[k] / pe - 1.0) * 1e4
            continue
        out_xt[si] = t[trig] - A
        for li in range(lats.shape[0]):
            k = _first(t, sd, t[trig] + lats[li], -d, trig)
            out[si, li] = np.nan if k < 0 else d * (p[k] / pe - 1.0) * 1e4
        w = 1e18
        k = trig
        while k < t.shape[0] and t[k] <= t[trig] + 250:
            v = d * (p[k] / pe - 1.0) * 1e4
            if v < w:
                w = v
            k += 1
        out[si, lats.shape[0]] = w
    return True


def cmd_lat(tp, predp, sym, outd):
    """Development rows for one coin: PRED |rate| ≥ 50 bps stamps, receiver by PRED, entries −10 s / −2 s."""
    import ticks as TK
    syms, s, t, r, k, iv, _ = load_table(tp)
    pred = np.nan_to_num(np.load(predp)["pred"])
    a0, a1 = aday(TICK0) * D, (aday(TICK1) + 1) * D
    si = list(syms).index(sym)
    idx = np.nonzero((s == si) & (t >= a0) & (t < a1) & (np.abs(pred) >= 50e4))[0]
    tk = TK.Ticks(sym, keep=3)
    n = len(idx)
    OUT = np.full((n, 2, len(LAT_STOPS), len(LAT_MS) + 1), np.nan, np.float32)
    XT = np.full((n, 2, len(LAT_STOPS)), -10**9, np.int64)
    FN = np.full((n, 2, len(FINE)), np.nan, np.float32)
    EP = np.zeros((n, 2), np.int64)
    ok = np.zeros(n, bool)
    for q, i in enumerate(idx):
        T = int(t[i]) * MIN
        sp = tk.span(T - 2 * MIN, T + 2 * MIN)
        if sp is None or len(sp[0]) == 0:
            continue
        tt, pp, ss, g = sp
        d = 1 if pred[i] < 0 else -1
        for ei, eo in enumerate((-10_000, -2_000)):
            o = np.full((len(LAT_STOPS), len(LAT_MS) + 1), np.nan)
            x = np.full(len(LAT_STOPS), -10**9, np.int64)
            f = np.full(len(FINE), np.nan)
            if _lat(tt, pp, ss, np.int64(T), np.int64(d), np.int64(eo), LAT_STOPS, LAT_MS, o, x, f):
                ok[q] = True
                j0 = _first(tt, ss, T + eo, d, 0)
                EP[q, ei] = pp[j0]
                for qq, fo in enumerate(FINE):
                    jj = _last_le(tt, T + fo)
                    f[qq] = d * (pp[jj] / pp[j0] - 1.0) * 1e4
            OUT[q, ei], XT[q, ei], FN[q, ei] = o, x, f
    os.makedirs(outd, exist_ok=True)
    np.savez_compressed(f"{outd}/{sym}.npz", row=idx, ok=ok, out=OUT, xt=XT, fine=FN, ep=EP)
    print(sym, n, int(ok.sum()), flush=True)


# ---------------------------------------------------------------- handoff 10.12: size-aware tape fills, 4-ms latency (owner «у нас все задержки 4 мс»)

FILL_STOPS = np.array([50.0, 100.0, 150.0])
FILL_LAT = np.array([0, 4, 250], np.int64)           # ms after the trigger print; 4 = headline (owner 10.12), 0 = the old row, 250 = side row
FILL_Q = np.array([0.0, 1_500.0, 10_000.0])          # $ notional; 0 = the first print only (the old size-free model)
FILL_E = -2_000                                       # entry: taker from T − 2 s
FILL_H = 60_000                                       # time exit (no trigger) at T + 60 s
FILL_WAIT = 5_000                                     # unfilled share recorded 5 s after the exit order
FILL_SPAN = 300_000                                   # prints loaded to T + 5 min; an exit not complete by then is flagged
NF = 6                                                # fields: move bps, held share, trigger ms − T, unfilled share at + 5 s, exit duration ms, complete


@numba.njit(cache=True)
def _consume(t, p, sd, q, i0, t0, side, usd, tlim, A):
    """Consume prints with sd == side from the first index ≥ i0 with t ≥ t0 until `usd` notional (usd ≤ 0 → the first print only),
    only prints with t < tlim. → (vwap e8, index of the last print used (−1 = none), filled $, $ filled at t < A, $ filled by t0 + FILL_WAIT,
    time of the last print used)."""
    n = t.shape[0]
    i = i0
    while i < n and t[i] < t0:
        i += 1
    got = 0.0
    qty = 0.0
    pre = 0.0
    w5 = 0.0
    last = -1
    while i < n and t[i] < tlim:
        if sd[i] == side:
            x = p[i] / 1e8 * q[i]
            take = x if usd <= 0 else min(x, usd - got)
            got += take
            qty += take / (p[i] / 1e8)
            if t[i] < A:
                pre += take
            if t[i] < t0 + FILL_WAIT:
                w5 += take
            last = i
            if usd <= 0 or got >= usd - 1e-9:
                break
        i += 1
    vw = got / qty * 1e8 if qty > 0 else np.nan
    return vw, last, got, pre, w5, (t[last] if last >= 0 else -1)


@numba.njit(cache=True)
def _fill(t, p, sd, q, A, d, sizes, stops, lats, out, ent):
    """Development (handoff 10.12), receiver side d held across the stamp at A. Per size Q:
    entry = consume own-side-aggressor prints from A + FILL_E until Q $ — must complete before A, else ent[z, 2] = 0 and the size is skipped;
    stop S (bps) triggers on the first print after the entry's last print with d · (p / vwap − 1) ≤ −S before A + FILL_H;
    exit = consume opposite-aggressor prints from trigger + L until Q $; no trigger → the same from A + FILL_H.
    out[z, s, l, :] = move bps vs the entry VWAP, held share (position share open at A), trigger ms − A (−1e9 none), unfilled share at
    exit start + 5 s, exit duration ms, complete (1 / 0); ent[z, :] = entry VWAP e8, entry duration ms, complete."""
    for z in range(sizes.shape[0]):
        Q = sizes[z]
        pe, ie, ge, _, _, te = _consume(t, p, sd, q, 0, A + FILL_E, d, Q, A, A)
        ok = ie >= 0 and (Q <= 0 or ge >= Q - 1e-9)
        ent[z, 0] = pe
        ent[z, 1] = (te - (A + FILL_E)) if ie >= 0 else -1
        ent[z, 2] = 1.0 if ok else 0.0
        if not ok:
            continue
        qq = Q if Q > 0 else ge
        for si in range(stops.shape[0]):
            j = ie + 1
            trig = -1
            while j < t.shape[0] and t[j] < A + FILL_H:
                if d * (p[j] / pe - 1.0) * 1e4 <= -stops[si]:
                    trig = j
                    break
                j += 1
            for li in range(lats.shape[0]):
                if trig >= 0:
                    t0 = t[trig] + lats[li]
                    i0 = trig
                    tr = t[trig] - A
                else:
                    t0 = A + FILL_H
                    i0 = ie + 1
                    tr = -1e9
                px, ix, gx, prex, w5, tx = _consume(t, p, sd, q, i0, t0, -d, Q, A + FILL_SPAN, A)
                if ix < 0:
                    out[z, si, li, 0] = np.nan
                    continue
                cx = Q <= 0 or gx >= Q - 1e-9
                out[z, si, li, 0] = d * (px / pe - 1.0) * 1e4
                if Q <= 0:
                    out[z, si, li, 1] = 1.0 if t[ix] >= A else 0.0
                    out[z, si, li, 3] = 0.0
                else:
                    out[z, si, li, 1] = 1.0 - prex / qq
                    out[z, si, li, 3] = 1.0 - w5 / qq
                out[z, si, li, 2] = tr
                out[z, si, li, 4] = tx - t0
                out[z, si, li, 5] = 1.0 if cx else 0.0


def cmd_fill(tp, predp, sym, outd):
    """Handoff 10.12 rows for one coin: PRED |rate| ≥ 50 bps stamps, receiver by PRED, entry −2 s, sizes × stops × latencies."""
    import ticks as TK
    syms, s, t, r, k, iv, _ = load_table(tp)
    pred = np.nan_to_num(np.load(predp)["pred"])
    a0, a1 = aday(TICK0) * D, (aday(TICK1) + 1) * D
    si = list(syms).index(sym)
    idx = np.nonzero((s == si) & (t >= a0) & (t < a1) & (np.abs(pred) >= 50e4))[0]
    tk = TK.Ticks(sym, keep=3, qty=True)
    n = len(idx)
    OUT = np.full((n, len(FILL_Q), len(FILL_STOPS), len(FILL_LAT), NF), np.nan, np.float64)
    ENT = np.full((n, len(FILL_Q), 3), np.nan, np.float64)
    ok = np.zeros(n, bool)
    for qi, i in enumerate(idx):
        T = int(t[i]) * MIN
        sp = tk.span(T - 2 * MIN, T + FILL_SPAN + MIN)
        if sp is None or len(sp[0]) == 0:
            continue
        tt, pp, ss, g, qq = sp
        d = 1 if pred[i] < 0 else -1
        o = np.full((len(FILL_Q), len(FILL_STOPS), len(FILL_LAT), NF), np.nan)
        e = np.full((len(FILL_Q), 3), np.nan)
        _fill(tt, pp, ss, qq, np.int64(T), np.int64(d), FILL_Q, FILL_STOPS, FILL_LAT, o, e)
        OUT[qi], ENT[qi] = o, e
        ok[qi] = True
    os.makedirs(outd, exist_ok=True)
    np.savez_compressed(f"{outd}/{sym}.npz", row=idx, ok=ok, out=OUT, ent=ENT)
    print(sym, n, int(ok.sum()), "bad days", tk.bad, flush=True)


def cmd_coins(tp, predp):
    syms, s, t, r, k, iv, _ = load_table(tp)
    pred = np.nan_to_num(np.load(predp)["pred"])
    pr = prev_rate(s, r)
    a0, a1 = aday(TICK0) * D, (aday(TICK1) + 1) * D
    sel = (t >= a0) & (t < a1) & ((np.abs(r) >= THR * 1e4) | (np.abs(pr) >= THR * 1e4) | (np.abs(pred) >= THR * 1e4))
    cnt = np.bincount(s[sel], minlength=len(syms))
    for i in np.argsort(-cnt):
        if cnt[i]:
            print(syms[i])


if __name__ == "__main__":
    c = sys.argv[1]
    if c == "coins":
        cmd_coins(sys.argv[2], sys.argv[3])
    elif c == "lat":
        cmd_lat(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5])
    elif c == "fill":
        cmd_fill(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5])
    if c == "table":
        cmd_table(sys.argv[2], sys.argv[3])
    elif c == "premlist":
        cmd_premlist(sys.argv[2], sys.argv[3])
    elif c == "pred":
        cmd_pred(sys.argv[2], sys.argv[3], sys.argv[4])
    elif c == "events":
        cmd_events(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5])
    elif c == "bars":
        cmd_bars(sys.argv[2], sys.argv[3])
