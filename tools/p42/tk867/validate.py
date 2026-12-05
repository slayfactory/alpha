#!/usr/bin/env python3
"""TK-867: implementation check of `ftab.py` BEFORE the engine batch (no P&L is read to choose anything; the cells are fixed by the Chronicle prereg).

  python3 validate.py <cells root with ftab_<w>.csv, dump/<w>> <trades_table.csv of TK-866> <trades csv root with hist/<w>/c0 and fwd/c0>      (srv, venv python with numpy)

1. look-ahead gate: for 300 candidates the features recomputed from bars cut at the signal minute (nothing from minute s on is known) must be identical.
2. against TK-866 (`trades_table.csv`, tick-store closes, NATR30 = TK-863 file): coin_240 / res_240 / natr30 of the 436 base trades vs this ftab (engine cache closes).
3. the static sets of the cells (critic's definition from the TK-866 table vs the ftab flag): n and Σ $ per half.
"""
import csv
import datetime as dt
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
import dissect as D  # noqa: E402
import ftab as F  # noqa: E402

ROOT, TT, TR = sys.argv[1], sys.argv[2], sys.argv[3]
T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25",
      "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
OWN = {"m01": ("2026-01-01", "2026-01-31"), "m02": ("2026-02-01", "2026-02-28"), "m03": ("2026-03-01", "2026-03-31"), "m04": ("2026-04-01", "2026-04-30"), "m05": ("2026-05-01", "2026-05-31"),
       "m06": ("2026-06-01", "2026-06-30"), "wa": ("2026-07-01", "2026-08-25"), "wb": ("2026-08-26", "2026-09-24"), "wc": ("2026-09-25", "2026-11-13"), "n1": ("2026-11-14", "2026-11-24"),
       "fwd": ("2026-11-25", "2026-12-04")}  # the entry days each run owns (as in the cells report)
CACHE = {w: f"/data/p42-tk621/{w}/cache" for w in T0 if w != "fwd"}
CACHE["fwd"] = "/data/tk855/bot/cache"


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return float("nan")


