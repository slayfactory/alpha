#!/usr/bin/env python3
"""TK-975 V2 (prereg «Prereg V1 / V3 / V2», kb/task/TK-975.md): early breakout entry on SLOW approaches, held beyond the level.

  python3 v2.py events <SYM> <rankpit.csv> <ev_dir> <out_dir>    stored Z10 events (X24 / X168 / slow random lines) + new X720 → npz
  python3 v2.py report <out_dir> <out.json>

Entry E5 at the Z 10 touch; take o ∈ {+5, +10, +20, +30, +50} bps BEYOND the level, stop none / 150 bps, τ 300 / 900 / 1 800 s.
Slow = 60-s move before the touch ≤ 23 bps (X24, random R23) / ≤ 38 bps (X168, X720, random R38). One position at a time per
(line, coin, direction): a touch within 1 830 s of the previous one is skipped.
"""
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk975 as T  # noqa: E402

T.OS = [5, 10, 20, 30, 50]
T.SS = [0, 150]
T.TAUS = [300, 900, 1800]
T.SARR = np.array(T.SS, np.float64)
T.TARR = np.array(T.TAUS, np.int64)
T.CELLS = [(o, s, tau) for o in T.OS for s in T.SS for tau in T.TAUS]
T.NC = len(T.CELLS)
T.ENTRIES = ["E5"]
T.SPAN_MS = 60_000 + 10_000 + 1_800_000 + 20_000
LINES = ["X24", "X168", "X720", "R23", "R38"]
THR = {"X24": 23.0, "X168": 38.0, "X720": 38.0, "R23": 23.0, "R38": 38.0}
BUSY_MS = 1_830_000
RAND_CAP = 80
# bps (taker, maker). Headline = Bybit VIP 3 derivatives (owner 10.12: the default for Bybit and the Binance equivalent);
# Bybit fee table https://www.bybit.com/en/help-center/article/Trading-Fee-Structure (last updated 2026-12-07):
# perpetual & expiry contracts VIP 0 0,0550 / 0,0200 %, VIP 3 0,0350 / 0,0140 %, VIP 5 0,0320 / 0,0100 %. F3 = the old 1,7 / 0 row.
FEES = {"VIP3": (3.5, 1.4), "VIP0": (5.5, 2.0), "VIP5": (3.2, 1.0), "F3": (1.7, 0.0)}
HEAD = "VIP3"
ERA_B = T.aday(dt.date(2026, 7, 1)) * T.DAY_MS
USD = 500.0
FIXED = (20, 0, 1800)          # whole-period reference cell (o, S, τ)


