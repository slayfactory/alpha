#!/usr/bin/env python3
"""TK-1111 engine checks, reader: the engine's trade lists of the cells of `cells1111.py` (`breakout tick --variants`, stage2.sh) -> the monthly line, the metric set, the exit kinds,
the engine against the grid for the RULE picks (A) and E + delta as a MODEL for the E + delta cells (B).

usage: engine_read.py <engine run dir (holds engine/<window>/<cell>/short-trades.csv)> <cells.json> <out dir> [--grid <titration tsv of r5>] [--lib /data/tk1107c/code/lib]
Rows = `tools/p42/tk1110/stage2.py load()`: the window's own days by the ENTRY day, first come (`busy`), money = engine net x 5 / 25 = % of the 500 $ deposit, a trade belongs to the
month of its SIGNAL day (the grid's bucket), the 17th bucket (signal day after 13.11.2026) apart. Classes as stage2: stop = kind stop, win = pnl > 0, small minus = the rest.
E + delta (MODEL, not the TK-989 tool): the TK-989 legs of 595 covered trades exist only for the 596 trades of TK-984 (their store is not on srv any more), so a new cell has no legs. The class
split of the K0N + e fill difference at 500 $ (TK-1107 wave 1B `r4.md` §1b, 16 buckets: return exit -0.690, trail -0.123, stop -0.012, entry legs +0.001 pp a month) is turned into a cost per
exit-kind trade by the ENGINE's own kind counts of the base cell of this run (`ed_base`): beta_class = delta_class x 16 / n_class(base). A cell's E + delta = E + sum_class beta_class x n_class(cell) / 16.
Classes: return (rt, tx = the rule exit, forced), trail (trail), stop (stop, be). `tx` and `forced` take the return exit's cost: a guess (market orders on a trigger print like rt)."""
import argparse
import csv
import datetime as dt
import json
import os
import sys
from collections import defaultdict

import numpy as np

ap = argparse.ArgumentParser()
ap.add_argument("run")
ap.add_argument("cells")
ap.add_argument("out")
ap.add_argument("--grid", default="")
ap.add_argument("--lib", default="/data/tk1107c/code/lib")
A = ap.parse_args()
sys.path.insert(0, A.lib)
import ev_tape as T  # noqa: E402

LAST_DAY = "2026-11-13"
FWD_FORCED_AFTER = T.FWD_FORCED_AFTER
MONTHS = [f"2025-{m:02d}" for m in range(8, 13)] + [f"2026-{m:02d}" for m in range(1, 12)]
D0, NDAYS = dt.date(2025, 8, 1), 470
# TK-1107 wave 1B r4.md section 1b, K0N+e at 500 $: the class split of E+Delta - E, pp a month over the 16 buckets
DELTA_PP = {"return": -0.690, "trail": -0.123, "stop": -0.012}
KIND_CLASS = {"rt": "return", "tx": "return", "forced": "return", "trail": "trail", "stop": "stop", "be": "stop"}


def load(cell):
    out = []
    for w, (t0, lo, hi) in T.WINDOWS.items():
        p = f"{A.run}/engine/{w}/{cell}/short-trades.csv"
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
            out.append(dict(sym=r["sym"], level=r["level"], sig=sig, ent=ent, ext=b + int(r["exit_ms"]), kind=r["kind"], pnl=float(r["net"]) * 5 / 25.0,
                            mo=("17th" if sday > LAST_DAY else sday[:7])))
    out.sort(key=lambda r: (r["ent"], r["sym"]))
    busy, keep = -1, []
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


def metrics(rows):
    r16 = [x for x in rows if x["mo"] != "17th"]
    mo = defaultdict(float)
    for x in rows:
        mo[x["mo"]] += x["pnl"]
    m = dict(monthly=[mo.get(k, 0.0) for k in MONTHS], b17=mo.get("17th", 0.0), n=len(r16), n17=len(rows) - len(r16))
    m["sum16"] = sum(m["monthly"])
    m["pp"] = m["sum16"] / 16.0
    m["worst"] = min(m["monthly"])
    m["below0"] = sum(1 for v in m["monthly"] if v < 0)
    for name, rr in (("b16", r16), ("b17all", rows)):
        for c in ("stop", "small", "win"):
            s = [x for x in rr if cls(x) == c]
            m[f"{name}_{c}"] = (len(s), sum(x["pnl"] for x in s))
    wins = [x["pnl"] for x in r16 if x["pnl"] > 0]
    loss = [x["pnl"] for x in r16 if x["pnl"] <= 0]
    m["wr"] = 100.0 * len(wins) / len(r16) if r16 else 0.0
    m["rr"] = (float(np.mean(wins)) / abs(float(np.mean(loss)))) if wins and loss else None
    # robustness (RULEBOOK section 5): the sum without its best trades / best month / best coin, pp a month of the 16 buckets (the month-less sum is over 15 buckets)
    pn = sorted((x["pnl"] for x in r16), reverse=True)
    m["no_top3"] = sum(pn[3:]) / 16.0
    m["no_top10"] = sum(pn[10:]) / 16.0
    m["no_bestmonth"] = (m["sum16"] - max(m["monthly"])) / 15.0
    by_sym = defaultdict(float)
    for x in r16:
        by_sym[x["sym"]] += x["pnl"]
    bc = max(by_sym.items(), key=lambda kv: kv[1]) if by_sym else ("", 0.0)
    m["best_coin"] = bc[0]
    m["no_bestcoin"] = (m["sum16"] - bc[1]) / 16.0
    o = sorted(r16, key=lambda x: x["ext"])
    m["stops_row"] = longest(cls(x) == "stop" for x in o)
    m["minus_row"] = longest(x["pnl"] <= 0 for x in o)
    dly = np.zeros(NDAYS)
    for x in r16:
        i = (dt.datetime.fromtimestamp(x["ext"] / 1000, dt.timezone.utc).date() - D0).days
        dly[min(max(i, 0), NDAYS - 1)] += x["pnl"]
    eq = np.cumsum(dly)
    hi, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            gap, hi, last = max(gap, i - last), v, i
    m["rehigh"] = max(gap, NDAYS - 1 - last)
    m["dd"] = float(max(0.0, (np.maximum.accumulate(np.maximum(eq, 0.0)) - eq).max()))
    kinds = defaultdict(int)
    for x in r16:
        kinds[x["kind"]] += 1
    m["kinds"] = dict(kinds)
    cl = defaultdict(int)
    for k, v in kinds.items():
        cl[KIND_CLASS.get(k, "return")] += v
    m["classes"] = dict(cl)
    return m


