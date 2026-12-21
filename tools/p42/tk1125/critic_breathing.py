#!/usr/bin/env python3
"""TK-1125 turbo-critic count (21.12.2026): how long the adverse phase lasts after a ladder fill («дышал импульс»).

A CRITIC COUNT, analysis only (В-339): it reads the stored fills of three books and the raw tick store, it is never the base of a backtest;
a stop that goes into a book is written in Rust in the engine. Runs on srv:
    python3 critic_breathing.py <out dir>
Reads: the dump fills of run K (cells 0 = run J best = H-J OFF, 2874 = run K best) and of run L (cell 373), 4 phases each; `.tk` days of the tick store.
Look-ahead: every measure of a lot uses the prints of [t_in, t_out] only (t_out = the exit the book took); the pre-fill speed uses the prints before t_in.
Writes: lots.tsv (one row per lot), positions.tsv (one row per position), grid.tsv (stop X after grace G, three definitions, frozen entries), check.txt.
"""
import collections
import csv
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ev_tape import DAY_MS, read_day_file  # noqa: E402  (the proven `.tk` reader)

ROOT = "/data/p42-tk599/tick-store"
BOOKS = (("J", "/data/tk1125/retune-k/dump/fills.tsv", "0"), ("K", "/data/tk1125/retune-k/dump/fills.tsv", "2874"), ("L", "/data/tk1125/retune-l/dump/fills.tsv", "373"))
GS = (0.0, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0, 600.0)   # grace, s
XS = (0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 5.0, 7.5, 10.0, 15.0, 20.0, 30.0)   # stop distance, % of the reference price
QS = (5.0, 30.0, 60.0)                                           # «no new extreme for q s» = the adverse run is over
COST_STOP = 1.4 + 3.5                                            # bps: maker entry + taker exit (src/wickwalk/kernel.rs MK, TK); the stop fills at the triggering print, no extra slip
USD_PER_BPS = 500.0 / 1e4


def load_fills(chk):
    lots = []
    for book, path, cell in BOOKS:
        with open(path, newline="") as f:
            for r in csv.DictReader(f, delimiter="\t"):
                if r["cell"] != cell:
                    continue
                if r["how"] == "21" and r["t_in_ms"] == r["t_out_ms"]:
                    chk["netting_fills_left_out"] += 1               # the opposite fill that nets a lot: no entry of the position (hold 0, net 0, the other side)
                    continue
                lots.append(dict(book=book, phase=r["phase"], job=r["job"], coin=r["coin"], pos=r["pos"], lot=r["lot"], sd=int(r["sd"]), rung=int(r["rung"]), t_in=int(r["t_in_ms"]), p_in=float(r["p_in"]),
                                 t_out=int(r["t_out_ms"]), p_out=float(r["p_out"]), how=r["how"], net_bps=float(r["net_bps"]), net_usd=float(r["net_usd"]), mae=float(r["mae_bps"])))
    return lots


def load_coin(sym, days, miss):
    ts, ps = [], []
    for d in sorted(days):
        date = str(np.datetime64(int(d), "D"))
        r = read_day_file(f"{ROOT}/{sym}/{sym}-{date}.tk", int(d))
        if r is None:
            miss.append((sym, date))
            continue
        ts.append(np.asarray(r[0], dtype=np.int64))
        ps.append(np.asarray(r[1], dtype=np.float64) / 1e8)
    if not ts:
        return np.zeros(0, np.int64), np.zeros(0)
    return np.concatenate(ts), np.concatenate(ps)


def price_before(T, P, t):
    i = np.searchsorted(T, t, "right") - 1
    return P[i] if i >= 0 else np.nan


def first_cross(cm, level):
    j = int(np.searchsorted(cm, level, "left"))
    return j if j < len(cm) else -1


