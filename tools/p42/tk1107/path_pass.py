#!/usr/bin/env python3
"""TK-1107 Wave 1 (1D): pass P-PATH — one per-trade table of the price path and the tape from the stored ticks, for the 639 K0N + e first-come trades (01.08.2025 – 10.12.2026; 615 seen + 24 of the 27 read days).

  srv (one unit):  systemd-run --unit=tk1107-ppath --collect -p MemoryMax=40G -p Nice=10 /data/tk592/venv/bin/python -I \
                   /data/tk1107/path/code/tools/p42/tk1107/path_pass.py /data/tk1107/path/out --jobs 8 [--ref rows.csv] [--smoke N]
  layout on srv:   <code>/tools/p42/tk985/ev_tape.py (byte-equal copy of the repo file) + <code>/tools/p42/tk1107/path_pass.py

Reads the proven tick store with the TK-985 reader (`ev_tape.Store`: no zip check, no `--store-verify`); one pass per coin: every coin-day file is decoded once and serves all trades of that coin (jobs = coins, a process pool).
Trade list = the engine rows of the base cell `x_e25_cn` (old windows y08..wc from /data/tk1036/batch1/run, n1 + fwd from /data/tk1036/unseen/mix), first-come over the whole list; checked row by row against TK-1003 `rows.csv`.
Isolation line moved to 11.12.2026 00:00 UTC (the 27 days 14.11–10.12 are read days; 11.12 and later stay unopened): a window that would pass it is cut and flagged `full24` = 0.

Outputs under <out>:  trades.csv · btc_1m.npz · path/<id>.npz (per trade) · path_trades.csv (one row per trade: quality flags, extremes, ages, per-T twin columns, first bar closes) · run.json.
Prices e8 (int64). Time of a print = ms; age = print ms − entry ms (prints strictly after the entry fill). No money is computed here: `pnl_pct` is the engine's stored net, % of the deposit, position = deposit.
"""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import json
import multiprocessing as mp
import os
import sys
import time
import traceback

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk985"))
import ev_tape as T  # noqa: E402

UTC = dt.timezone.utc
DAY = 86_400_000
HOUR = 3_600_000
LAST_MS = int(dt.datetime(2026, 12, 11, tzinfo=UTC).timestamp() * 1000)
T.LAST_MS = LAST_MS                                   # the isolation line of the reader: 11.12.2026 (read days end 10.12)
ROOT25 = "/data/tk1055/r/tk904w/ticks"                # 2025 tick store (28.06 – 31.12.2025): a farm of per-day symlinks into /data/tk901/tick-store (627 day files used) and the proven store; /data/tk904/w/ticks (the ev_tape default) is gone from srv
ROOT26 = "/data/p42-tk599/tick-store"                 # proven store (12.12.2025 → )
ROOT_OLD = "/data/tk1036/batch1/run"
ROOT_MIX = "/data/tk1036/unseen/mix"
BASE = "x_e25_cn"
PRE_MS = 24 * HOUR                                     # ticks read before the entry (pre-context, ATR warm-up of the 1-h bars)
H24, H4 = 24 * HOUR, 4 * HOUR
POST_MS = 25 * HOUR                                    # ticks read after the entry (24 h + the last bar of 1 h)
TFS = (60, 300, 1800, 3600)                            # clock bars, seconds
PRE_BARS = 15                                          # bars kept before the bar of the entry (ATR(14) needs 14 + the previous close)
AGES = ((30_000, "30s"), (60_000, "60s"), (300_000, "5m"), (1_800_000, "30m"))
BC = ((300, "5m"), (1800, "30m"), (3600, "1h"))        # first closed bar after the entry, the three timeframes of ST-C1
TICK_ENT = (2_000, 60_000)                             # raw ticks: [ent - 2 s, ent + 60 s]
TICK_EXT = (10_000, 60_000)                            # raw ticks: [ext - 10 s, ext + 60 s]
BTC_PRE_MIN, BTC_POST_MIN = 60, 1440


# ───────────────────────────── trade list ─────────────────────────────

