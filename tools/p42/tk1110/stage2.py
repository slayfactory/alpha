#!/usr/bin/env python3
"""TK-1110 stage 2 (protocol §10), step 3: the picks of the selection stage read from the ENGINE's own trade lists (`breakout tick --variants`, stage2.sh).

usage: stage2.py <s2 dir> <xselect out dir> <out dir> [--lib <dir with ev_tape.py affected.py>] [--draws 2000]
  <s2 dir>   : holds picks.json (pickcells.py) and engine/<window>/<cell>/short-trades.csv (stage2.sh)
  <xselect>  : summary.csv of `alpha breakout xselect` (the grid's pick-minus-base list per panel and procedure)
Rows: the engine's `short-trades.csv`, window own days by the ENTRY day (ev_tape.WINDOWS), money = engine net x 5 on 2 500 $ -> % of the 500 $ deposit = pnl / 25 (one place, no leverage,
Bybit VIP 3 maker 1.4 / taker 3.5 bps less 10 % rebate, delay 4 ms, engine fills), first-come flag `fc` as ev_tape.load_cell; a trade belongs to the month of its SIGNAL day (the grid's bucket);
the 17th bucket (signal day after 13.11.2026) is not a test month and is left out. A fold = the pick of that fold against the base cell of its line in the test month.
Per panel and procedure: the engine's Δ_oos (pp a month, 11 test months) beside the grid's, the largest fold difference; Δ_oos without its 10 best changed trades (changed = a trade of the pick sequence
absent from the base's list or with another result, plus a base trade the pick does not take; gain = pick money minus base money of the same key; the 10 largest gains removed); the 90 % interval of the
daily Δ (exit day, 7-day blocks, draws, seed 1110); the metric set of §7 on the test months (pick sequence and base): n, stops / small minuses / wins n · Σ, NET, WR, avg win, avg loss, R:R, перехай
(max days to a new P&L high, day axis = exit day), DD % and $, Sharpe (secondary), max stops / minuses in a row, worst month.
Output: <out>/stage2.csv (one row per panel x procedure), <out>/stage2.md (headline procedures), <out>/stage2_cells.csv (engine Σ16 and trades per engine cell). Read-only."""
import argparse
import csv
import datetime as dt
import json
import os
import sys
from collections import defaultdict

import numpy as np

ap = argparse.ArgumentParser()
ap.add_argument("s2")
ap.add_argument("xsel")
ap.add_argument("out")
ap.add_argument("--lib", default="/data/tk1107c/code/lib")
ap.add_argument("--draws", type=int, default=2000)
ap.add_argument("--long", default="", help="engine dir of the long-horizon run (stage2.sh with HORIZON_H=240) of the picks with unresolved lots")
A = ap.parse_args()
sys.path.insert(0, A.lib)
import ev_tape as T  # noqa: E402
import affected as AF  # noqa: E402

LAST_DAY = "2026-11-13"
FWD_FORCED_AFTER = T.FWD_FORCED_AFTER
HEAD = ("total-expanding", "monthsup-expanding")


def load(cell, root=None):
    root = root or A.s2
    out = []
    for w, (t0, lo, hi) in T.WINDOWS.items():
        p = f"{root}/engine/{w}/{cell}/short-trades.csv"
        if not os.path.exists(p):
            continue
        b = T.ms_of(t0)
        for r in csv.DictReader(open(p, encoding="utf-8")):
            ent = b + int(r["entry_ms"])
            d = T.day_str(ent)
            if not (lo <= d <= hi):
                continue
            if w == "fwd" and d > FWD_FORCED_AFTER and r["kind"] == "forced":
                continue
            sig = b + int(r["sig_ms"])
            sday = T.day_str(sig)
            pnl = float(r["net"]) * 5 / 25.0
            out.append(dict(w=w, sym=r["sym"], level=r["level"], sig=sig, ent=ent, ext=b + int(r["exit_ms"]), kind=r["kind"], pnl=pnl,
                            mo=("17th" if sday > LAST_DAY else sday[:7]), key=(w, r["sym"], r["level"], sig)))
    out.sort(key=lambda r: (r["ent"], r["sym"]))
    busy = -1
    keep = []
    for r in out:
        if r["ent"] >= busy:
            busy = r["ext"]
            keep.append(r)
    return keep


