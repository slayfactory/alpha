#!/usr/bin/env python3
"""TK-1107 wave 1C reader: the five engine batches -> md tables by year and month, every figure with its count.

  python3 read1107.py <run root> <out dir> [--lib <dir with ev_tape.py report.py affected.py>] [--manifest <manifest.tsv>]
  srv: /data/tk592/venv/bin/python -I read1107.py /data/tk1107c/run <out> --lib /data/tk1107c/code/lib --manifest /data/tk1107c/cells/manifest.tsv

Rows: `short-trades.csv` (+ `short-lots.csv`) of every cell and window; owned entry days of ev_tape.WINDOWS (14 windows = 16 monthly buckets 01.08.2025-13.11.2026); money = engine net x 5 on 2 500 $ -> % of the deposit = pnl / 25
(position = deposit, no leverage, 500 $ headline, VIP 3 fee, delay 4 ms, engine fills); first-come flag `fc` as ev_tape.load_cell (TK-983). Pooled pp a month = sum of the 16 buckets / 16; by year 2025 / 5, 2026 / 11.
The 17th bucket = the 27 days 14.11-10.12.2026 = windows n1 (owned 14-24.11) + fwd (owned 25.11-10.12; its tree stops at 10.12: reserved from 11.12, PS-1384, the engine never saw later days); «seen, used up»: no rule is chosen on it.
Classes: stop = kind `stop`; win = pnl > 0; small minus = the rest. Intervals: 90 % 7-day-block bootstrap of the daily (exit day) difference cell - reference, 4 000 draws, seed 1107.
"""
import argparse
import csv
import datetime as dt
import os
import sys
from collections import OrderedDict

import numpy as np

ap = argparse.ArgumentParser()
ap.add_argument("run")
ap.add_argument("out")
ap.add_argument("--lib", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "lib"))
ap.add_argument("--manifest", default=None)
ap.add_argument("--only", default=None)
A_ = ap.parse_args()
sys.path.insert(0, A_.lib)
import affected as AF  # noqa: E402
import ev_tape as T  # noqa: E402
import report as R  # noqa: E402

LAST_DAY, U_LO, U_HI = "2026-11-13", "2026-11-14", "2026-12-10"
MAIN_W = ("y08", "y09", "y10", "y11", "y12", "m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc")
U_W = ("n1", "fwd")                                                           # the 17th bucket: n1 owned 14.11-24.11, fwd owned 25.11-10.12
MONTHS = ["2025-08", "2025-09", "2025-10", "2025-11", "2025-12"] + [f"2026-{m:02d}" for m in range(1, 12)]
YR = {"2025": 5.0, "2026": 11.0}
STORED = {"x_e25_cn": (615, 50.47), "k5n_e25": (528, 61.60)}                   # plan §1.1: trades, Σ % over 16 buckets (reader check)
UNSEEN = {"K0N": (24, -5.36), "K5N": (17, -1.03)}                              # plan §1.1 (n1 + fwd stored rows; K5N to 08.12)
DAY0 = dt.date(2025, 8, 1)
NDAY = (dt.date(2026, 11, 13) - DAY0).days + 1

# bounds the plan prints, pp a month, label «модель» unless stated; beside the engine's always-fires number (plan §3.3 / part rows)
BOUND = {
    "SM-01": "+5.04 at zero shift cost (D = 10 bps; mod, unreachable)",
    "SM-11": "+1.19 maker all-fill (mod, D6); +0.149 per bp on the 239",
    "R5": "skipping the 62 entries in second 0-1: -0.36 (m); never-errs +0.37",
    "SM-09": "+0.33 ... +1.24 if 2.2 ... 8.3 bps after the trigger are recovered (mod, sign mixed)",
    "SM-08 / W-19": "+0.31 never-errs on the 239 (all 441 exits +0.58); W-19 +0.27 on the 202 rt wins (mod); measured A8m - A8 -0.09",
    "W-09 / SM-17": "+0.14 as is, +0.55 cooldown off (never-errs, TK-992)",
    "W-01 / SM-16": "stored (2;5) +0.77 K0N / +0.68 K5N (m); whole x2 ladder +0.63",
    "W-12": "+0.72 gross hindsight pool (115 small minuses with MFE >= 0.3 %)",
    "W-22": "engine neighbours S 4 / 6 / 8 x M 2: +1.45 / +2.08 / +1.88 (m)",
    "SM-16": "115 of 239 small minuses touch 30 bps (m); money not counted (a whole-position replay +0.86 ... +3.3 is discarded as overstated)",
    "SM-02": "old base: lot 2 = 76-83 % of the small-loss money (m, $)",
    "ST-A3": "stuck exit at 2.5 %: -0.20 (m); never-errs 2.41 (mod)",
    "ST-A2": "10 % stop + stuck exit: +0.34 / -0.08 (m, K0N / K5N), tail removed 3.14 / 2.19 (mod)",
}