def main():
    tt = {}
    for r in csv.DictReader(open(TT)):
        tt[(r["sym"], int(r["entry_ms"]))] = r
    ft, trades = {}, []
    for w in T0:
        p = f"{ROOT}/ftab_{w}.csv"
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p)):
            ft[(w, r["sym"], int(r["sig_ms"]))] = r
        run = f"{TR}/hist/{w}/c0" if w != "fwd" else f"{TR}/fwd/c0"
        lo, hi = OWN[w]
        for r in csv.DictReader(open(f"{run}/short-trades.csv")):
            ent = ms(T0[w]) + int(r["entry_ms"])
            day = dt.datetime.fromtimestamp(ent / 1000, dt.timezone.utc).date().isoformat()
            if lo <= day <= hi and (r["sym"], ent) in tt:
                trades.append((w, r["sym"], int(r["sig_ms"]), ent))
    print(f"base trades matched to the TK-866 table: {len(trades)} of {len(tt)}; ftab rows {len(ft)}")
    # 1. look-ahead gate
    rng = np.random.default_rng(867)
    keys = list(ft)
    pick = [keys[i] for i in rng.choice(len(keys), size=min(300, len(keys)), replace=False)]
    bad = 0
    for w, sym, sig in pick:
        b = D.Bars.get(f"{CACHE[w]}/{sym}.b42")
        bt = D.Bars.get(f"{CACHE[w]}/BTCUSDT.b42")
        s = sig // 60000
        bc, btc = b.cut(s), bt.cut(s)
        f1 = F.features(b, F.ffill(b.c), F.ffill(bt.c), s)
        f2 = F.features(bc, F.ffill(bc.c), F.ffill(btc.c), s)
        for c in F.COLS:
            a, z = f1[c], f2[c]
            if not ((math.isnan(a) and math.isnan(z)) or a == z):
                bad += 1
                print("LOOK-AHEAD", w, sym, sig, c, a, z)
    print(f"look-ahead gate: {len(pick)} candidates, {bad} differences")
    # 2. vs TK-866
    d_coin, d_nat, d_res, miss = [], [], [], 0
    for w, sym, sig, ent in trades:
        f, t = ft.get((w, sym, sig)), tt[(sym, ent)]
        if f is None:
            miss += 1
            continue
        c866 = num(t["coin_240"])  # % change
        l866 = math.log(1 + c866 / 100) * 100 if not math.isnan(c866) else float("nan")
        d_coin.append(num(f["coin240"]) - l866)
        d_nat.append(num(f["natr30"]) - num(t["natr30"]))
        r866 = num(t["res_240"])
        n866 = num(t["natr30"])
        d_res.append(num(f["res_n"]) - r866 / n866 if n866 > 0 else float("nan"))
        if abs(d_res[-1]) > 1e-4 or (math.isnan(d_res[-1]) and not (math.isnan(num(f["res_n"])) and math.isnan(r866))):
            print(f"  res_n differs: {sym} {dt.datetime.fromtimestamp(ent / 1000, dt.timezone.utc):%d.%m %H:%M} ftab {num(f['res_n']):+.4f} (beta {num(f['beta']):.4f}) vs TK-866 {r866 / n866 if n866 > 0 else float('nan'):+.4f} "
                  f"(bsrc {t['bsrc_240']}, age_d {t['age_d']})")
    for nm, d in (("coin240 (ln, pp)", d_coin), ("natr30 (pp)", d_nat), ("res_n (units of NATR30)", d_res)):
        a = np.array(d)
        fin = a[np.isfinite(a)]
        print(f"{nm}: n {len(fin)} of {len(a)} finite, |Δ| median {np.median(np.abs(fin)):.2e}, p99 {np.percentile(np.abs(fin), 99):.2e}, max {np.abs(fin).max():.2e}; ftab NaN where TK-866 finite: "
              f"{int(sum(1 for x in a if not np.isfinite(x)))}")
    print(f"trades without ftab row: {miss}")
    # 3. static sets: critic definition (TK-866 table) vs ftab flags
    cut = {"q1": (3.0, "coin", -0.417), "q2": (2.5, "coin", -0.2), "q3": (3.0, "coin", -0.8), "q4": (3.0, "res", -0.417)}
    print("\nstatic sets (TK-866 definition = tick-store closes, % change; ftab = engine cache closes, ln): n · Σ $ (A1 / A2 / F)")
    for q, (nmax, col, c) in cut.items():
        crit, mine = set(), set()
        for w, sym, sig, ent in trades:
            t, f = tt[(sym, ent)], ft[(w, sym, sig)]
            nat = num(t["natr30"])
            x = num(t["coin_240"] if col == "coin" else t["res_240"]) / nat
            if nat <= nmax and x > c:
                crit.add((w, sym, sig, ent))
            if num(f[q]) == 1:
                mine.add((w, sym, sig, ent))

        def tot(s):
            h = {"A1": [0, 0.0], "A2": [0, 0.0], "F": [0, 0.0]}
            for _, sym, _, ent in s:
                t = tt[(sym, ent)]
                p = t["period"] if t["period"] in h else ("A1" if ent < ms("2026-07-01") else "A2" if ent < ms("2026-11-25") else "F")
                h[p][0] += 1
                h[p][1] += num(t["usd"])
            return " / ".join(f"{h[k][0]}·{h[k][1]:+.1f}" for k in ("A1", "A2", "F")), sum(v[0] for v in h.values()), sum(v[1] for v in h.values())

        ca, cb = tot(crit), tot(mine)
        print(f"- {q}: TK-866 definition {ca[1]} trades Σ {ca[2]:+.1f} ({ca[0]}) | ftab {cb[1]} trades Σ {cb[2]:+.1f} ({cb[0]}) | in both {len(crit & mine)}, only TK-866 {len(crit - mine)}, only ftab {len(mine - crit)}")
        for k in sorted(crit - mine) + sorted(mine - crit):
            t = tt[(k[1], k[3])]
            print(f"    {'only TK-866' if k in crit else 'only ftab   '} {k[1]} {dt.datetime.fromtimestamp(k[3] / 1000, dt.timezone.utc):%d.%m %H:%M} usd {num(t['usd']):+.1f} natr30 {num(t['natr30']):.3f} "
                  f"coin_n866 {num(t['coin_240']) / num(t['natr30']):+.4f} res_n866 {num(t['res_240']) / num(t['natr30']):+.4f} | ftab coin_n {num(ft[(k[0], k[1], k[2])]['coin_n']):+.4f} res_n {num(ft[(k[0], k[1], k[2])]['res_n']):+.4f}")


if __name__ == "__main__":
    main()
