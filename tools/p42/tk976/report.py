#!/usr/bin/env python3
"""TK-976 report: per signal × bucket × entry × exit × fee row — trades, months, curve, losses, placebo give-back, I-03 legs, bar-era pick.

  python3 report.py <table.npz> <pred.npz> <events_dir> <bars.npz> <out_dir>
Writes <out_dir>/cells.csv (every cell, every fee row), months.csv (cell × month), trades_<cell>.csv for the named cells, summary.json, report.md.
Money: $ on the 1 500 $ position (В-238), % of the 500 $ margin; unleveraged % on notional = Σ net bps / 100.
"""
import csv
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stamp as S  # noqa: E402

POS, MARGIN = 1500.0, 500.0
# headline = Bybit VIP 3 derivatives (owner 10.12: «у нас по дефолту можно считать что комиссия вип 3 байбита. ну такая же на бинансе эквивалент»):
# taker 0,0350 % / maker 0,0140 % — https://www.bybit.com/en/help-center/article/Trading-Fee-Structure (last updated 2026-12-07, read 10.12);
# side rows: Binance VIP 0 5 / 2, VIP 0 + BNB 4,5 / 1,8, VIP 3 − 10 % refund 3,15 / 1,26
FEES = {"vip3": (3.5, 1.4), "vip0": (5.0, 2.0), "vip0_bnb": (4.5, 1.8), "vip3_refund": (3.15, 1.26)}
BUCKETS = [("30-50", 30, 50), ("50-100", 50, 100), ("100-200", 100, 200), ("ge200", 200, 1e9), ("ge50", 50, 1e9), ("ge30", 30, 1e9)]
ENT = ["-60s", "-10s", "-2s"]
SIGS = ["PREV", "PRED", "ORACLE"]
E0 = dt.date(1970, 1, 1)