def cls(r):
    return "stop" if r["kind"] == "stop" else "win" if r["pnl"] > 0 else "small"


def load(roots, batch, cell):
    """-> (rows16, rows17) first-come rows; rows17 = unseen days from the fwd run."""
    out, lots = [], {}
    for w in MAIN_W + U_W:
        p = f"{roots['main']}/{batch}/run/{w}/{cell}"
        if not os.path.exists(f"{p}/short-trades.csv"):
            continue
        t0, lo, hi = T.WINDOWS[w]
        b = T.ms_of(t0)
        if w == "fwd":
            lo, hi = "2026-11-25", U_HI
        lp = f"{p}/short-lots.csv"
        lt = {}
        if os.path.exists(lp):
            for r in csv.DictReader(open(lp, encoding="utf-8")):
                lt[(r["sym"], r["level"], r["sig_ms"])] = (int(r["lot2"]), r["kind1"], r["kind2"], float(r["net1"]) * 5, float(r["net2"]) * 5)
        for r in csv.DictReader(open(f"{p}/short-trades.csv", encoding="utf-8")):
            ent = b + int(r["entry_ms"])
            d = T.day_str(ent)
            if not (lo <= d <= hi):
                continue
            if w == "fwd" and d > T.FWD_FORCED_AFTER and r["kind"] == "forced":   # the end-of-data close of the bot tree (as ev_tape.load_cell)
                continue
            pnl = float(r["net"]) * 5
            k = (r["sym"], r["level"], r["sig_ms"])
            l2, k1, k2, n1, n2 = lt.get(k, (0, "", "", pnl, 0.0))
            out.append(dict(w=w, sym=r["sym"], level=int(r["level"]), sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), day=d, mo=d[:7], kind=r["kind"], pnl=pnl,
                            takes=int(r["takes"]), l2=l2, k1=k1, k2=k2, n1=n1, n2=n2))
    out.sort(key=lambda r: (r["ent"], r["sym"]))
    busy = -1
    for r in out:
        r["fc"] = int(r["ent"] >= busy)
        if r["fc"]:
            busy = r["ext"]
    fc = [r for r in out if r["fc"]]
    return [r for r in fc if r["day"] <= LAST_DAY], [r for r in fc if r["day"] > LAST_DAY]


def key(r):
    return (r["w"], r["sym"], r["level"], r["sig"])


def daily(rows):
    a = np.zeros(NDAY)
    for x in rows:
        i = (dt.date.fromisoformat(R.day_of(x["ext"])) - DAY0).days
        if 0 <= i < NDAY:
            a[i] += x["pnl"] / 25.0
    return a


def maxdd(rows):
    c = np.cumsum(daily(rows))
    return float(max(0.0, (np.maximum.accumulate(np.maximum(c, 0.0)) - c).max()))


def monthly(rows):
    m = OrderedDict((k, [0, 0.0]) for k in MONTHS)
    for x in rows:
        m[x["mo"]][0] += 1
        m[x["mo"]][1] += x["pnl"] / 25.0
    return m


def vessels(rows, yr=None):
    sel = [x for x in rows if yr is None or x["mo"][:4] == yr]
    out = {}
    for c in ("stop", "small", "win"):
        s = [x for x in sel if cls(x) == c]
        out[c] = (len(s), sum(x["pnl"] for x in s) / 25.0)
    out["n"] = len(sel)
    out["net"] = sum(x["pnl"] for x in sel) / 25.0
    return out


def avg(v):
    return v[1] / v[0] if v[0] else 0.0


def vs(v):
    """one vessel: n trades, Σ % of the deposit, the size of one trade beside its count."""
    return f"{v[0]} trades · Σ {f(v[1], 1)} · {f(avg(v))} % a trade" if v[0] else "0 trades"


def yv(a, b):
    return f"{a[0]} · {f(a[1], 1)} / {b[0]} · {f(b[1], 1)}"