def grid_rows(path):
    out = {}
    if not path or not os.path.exists(path):
        return out
    for r in csv.DictReader(open(path, encoding="utf-8"), delimiter="\t"):
        d = dict(t.split("=", 1) for t in r["description"].split() if "=" in t)
        out[tuple(d.get(k) for k in ("s", "n_tp", "rf", "t_low", "t_high", "xr"))] = [float(x) for x in r["nets_17"].split(";")]
    return out


def main():
    meta = json.load(open(A.cells, encoding="utf-8"))
    os.makedirs(A.out, exist_ok=True)
    res = {c: metrics(load(c)) for c in meta}
    base = res.get("ed_base")
    beta = {}
    if base:
        for c, d in DELTA_PP.items():
            n = base["classes"].get(c, 0)
            beta[c] = d * 16.0 / n if n else 0.0
    gr = grid_rows(A.grid)
    rows = []
    for c, m in res.items():
        mt = meta[c]
        dpp = sum(beta[k] * m["classes"].get(k, 0) for k in beta) / 16.0 if beta else float("nan")
        row = dict(cell=c, group=mt["group"], rule=mt["rule"], keys=" ".join(f"{k}={v}" for k, v in mt["keys"]), n=m["n"], pp=m["pp"], sum16=m["sum16"], worst=m["worst"], below0=m["below0"],
                   stops=m["b16_stop"], small=m["b16_small"], wins=m["b16_win"], wr=m["wr"], rr=m["rr"], rehigh=m["rehigh"], dd=m["dd"], stops_row=m["stops_row"], minus_row=m["minus_row"],
                   b17=m["b17"], kinds=m["kinds"], delta_pp=dpp, ed_pp=m["pp"] + dpp, no_top3=m["no_top3"], no_top10=m["no_top10"], no_bestmonth=m["no_bestmonth"], best_coin=m["best_coin"], no_bestcoin=m["no_bestcoin"])
        if mt["group"] in ("rule", "twin_none", "twin_price"):
            k = tuple(dict(mt["keys"]).get(x) for x in ("s", "n_tp", "rf", "t_low", "t_high")) + (mt["rule"],)
            g = gr.get(k)
            if g:
                diff = [abs(a - b) for a, b in zip(m["monthly"], g[:16])]
                row["grid_max_month_diff"] = max(diff)
                row["grid_sum16_diff"] = m["sum16"] - sum(g[:16])
                row["grid_b17_diff"] = m["b17"] - g[16]
        rows.append(row)
    json.dump(dict(beta=beta, delta_pp=DELTA_PP, rows=rows, monthly={c: m["monthly"] for c, m in res.items()}), open(os.path.join(A.out, "engine.json"), "w"), indent=1)
    with open(os.path.join(A.out, "engine.csv"), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["cell", "group", "rule", "keys", "trades16", "pp_a_month", "sum16", "worst_month", "months_below_0", "stops_n", "stops_sum", "small_n", "small_sum", "wins_n", "wins_sum", "wr",
                    "rr", "rehigh_days", "dd", "stops_in_row", "minuses_in_row", "bucket17", "kinds", "delta_model_pp", "e_plus_delta_pp", "grid_max_month_diff", "grid_sum16_diff", "grid_b17_diff"] + MONTHS)
        for r in rows:
            w.writerow([r["cell"], r["group"], r["rule"], r["keys"], r["n"], f"{r['pp']:.3f}", f"{r['sum16']:.3f}", f"{r['worst']:.3f}", r["below0"], r["stops"][0], f"{r['stops'][1]:.3f}",
                        r["small"][0], f"{r['small'][1]:.3f}", r["wins"][0], f"{r['wins'][1]:.3f}", f"{r['wr']:.1f}", "" if r["rr"] is None else f"{r['rr']:.2f}", r["rehigh"], f"{r['dd']:.2f}",
                        r["stops_row"], r["minus_row"], f"{r['b17']:.3f}", json.dumps(r["kinds"], sort_keys=True), f"{r['delta_pp']:.3f}", f"{r['ed_pp']:.3f}",
                        f"{r.get('grid_max_month_diff', float('nan')):.4f}", f"{r.get('grid_sum16_diff', float('nan')):.4f}", f"{r.get('grid_b17_diff', float('nan')):.4f}"]
                       + [f"{v:.3f}" for v in res[r["cell"]]["monthly"]])
    print(f"cells {len(rows)}; beta (% of the deposit per exit-kind trade) {json.dumps({k: round(v, 5) for k, v in beta.items()})}")


main()
