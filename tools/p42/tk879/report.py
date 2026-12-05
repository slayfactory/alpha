#!/usr/bin/env python3
"""TK-879: report of the pre-registered run (Chronicle PS-…): re-runs of devalued verdicts — cells c0 base · c1 ra4 + fu · c2 e 0,25 · c3 e 0,35 · c4 V2 · c5 V11 · c6 n_bounce 1 · c7 session 00–04 GMT+4 + fu · c8 w2 40 · c9 w2 30 (p = 3), d0..d9 = the same with p = 1.

  python3 report.py /data/tk879/batch > report.md            (srv; venv python with numpy + scipy; imports cells_report.py / t60_report.py of TK-863 from ../tk863)

Halves: A1 = m01–m06 (entry days 01.01–30.06), A2 = wa wb wc n1 (01.07–24.11), F = forward + live 25.11–04.12 (observation only). Money = engine net × 5; % of the 500 $ margin = $ / 5.
Rule per cell c1..c9, in BOTH A1 and A2: ΔΣ $ vs c0 > 0 AND max drawdown $ of the half ≤ 1.2 × c0 of the same half.
Yardstick for the skip cells c1 / c7: trades cut, stops cut with the hypergeometric P, $ per removed non-stop trade, excess over random removal, day-block CI per half.
"""
import csv
import datetime as dt
import json
import math
import os
import sys

import numpy as np
from scipy.stats import hypergeom

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
import cells_report as C  # noqa: E402  (TK-863; reads ROOT from argv[1])

T = C.T
ROOT = C.ROOT
HALF = C.HALF
CELLS = [f"c{i}" for i in range(10)]
REF = [f"d{i}" for i in range(10)]
NAMES = {"c0": "c0 base", "c1": "c1 ra4 + fu", "c2": "c2 e 0,25", "c3": "c3 e 0,35", "c4": "c4 slope V2", "c5": "c5 slope V11", "c6": "c6 n_bounce 1", "c7": "c7 session 00–04 + fu", "c8": "c8 w2 40", "c9": "c9 w2 30"}
NAMES.update({f"d{i}": NAMES[f"c{i}"].replace("c%d" % i, "d%d" % i) + " p=1" for i in range(10)})
FLAG = {"c1": "ra4", "c7": "s0004", "d1": "ra4", "d7": "s0004"}
STATIC = {"c1": (-28.7, 53.4), "c7": (101.2, -47.8), "c8": (22.7, 8.9), "c9": (45.3, 17.7)}  # step 1 (kb/task/TK-879/static1.md)
TZ = dt.timezone(dt.timedelta(hours=4))
SEED = 879


def when(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%d.%m %H:%M")


def month(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%Y-%m")


def ext(cell):
    """per trade key -> (level, fees × SCALE)."""
    out = {}
    runs = [(w, f"{ROOT}/hist/{w}/{cell}") for w, *_ in T.WIN] + [("fwd", f"{ROOT}/fwd/{cell}")]
    for w, run in runs:
        p = os.path.join(run, "short-trades.csv")
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p)):
            out[(w, r["sym"], int(r["sig_ms"]))] = (int(r["level"]), float(r["fees"]) * T.SCALE)
    return out


def meta_sum(cell, key):
    tot = None
    for w in [w for w, *_ in T.WIN] + ["fwd"]:
        p = f"{ROOT}/{'fwd' if w == 'fwd' else 'hist/' + w}/{cell}/meta.json"
        if os.path.exists(p):
            v = json.load(open(p))["short"].get(key)
            if v is not None:
                tot = v if tot is None else [a + b for a, b in zip(tot, v)]
    return tot


def wob(rr):
    return sum(r["pnl"] for r in rr) - max((r["pnl"] for r in rr), default=0.0)


def line(r):
    return f"{r['sym'][:-4]} {when(r['ent'])} {r['half']} {r['kind']} {r['pnl']:+.1f}"