def load_trades(ref_csv: str | None = None) -> list[dict]:
    """first-come K0N + e trades 01.08.2025 – 10.12.2026 (ev_tape.load_cell rows), same list as TK-1003 `rows.csv` fc = 1."""
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
    T.FWD_FORCED_AFTER = "2026-11-24"
    old = [w for w in T.WINDOWS if w not in ("n1", "fwd")]
    rows = T.load_cell(ROOT_OLD, BASE, old) + [r for r in T.load_cell(ROOT_MIX, BASE, ["n1", "fwd"]) if r["day"] >= "2026-11-14"]
    rows.sort(key=lambda r: (r["ent"], r["sym"]))
    busy = -1
    for r in rows:
        r["fc"] = int(r["ent"] >= busy)
        if r["fc"]:
            busy = r["ext"]
    fc = [r for r in rows if r["fc"]]
    out = []
    for r in fc:
        out.append(dict(id=f"{r['sym']}-{r['sig']}", sym=r["sym"], w=r["w"], day=r["day"], mo=r["mo"], sig=r["sig"], ent=r["ent"], ext=r["ext"], kind=r["kind"], cl=r["cl"],
                        pnl_pct=r["pnl"] / 25.0, e8=r["ent_px"], L8=r["level_e8"], lvl=r["level"], unseen=int(r["day"] >= "2026-11-14")))
    assert len({r["id"] for r in out}) == len(out), "duplicate trade id"
    if ref_csv:
        ref = {(x["sym"], int(x["ent"])): x for x in csv.DictReader(open(ref_csv, encoding="utf-8")) if x["cell"] == "K0N" and x["fc"] == "1"}
        mine = {(r["sym"], r["ent"]): r for r in out}
        bad = [k for k in set(mine) & set(ref) if mine[k]["ext"] != int(ref[k]["ext"]) or abs(mine[k]["pnl_pct"] - float(ref[k]["pct"])) > 1e-4 or mine[k]["cl"] != ref[k]["cl"]]
        print(f"ref check: mine {len(mine)} · ref {len(ref)} · common {len(set(mine) & set(ref))} · mine only {len(set(mine) - set(ref))} · ref only {len(set(ref) - set(mine))} · mismatches {len(bad)}", flush=True)
        assert not bad and set(mine) == set(ref), "trade list differs from TK-1003 rows.csv"
    return out


# ───────────────────────────── aggregation ─────────────────────────────

def agg(t, p, v, bf, bounds, carry0: int) -> dict:
    """bars over [bounds[k], bounds[k+1]) of the ticks (t sorted): o h l c (e8, an empty bar carries the last print, `carry0` before any), bv / sv (taker buy / sell notional), cnt, nbuy (taker-buy prints)."""
    nb = len(bounds) - 1
    idx = np.searchsorted(t, bounds, "left")
    cnt = np.diff(idx)
    nz = cnt > 0
    o = np.zeros(nb, np.int64)
    h = np.zeros(nb, np.int64)
    lo = np.zeros(nb, np.int64)
    c = np.zeros(nb, np.int64)
    bv = np.zeros(nb)
    sv = np.zeros(nb)
    nbuy = np.zeros(nb, np.int32)
    if nz.any():
        end = int(idx[-1])
        P, V, B = p[:end], v[:end], bf[:end]
        st = idx[:-1][nz]
        o[nz] = P[st]
        h[nz] = np.maximum.reduceat(P, st)
        lo[nz] = np.minimum.reduceat(P, st)
        c[nz] = P[idx[1:][nz] - 1]
        bv[nz] = np.add.reduceat(np.where(B, V, 0.0), st)
        sv[nz] = np.add.reduceat(np.where(B, 0.0, V), st)
        nbuy[nz] = np.add.reduceat(B.astype(np.int32), st)
        ptr = np.maximum.accumulate(np.where(nz, np.arange(nb), -1))
        cc = np.where(ptr >= 0, c[np.maximum(ptr, 0)], carry0)
        e = ~nz
        o[e] = h[e] = lo[e] = c[e] = cc[e]
    else:
        o[:] = h[:] = lo[:] = c[:] = carry0
    return dict(o=o, h=h, l=lo, c=c, bv=bv, sv=sv, cnt=cnt.astype(np.int32), nbuy=nbuy)