def main(out):
    os.makedirs(out, exist_ok=True)
    miss, chk = [], collections.Counter()
    lots = load_fills(chk)
    by_coin = collections.defaultdict(list)
    for x in lots:
        by_coin[x["coin"]].append(x)
    grid = collections.defaultdict(lambda: np.zeros(9))   # n_stop, n_offwin, n_false, usd_false, n_true, usd_true, n_removed, worst final lot bps, usd of the final lots below -1000 bps
    base = collections.Counter()
    fl = open(f"{out}/lots.tsv", "w")
    hx = "\t".join(f"th{x}" for x in XS)
    fl.write("book\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tsweep_n\tlast_sweep\thow\tnet_bps\tnet_usd\thold_s\tdepth_pct\tdt_ext_s\tmae_engine_pct\tmv1\tmv5\tmv60\t"
             "tq5\tdq5\ttq30\tdq30\ttq60\tdq60\tt_back\td_back\t" + hx + "\n")
    fp = open(f"{out}/positions.tsv", "w")
    fp.write("book\tphase\tjob\tcoin\tpos\tsd\tn_lots\tn_sweeps\tn_sweeps_1s\tt_first\tspan_fill_s\tlife_s\tnet_usd\tdepth_avg_pct\tover_last_pct\tover_deep_pct\tdt_ext_from_last_s\tdt_ext_from_first_s\n")
    for sym in sorted(by_coin):
        L = by_coin[sym]
        days = set()
        for x in L:
            days.update(range((x["t_in"] - 60_000) // DAY_MS, x["t_out"] // DAY_MS + 1))
        T, P = load_coin(sym, days, miss)
        groups = collections.defaultdict(list)
        for x in L:
            groups[(x["book"], x["phase"], x["job"], x["pos"])].append(x)
        for (book, phase, job, pos), G in sorted(groups.items()):
            G.sort(key=lambda x: (x["t_in"], x["rung"]))
            sd = G[0]["sd"]
            taus = sorted({x["t_in"] for x in G})
            t_end = max(x["t_out"] for x in G)
            sweep_n = collections.Counter(x["t_in"] for x in G)
            n_sw1 = 1 + sum(1 for a, b in zip(taus, taus[1:]) if b - a > 1000)
            a0, a1 = int(np.searchsorted(T, taus[0], "left")), int(np.searchsorted(T, t_end, "right"))
            tp, pp = T[a0:a1], P[a0:a1]
            chk["positions"] += 1
            if len(tp) == 0:
                chk["positions_no_tape"] += 1
                continue
            # ---- the position: the adverse extreme price over its life, against the last fill and the deepest fill
            ext_i = int(np.argmax(-sd * pp))                       # long: lowest print, short: highest print (first of equals)
            ext_p, ext_t = pp[ext_i], tp[ext_i]
            last = [x for x in G if x["t_in"] == taus[-1]]
            ref_last = min(x["p_in"] for x in last) if sd > 0 else max(x["p_in"] for x in last)
            ref_deep = min(x["p_in"] for x in G) if sd > 0 else max(x["p_in"] for x in G)
            avg = sum(x["p_in"] for x in G) / len(G)
            fp.write(f"{book}\t{phase}\t{job}\t{sym}\t{pos}\t{sd}\t{len(G)}\t{len(taus)}\t{n_sw1}\t{taus[0]}\t{(taus[-1] - taus[0]) / 1e3:.3f}\t{(t_end - taus[0]) / 1e3:.3f}\t{sum(x['net_usd'] for x in G):.4f}\t"
                     f"{max(0.0, sd * (avg - ext_p) / avg * 100):.5f}\t{max(0.0, sd * (ref_last - ext_p) / ref_last * 100):.5f}\t{max(0.0, sd * (ref_deep - ext_p) / ref_deep * 100):.5f}\t"
                     f"{(ext_t - taus[-1]) / 1e3:.3f}\t{(ext_t - taus[0]) / 1e3:.3f}\n")
            # ---- position stop «from the last filled rung»: after each fill event the stop sits X % beyond that event's deepest fill, armed G s after it, until the next fill event
            for g in GS:
                for xs in XS:
                    hit = None
                    for k, tau in enumerate(taus):
                        ev = [x for x in G if x["t_in"] == tau]
                        ref = min(x["p_in"] for x in ev) if sd > 0 else max(x["p_in"] for x in ev)
                        seg_end = taus[k + 1] if k + 1 < len(taus) else t_end + 1
                        s0 = int(np.searchsorted(tp, tau + int(g * 1000), "left"))
                        s1 = int(np.searchsorted(tp, seg_end, "left"))
                        if s1 <= s0:
                            continue
                        adv = sd * (ref - pp[s0:s1]) / ref * 100
                        w = np.flatnonzero(adv >= xs)
                        if len(w):
                            hit = (tp[s0 + w[0]], pp[s0 + w[0]])
                            break
                    if hit is None:
                        continue
                    ts_, ps_ = hit
                    for x in G:
                        wl = "win" if x["net_usd"] > 0 else "loss"
                        key = (book, phase, "pos_last_rung", g, xs, wl)
                        if x["t_out"] <= ts_:
                            continue                                # already out: untouched
                        a = grid[key]
                        if x["t_in"] > ts_:                          # a later rung of a position already stopped: not entered (frozen entries: nothing replaces it)
                            d = -x["net_bps"]
                            a[6] += 1
                        else:
                            d = (sd * (ps_ - x["p_in"]) / x["p_in"] * 1e4 - COST_STOP) - x["net_bps"]
                            a[0] += 1
                            a[1] += x["net_usd"] > 0
                        if d < 0:
                            a[2] += 1
                            a[3] += d * USD_PER_BPS
                        else:
                            a[4] += 1
                            a[5] += d * USD_PER_BPS
            # ---- each lot
            for x in G:
                chk["lots"] += 1
                wl = "win" if x["net_usd"] > 0 else "loss"
                base[(x["book"], x["phase"], wl)] += 1
                i0, i1 = int(np.searchsorted(T, x["t_in"], "left")), int(np.searchsorted(T, x["t_out"], "right"))
                if i1 <= i0:
                    chk["lots_no_tape"] += 1
                    continue
                t, p = T[i0:i1], P[i0:i1]
                chk["lots_print_at_t_in"] += int(t[0] == x["t_in"])
                adv = sd * (x["p_in"] - p) / x["p_in"] * 100
                cm = np.maximum.accumulate(np.maximum(adv, 0.0))
                depth = float(cm[-1])
                k = int(np.argmax(adv)) if depth > 0 else 0
                dt_ext = (t[k] - x["t_in"]) / 1e3 if depth > 0 else 0.0
                chk["mae_equal_1bp"] += int(abs(-x["mae"] / 100 - depth) < 0.01)
                mv = [sd * (price_before(T, P, x["t_in"] - m) - x["p_in"]) / x["p_in"] * 100 for m in (1000, 5000, 60000)]
                # the adverse run ends at the first new extreme that is not exceeded for q s (the fill itself is extreme 0)
                ne = np.flatnonzero(np.diff(np.concatenate(([0.0], cm))) > 0)
                te = np.concatenate(([x["t_in"]], t[ne]))
                de = np.concatenate(([0.0], cm[ne]))
                tq = []
                for q in QS:
                    gaps = np.flatnonzero(np.diff(te) > q * 1000)
                    j = int(gaps[0]) if len(gaps) else len(te) - 1
                    tq += [(te[j] - x["t_in"]) / 1e3, de[j]]
                # the first underwater excursion: from the first adverse print to the first print back at or through the fill price
                und = np.flatnonzero(adv > 0)
                if len(und) == 0:
                    t_back, d_back = -1.0, 0.0
                else:
                    u0 = int(und[0])
                    bk = np.flatnonzero(adv[u0:] <= 0)
                    u1 = u0 + int(bk[0]) if len(bk) else len(adv)
                    t_back = (t[min(u1, len(t) - 1)] - x["t_in"]) / 1e3 if len(bk) else -2.0   # -2 = never back before the exit
                    d_back = float(adv[u0:u1].max())
                th = []
                for xs in XS:
                    j = first_cross(cm, xs)
                    th.append(f"{(t[j] - x['t_in']) / 1e3:.3f}" if j >= 0 else "")
                fl.write(f"{book}\t{phase}\t{job}\t{sym}\t{pos}\t{x['lot']}\t{sd}\t{x['rung']}\t{sweep_n[x['t_in']]}\t{int(x['t_in'] == taus[-1])}\t{x['how']}\t{x['net_bps']:.3f}\t{x['net_usd']:.4f}\t"
                         f"{(x['t_out'] - x['t_in']) / 1e3:.3f}\t{depth:.5f}\t{dt_ext:.3f}\t{-x['mae'] / 100:.5f}\t{mv[0]:.4f}\t{mv[1]:.4f}\t{mv[2]:.4f}\t"
                         + "\t".join(f"{v:.4f}" for v in tq) + f"\t{t_back:.3f}\t{d_back:.5f}\t" + "\t".join(th) + "\n")
                # ---- lot stops, frozen entries: (a) X % from the lot's own fill, armed after G; (b) X % beyond the adverse extreme seen during the grace window
                for g in GS:
                    ig = int(np.searchsorted(t, x["t_in"] + int(g * 1000), "left"))
                    cg = np.maximum.accumulate(adv[ig:]) if ig < len(t) else None
                    mg = float(cm[min(ig, len(cm)) - 1]) if ig > 0 else 0.0
                    for var, off in (("lot_own_fill", 0.0), ("lot_wick_extreme", mg)):
                        for xs in XS:
                            j = first_cross(cg, off + xs) if cg is not None else -1
                            a = grid[(book, phase, var, g, xs, wl)]
                            fin = x["net_bps"]
                            if j >= 0:
                                fin = -adv[ig + j] * 100 - COST_STOP
                                d = fin - x["net_bps"]
                                a[0] += 1
                                a[1] += x["net_usd"] > 0
                                if d < 0:
                                    a[2] += 1
                                    a[3] += d * USD_PER_BPS
                                else:
                                    a[4] += 1
                                    a[5] += d * USD_PER_BPS
                            a[7] = min(a[7], fin)
                            if fin < -1000:
                                a[8] += fin * USD_PER_BPS
        print(sym, len(L), flush=True)
    fl.close()
    fp.close()
    with open(f"{out}/grid.tsv", "w") as f:
        f.write("book\tphase\tvariant\tG_s\tX_pct\toff\tn_lots_base\tn_stopped\tn_stopped_off_profitable\tn_false\tusd_false\tn_true\tusd_true\tn_not_entered\tworst_lot_bps\ttail_usd_below_1000bps\n")
        for (book, phase, var, g, xs, wl), a in sorted(grid.items()):
            f.write(f"{book}\t{phase}\t{var}\t{g}\t{xs}\t{wl}\t{base[(book, phase, wl)]}\t{int(a[0])}\t{int(a[1])}\t{int(a[2])}\t{a[3]:.2f}\t{int(a[4])}\t{a[5]:.2f}\t{int(a[6])}\t{a[7]:.1f}\t{a[8]:.2f}\n")
    with open(f"{out}/check.txt", "w") as f:
        for k2, v in sorted(chk.items()):
            f.write(f"{k2}\t{v}\n")
        f.write(f"missing_days\t{len(miss)}\n")
        for m in miss[:50]:
            f.write(f"missing\t{m[0]}\t{m[1]}\n")


if __name__ == "__main__":
    main(sys.argv[1])