def pp(rows, yr=None):
    s = sum(x["pnl"] for x in rows if yr is None or x["mo"][:4] == yr) / 25.0
    return s / (YR[yr] if yr else 16.0)


def ci(a, b):
    d = daily(a) - daily(b)
    lo, hi = AF.boot_ci(d, np.random.default_rng(1107), 7, 4000, (5, 95))
    return lo / 16.0, hi / 16.0


def f(x, d=2, sign=True):
    return ("%+.*f" % (d, x)) if sign else ("%.*f" % (d, x))


def main():
    os.makedirs(A_.out, exist_ok=True)
    man = [ln.rstrip("\n").split("\t") for ln in open(A_.manifest or os.path.join(os.path.dirname(A_.run.rstrip("/")), "cells", "manifest.tsv"), encoding="utf-8")][1:]
    roots = {"main": A_.run}
    batches = OrderedDict()
    for b, cell, line, row, ref, dl in man:
        batches.setdefault(b, []).append(dict(cell=cell, line=line, row=row, ref=ref, delta=dl))
    cache = {}

    def get(b, cell):
        if (b, cell) not in cache:
            cache[(b, cell)] = load(roots, b, cell)
        return cache[(b, cell)]

    csvrows = []
    check = []
    for bname, cells in batches.items():
        if A_.only and bname != A_.only:
            continue
        L = [f"# TK-1107 wave 1C · batch B-{bname.upper()} (seen data, a direction, never a verdict)\n"]
        L.append("Data sheet: engine cells on the resident engine (TK-1054 part 2 driver, plain build `alpha-p2b-plain` md5 5521a17b), 14 windows y08 … wc = 16 monthly buckets 01.08.2025 – 13.11.2026 (2025 = 5, 2026 = 11), "
                 "one place, whole deposit 500 $, no leverage, VIP 3 fee (maker 1.4 / taker 3.5 bps a leg), delay 4 ms, engine fills (измерено). Money = % of the deposit; pp a month = Σ of the 16 buckets ÷ 16 "
                 "(2025 ÷ 5, 2026 ÷ 11). Every level is beside its counts by year and month. The 17th bucket = the 27 days 14.11 – 10.12.2026 from the n1 + fwd window runs "
                 "(the fwd tree ends 10.12): «seen, used up», no cut may be chosen on it.\n")
        names = [c["cell"] for c in cells]
        trials = [c for c in cells if c["row"] not in ("base", "ref", "ref (stored)")]
        L.append(f"Trial counter: {len(trials)} variant cells in this batch (K0N + K5N lines; bases and references not counted); the G-off gate = the stored base / ladder cells byte-equal to the stored TK-1024 run in every window (PASS, campaign log).\n")
        data = {c["cell"]: get(bname, c["cell"]) for c in cells}
        # --- reader check on the stored bases
        for c in cells:
            if c["cell"] in STORED:
                r16, r17 = data[c["cell"]]
                n, s = len(r16), sum(x["pnl"] for x in r16) / 25.0
                check.append((bname, c["cell"], n, s, STORED[c["cell"]], len(r17), sum(x["pnl"] for x in r17) / 25.0))
        # --- table 1: level
        by_line = OrderedDict()
        for c in cells:
            by_line.setdefault(c["line"], []).append(c)
        for line, cl in by_line.items():
            L.append(f"\n## {line}\n")
            L.append("### Level and robustness (pp a month; перехай = max days to a new P&L high, exit-day axis; DD = max drawdown of the daily series, % of the deposit; one realization)\n")
            L.append("| cell | row | key delta | reference | n | перехай d | DD % | WR % | R:R | Sharpe | stops row | minus row | months < 0 | worst month | months ≥ 3 | net 2025 pp/mo | net 2026 pp/mo | **pooled pp/mo** |")
            L.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
            for c in cl:
                r16, r17 = data[c["cell"]]
                m = R.metrics(r16, "2026")
                mo = monthly(r16)
                neg = [k for k, v in mo.items() if v[0] and v[1] < 0]
                worst = min(mo.items(), key=lambda kv: kv[1][1])
                L.append(f"| `{c['cell']}` | {c['row']} | {c['delta'] or '—'} | `{c['ref']}` | {m['n']} | {m['rehigh']} | {maxdd(r16):.1f} | {m['wr']:.0f} | {('%.2f' % m['rr']) if m['rr'] else '—'} | "
                         f"{('%.2f' % m['sharpe']) if m['sharpe'] else '—'} | {m['max_stops_row']} | {m['max_minus_row']} | {len(neg)} of {sum(1 for v in mo.values() if v[0])} | {worst[0]} {f(worst[1][1])} | {m['m3'][0]} of {m['m3'][1]} | "
                         f"{f(pp(r16, '2025'))} | {f(pp(r16, '2026'))} | **{f(pp(r16))}** |")
            # --- table 2: vessels and delta
            L.append("\n### The four vessels (each: n trades · Σ % of the deposit over 16 buckets · the size of one trade in % beside its count; by year n · Σ) and Δ against the reference (90 % 7-day-block interval, pp a month; trials = cells of the batch)\n")
            L.append("| cell | stops: n · Σ · % a stop | small minuses: n · Σ · % a trade | wins: n · Σ · % a win | NET Σ | Δ pooled vs ref | Δ 2025 | Δ 2026 | stops 2025 / 2026 (n · Σ) | small 2025 / 2026 (n · Σ) | wins 2025 / 2026 (n · Σ) |")
            L.append("|---|---|---|---|---|---|---|---|---|---|---|")
            for c in cl:
                r16, _ = data[c["cell"]]
                rf, _ = data[c["ref"]] if c["ref"] in data else get(bname, c["ref"])
                v = vessels(r16)
                lo, hi = ci(r16, rf)
                v25, v26 = vessels(r16, "2025"), vessels(r16, "2026")
                d25, d26 = pp(r16, "2025") - pp(rf, "2025"), pp(r16, "2026") - pp(rf, "2026")
                L.append(f"| `{c['cell']}` | {vs(v['stop'])} | {vs(v['small'])} | {vs(v['win'])} | "
                         f"{f(v['net'], 1)} | **{f(pp(r16) - pp(rf))}** [{f(lo)}; {f(hi)}] | {f(d25)} | {f(d26)} | {yv(v25['stop'], v26['stop'])} | {yv(v25['small'], v26['small'])} | {yv(v25['win'], v26['win'])} |")
            # --- table 3: delta by month and without the top 2 months (critic 8) and the 17th bucket (critic 1)
            L.append("\n### Δ against the reference by month: top-2 months out, months Δ < 0, and the 17th bucket (the 27 unseen days, «seen, used up»)\n")
            L.append("| cell | Δ pooled | months Δ < 0 | the 2 months that carry the sign of Δ | Δ without those 2 (pp/mo) | their share of Δ | 17th bucket: n (stops / small / wins) | 17th net % | 17th Δ vs ref | ref 17th net % (n) |")
            L.append("|---|---|---|---|---|---|---|---|---|---|")
            for c in cl:
                if c["row"] in ("base", "ref", "ref (stored)") and c["cell"] == c["ref"]:
                    continue
                r16, r17 = data[c["cell"]]
                rf16, rf17 = data[c["ref"]] if c["ref"] in data else get(bname, c["ref"])
                mc, mr = monthly(r16), monthly(rf16)
                dm = OrderedDict((k, mc[k][1] - mr[k][1]) for k in MONTHS)
                tot = sum(dm.values())
                sg = 1.0 if tot >= 0 else -1.0                           # the two months that carry the sign of the total (largest Δ for a gain, most negative Δ for a loss)
                top = sorted(dm.items(), key=lambda kv: -sg * kv[1])[:2]
                wo = tot - sum(v for _, v in top)
                negm = sum(1 for v in dm.values() if v < -1e-9)
                share = (sum(v for _, v in top) / tot) if abs(tot) > 1e-9 else float("nan")
                v17, vr17 = vessels(r17), vessels(rf17)
                L.append(f"| `{c['cell']}` | {f(tot / 16)} | {negm} of 16 | {top[0][0]} {f(top[0][1])}, {top[1][0]} {f(top[1][1])} | {f(wo / 16)} | {('%.0f %%' % (100 * share)) if share == share else '—'} | "
                         f"{v17['n']} ({v17['stop'][0]} / {v17['small'][0]} / {v17['win'][0]}) | {f(v17['net'])} | {f(v17['net'] - vr17['net'])} | {f(vr17['net'])} ({vr17['n']}) |")
                csvrows.append([bname, line, c["cell"], c["row"], c["ref"], len(r16), f(pp(r16) - pp(rf16), 3), f(wo / 16, 3), negm, f(v17["net"], 3), v17["n"], f(vr17["net"], 3)])
            # --- table 4: monthly nets with counts
            L.append("\n### Net % of the deposit by month (n trades) — the reference first, then the cells; months < 0 and the worst month are in the level table\n")
            ordc = []
            for c in cl:
                if c["ref"] not in [x for x in ordc]:
                    ordc.append(c["ref"])
            allc = []
            for rname in ordc:
                allc.append(rname)
                allc += [c["cell"] for c in cl if c["ref"] == rname and c["cell"] != rname]
            allc = list(OrderedDict.fromkeys(allc))
            L.append("| month | " + " | ".join(f"`{n}`" for n in allc) + " |")
            L.append("|---|" + "---|" * len(allc))
            mm = {n: monthly(data[n][0] if n in data else get(bname, n)[0]) for n in allc}
            for k in MONTHS:
                L.append(f"| {k} | " + " | ".join(f"{f(mm[n][k][1])} ({mm[n][k][0]})" for n in allc) + " |")
            L.append("| Σ 16 buckets | " + " | ".join(f"{f(sum(v[1] for v in mm[n].values()), 1)} ({sum(v[0] for v in mm[n].values())})" for n in allc) + " |")
            L.append("| 17th: 14.11 – 10.12 | " + " | ".join(
                f"{f(vessels((data[n] if n in data else get(bname, n))[1])['net'])} ({vessels((data[n] if n in data else get(bname, n))[1])['n']})" for n in allc) + " |")
        # --- bounds beside the always-fires numbers
        rows_here = sorted({c["row"] for c in cells if c["row"] in BOUND})
        if rows_here:
            L.append("\n## Plan bounds beside the engine's always-fires Δ (pp a month; bound label модель unless stated)\n")
            L.append("| row | plan bound | engine cells (K0N Δ pooled; K5N Δ pooled) |")
            L.append("|---|---|---|")
            for rw in rows_here:
                parts = []
                for c in cells:
                    if c["row"] != rw or c["line"] != "K0N":
                        continue
                    k5 = next((x for x in cells if x["line"] == "K5N" and x["cell"].split("_", 1)[1] == c["cell"].split("_", 1)[1]), None)
                    d0 = pp(data[c["cell"]][0]) - pp(data[c["ref"]][0] if c["ref"] in data else get(bname, c["ref"])[0])
                    d5 = (pp(data[k5["cell"]][0]) - pp(data[k5["ref"]][0] if k5["ref"] in data else get(bname, k5["ref"])[0])) if k5 else float("nan")
                    parts.append(f"`{c['cell']}` {f(d0)}; {f(d5)}")
                L.append(f"| {rw} | {BOUND[rw]} | " + " · ".join(parts) + " |")
        # --- batch specific blocks
        if bname == "entry":
            L += entry_blocks(cells, data, lambda n: get(bname, n))
        if bname == "ladder":
            L += w22_blocks(cells, data)
        if bname == "lot":
            L += lot_blocks(cells, data)
        if bname == "stop":
            L += stop_blocks(cells, data)
        open(os.path.join(A_.out, f"{bname}.md"), "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")
    summary(batches, get)
    with open(os.path.join(A_.out, "cells.csv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("batch,line,cell,row,ref,n,delta_pooled_pp,delta_without_top2_pp,months_delta_neg,net17_pct,n17,ref_net17_pct\n")
        for r in csvrows:
            fh.write(",".join(str(x) for x in r) + "\n")
    with open(os.path.join(A_.out, "reader-check.md"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("| batch | stored base cell | n trades 16 buckets (reader) | Σ % (reader) | plan §1.1: n, Σ % | 17th bucket n, Σ % (reader) | plan: 17th (K0N 24, -5.36; K5N 17, -1.03 to 08.12) |\n|---|---|---|---|---|---|---|\n")
        for b, c, n, s, st, n17, s17 in check:
            fh.write(f"| {b} | `{c}` | {n} | {s:.2f} | {st[0]}, {st[1]:+.2f} | {n17}, {s17:+.2f} | {UNSEEN['K0N' if c == 'x_e25_cn' else 'K5N']} |\n")


def stat(get, bname, c):
    r16, r17 = get(bname, c["cell"])
    rf16, rf17 = get(bname, c["ref"])
    mc, mr = monthly(r16), monthly(rf16)
    dm = [mc[k][1] - mr[k][1] for k in MONTHS]
    tot = sum(dm)
    sg = 1.0 if tot >= 0 else -1.0
    top2 = sum(sorted(dm, key=lambda v: -sg * v)[:2])
    lo, hi = ci(r16, rf16)
    return dict(d=tot / 16, lo=lo, hi=hi, wo=(tot - top2) / 16, neg=sum(1 for v in dm if v < -1e-9), d17=vessels(r17)["net"] - vessels(rf17)["net"], n=len(r16), n17=len(r17))


def summary(batches, get):
    """one table per batch: both lines side by side, Δ pooled pp a month with the 90 % interval, months Δ < 0 of 16, Δ without the 2 months that carry the sign, the 17th bucket Δ (seen, used up)."""
    L = ["# TK-1107 wave 1C · summary: every variant cell, K0N and K5N side by side (seen data, a direction, never a verdict)\n",
         "Δ = cell − its reference, pp a month on the 16 buckets (pooled ÷ 16); [90 % 7-day-block interval]; `neg` = months with Δ < 0 of 16; `w/o 2` = Δ without the two months that carry the sign of Δ; `17th` = Δ on the 27 unseen days "
         "(% of the deposit, «seen, used up»). The reference of each cell is in the batch tables (`fu0` / `fu0n2` / stored 10 % cells where the engine forbids the base keys).\n"]
    for bname, cells in batches.items():
        if A_.only and bname != A_.only:
            continue
        L.append(f"\n## B-{bname.upper()}\n")
        L.append("| row | cell | key delta | ref | K0N Δ [interval] | neg | w/o 2 | 17th | K5N Δ [interval] | neg | w/o 2 | 17th |")
        L.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
        k0 = [c for c in cells if c["line"] == "K0N" and c["row"] not in ("base", "ref", "ref (stored)")]
        for c in k0:
            suffix = c["cell"].split("_", 1)[1] if c["cell"].startswith("n_") else None
            c5 = next((x for x in cells if x["line"] == "K5N" and ((suffix and x["cell"] == "k_" + suffix) or (not suffix and x["cell"].replace("k5_", "cn_", 1) == c["cell"]))), None)
            a = stat(get, bname, c)
            b = stat(get, bname, c5) if c5 else None
            fb = (lambda x: f"{f(x['d'])} [{f(x['lo'])}; {f(x['hi'])}] | {x['neg']} | {f(x['wo'])} | {f(x['d17'])}") if b else "— | — | — | —"
            L.append(f"| {c['row']} | `{c['cell']}` | {c['delta']} | `{c['ref']}` | {f(a['d'])} [{f(a['lo'])}; {f(a['hi'])}] | {a['neg']} | {f(a['wo'])} | {f(a['d17'])} | {fb(b) if b else '— | — | — | —'} |")
    open(os.path.join(A_.out, "summary.md"), "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")


def entry_blocks(cells, data, getter):
    L = []
    L.append("\n## SM-01 · the later entry: new stops against the reference, and what the entry price costs\n")
    L.append("«42 stops → 0» holds only on the base's own stops: each `ek` / `xb` cell has its own stops. New stops = stops of the cell whose signal (window, sym, level, sig_ms) was NOT a stop in the reference.\n")
    L.append("Entry price shift against the reference entry, bps, by year and month: не посчитано (the entry price column of `short-trades.csv` is not read; the count that would: the entry price of every matched trade, the shift by year and month).\n")
    L.append("| cell | stops (ref → cell) | stops that the reference also has | NEW stops n · Σ % | new stops: coin, day, % | small minuses (ref → cell) | wins (ref → cell) | trades (ref → cell) |")
    L.append("|---|---|---|---|---|---|---|---|")
    for c in cells:
        if not (c["row"].startswith("SM-01") and (c["cell"].split("_", 1)[1].startswith(("ek", "xb")))):
            continue
        r16, _ = data[c["cell"]]
        rf, _ = data[c["ref"]]
        rk = {key(r): r for r in rf}
        st_ref = {key(r) for r in rf if cls(r) == "stop"}
        st = [r for r in r16 if cls(r) == "stop"]
        new = [r for r in st if key(r) not in st_ref]
        both = [r for r in st if key(r) in st_ref]
        v, vr = vessels(r16), vessels(rf)
        lst = "; ".join(f"{r['sym']} {r['day']} {f(r['pnl'] / 25.0)}" for r in sorted(new, key=lambda r: r["pnl"])[:8]) + (" …" if len(new) > 8 else "")
        L.append(f"| `{c['cell']}` | {vr['stop'][0]} → {v['stop'][0]} | {len(both)} | {len(new)} · {f(sum(r['pnl'] for r in new) / 25.0, 1)} | {lst or '—'} | {vr['small'][0]} → {v['small'][0]} | {vr['win'][0]} → {v['win'][0]} | {vr['n']} → {v['n']} |")
    L.append("\n## R5 · the entries at the minute boundary under delay 4 / 20 / 50 / 100 ms (K0N and K5N)\n")
    L.append("Second of the minute of the ENTRY (absolute entry ms mod 60 000): s0 = second 0 (< 1 s), s01 = seconds 0 – 1 (< 2 s). The plan's «62 entries in second 0…1» is matched to the count below.\n")
    L.append("| line | delay | n | entries s0 | s0 net % | entries s01 | s01 net % | the rest net % | all net % |")
    L.append("|---|---|---|---|---|---|---|---|---|")
    for line, base, pre in (("K0N", "x_e25_cn", "n"), ("K5N", "k5n_e25", "k")):
        for lab, cn in (("4 (base)", base), ("20", f"{pre}_lat20"), ("50", f"{pre}_lat50"), ("100", f"{pre}_lat100")):
            r16, _ = data[cn]
            s0 = [r for r in r16 if r["ent"] % 60000 < 1000]
            s01 = [r for r in r16 if r["ent"] % 60000 < 2000]
            rest = [r for r in r16 if r["ent"] % 60000 >= 2000]
            L.append(f"| {line} | {lab} | {len(r16)} | {len(s0)} | {f(sum(r['pnl'] for r in s0) / 25.0)} | {len(s01)} | {f(sum(r['pnl'] for r in s01) / 25.0)} | {f(sum(r['pnl'] for r in rest) / 25.0)} | {f(sum(r['pnl'] for r in r16) / 25.0)} |")
    return L


def lot_blocks(cells, data):
    L = ["\n## ST-A6 / SM-02 · lot 2 against the three classes (from `short-lots.csv` of every cell; % of the deposit over the 16 buckets)\n"]
    L.append("Per class of the trade: trades with lot 2 filled, lot 1's Σ and lot 2's Σ (net1 + net2 = the trade's net, checked below). The stored rows DO carry a per-lot field (`short-lots.csv`: lot2, kind1, kind2, net1, net2), so no extra per-lot pass was needed.\n")
    L.append("| cell | class | trades | with lot 2 | Σ lot 1 | Σ lot 2 | lot 2 share of the class money | two-lot stops: n · Σ % · % a stop (worst … best) |")
    L.append("|---|---|---|---|---|---|---|---|")
    bad = 0
    for c in cells:
        r16, _ = data[c["cell"]]
        for r in r16:
            if abs((r["n1"] + r["n2"]) - r["pnl"]) > 1e-4:
                bad += 1
        for cl_ in ("stop", "small", "win"):
            s = [r for r in r16 if cls(r) == cl_]
            l2 = [r for r in s if r["l2"]]
            s1 = sum(r["n1"] for r in s) / 25.0
            s2 = sum(r["n2"] for r in s) / 25.0
            sh = (s2 / (s1 + s2)) if abs(s1 + s2) > 1e-9 else float("nan")
            two = [r for r in l2 if cl_ == "stop"]
            tl = (f"{len(two)} · {f(sum(r['pnl'] for r in two) / 25.0, 1)} · {f(sum(r['pnl'] for r in two) / 25.0 / len(two))} % a stop in {len(two)} trades ({f(min(r['pnl'] for r in two) / 25.0)} … {f(max(r['pnl'] for r in two) / 25.0)})" if two else "0") if cl_ == "stop" else ""
            L.append(f"| `{c['cell']}` | {cl_} | {len(s)} | {len(l2)} | {f(s1, 1)} | {f(s2, 1)} | {('%.0f %%' % (100 * sh)) if sh == sh else '—'} | {tl} |")
    L.append(f"\nCheck net1 + net2 = net: {bad} rows differ by more than 1e-4 (of all rows read).\n")
    return L


def w22_blocks(cells, data):
    """RULEBOOK §5 group reads for the W-22 cells: the sum without its top 3 trades, without the best coin, without the best month; the trade-by-trade list goes to w22-trades.csv."""
    L = ["\n## W-22 · the RULEBOOK §5 group reads: the sum without its top 3 trades, without the best coin and without the best month (rows of the 16 buckets, % of the deposit, pp a month = Σ ÷ 16; the best coin / month is the cell's own)\n"]
    L.append("| line | cell | n | Σ % | pp/mo | top 3 trades: coin day % | without its top 3 trades pp/mo | best coin: Σ % (n) | without the best coin pp/mo | Δ vs the base, both without that coin pp/mo | best month: Σ % (n) | without the best month pp/mo | the coins with a positive Σ: n of coins |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    out = ["line,cell,window,sym,day,level,kind,pnl_pct"]
    for line, base in (("K0N", "x_e25_cn"), ("K5N", "k5n_e25")):
        names = [base] + [c["cell"] for c in cells if c["line"] == line and c["row"] == "W-22"]
        bcoin = {}
        for r in data[base][0]:
            bcoin[r["sym"]] = bcoin.get(r["sym"], 0.0) + r["pnl"] / 25.0
        btot = sum(r["pnl"] for r in data[base][0]) / 25.0
        for nm in names:
            r16 = data[nm][0]
            tot = sum(r["pnl"] for r in r16) / 25.0
            top3 = sorted(r16, key=lambda r: -r["pnl"])[:3]
            t3 = sum(r["pnl"] for r in top3) / 25.0
            coin, cn = {}, {}
            for r in r16:
                coin[r["sym"]] = coin.get(r["sym"], 0.0) + r["pnl"] / 25.0
                cn[r["sym"]] = cn.get(r["sym"], 0) + 1
            bc = max(coin, key=lambda k: coin[k])
            mo = monthly(r16)
            bm = max(mo, key=lambda k: mo[k][1])
            dcoin = ((tot - coin[bc]) - (btot - bcoin.get(bc, 0.0))) / 16.0
            L.append(f"| {line} | `{nm}` | {len(r16)} | {f(tot, 1)} | {f(tot / 16)} | " + "; ".join(f"{r['sym']} {r['day']} {f(r['pnl'] / 25.0)}" for r in top3)
                     + f" | {f((tot - t3) / 16)} | {bc} {f(coin[bc], 1)} ({cn[bc]}) | {f((tot - coin[bc]) / 16)} | {f(dcoin)} | {bm} {f(mo[bm][1], 1)} ({mo[bm][0]}) | {f((tot - mo[bm][1]) / 16)} | {sum(1 for v in coin.values() if v > 0)} of {len(coin)} |")
            for r in r16:
                out.append(f"{line},{nm},{r['w']},{r['sym']},{r['day']},{r['level']},{r['kind']},{r['pnl'] / 25.0:.4f}")
    with open(os.path.join(A_.out, "w22-trades.csv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(out) + "\n")
    L.append("\nThe trade-by-trade list of these cells (window, coin, day, level, kind, % of the deposit) is `w22-trades.csv`. The base is the first row of each line; a Δ cell compares the cell and the base after the same coin is taken out of both.\n")
    return L


def stop_blocks(cells, data):
    L = ["\n## ST-A2 / ST-A3 · the stuck exit (kind `sb`): fires, what they were, and the age / flag cells read as a SECOND selection\n"]
    L.append("The cells of this batch are a second selection on a rule that TK-999 already picked a first time (60 s, busy flag): every cell is counted into the trial counter and read on the 17th bucket as well; no age or flag is chosen here.\n")
    L.append("| cell | exits kind `sb` n · Σ % | of them a win in the reference n | stops n (ref → cell) | worst trade % | trades < −2.5 % n (tail) |")
    L.append("|---|---|---|---|---|---|")
    for c in cells:
        if "sk" not in c["cell"]:
            continue
        r16, _ = data[c["cell"]]
        rf, _ = data[c["ref"]]
        sb = [r for r in r16 if r["kind"] == "sb"]
        rfk = {key(r): r for r in rf}
        wins_ref = sum(1 for r in sb if key(r) in rfk and rfk[key(r)]["pnl"] > 0)
        v, vr = vessels(r16), vessels(rf)
        L.append(f"| `{c['cell']}` | {len(sb)} · {f(sum(r['pnl'] for r in sb) / 25.0, 1)} | {wins_ref} | {vr['stop'][0]} → {v['stop'][0]} | {f(min(r['pnl'] for r in r16) / 25.0)} | {sum(1 for r in r16 if r['pnl'] / 25.0 < -2.5)} |")
    return L


if __name__ == "__main__":
    main()
