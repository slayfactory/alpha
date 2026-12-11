#!/usr/bin/env python3
"""TK-990 per-breakout path numbers (prereg §§ 2, 3, 5): ticks + minute bars of every breakout of `pop.jsonl` -> `paths-<i>.jsonl`.

  python3 run_paths.py <pop.jsonl> <out dir> [--shard i/n] [--block T|M|TM] [--limit N]        (srv; numpy + pyarrow + numba; reads only, no engine)

Block T = entries 01.07.2025 - 13.11.2026 (ticks: class, MFE_b, MFE_e, K, E features, gate fields); block M = entries 01.01 - 30.06.2025 (minute bars: NATR,
MFE_e and money only; never pooled with T). Tick days >= 14.11.2026 are never opened: a record whose window crosses that line gets `cut` = true.
No thresholds (T_bps, fat) are applied here; those are fixed in the Chronicle amendment after the quantiles (prereg § 10 item 3).
"""
from __future__ import annotations

import bisect
import csv
import json
import os
import sys
import time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from tk990 import bars as BR          # noqa: E402
from tk990 import classify as C       # noqa: E402
from tk990 import pop as POP          # noqa: E402
from tk990 import tape as TP          # noqa: E402

MIN = 60_000
T_FIRST, T_LAST, M_FIRST, M_LAST = "2025-07-01", "2026-11-13", "2025-01-01", "2025-06-30"
ORD = {"K0N": "/data/tk960/b2/run/{w}/x_e25_cn/short-orders.csv", "K5N": "/data/tk960/b3/run/{w}/k5n_e25/short-orders.csv"}