def ci(delta, B=10000, seed=SEED):
    """circular block bootstrap by days (block ceil(n^(1/3))): 95 % interval of the SUM of the daily difference."""
    n = len(delta)
    b = max(1, math.ceil(n ** (1 / 3)))
    k = math.ceil(n / b)
    rng = np.random.default_rng(seed)
    st = rng.integers(0, n, size=(B, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = delta[idx.reshape(B, -1)[:, :n]].sum(axis=1)
    return float(np.percentile(sums, 2.5)), float(np.percentile(sums, 97.5))


def main():
    rows = {c: C.load_cell(c) for c in CELLS + REF if os.path.isdir(f"{ROOT}/fwd/{c}")}
    ex = {c: ext(c) for c in rows}
    idx = json.load(open(T.IDX))
    cc = {k: i for i, k in enumerate(idx["cols"])}
    page = {(t[cc["sym"]], t[cc["entry_ms"]]): t[cc["pnl"]] * T.SCALE for t in idx["trades"]}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in rows["c0"]}
    miss, extra = [k for k in page if k not in mine], [k for k in mine if k not in page]
    md = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"Gate c0 vs page «База 2,5 % · плечо 5»: page {len(page)} trades, c0 {len(mine)}, missing {len(miss)}, extra {len(extra)}, max |Δ$| {md:.2e}, Σ page {sum(page.values()):+.3f}, Σ c0 {sum(mine.values()):+.3f}")
    print("Filter statistics [candidates, dropped, no_key, no_value] (no_key must be 0):")
    for c in rows:
        if c in FLAG:
            print(f"- {c} ({FLAG[c]}): {C.meta_filter(c)}")
    for c in ("c1", "c7", "d1", "d7"):
        if c in rows:
            print(f"fu counters per run sum [level used up, no entry] ({c}): {meta_sum(c, 'fu_[level_used_up,no_entry]')}")
    print()
    for h, (s, e) in HALF.items():
        print(f"\n### {h} ({s} … {e})\n")
        for c in rows:
            rr = [r for r in rows[c] if h == "ALL" or r["half"] == h]
            st_ = C.stats(rr, s, e)
            print(f"- **{NAMES[c]}**: " + C.fmt(st_) + f" · Σ without the best trade {wob(rr):+.1f} · worst trade {min((r['pnl'] for r in rr), default=0):+.1f} $ ({min((r['pnl'] for r in rr), default=0) / T.MARGIN * 100:.1f} %) · loss per stop mean {np.mean([r['pnl'] for r in rr if r['kind'] == 'stop']) if any(r['kind'] == 'stop' for r in rr) else 0:+.1f} $")
    st = {(c, h): C.stats([r for r in rows[c] if h == "ALL" or r["half"] == h], *HALF[h]) for c in rows for h in ("A1", "A2", "F", "ALL")}

    print("\n### Rule per cell (ΔΣ $ vs c0 > 0 AND dd ≤ 1.2 × c0 in the same half, both A1 and A2)\n\n| cell | half | ΔΣ $ | static expectation (step 1) | dd $ (c0) | re-high max d (c0) | pass |\n|---|---|---|---|---|---|---|")
    passed = {}
    for c in CELLS[1:]:
        if c not in rows:
            continue
        ok_c = True
        for hi, h in enumerate(("A1", "A2")):
            s0, sc = st[("c0", h)], st[(c, h)]
            a = sc["tot"] - s0["tot"]
            ok = a > 0 and sc["dd"] <= 1.2 * s0["dd"] + C.EPS
            ok_c = ok_c and ok
            exp = f"{STATIC[c][hi]:+.1f}" if c in STATIC else "–"
            print(f"| {NAMES[c]} | {h} | {a:+.1f} | {exp} | {sc['dd']:.1f} ({s0['dd']:.1f}) | {sc['gmax']:.0f} ({s0['gmax']:.0f}) | {'yes' if ok else 'no'} |")
        passed[c] = ok_c
        for h in ("F", "ALL"):
            a = st[(c, h)]["tot"] - st[("c0", h)]["tot"]
            print(f"| {NAMES[c]} | {h} (info) | {a:+.1f} | – | {st[(c, h)]['dd']:.1f} ({st[('c0', h)]['dd']:.1f}) | Sharpe {st[(c, h)]['sharpe']:.2f} ({st[('c0', h)]['sharpe']:.2f}) | |")
    print("\nVerdict by the rule: " + "; ".join(f"{NAMES[c]} {'PASS' if passed[c] else 'FAIL'}" for c in passed) + ".")
    if "d0" in rows:
        print("\nReference p = 1 (not part of the rule): ΔΣ vs d0 A1 / A2 / F and dd per half\n")
        for i in range(1, 10):
            c = f"d{i}"
            if c in rows:
                print(f"- {NAMES[c]}: ΔΣ " + " / ".join(f"{h} {st[(c, h)]['tot'] - st[('d0', h)]['tot']:+.1f}" for h in ("A1", "A2", "F")) + " · dd " + " / ".join(f"{h} {st[(c, h)]['dd']:.1f} ({st[('d0', h)]['dd']:.1f})" for h in ("A1", "A2")))

    print("\n### Day-block CI of the engine ΔΣ per half (circular blocks ⌈n^{1/3}⌉ days, 10 000 draws, seed 879; paired by day)\n")
    for c in CELLS[1:]:
        if c not in rows:
            continue
        o = []
        for h in ("A1", "A2"):
            s, e = HALF[h]
            d0 = C.daily([r for r in rows["c0"] if r["half"] == h], s, e)
            dc = C.daily([r for r in rows[c] if r["half"] == h], s, e)
            lo, hi = ci(dc - d0)
            o.append(f"{h} {np.sum(dc - d0):+.1f} [{lo:+.0f}; {hi:+.0f}]")
        print(f"- {NAMES[c]}: " + " · ".join(o))

    # ---- yardstick for the skip cells + set differences for all cells
    k0 = {r["key"]: r for r in rows["c0"]}
    ft = C.ftab_rows()
    N0 = len(k0)
    K0 = sum(r["kind"] == "stop" for r in k0.values())
    mean_all = sum(r["pnl"] for r in k0.values()) / N0
    ns0 = [r["pnl"] for r in k0.values() if r["kind"] != "stop"]
    mean_ns = float(np.mean(ns0))
    print(f"\n### Yardstick (c0: {N0} trades, {K0} stops, mean {mean_all:+.2f} $/trade, non-stop mean {mean_ns:+.2f} $)\n")
    for c in CELLS[1:]:
        if c not in rows:
            continue
        kc = {r["key"] for r in rows[c]}
        rem = [k0[k] for k in k0 if k not in kc]
        new = [r for r in rows[c] if r["key"] not in k0]
        stops_rem = [r for r in rem if r["kind"] == "stop"]
        ns_rem = [r["pnl"] for r in rem if r["kind"] != "stop"]
        d_eng = sum(r["pnl"] for r in rows[c]) - sum(r["pnl"] for r in rows["c0"])
        o = [f"{NAMES[c]}: c0 trades not in the cell {len(rem)} ({100 * len(rem) / N0:.1f} %), Σ {sum(r['pnl'] for r in rem):+.1f} $, stops {len(stops_rem)} ({100 * len(stops_rem) / K0:.0f} % of {K0}) Σ {sum(r['pnl'] for r in stops_rem):+.1f}",
             f"cell trades not in c0 {len(new)} Σ {sum(r['pnl'] for r in new):+.1f} $ (stops {sum(r['kind'] == 'stop' for r in new)})", f"engine ΔΣ {d_eng:+.1f}"]
        if rem:
            o.append(f"hypergeometric P(X ≥ {len(stops_rem)}) {hypergeom.sf(len(stops_rem) - 1, N0, K0, len(rem)):.3f}")
            o.append(f"non-stop removed {len(ns_rem)}: {np.mean(ns_rem) if ns_rem else float('nan'):+.2f} $/trade vs {mean_ns:+.2f}")
            o.append(f"excess over random removal (ΔΣ + n × mean) {d_eng + len(rem) * mean_all:+.1f}")
        for h in ("A1", "A2", "F"):
            hk = [r for r in k0.values() if r["half"] == h]
            hr = [r for r in rem if r["half"] == h]
            Kh = sum(r["kind"] == "stop" for r in hk)
            kh = sum(r["kind"] == "stop" for r in hr)
            if hr and Kh:
                o.append(f"{h}: cut {len(hr)} of {len(hk)}, stops {kh} of {Kh} (P {hypergeom.sf(kh - 1, len(hk), Kh, len(hr)):.3f}, enrichment {(kh / len(hr)) / (Kh / len(hk)):.2f}×)")
        print("- " + " · ".join(o))
    print("\n### Removed, freed-slot trades, fu check (skip cells)\n")
    for c in ("c1", "c7"):
        if c not in rows:
            continue
        kc = {r["key"] for r in rows[c]}
        flag = FLAG[c]
        stat = {k for k in k0 if k in ft and C.num(ft[k][flag]) == 1}
        rem = {k for k in k0 if k not in kc}
        new = [r for r in rows[c] if r["key"] not in k0]
        rem_lv = {(k[1], ex["c0"][k][0]) for k in rem}
        same_level = [r for r in new if (r["sym"], ex[c][r["key"]][0]) in rem_lv]
        rr = [k0[k] for k in rem]
        stops = [r for r in rr if r["kind"] == "stop"]
        print(f"- **{c}**: removed {len(rem)} c0 trades (Σ {sum(r['pnl'] for r in rr):+.1f} $, stops {len(stops)} / {sum(r['pnl'] for r in stops):+.1f} $; static set {flag} = 1: {len(stat)}; overlap {len(stat & rem)}; removed outside the static set {len(rem - stat)}; static-set trades kept {len(stat - rem)}), "
              f"new trades through freed slots {len(new)} (Σ {sum(r['pnl'] for r in new):+.1f} $); **trades on the (coin, level) of a removed trade: {len(same_level)}**")
        for r in sorted(rr, key=lambda r: r["ent"]):
            print(f"    - removed {line(r)}{'' if (r['key'] in stat) else '  [outside the static set]'}")
        for r in sorted(new, key=lambda r: r["ent"]):
            print(f"    - new {line(r)} level {ex[c][r['key']][0]}" + ("  [same coin + level as a removed trade]" if r in same_level else ""))
        for k in sorted(stat - rem, key=lambda k: k0[k]["ent"]):
            print(f"    - static-set trade kept {line(k0[k])}")
        by = {}
        for r in rr:
            b = by.setdefault(r["sym"][:-4], [0, 0.0, 0])
            b[0] += 1
            b[1] += r["pnl"]
            b[2] += r["kind"] == "stop"
        print("    - removed by coin (n · Σ $ · stops): " + ", ".join(f"{k} {v[0]}·{v[1]:+.1f}·{v[2]}" for k, v in sorted(by.items(), key=lambda kv: kv[1][1])))
        print("    - removed wins ≥ 10 $: " + ", ".join(line(r) for r in sorted(rr, key=lambda r: r["ent"]) if r["pnl"] >= 10))
    print("\n### ΔΣ by month (GMT+4) per cell\n")
    for c in CELLS[1:]:
        if c not in rows:
            continue
        mon = {}
        for r in rows[c]:
            mon.setdefault(month(r["ent"]), [0.0, 0.0])[0] += r["pnl"]
        for r in k0.values():
            mon.setdefault(month(r["ent"]), [0.0, 0.0])[1] += r["pnl"]
        print(f"- {NAMES[c]}: " + ", ".join(f"{m} {v[0] - v[1]:+.1f}" for m, v in sorted(mon.items())))
    print("\n### Stops: loss per stop and worst, % of the 500 $ margin (c0 vs w2 cells)\n")
    for c in ("c0", "c8", "c9"):
        if c in rows:
            s = [r["pnl"] for r in rows[c] if r["kind"] == "stop"]
            print(f"- {NAMES[c]}: stops {len(s)} Σ {sum(s):+.1f} $, mean {np.mean(s):+.2f} $ ({np.mean(s) / T.MARGIN * 100:+.1f} %), worst {min(s):+.1f} $ ({min(s) / T.MARGIN * 100:+.1f} %); max dd ALL {st[(c, 'ALL')]['dd']:.1f} $ ({st[(c, 'ALL')]['dd'] / T.MARGIN * 100:.1f} % of margin)")
    print("\nTrial counter: ≈ 375 cells looked at before + 11 static looks (step 1) + the 10 engine cells of this run (c0 .. c9; d0 .. d9 are the p = 1 reference).")


if __name__ == "__main__":
    main()