def day_of(tmin):
    return int(tmin // S.D)


def ym(day):
    d = E0 + dt.timedelta(days=int(day))
    return f"{d.year}-{d.month:02d}"


def curve_stats(days, net_bps, d0, d1):
    """daily Σ $ on the calendar [d0, d1] → max days to a new high (incl. an open stretch at the end), max drawdown $."""
    pnl = np.zeros(d1 - d0 + 1)
    np.add.at(pnl, days - d0, net_bps * POS / 1e4)
    eq = np.cumsum(pnl)
    hi, last_hi, longest, dd = 0.0, -1, 0, 0.0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            hi, last_hi = v, i
        longest = max(longest, i - last_hi)
        dd = max(dd, hi - v)
    return longest, dd


def max_run(neg):
    best = cur = 0
    for x in neg:
        cur = cur + 1 if x else 0
        best = max(best, cur)
    return best


def boot_ci(days, net, rng, reps=1000):
    ud, inv = np.unique(days, return_inverse=True)
    sums = np.bincount(inv, net)
    cnts = np.bincount(inv)
    k = len(ud)
    if k < 3:
        return float("nan"), float("nan")
    pick = rng.integers(0, k, (reps, k))
    m = sums[pick].sum(1) / cnts[pick].sum(1)
    return float(np.percentile(m, 2.5)), float(np.percentile(m, 97.5))


def metrics(tr, d0, d1, months_all, rng, stop_row):
    """tr: dict of arrays (day, T, coin, net, kind, sig) sorted by T, coin."""
    net = tr["net"]
    n = len(net)
    out = {"n": n}
    if n == 0:
        return out
    usd = net * POS / 1e4
    mon = tr["mon"]
    pm = {m: float(net[mon == m].sum() / 100) for m in months_all}
    pv = np.array(list(pm.values()))
    longest, dd = curve_stats(tr["day"], net, d0, d1)
    big = (tr["kind"] == 2) if stop_row else (net <= -100)
    small = (net < 0) & ~big
    win = net > 0
    lo, hi = boot_ci(tr["day"], net, rng)
    coins = tr["coin"]
    by = {c: net[coins == c].sum() for c in np.unique(coins)}
    top = max(by, key=by.get)
    rest = net[coins != top]
    # one position at a time: per stamp time the largest |signal|
    order = np.lexsort((-np.abs(tr["sig"]), tr["T"]))
    first = np.ones(n, bool)
    tt = tr["T"][order]
    first[1:] = tt[1:] != tt[:-1]
    p1 = order[first]
    out.update({
        "wr": float(win.mean()), "mean_bps": float(net.mean()), "sum_pct_notional": float(net.sum() / 100),
        "ci_lo": lo, "ci_hi": hi, "months": len(months_all), "months_pos": int((pv > 0).sum()),
        "month_mean_pct": float(pv.mean()), "month_sd_pct": float(pv.std(ddof=1)) if len(pv) > 1 else 0.0,
        "max_days_new_high": int(longest), "max_dd_usd": float(dd), "max_dd_pct_margin": float(dd / MARGIN * 100),
        "worst_bps": float(net.min()), "max_losses_row": max_run(net < 0),
        "stops_n": int(big.sum()), "stops_usd": float(usd[big].sum()), "small_n": int(small.sum()), "small_usd": float(usd[small].sum()),
        "wins_n": int(win.sum()), "wins_usd": float(usd[win].sum()), "sum_usd": float(usd.sum()), "sum_pct_margin": float(usd.sum() / MARGIN * 100),
        "top_coin": str(top), "top_coin_share": float(by[top] / net.sum()) if net.sum() else float("nan"),
        "mean_wo_top_coin": float(rest.mean()) if len(rest) else float("nan"),
        "coins": len(by), "p1_n": int(len(p1)), "p1_sum_usd": float(usd[p1].sum()), "p1_mean_bps": float(net[p1].mean()),
        "p1_max_days_new_high": int(curve_stats(tr["day"][p1], net[p1], d0, d1)[0]),
        "per_month": pm,
    })
    return out


def main(tp, predp, evd, barsp, outd):
    os.makedirs(outd, exist_ok=True)
    syms, s, t, r, k, iv, liq = S.load_table(tp)
    pred = np.load(predp)["pred"]
    pr = S.prev_rate(s, r)
    sigv = {"PREV": pr.astype(float), "PRED": pred, "ORACLE": r.astype(float)}
    # ---------------- load tick-era paths
    R, MV, KD, EP, LG, XT = [], [], [], [], [], []
    for f in sorted(glob.glob(f"{evd}/*.npz")):
        z = np.load(f)
        ok = z["ok"]
        R.append(z["row"][ok]); MV.append(z["mv"][ok]); KD.append(z["kind"][ok]); EP.append(z["ep"][ok]); LG.append(z["leg"][ok]); XT.append(z["xt"][ok])
    row = np.concatenate(R)
    mv = np.concatenate(MV).astype(float)
    kd = np.concatenate(KD)
    ep = np.concatenate(EP).astype(float)
    lg = np.concatenate(LG)
    xt = np.concatenate(XT)
    d0, d1 = S.aday(S.TICK0), S.aday(S.TICK1)
    months_all = sorted({ym(d) for d in range(d0, d1 + 1)})
    rng = np.random.default_rng(976)
    cells, monthrows = [], []
    keep = {}
    rate_bps = r[row] / 1e4
    mark = k[row].astype(float)
    tmin = t[row]
    day = (tmin // S.D).astype(int)
    coin = syms[s[row]]
    mon_row = np.array([ym(x) for x in day])
    for sg in SIGS:
        v = sigv[sg][row] / 1e4
        has = ~np.isnan(v)
        dside = np.where(v < 0, 1, -1)               # receiver by the signal
        si = np.where(dside == 1, 0, 1)
        for bn, lo, hi in BUCKETS:
            sel = has & (np.abs(v) >= lo) & (np.abs(v) < hi)
            for ei in range(3):
                for xi, xn in enumerate(S.EXITS):
                    idx = np.nonzero(sel)[0]
                    m = mv[idx, 0, si[idx], ei, xi]
                    good = ~np.isnan(m)
                    idx, m = idx[good], m[good]
                    kind = kd[idx, 0, si[idx], ei, xi]
                    pe = ep[idx, 0, si[idx], ei]
                    held = xt[idx, 0, si[idx], ei, xi] > 0                    # exit after the stamp → paid; a stop before T → no payment
                    pay = -dside[idx] * rate_bps[idx] * np.where(mark[idx] > 0, mark[idx] / pe, 1.0) * held
                    plc = np.nanmean(np.stack([mv[idx, 1, si[idx], ei, xi], mv[idx, 2, si[idx], ei, xi]]), 0)
                    order = np.lexsort((coin[idx], tmin[idx]))
                    idx, m, kind, pay, plc, held = idx[order], m[order], kind[order], pay[order], plc[order], held[order]
                    for fn, (ft, fm) in FEES.items():
                        fee = ft + np.where(kind == 1, fm, ft)
                        net = pay + m - fee
                        tr = {"day": day[idx], "mon": mon_row[idx], "T": tmin[idx], "coin": coin[idx], "net": net, "kind": kind, "sig": v[idx]}
                        mt = metrics(tr, d0, d1, months_all, rng, xn.startswith("S"))
                        key = f"{sg}|{bn}|{ENT[ei]}|{xn}|{fn}"
                        mt.update({"cell": key, "signal": sg, "bucket": bn, "entry": ENT[ei], "exit": xn, "fee": fn,
                                   "gross_bps": float((pay + m).mean()) if len(m) else float("nan"),
                                   "pay_bps": float(pay.mean()) if len(m) else float("nan"),
                                   "move_bps": float(m.mean()) if len(m) else float("nan"),
                                   "placebo_move_bps": float(np.nanmean(plc)) if len(m) else float("nan"),
                                   "kept_share": float((pay + m).sum() / pay.sum()) if len(m) and pay.sum() else float("nan"),
                                   "breakeven_rt_fee": float((pay + m).mean()) if len(m) else float("nan"),
                                   "maker_exit_share": float((kind == 1).mean()) if len(m) else float("nan"),
                                   "exit_before_stamp_n": int((~held).sum()),
                                   "exit_in_15s_n": int(((xt[idx, 0, si[idx], ei, xi] > 0) & (xt[idx, 0, si[idx], ei, xi] < 15_000)).sum())})
                        pm = mt.pop("per_month", {})
                        cells.append(mt)
                        for mo, val in pm.items():
                            sel_m = tr["mon"] == mo
                            monthrows.append({"cell": key, "month": mo, "n": int(sel_m.sum()), "pct_notional": val,
                                              "wr": float((net[sel_m] > 0).mean()) if sel_m.any() else float("nan")})
                        if fn == "vip3":
                            keep[key] = (tr, pay, m, plc)
    cols = list(cells[0].keys())
    for c in cells:
        for kk in c:
            if kk not in cols:
                cols.append(kk)
    with open(f"{outd}/cells.csv", "w", newline="") as f:
        w = csv.DictWriter(f, cols)
        w.writeheader()
        w.writerows(cells)
    with open(f"{outd}/months.csv", "w", newline="") as f:
        w = csv.DictWriter(f, ["cell", "month", "n", "pct_notional", "wr"])
        w.writeheader()
        w.writerows(monthrows)
    # ---------------- I-03 legs (receiver side by PREV, no payment)
    i03 = []
    v = pr[row] / 1e4
    for bn, lo, hi in BUCKETS:
        sel = (np.abs(v) >= lo) & (np.abs(v) < hi)
        d = np.where(v[sel] < 0, 1, -1)
        L = lg[sel]
        res = {"bucket": bn, "n": int(sel.sum())}
        for a, an in enumerate(["stamp", "plc-30", "plc+30"]):
            pre = d * (L[:, a, 1] / L[:, a, 0] - 1) * 1e4
            post = d * (L[:, a, 3] / L[:, a, 2] - 1) * 1e4
            res[f"pre_{an}"] = float(np.nanmean(pre))
            res[f"pre_{an}_hit"] = float(np.nanmean(pre > 0))
            res[f"post_{an}"] = float(np.nanmean(post))
            res[f"post_{an}_hit"] = float(np.nanmean(post > 0))
        i03.append(res)
    # ---------------- price path across the stamp (receiver by PREV), bps vs the last print ≤ A − 60 s
    path = []
    names = ["-30m", "-60s", "+16s", "+300s", "-10s", "-2s", "-1s", "0", "+1s", "+2s", "+5s", "+10s"]
    order_pts = [0, 4, 5, 6, 7, 8, 9, 10, 11, 2, 3]
    for bn, lo, hi in BUCKETS:
        sel = (np.abs(v) >= lo) & (np.abs(v) < hi)
        d = np.where(v[sel] < 0, 1, -1)
        for a, an in enumerate(["stamp", "plc-30", "plc+30"]):
            L = lg[sel, a]
            rec = {"bucket": bn, "anchor": an, "n": int(sel.sum())}
            for q in order_pts:
                rec[names[q]] = float(np.nanmean(d * (L[:, q] / L[:, 1] - 1) * 1e4))
            path.append(rec)
    # ---------------- bar era pick (2025, PREV, taker VIP0 10 bps)
    bz = np.load(barsp)["rows"]
    bi = bz[:, 0].astype(int)
    bv = pr[bi] / 1e4
    bd = np.where(bv < 0, 1, -1)
    bm = k[bi].astype(float)
    bars = []
    for bn, lo, hi in BUCKETS:
        sel = (np.abs(bv) >= lo) & (np.abs(bv) < hi)
        for en, ec in (("-60s", 1), ("-0", 2)):
            for xn, xc in (("+60", 3), ("+300", 4)):
                pe, px = bz[sel, ec], bz[sel, xc]
                g = ~np.isnan(pe) & ~np.isnan(px) & (pe > 0)
                dd = bd[sel][g]
                pay = -dd * r[bi][sel][g] / 1e4 * np.where(bm[sel][g] > 0, bm[sel][g] / pe[g], 1)
                net = pay + dd * (px[g] / pe[g] - 1) * 1e4 - 7.0
                bars.append({"bucket": bn, "entry": en, "exit": xn, "n": int(g.sum()), "mean_net_bps": float(net.mean()) if g.any() else float("nan"),
                             "wr": float((net > 0).mean()) if g.any() else float("nan"), "pay_bps": float(pay.mean()) if g.any() else float("nan")})
    cand = [b for b in bars if b["bucket"] in ("30-50", "50-100", "100-200", "ge200") and b["n"] > 0]
    pick = max(cand, key=lambda b: b["mean_net_bps"])
    pmap = {"-60s": "-60s", "-0": "-2s"}
    xmap = {"+60": "X60", "+300": "X300"}
    pick_cell = f"PREV|{pick['bucket']}|{pmap[pick['entry']]}|{xmap[pick['exit']]}|vip3"
    # ---------------- scale: stamps / coins a month by bucket (PREV), liquid share
    scale = {}
    for bn, lo, hi in BUCKETS:
        sel = (np.abs(v) >= lo) & (np.abs(v) < hi)
        per = {}
        for mo in months_all:
            mm = sel & (mon_row == mo)
            liqn = sum(1 for c, dday in zip(coin[mm], day[mm]) if liq.get(str(c), {}).get(prev_month(ym(dday)), 0) >= 20e6)
            per[mo] = {"stamps": int(mm.sum()), "coins": int(len(set(coin[mm]))), "liquid": int(liqn)}
        scale[bn] = per
    # ---------------- trade lists of the key cells
    for key in list(keep):
        if key.split("|")[0] == "PREV" and key.split("|")[1] in ("ge50", "ge30") or key == pick_cell:
            tr, pay, m, plc = keep[key]
            with open(f"{outd}/trades_{key.replace('|', '_')}.csv", "w", newline="") as f:
                w = csv.writer(f)
                w.writerow(["utc", "coin", "signal_bps", "pay_bps", "move_bps", "placebo_move_bps", "kind", "net_bps", "usd"])
                for j in range(len(tr["net"])):
                    w.writerow([dt.datetime.fromtimestamp(int(tr["T"][j]) * 60, dt.timezone.utc).strftime("%Y-%m-%d %H:%M"), tr["coin"][j],
                                round(float(tr["sig"][j]), 2), round(float(pay[j]), 2), round(float(m[j]), 2), round(float(plc[j]), 2),
                                int(tr["kind"][j]), round(float(tr["net"][j]), 2), round(float(tr["net"][j]) * POS / 1e4, 2)])
    json.dump({"path": path, "bars": bars, "pick": pick, "pick_cell": pick_cell, "i03": i03, "scale": scale, "events": int(len(row)),
               "cells": len(cells)}, open(f"{outd}/summary.json", "w"), indent=1)
    print("cells", len(cells), "events", len(row), "pick", pick_cell, flush=True)


def prev_month(m):
    y, mo = map(int, m.split("-"))
    return f"{y - 1}-12" if mo == 1 else f"{y}-{mo - 1:02d}"


if __name__ == "__main__":
    main(*sys.argv[1:6])