def atr14(h, lo, c, carry_c: int):
    """TR and the sum of TR over the 14 bars ending at each bar, ÷ 14 (NaN for the first 13 bars); TR of the first bar uses the carried previous close."""
    pc = np.empty_like(c)
    pc[0] = carry_c
    pc[1:] = c[:-1]
    tr = np.maximum(h - lo, np.maximum(np.abs(h - pc), np.abs(lo - pc))).astype(np.float64)
    atr = np.full(len(tr), np.nan)
    if len(tr) >= 14:
        cs = np.concatenate([[0.0], np.cumsum(tr)])
        atr[13:] = (cs[14:] - cs[:-14]) / 14.0
    return tr, atr


def bar_ok(start_ms: int, tf_ms: int, nb: int, okd: dict) -> np.ndarray:
    """bar readable: every day file it touches was read and the bar ends before the isolation line."""
    s = start_ms + np.arange(nb, dtype=np.int64) * tf_ms
    e = s + tf_ms
    d0, d1 = s // DAY, (e - 1) // DAY
    good = {int(d): bool(okd.get(int(d), False)) for d in np.unique(np.concatenate([d0, d1]))}
    ok = np.array([good[int(a)] and good[int(b)] for a, b in zip(d0, d1)]) if nb else np.zeros(0, bool)
    return ok & (e <= LAST_MS)


# ───────────────────────────── BTC 1-min table ─────────────────────────────

_S: dict = {}


def store(fam: str):
    if fam not in _S:
        _S[fam] = T.Store(ROOT25, ROOT26, keep=4) if fam == "25" else T.Store(ROOT26, ROOT25, keep=4)
    return _S[fam]


def fam_of_day(d: int) -> str:
    return "25" if d * DAY < T.ms_of("2025-12-12") else "26"


def btc_day(d: int):
    x = store(fam_of_day(d)).day("BTCUSDT", d)
    if x is None:
        return d, None
    t, p, v, bf = x
    bounds = d * DAY + np.arange(1441, dtype=np.int64) * 60_000
    return d, agg(t, p, v, bf, bounds, int(p[0]))


def build_btc(out: str, jobs: int) -> dict:
    d0, d1 = T.ms_of("2025-07-31") // DAY, (LAST_MS - 1) // DAY
    days = list(range(d0, d1 + 1))
    n = len(days) * 1440
    tab = {k: np.zeros(n, np.int64) for k in ("o", "h", "l", "c")}
    tab.update(bv=np.zeros(n), sv=np.zeros(n), cnt=np.zeros(n, np.int32), ok=np.zeros(n, bool))
    with mp.get_context("fork").Pool(jobs) as pool:
        for d, a in pool.imap_unordered(btc_day, days, chunksize=2):
            i = (d - d0) * 1440
            if a is None:
                continue
            for k in ("o", "h", "l", "c", "bv", "sv", "cnt"):
                tab[k][i:i + 1440] = a[k]
            tab["ok"][i:i + 1440] = True
    tab["m0"] = np.int64(d0 * 1440)
    np.savez_compressed(f"{out}/btc_1m.npz", **tab)
    return tab


# ───────────────────────────── one trade ─────────────────────────────

def bps(a, b):
    return (a - b) / b * 1e4