def cls(r):
    return "stop" if r["kind"] == "stop" else "win" if r["pnl"] > 0 else "small"


def longest(flags):
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def daily(rows, d0, n):
    a = np.zeros(n)
    for x in rows:
        i = (dt.datetime.fromtimestamp(x["ext"] / 1000, dt.timezone.utc).date() - d0).days
        a[min(max(i, 0), n - 1)] += x["pnl"]
    return a


def metrics(rows, d0, n, months):
    m = dict(n=len(rows))
    for c in ("stop", "small", "win"):
        s = [x for x in rows if cls(x) == c]
        m[c] = (len(s), sum(x["pnl"] for x in s))
    m["net"] = sum(x["pnl"] for x in rows)
    wins = [x["pnl"] for x in rows if x["pnl"] > 0]
    loss = [x["pnl"] for x in rows if x["pnl"] <= 0]
    m["wr"] = 100.0 * len(wins) / len(rows) if rows else 0.0
    m["avg_win"] = (len(wins), float(np.mean(wins)) if wins else 0.0)
    m["avg_loss"] = (len(loss), float(np.mean(loss)) if loss else 0.0)
    m["rr"] = float(np.mean(wins) / abs(np.mean(loss))) if wins and loss else None
    o = sorted(rows, key=lambda x: x["ext"])
    m["stops_row"] = longest(cls(x) == "stop" for x in o)
    m["minus_row"] = longest(x["pnl"] <= 0 for x in o)
    dly = daily(rows, d0, n)
    eq = np.cumsum(dly)
    hi, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            gap, hi, last = max(gap, i - last), v, i
    m["rehigh"] = max(gap, n - 1 - last)
    m["dd"] = float(max(0.0, (np.maximum.accumulate(np.maximum(eq, 0.0)) - eq).max())) if n else 0.0
    sd = dly.std(ddof=1) if n > 1 else 0.0
    m["sharpe"] = float(dly.mean() / sd * np.sqrt(365)) if sd > 0 else None
    mo = defaultdict(float)
    for x in rows:
        mo[x["mo"]] += x["pnl"]
    m["worst_month"] = min((mo.get(k, 0.0) for k in months), default=0.0)
    m["months_ge0"] = sum(1 for k in months if mo.get(k, 0.0) >= 0.0)
    return m


def seq(ps, rows):
    """the pick sequence of the folds `ps` against the base of its line: (pick rows, base rows, Δ per fold, gains of the changed trades)."""
    bm = defaultdict(list)
    for x in rows[ps[0]["base"]]:
        bm[x["mo"]].append(x)
    pick_rows, base_rows, fold_d, gains = [], [], [], []
    for p in ps:
        pm = [x for x in rows[p["cell"]] if x["mo"] == p["month"]]
        b = bm[p["month"]]
        pick_rows += pm
        base_rows += b
        fold_d.append(sum(x["pnl"] for x in pm) - sum(x["pnl"] for x in b))
        bk = {x["key"]: x for x in b}
        pk = {x["key"]: x for x in pm}
        for k, x in pk.items():
            y = bk.get(k)
            if y is None or abs(y["pnl"] - x["pnl"]) > 1e-9 or y["ext"] != x["ext"]:
                gains.append(x["pnl"] - (y["pnl"] if y else 0.0))
        for k, y in bk.items():
            if k not in pk:
                gains.append(-y["pnl"])
    return pick_rows, base_rows, fold_d, gains


def month_end(mo):
    y, mm = int(mo[:4]), int(mo[5:])
    nxt = dt.date(y + (mm == 12), mm % 12 + 1, 1)
    return min(nxt - dt.timedelta(days=1), dt.date.fromisoformat(LAST_DAY))