def cmd_events(sym, rankpit, evdir, out):
    ranks = T.rank_months(rankpit, sym)
    a = np.load(f"{evdir}/{sym}.npz")
    rng = np.random.default_rng(975 + sum(map(ord, sym)))
    jobs = []
    z10 = (a["z"] == 10) & (a["rank"] <= 100)
    for li, di in ((0, 0), (1, 1)):
        for i in np.nonzero(z10 & (a["di"] == di) & (a["m60"] <= THR[LINES[li]]))[0]:
            jobs.append((int(a["t0"][i]), li, int(a["d"][i]), int(a["px"][i])))
    for li in (3, 4):
        idx = np.nonzero(z10 & (a["di"] == 3) & (a["m60"] <= THR[LINES[li]]))[0]
        if len(idx) > RAND_CAP:
            idx = np.sort(rng.choice(idx, RAND_CAP, replace=False))
        for i in idx:
            jobs.append((int(a["t0"][i]), li, int(a["d"][i]), int(a["px"][i])))
    # X720: 30-day extreme, age ≥ 4 320 min, new events (Z 10)
    m0, o, h, l, ok = T.load_bars(sym, d0=dt.date(2025, 10, 15))
    m_lo, m_hi = T.aday(T.EV0) * T.D - m0, (T.aday(T.EV1) + 1) * T.D - m0
    x = T.x_events(o, h, l, ok, m_lo, m_hi, 43_200, 4_320)
    for m, d, px, _ in x[10]:
        ms = (m0 + m) * 60_000
        if ranks.get(T.ym_of_ms(ms), 999) <= 100:
            jobs.append((ms, 2, d, px))
    jobs.sort()
    tk = T.Ticks(sym)
    busy = {}
    rows = []
    lost = {}
    for t, li, d, px in jobs:
        t_min = t // 60_000 * 60_000
        if t < busy.get((li, d), -1):
            lost["busy"] = lost.get("busy", 0) + 1
            continue
        r = T.run_event(tk, t_min, d, px, 10)
        if isinstance(r, str) or r["E5"] is None:
            lost[r if isinstance(r, str) else "noentry"] = lost.get(r if isinstance(r, str) else "noentry", 0) + 1
            continue
        if li == 2 and r["m60"] > THR["X720"]:
            continue
        busy[(li, d)] = r["t0"] + BUSY_MS
        e = r["E5"]
        rows.append(dict(li=li, d=d, t0=r["t0"], m60=r["m60"], rank=ranks.get(T.ym_of_ms(r["t0"]), 999), te=e["t_e"],
                         kind=e["kind"], g=e["g"], g250=e["g250"], off=e["off"]))
    n = len(rows)
    np.savez_compressed(f"{out}/{sym}.npz", sym=np.array(sym), **{k: np.array([r[k] for r in rows]).reshape(n, *(() if np.ndim(rows[0][k]) == 0 else (T.NC,)))
                                                                for k in ("li", "d", "t0", "m60", "rank", "te", "kind", "g", "g250", "off")} if n else {})
    print(sym, n, {LINES[i]: sum(1 for r in rows if r["li"] == i) for i in range(5)}, lost, flush=True)


def trades_of(R, line, uni, j, era=None):
    s = (R["li"] == line) & ((R["rank"] <= 50) if uni == "U50" else (R["rank"] > 50) & (R["rank"] <= 100)) & (R["kind"][:, j] >= 1)
    if era == "A":
        s &= R["t0"] < ERA_B
    elif era == "B":
        s &= R["t0"] >= ERA_B
    return np.nonzero(s)[0]


def net(R, idx, j, fee=HEAD, col="g"):
    tk, mk = FEES[fee]
    kd = R["kind"][idx, j]
    g = R[col][idx, j]
    return g - tk - np.where(kd == 1, mk, tk)