def one(r: dict, btc: dict, outdir: str) -> dict:
    sym, ent, ext, e8, L8 = r["sym"], r["ent"], r["ext"], r["e8"], r["L8"]
    st = store("25" if r["w"] in T.W2025 else "26")
    t, p, v, bf, okd = st.span(sym, ent - PRE_MS, min(ent + POST_MS, LAST_MS))
    ie = int(np.searchsorted(t, ent, "right"))                     # prints strictly after the entry fill start here
    tp, pp, vp, bp = t[ie:], p[ie:], v[ie:], bf[ie:]
    p0 = int(p[ie - 1]) if ie > 0 else (int(pp[0]) if len(pp) else e8)
    end24 = min(ent + H24, LAST_MS)
    days24 = range(ent // DAY, (end24 - 1) // DAY + 1)
    days_pre = range((ent - PRE_MS) // DAY, ent // DAY + 1)
    full24 = int(ent + H24 <= LAST_MS and all(okd.get(d, False) for d in days24))
    row = dict(r)
    row.update(life_ms=ext - ent, ent_vs_L_bps=bps(e8, L8), full24=full24, ok_pre24=int(all(okd.get(d, False) for d in days_pre)),
               miss_days=";".join(T.day_str(d * DAY) for d, g in sorted(okd.items()) if not g), p0=p0, n_pre24=ie, lastday_ok=int(okd.get(int((end24 - 1) // DAY), False)))
    # pre-entry context
    for nm, w_ in (("pre1h", HOUR), ("pre4h", H4), ("pre24", PRE_MS)):
        i0 = int(np.searchsorted(t, ent - w_, "left"))
        q = p[i0:ie]
        row[f"{nm}_hi"], row[f"{nm}_lo"] = (int(q.max()), int(q.min())) if len(q) else ("", "")
    # 1-s path, entry-aligned: bar k = prints with age in (k s, k+1 s]
    n = int((end24 - ent) // 1000)
    bounds = ent + 1 + np.arange(n + 1, dtype=np.int64) * 1000
    S = agg(tp, pp, vp, bp, bounds, p0)
    sec_day = (ent + np.arange(n, dtype=np.int64) * 1000) // DAY
    s_ok = np.array([bool(okd.get(int(d), False)) for d in sec_day]) if n else np.zeros(0, bool)
    # extremes and first-passage ages, over the prints of 24 h after the entry
    j24 = int(np.searchsorted(tp, ent + H24, "right"))
    q24, t24 = pp[:j24], tp[:j24]
    row["n_24h"] = j24
    if j24:
        cmin, cmax = np.minimum.accumulate(q24), np.maximum.accumulate(q24)
        k = int(q24.argmax()); row.update(x24_pmax=int(q24[k]), x24_tmax_ms=int(t24[k] - ent))
        k = int(q24.argmin()); row.update(x24_pmin=int(q24[k]), x24_tmin_ms=int(t24[k] - ent))
        row["x24_pend"] = int(q24[-1])
        j4 = int(np.searchsorted(t24, ent + H4, "right"))
        if j4:
            k = int(q24[:j4].argmax()); row.update(x4_pmax=int(q24[k]), x4_tmax_ms=int(t24[k] - ent))
            k = int(q24[:j4].argmin()); row.update(x4_pmin=int(q24[k]), x4_tmin_ms=int(t24[k] - ent))
        m = q24 < L8
        k = int(m.argmax())
        age_lt = int(t24[k] - ent) if m[k] else None
        m = q24 <= L8
        k = int(m.argmax())
        age_le = int(t24[k] - ent) if m[k] else None
        thr = e8 - e8 * 10 // 10_000
        m = q24 <= thr
        k = int(m.argmax())
        age_m10 = int(t24[k] - ent) if m[k] else None
    else:
        cmin = cmax = np.zeros(0, np.int64)
        age_lt = age_le = age_m10 = None
    row.update(age_lt_L_ms="" if age_lt is None else age_lt, age_le_L_ms="" if age_le is None else age_le, age_mfe10_ms="" if age_m10 is None else age_m10,
               below_L_in_life="" if not j24 else int(age_lt is not None and age_lt <= ext - ent))

    def at(j: int):
        """(min, max, last) of the prints 1..j after the entry; no print yet = the carried last price p0."""
        return (int(cmin[j - 1]), int(cmax[j - 1]), int(q24[j - 1])) if j > 0 else (p0, p0, p0)

    jl = int(np.searchsorted(t24, ext, "right"))
    for nm, j in (("life", jl), ("24h", j24)):
        lo_, hi_, _ = at(j)
        row[f"depthL_{nm}_bps"] = (L8 - lo_) / L8 * 1e4
        row[f"mfe_{nm}_bps"] = (e8 - lo_) / e8 * 1e4
        row[f"mae_{nm}_bps"] = (hi_ - e8) / e8 * 1e4
    for T_ms, nm in AGES:
        j = int(np.searchsorted(t24, ent + T_ms, "right"))
        lo_, hi_, last_ = at(j)
        row[f"alive_{nm}"] = int(ext - ent > T_ms)
        row[f"belowL_{nm}"] = int(age_lt is not None and age_lt <= T_ms)
        row[f"depthL_{nm}_bps"] = (L8 - lo_) / L8 * 1e4
        row[f"mfe_{nm}_bps"] = (e8 - lo_) / e8 * 1e4
        row[f"mae_{nm}_bps"] = (hi_ - e8) / e8 * 1e4
        row[f"ret_{nm}_bps"] = (e8 - last_) / e8 * 1e4
        row[f"nprint_{nm}"] = j
    # clock bars (60 / 300 / 1800 / 3600 s) from 15 bars before the bar of the entry to the end of the 24 h
    z = dict(s_last=S["c"], s_hi=S["h"], s_lo=S["l"], s_cnt=S["cnt"], s_nbuy=S["nbuy"], s_bv=S["bv"].astype(np.float32), s_sv=S["sv"].astype(np.float32), s_ok=s_ok)
    for tf in TFS:
        tfm = tf * 1000
        s0 = ent // tfm - PRE_BARS
        nb = (end24 - 1) // tfm - s0 + 1
        start = s0 * tfm
        i0 = int(np.searchsorted(t, start, "left"))
        carry = int(p[i0 - 1]) if i0 > 0 else (int(p[0]) if len(p) else e8)
        B = agg(t, p, v, bf, start + np.arange(nb + 1, dtype=np.int64) * tfm, carry)
        tr, atr = atr14(B["h"], B["l"], B["c"], carry)
        ok = bar_ok(start, tfm, nb, okd)
        z.update({f"b{tf}_{k}": a for k, a in (("o", B["o"]), ("h", B["h"]), ("l", B["l"]), ("c", B["c"]), ("cnt", B["cnt"]), ("nbuy", B["nbuy"]),
                                               ("bv", B["bv"].astype(np.float32)), ("sv", B["sv"].astype(np.float32)), ("tr", tr), ("atr", atr), ("ok", ok))})
        z[f"b{tf}_t0"] = np.int64(start)
        z[f"b{tf}_k_ent"] = np.int64(PRE_BARS)
        for tfx, nm in BC:
            if tfx != tf:
                continue
            kk = PRE_BARS                                            # the bar that holds the entry; its close = the first closed bar after the entry
            bc = start + (kk + 1) * tfm
            c = int(B["c"][kk])
            a = float(atr[kk])
            row.update({f"bc{nm}_age_ms": bc - ent, f"bc{nm}_touched": int(ext > bc), f"bc{nm}_c": c, f"bc{nm}_vs_L_bps": (c - L8) / L8 * 1e4,
                        f"bc{nm}_vs_e8_bps": (c - e8) / e8 * 1e4, f"bc{nm}_atr_bps": a / c * 1e4, f"bc{nm}_below_L_atr": (L8 - c) / a if a > 0 else "", f"bc{nm}_ok": int(ok[kk])})
    # BTC 1-min path [ent - 60 min, ent + 24 h]
    m_ent = ent // 60_000
    i0 = m_ent - BTC_PRE_MIN - int(btc["m0"])
    i1 = i0 + BTC_PRE_MIN + BTC_POST_MIN + 1
    for k in ("o", "h", "l", "c", "ok"):
        z[f"btc_{k}"] = btc[k][i0:i1]
    z["btc_m0"] = np.int64(m_ent - BTC_PRE_MIN)
    ic = BTC_PRE_MIN - 1                                              # the last full minute before the entry minute
    cb, c60 = int(btc["c"][i0 + ic]), int(btc["c"][i0])
    row.update(btc_c_ent=cb, btc_ret_1h_bps=(cb - c60) / c60 * 1e4 if c60 else "", btc_ok_ent=int(btc["ok"][i0 + ic] and btc["ok"][i0]))
    # raw ticks around the entry and the exit
    for tag, (c0, lo_ms, hi_ms) in (("e", (ent, TICK_ENT[0], TICK_ENT[1])), ("x", (ext, TICK_EXT[0], TICK_EXT[1]))):
        i0 = int(np.searchsorted(t, c0 - lo_ms, "left"))
        i1 = int(np.searchsorted(t, c0 + hi_ms, "right"))
        z.update({f"t{tag}_t": t[i0:i1], f"t{tag}_p": p[i0:i1], f"t{tag}_v": v[i0:i1].astype(np.float32), f"t{tag}_b": bf[i0:i1]})
    z.update(ent=np.int64(ent), ext=np.int64(ext), e8=np.int64(e8), L8=np.int64(L8), p0=np.int64(p0), n_s=np.int64(n))
    np.savez_compressed(f"{outdir}/path/{r['id']}.npz", **z)
    return row


def coin_job(args):
    sym, recs, outdir = args
    out = []
    for r in recs:
        try:
            out.append(one(r, _BTC, outdir))
        except Exception:                                              # one trade must not kill the pass: the row carries the error
            out.append(dict(r, error=traceback.format_exc().strip().splitlines()[-1][:200]))
    _S.clear()
    return out


_BTC: dict = {}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--jobs", type=int, default=8)
    ap.add_argument("--ref", default="")
    ap.add_argument("--smoke", type=int, default=0, help="only the first N coins (sorted by trade count)")
    ap.add_argument("--reuse-btc", action="store_true", help="read <out>/btc_1m.npz if it exists (same code, same days)")
    a = ap.parse_args()
    out = a.out
    os.makedirs(f"{out}/path", exist_ok=True)
    t0 = time.time()
    trades = load_trades(a.ref or None)
    fields = list(trades[0])
    with open(f"{out}/trades.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=fields)
        w.writeheader()
        w.writerows(trades)
    print(f"trades {len(trades)} (unseen {sum(r['unseen'] for r in trades)}) {time.time() - t0:.1f}s", flush=True)
    store("26").day("BTCUSDT", T.ms_of("2026-06-01") // DAY)           # compiles / loads the jitted decoder once before the pool forks
    _S.clear()
    t1 = time.time()
    if a.reuse_btc and os.path.exists(f"{out}/btc_1m.npz"):
        z = np.load(f"{out}/btc_1m.npz")
        btc = {k: z[k] for k in z.files}
        btc["m0"] = int(btc["m0"])
    else:
        btc = build_btc(out, a.jobs)
    btc_s = round(time.time() - t1, 1)
    print(f"btc 1-min table {len(btc['c'])} minutes, readable days {int(btc['ok'].sum()) // 1440} {btc_s}s", flush=True)
    _BTC.update(btc)
    by: dict = {}
    for r in trades:
        by.setdefault(r["sym"], []).append(r)
    jobs = sorted(by.items(), key=lambda kv: -len(kv[1]))
    if a.smoke:
        jobs = jobs[: a.smoke]
    t2 = time.time()
    rows, done = [], 0
    with mp.get_context("fork").Pool(a.jobs, maxtasksperchild=12) as pool:
        for res in pool.imap_unordered(coin_job, [(s, rs, out) for s, rs in jobs], chunksize=1):
            rows.extend(res)
            done += 1
            if done % 25 == 0:
                print(f"coins {done}/{len(jobs)} trades {len(rows)} {time.time() - t2:.1f}s", flush=True)
    rows.sort(key=lambda r: (r["ent"], r["sym"]))
    cols = []
    for r in rows:
        for k in r:
            if k not in cols:
                cols.append(k)
    with open(f"{out}/path_trades.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=cols)
        w.writeheader()
        w.writerows(rows)
    err = [r for r in rows if r.get("error")]
    meta = dict(trades=len(rows), errors=len(err), coins=len(jobs), jobs=a.jobs, wall_s=round(time.time() - t0, 1), pass_s=round(time.time() - t2, 1), btc_s=btc_s,
                last_ms=LAST_MS, full24=sum(int(r.get("full24") or 0) for r in rows), smoke=a.smoke)
    json.dump(meta, open(f"{out}/run.json", "w"))
    print("done", json.dumps(meta), flush=True)
    for r in err[:10]:
        print("ERROR", r["id"], r["error"], flush=True)


if __name__ == "__main__":
    main()