def fl(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return None


def load_ladder(w: str, line: str) -> dict:
    """(sym, level, sig_rel) -> {take1, take8} placed prices e8 (the first lot's ladder orders)."""
    out = {}
    p = ORD[line].format(w=w)
    if not os.path.exists(p):
        return out
    for r in csv.DictReader(open(p, encoding="utf-8")):
        if r["role"] in ("take1", "take8") and r["event"] == "place" and r["lot"] == "0":
            out.setdefault((r["sym"], int(r["level"]), int(r["sig_ms"])), {})[r["role"]] = int(r["px_e8"])
    return out


def load_cands(w: str):
    """The window's candidate signals (ftab-live.csv of the K0N batch): sorted [(abs sig ms, sym)]."""
    p = f"{POP.FTAB_ROOT}/{w}/ftab-live.csv"
    t0 = POP.ms_of(POP.WINDOWS[w][0])
    rows = []
    if os.path.exists(p):
        for r in csv.DictReader(open(p, encoding="utf-8")):
            rows.append((int(r["sig_ms"]) + t0, r["sym"]))
    rows.sort()
    return rows, [x[0] for x in rows]


def breadth(cands, sym: str, sig: int) -> int:
    rows, ts = cands
    a, b = bisect.bisect_left(ts, sig - 5 * MIN), bisect.bisect_right(ts, sig + 5 * MIN)
    return len({s for _, s in rows[a:b] if s != sym})


def last_before(T, P, ms: int):
    i = int(np.searchsorted(T, ms, "right")) - 1
    return float(P[i]) if i >= 0 else None


def mv_short(old, now):
    """Move in the SHORT direction (price falling = +), bps of the old price."""
    if old in (None, 0) or now is None:
        return None
    return (old - now) / old * 1e4


def entry_of(r):
    """Entry record: K0N else K5N else the other cell's (P_O)."""
    return r["lines"].get("K0N") or r["lines"].get("K5N") or r.get("other")


def base_rec(r):
    ent = entry_of(r)
    day = (r["lines"].get("K0N") or r["lines"].get("K5N") or {}).get("day") or POP.day_of(r["sig"])
    rec = dict(id=f"{r['w']}|{r['sym']}|{r['lvl']}|{r['sig']}", w=r["w"], sym=r["sym"], lvl=r["lvl"], sig=r["sig"], L=r["L"], day=day, mo=day[:7],
               po=("other" in r), lines=sorted(r["lines"]), ent_src=("K0N" if "K0N" in r["lines"] else "K5N" if "K5N" in r["lines"] else "other"),
               te=ent["ent"], Pe=ent["ent_px"], touch_eng=ent.get("touch"))
    money = {}
    for ln, v in r["lines"].items():
        n = v["notional"]
        money[ln] = dict(fc=v["fc"], pnl=v["pnl"], gross=v["gross"], fees=v["fees"], gross_bps=v["gross"] / n * 1e4, net_bps=v["pnl"] / n * 1e4, notional=n,
                         kind=v["kind"], cl=v["cl"], hold=v["ext"] - v["ent"], te=v["ent"], Pe=v["ent_px"], takes=v["takes"], ext=v["ext"])
    rec["money"] = money
    if "other" in r:
        rec["other_cell"] = r["other"]["cell"]
        rec["other_cells"] = r.get("other_cells", [r["other"]["cell"]])
    return rec


def entry_feats(r, rec, natr_pct):
    age, cons, ft = r.get("age") or {}, r.get("consol") or {}, r.get("feat") or {}
    rec.update(e_hour=int(((r["sig"] // 3_600_000) + 4) % 24), e_h3=ft.get("h3"), e_nc24=ft.get("nc24"), e_natr_pct=natr_pct,
               e_setup_age=fl(age.get("setup_age_min")), e_members=fl(age.get("members")), e_casc=fl(age.get("cascade_width_pct")),
               e_gap=fl(age.get("max_gap_min")), e_share=fl(cons.get("share_pct")), e_zone_dist_bps=(fl((r.get("zone") or {}).get("signal dist_e8")) or 0) / r["L"] * 1e4,
               e_s0004=ft.get("s0004"), e_h3n=ft.get("h3n"))


def do_block_m(r, rec, bars):
    """Minute-bar block: NATR, MFE_e(H) from the minute lows AFTER the entry minute (the entry minute itself is not used: conservative)."""
    natr = BR.natr_at(bars, r["sym"], r["sig"])
    rec.update(block="M", natr=natr, natr_pct=None if natr is None else natr * 100)
    mfe = {}
    for ln, m in rec["money"].items():
        m0 = m["te"] // MIN + 1
        x = bars.span(r["sym"], m0, m0 + 60)
        res = {}
        for h in C.HORIZONS:
            lo = x[2][:h]
            lo = lo[lo > 0]
            res[h] = float((m["Pe"] - lo.min()) / m["Pe"] * 1e4) if len(lo) else None
        mfe[ln] = res
    rec["mfe_e"] = mfe
    return rec


def do_block_t(r, rec, bars, btc, store, ladders, cands):
    sym, L, sig = r["sym"], float(r["L"]), r["sig"]
    natr = BR.natr_at(bars, sym, sig)
    rec.update(block="T", natr=natr, natr_pct=None if natr is None else natr * 100)
    if natr is None:
        rec["unread"] = "natr"
        return rec
    npct = natr * 100
    tick_pct = float(r["tick"]["tick_pct"])
    c, F = C.guard_bps(npct, tick_pct), C.far_bps(npct)
    ents = [m["te"] for m in rec["money"].values()] + [rec["te"]]
    t_end = max(sig + 190 * MIN, max(ents) + 61 * MIN)
    rec.update(c_bps=c, far_bps=F, tick_pct=tick_pct, cut=bool(t_end > TP.LAST_MS))
    T, P, V, B, okd = store.span(sym, sig - 30 * MIN, t_end)
    rec["days_bad"] = int(sum(1 for v in okd.values() if not v))
    if rec["days_bad"] or not len(T):
        rec["unread"] = "tape"
        return rec
    g = C.depth_bps(P, L)
    cl = C.classify(T, g, sig, c, F)
    for k in ("cls", "sub", "t0", "tc", "a_near", "adv_far"):
        rec[k] = cl[k]
    rec["t_far"] = None if cl["i_far"] is None else int(T[cl["i_far"]])
    rec["t_fail"] = None if cl["i_fail"] is None else int(T[cl["i_fail"]])
    rec["t_re"] = None if cl["i_re"] is None else int(T[cl["i_re"]])
    rec["t_adv"] = None if cl["i_adv"] is None else int(T[cl["i_adv"]])
    # entry-side (E) features, strictly before the entry
    Pe, te = float(rec["Pe"]), rec["te"]
    entry_feats(r, rec, npct)
    rec["e_gap_e_bps"] = -float(C.depth_bps(Pe, L))                   # E5: how far above the level the entry sits (bps, >= 0)
    m = sig // MIN
    cb = bars.span(sym, m - 1441, m)[3]
    rec["e_mv24h_bps"] = mv_short(float(cb[0]) if cb[0] else None, float(cb[-1]) if cb[-1] else None)
    bb = btc.span("BTCUSDT", m - 61, m)[3]
    rec["e_btc60_bps"] = mv_short(float(bb[0]) if bb[0] else None, float(bb[-1]) if bb[-1] else None)
    rec["e_mv15m_bps"] = mv_short(last_before(T, P, sig - 15 * MIN), last_before(T, P, sig))
    rec["e_breadth"] = breadth(cands, sym, sig)
    # gate fields
    i0 = int(np.searchsorted(T, te // 1000 * 1000, "left"))
    i1 = int(np.searchsorted(T, te // 1000 * 1000 + 1000, "left"))
    rec["tape_lo"], rec["tape_hi"] = (int(P[i0:i1].min()), int(P[i0:i1].max())) if i1 > i0 else (None, None)
    gl = {}
    for ln, mm in rec["money"].items():
        lad = ladders.get(ln, {}).get((sym, r["lvl"], r["lines_sigrel"][ln]))
        if lad and "take1" in lad:
            gl[ln] = {k: (mm["Pe"] - v) / mm["Pe"] * 1e4 / (npct * 100) for k, v in lad.items()}
    rec["take_natr"] = gl
    # paths
    if cl["tc"] is not None:
        ps = C.peak_stats(T, g, P, Pe, te, cl["tc"])
        rec["mfe_b"] = {h: v[0] for h, v in ps.items()}
        rec["t_peak"] = {h: v[1] for h, v in ps.items()}
        rec["mae_pre"] = {h: v[2] for h, v in ps.items()}
        rec["mfe_b_natr"] = {h: v[0] / (npct * 100) for h, v in ps.items()}
        rec["k"] = C.k_features(T, P, V, B, L, cl["tc"])
    mfe = {}
    for ln, mm in rec["money"].items():
        mfe[ln] = C.entry_mfe(T, P, float(mm["Pe"]), mm["te"])
    if "other" in r:
        mfe["other"] = C.entry_mfe(T, P, Pe, te)
    rec["mfe_e"] = mfe
    return rec


def main():
    a = sys.argv
    pop_p, out_dir = a[1], a[2]
    shard = (0, 1)
    blocks = "TM"
    limit = None
    if "--shard" in a:
        i, n = a[a.index("--shard") + 1].split("/")
        shard = (int(i), int(n))
    if "--block" in a:
        blocks = a[a.index("--block") + 1]
    if "--limit" in a:
        limit = int(a[a.index("--limit") + 1])
    os.makedirs(out_dir, exist_ok=True)
    recs = [json.loads(l) for l in open(pop_p, encoding="utf-8")]
    syms = sorted({r["sym"] for r in recs})
    mine = {s for k, s in enumerate(syms) if k % shard[1] == shard[0]}
    recs = sorted((r for r in recs if r["sym"] in mine), key=lambda r: (r["sym"], r["sig"]))
    if limit:
        recs = recs[:limit]
    bars, btc, store = BR.Bars(), BR.Bars(keep=1), TP.Store()
    ladders, cands = {}, {}
    out = open(f"{out_dir}/paths-{shard[0]}.jsonl", "w", encoding="utf-8")
    t0, n = time.time(), 0
    for r in recs:
        rec = base_rec(r)
        r["lines_sigrel"] = {ln: v["sig_rel"] for ln, v in r["lines"].items()}
        d = rec["day"]
        try:
            if T_FIRST <= d <= T_LAST and "T" in blocks:
                for ln in ORD:
                    if (r["w"], ln) not in ladders:
                        ladders[(r["w"], ln)] = load_ladder(r["w"], ln)
                lad = {ln: ladders[(r["w"], ln)] for ln in ORD}
                if r["w"] not in cands:
                    cands[r["w"]] = load_cands(r["w"])
                rec = do_block_t(r, rec, bars, btc, store, lad, cands[r["w"]])
            elif M_FIRST <= d <= M_LAST and "M" in blocks:
                rec = do_block_m(r, rec, bars)
            else:
                rec["block"] = "-"
        except Exception as e:  # a record that cannot be read is listed, never skipped silently
            rec["unread"] = f"err:{type(e).__name__}:{str(e)[:80]}"
        out.write(json.dumps(rec, separators=(",", ":"), default=lambda o: None if o != o else str(o)) + "\n")
        n += 1
        if n % 100 == 0:
            print(n, "of", len(recs), f"{time.time() - t0:.0f}s", flush=True)
    out.close()
    print("done", n, f"{time.time() - t0:.0f}s")


if __name__ == "__main__":
    main()