def main():
    os.makedirs(A.out, exist_ok=True)
    picks = json.load(open(f"{A.s2}/picks.json", encoding="utf-8"))
    grid = {}
    for r in csv.DictReader(open(f"{A.xsel}/summary.csv", encoding="utf-8")):
        dl = r["delta_list_then_picks"].split(" | ")[0].split(";")
        grid[(r["panel"], r["procedure"])] = (float(r["delta_oos_pp_month"]), [float(x) for x in dl], r)
    cells = sorted({p["cell"] for p in picks if p["cell"]} | {"base_k0n", "base_k5n"})
    rows = {c: load(c) for c in cells}
    long_rows = {}
    if A.long:
        for c in sorted(os.listdir(f"{A.long}/engine/y08")):
            long_rows[c] = load(c, A.long)
    with open(f"{A.out}/stage2_cells.csv", "w", encoding="utf-8", newline="") as o:
        w = csv.writer(o, lineterminator="\n")
        w.writerow(["cell", "trades_fc", "sum_16_buckets_pct", "sum_17th_pct"])
        for c in cells:
            w.writerow([c, len(rows[c]), "%.4f" % sum(x["pnl"] for x in rows[c] if x["mo"] != "17th"), "%.4f" % sum(x["pnl"] for x in rows[c] if x["mo"] == "17th")])
    by = defaultdict(list)
    for p in picks:
        by[(p["panel"], p["proc"])].append(p)
    res = []
    for (panel, proc), ps in sorted(by.items()):
        ps.sort(key=lambda p: p["fold"])
        months = sorted(p["month"] for p in ps)
        g = grid[(panel, proc)]
        rec = dict(panel=panel, procedure=proc, folds=len(ps), grid_delta_oos=g[0])
        if any(p["rule"] for p in ps):
            rec.update(engine="rule picks: no engine cell (needs the external-exit file P42_XE); grid number only")
            res.append(rec)
            continue
        base = ps[0]["base"]
        pick_rows, base_rows, fold_d, gains = seq(ps, rows)
        nf = len(ps)
        top = sorted(gains, reverse=True)[:10]
        d0 = dt.date.fromisoformat(months[0] + "-01")
        d1 = month_end(months[-1])
        n = (d1 - d0).days + 1
        dd = daily(pick_rows, d0, n) - daily(base_rows, d0, n)
        lo, hi = AF.boot_ci(dd, np.random.default_rng(1110), 7, A.draws, (5, 95))
        gl = g[1]
        # the grid's list is in the order of its folds (fold 1..11 as the picks)
        diff = max(abs(a - b) for a, b in zip(fold_d, gl)) if len(gl) == len(fold_d) else None
        mp = metrics(pick_rows, d0, n, months)
        mb = metrics(base_rows, d0, n, months)
        rec.update(engine_delta_oos=sum(fold_d) / nf, max_fold_diff_vs_grid=diff, engine_delta_list=";".join("%.4f" % v for v in fold_d),
                   without_10_best_changed=(sum(fold_d) - sum(top)) / nf, changed_trades=len(gains), top10_gain_sum=sum(top), boot90_lo=lo / nf, boot90_hi=hi / nf,
                   engine_pick_sum=mp["net"], engine_base_sum=mb["net"], pick=mp, base=mb)
        if long_rows and any(p["cell"] in long_rows for p in ps):
            r2 = dict(rows)
            r2.update(long_rows)
            _, _, fd2, g2 = seq(ps, r2)
            t2 = sorted(g2, reverse=True)[:10]
            rec.update(delta_240h=sum(fd2) / nf, without_10_240h=(sum(fd2) - sum(t2)) / nf, max_fold_diff_240h_vs_72h=max(abs(a - b) for a, b in zip(fd2, fold_d)),
                       delta_list_240h=";".join("%.4f" % v for v in fd2))
        res.append(rec)
    flat = ["panel", "procedure", "folds", "grid_delta_oos", "engine_delta_oos", "max_fold_diff_vs_grid", "without_10_best_changed", "changed_trades", "top10_gain_sum", "boot90_lo", "boot90_hi",
            "engine_pick_sum", "engine_base_sum", "pick_n", "pick_stops", "pick_small", "pick_wins", "pick_wr", "pick_rr", "pick_rehigh", "pick_dd", "pick_sharpe", "pick_stops_row", "pick_minus_row",
            "pick_worst_month", "base_n", "base_stops", "base_small", "base_wins", "base_wr", "base_rr", "base_rehigh", "base_dd", "base_sharpe", "base_stops_row", "base_minus_row", "base_worst_month",
            "engine_delta_list", "delta_240h", "without_10_240h", "max_fold_diff_240h_vs_72h", "delta_list_240h", "note"]
    def fmt(x):
        return "" if x is None else ("%.4f" % x if isinstance(x, float) else str(x))
    with open(f"{A.out}/stage2.csv", "w", encoding="utf-8", newline="") as o:
        w = csv.writer(o, lineterminator="\n")
        w.writerow(flat)
        for r in res:
            if "engine" in r:
                w.writerow([r["panel"], r["procedure"], r["folds"], fmt(r["grid_delta_oos"])] + [""] * (len(flat) - 5) + [r["engine"]])
                continue
            p, b = r["pick"], r["base"]
            w.writerow([r["panel"], r["procedure"], r["folds"], fmt(r["grid_delta_oos"]), fmt(r["engine_delta_oos"]), fmt(r["max_fold_diff_vs_grid"]), fmt(r["without_10_best_changed"]),
                        r["changed_trades"], fmt(r["top10_gain_sum"]), fmt(r["boot90_lo"]), fmt(r["boot90_hi"]), fmt(r["engine_pick_sum"]), fmt(r["engine_base_sum"]),
                        p["n"], "%d·%.2f" % p["stop"], "%d·%.2f" % p["small"], "%d·%.2f" % p["win"], fmt(p["wr"]), fmt(p["rr"]), p["rehigh"], fmt(p["dd"]), fmt(p["sharpe"]), p["stops_row"], p["minus_row"],
                        fmt(p["worst_month"]), b["n"], "%d·%.2f" % b["stop"], "%d·%.2f" % b["small"], "%d·%.2f" % b["win"], fmt(b["wr"]), fmt(b["rr"]), b["rehigh"], fmt(b["dd"]), fmt(b["sharpe"]),
                        b["stops_row"], b["minus_row"], fmt(b["worst_month"]), r["engine_delta_list"], fmt(r.get("delta_240h")), fmt(r.get("without_10_240h")),
                        fmt(r.get("max_fold_diff_240h_vs_72h")), r.get("delta_list_240h", ""), ""])
    with open(f"{A.out}/stage2.md", "w", encoding="utf-8", newline="\n") as o:
        o.write("# Stage 2: the picks on the engine's trade lists (headline procedures = the two expanding rules)\n\n")
        o.write("Money in % of the 500 $ deposit (one place, no leverage), 11 test months, pp a month = Σ ÷ 11; Δ = pick sequence minus the base cell of its line on the same months; `E` = engine fills.\n\n")
        o.write("| panel | procedure | grid Δ_oos | engine Δ_oos | max fold diff | Δ_oos without 10 best changed | 90 % interval of Δ_oos | changed trades | engine Δ_oos at 240 h (picks with unresolved lots) | pick: n · stops · small · wins | pick перехай d · DD % · WR % · R:R | base перехай d · DD % · WR % · R:R |\n")
        o.write("|---|---|---|---|---|---|---|---|---|---|---|---|\n")
        for r in res:
            if r["procedure"] not in HEAD:
                continue
            if "engine" in r:
                o.write(f"| {r['panel']} | {r['procedure']} | {r['grid_delta_oos']:+.2f} | не посчитано | | | | | | {r['engine']} | | |\n")
                continue
            p, b = r["pick"], r["base"]
            o.write("| %s | %s | %+.2f | %+.2f | %.3f | %+.2f | %+.2f .. %+.2f | %d | %s | %d · %d·%.1f · %d·%.1f · %d·%.1f | %d · %.1f · %.1f · %s | %d · %.1f · %.1f · %s |\n" % (
                r["panel"], r["procedure"], r["grid_delta_oos"], r["engine_delta_oos"], r["max_fold_diff_vs_grid"] if r["max_fold_diff_vs_grid"] is not None else float("nan"),
                r["without_10_best_changed"], r["boot90_lo"], r["boot90_hi"], r["changed_trades"], ("%+.2f (without 10 best %+.2f)" % (r["delta_240h"], r["without_10_240h"])) if "delta_240h" in r else "same cells (no unresolved lot)", p["n"], p["stop"][0], p["stop"][1], p["small"][0], p["small"][1], p["win"][0], p["win"][1],
                p["rehigh"], p["dd"], p["wr"], "%.2f" % p["rr"] if p["rr"] is not None else "-", b["rehigh"], b["dd"], b["wr"], "%.2f" % b["rr"] if b["rr"] is not None else "-"))
    print(f"stage2: {len(res)} rows, {len(cells)} engine cells; out {A.out}")


main()