def full_stats(R, idx, j):
    if len(idx) == 0:
        return None
    nt = net(R, idx, j)
    kd = R["kind"][idx, j]
    g = R["g"][idx, j]
    o = dict(n=int(len(idx)), gross=float(g.mean()), **{f"net_{f}": float(net(R, idx, j, f).mean()) for f in FEES},
             net_s250=float(net(R, idx, j, HEAD, "g250").mean()), win=float((nt > 0).mean()), take=float((kd == 1).mean()))
    w, lo = nt[nt > 0], nt[nt <= 0]
    o["rr"] = float(w.mean() / -lo.mean()) if len(w) and len(lo) and lo.mean() < 0 else None
    st, sm = kd == 2, (kd == 3) & (nt < 0)
    o.update(stop_n=int(st.sum()), stop_usd=float(nt[st].sum() / 1e4 * USD), small_n=int(sm.sum()), small_usd=float(nt[sm].sum() / 1e4 * USD),
             small_q=[float(x) for x in np.percentile(nt[sm], [50, 5, 1])] if sm.any() else None, worst=float(nt.min()))
    ex = R["te"][idx] + R["off"][idx, j].astype(np.int64)  # off = ms (kernel), not s
    order = np.argsort(ex)
    best = cur = bs = cs = 0
    for v, k in zip(nt[order], kd[order]):
        cur = cur + 1 if v <= 0 else 0
        cs = cs + 1 if k == 2 else 0
        best, bs = max(best, cur), max(bs, cs)
    o.update(max_losses_row=best, max_stops_row=bs)
    day = (ex // T.DAY_MS).astype(np.int64)
    dmin = int(day.min())
    daily = np.bincount(day - dmin, weights=nt)
    cum = np.cumsum(daily)
    hi, last, longest = -1e18, 0, 0
    for k, v in enumerate(cum):
        if v > hi + 1e-9:
            hi, last = v, k
        longest = max(longest, k - last)
    o["max_days_to_high"] = int(longest)
    mo = np.array([dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m") for t in R["te"][idx]])
    o["months"] = {}
    for m in sorted(set(mo)):
        k = mo == m
        nk = nt[k]
        o["months"][m] = dict(n=int(k.sum()), win=float((nk > 0).mean()), gross=float(g[k].mean()), net_head=float(nk.mean()),
                              net_VIP0=float(net(R, idx[k], j, "VIP0").mean()), pct=float(nk.sum() / 100),
                              stop_n=int((kd[k] == 2).sum()), stop_usd=float(nk[kd[k] == 2].sum() / 1e4 * USD),
                              small_n=int(((kd[k] == 3) & (nk < 0)).sum()), small_usd=float(nk[(kd[k] == 3) & (nk < 0)].sum() / 1e4 * USD))
    vals = np.array([v["pct"] for v in o["months"].values()])
    o.update(months_pos=int((vals > 0).sum()), months_n=len(vals), sharpe_daily=float(daily.mean() / daily.std() * np.sqrt(365)) if daily.std() > 0 else None)
    return o


def cmd_report(src, out):
    parts = [np.load(f) for f in sorted(glob.glob(f"{src}/*.npz"))]
    parts = [p for p in parts if "li" in p.files]
    R = {k: np.concatenate([p[k] for p in parts]) for k in ("li", "d", "t0", "m60", "rank", "te", "kind", "g", "g250", "off")}
    for k in ("g", "g250"):
        R[k] = R[k].astype(np.float64)
    res = dict(cells=T.CELLS, fees=FEES, head=HEAD, lines={})
    for li, ln in enumerate(LINES):
        for uni in ("U50", "U100"):
            key = f"{ln}|{uni}"
            o = dict(grid={})
            for era in ("A", "B"):
                v = []
                for j in range(T.NC):
                    idx = trades_of(R, li, uni, j, era)
                    v.append(float(net(R, idx, j).mean()) if len(idx) >= 30 else -1e9)
                o["grid"][era] = v
                o[f"pos_{era}"] = int(sum(1 for x in v if x > 0))
                o[f"n_{era}"] = int(len(trades_of(R, li, uni, 0, era)))
            o["picks"] = {}
            for pe, re_ in (("A", "B"), ("B", "A")):
                j = int(np.argmax(o["grid"][pe]))
                oo, s_, tau = T.CELLS[j]
                rd = full_stats(R, trades_of(R, li, uni, j, re_), j)
                k = T.OS.index(oo)
                nb = []
                for kk in (k - 1, k + 1):
                    if 0 <= kk < len(T.OS):
                        jj = T.CELLS.index((T.OS[kk], s_, tau))
                        ii = trades_of(R, li, uni, jj, re_)
                        nb.append(float(net(R, ii, jj).mean()) if len(ii) else None)
                o["picks"][f"{pe}->{re_}"] = dict(cell=dict(o=oo, S=s_, tau=tau), pick_net=o["grid"][pe][j], read=rd, neighbours_read_net=nb,
                                                  whole=full_stats(R, trades_of(R, li, uni, j), j))
            jf = T.CELLS.index(FIXED)
            o[f"fixed_o{FIXED[0]}_S{FIXED[1] or '-'}_t{FIXED[2]}"] = full_stats(R, trades_of(R, li, uni, jf), jf)
            o["gross_by_cell_all"] = {f"o{c[0]} S{c[1] or '-'} t{c[2]}": float(R["g"][trades_of(R, li, uni, j), j].mean()) if len(trades_of(R, li, uni, j)) else None
                                      for j, c in enumerate(T.CELLS)}
            del o["grid"]
            res["lines"][key] = o
    json.dump(res, open(out, "w"), indent=1, default=float)
    print("done")


if __name__ == "__main__":
    if sys.argv[1] == "events":
        cmd_events(*sys.argv[2:6])
    else:
        cmd_report(sys.argv[2], sys.argv[3])
