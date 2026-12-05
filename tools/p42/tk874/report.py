#!/usr/bin/env python3
"""TK-874: report of the pre-registered run (Chronicle PS-…): hot last hour in a quiet coin — cells C0 base · C1 H1 + fu · C2 H1 without fu · C3 H2 + fu · C4 TK-867 N1 + fu (p = 3), d0..d3 = the same with p = 1 (reference).

  python3 report.py /data/tk874/batch > report.md            (srv; venv python with numpy; imports cells_report.py / t60_report.py of TK-863 from the tk863 directory next to it or from CODE)

Halves: A1 = m01–m06 (entry days 01.01–30.06), A2 = wa wb wc n1 (01.07–24.11), F = forward + live 25.11–04.12 (observation only, never a part of a decision). Money = engine net × 5; % of the 500 $ margin = $ / 5.
Rule per cell C1 / C2 / C3 / C4, in BOTH A1 and A2: ΔΣ $ vs C0 > 0 AND max drawdown $ of the half ≤ 1.2 × C0 of the same half. H1 works if C1 passes, N1 (C4 = TK-867 C1 + fu) if C4 passes. A finding is written only if a cell passes.
fu check (C1 / C3): no trade of the cell on the (coin, level) of a candidate that the filter removed (the skip consumes the level); the same count for C2 (fu off) is the leak the key closes.
"""
import csv
import datetime as dt
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
import cells_report as C  # noqa: E402  (TK-863; reads ROOT from argv[1])

T = C.T
ROOT = C.ROOT
HALF = C.HALF
CELLS = ["c0", "c1", "c2", "c3", "c4"]
REF = ["d0", "d1", "d2", "d3", "d4"]
NAMES = {"c0": "C0 base", "c1": "C1 H1 + fu", "c2": "C2 H1 (fu off)", "c3": "C3 H2 + fu", "c4": "C4 TK-867 N1 + fu", "d0": "D0 base p=1", "d1": "D1 H1 + fu p=1", "d2": "D2 H1 (fu off) p=1", "d3": "D3 H2 + fu p=1", "d4": "D4 N1 + fu p=1"}
FLAG = {"c1": "h1", "c2": "h1", "c3": "h2", "c4": "q1", "d1": "h1", "d2": "h1", "d3": "h2", "d4": "q1"}
STATIC = {"c1": (250.6, 140.7, 73.6), "c2": (178.5, 68.5, 73.6), "c3": (269.8, 112.6, 118.9), "c4": (float("nan"), 204.3, 55.2)}  # c4: the TK-870 f1 run (no prereg), not a static replay
TZ = dt.timezone(dt.timedelta(hours=4))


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


def main():
    rows = {c: C.load_cell(c) for c in CELLS + REF if os.path.isdir(f"{ROOT}/fwd/{c}")}
    ex = {c: ext(c) for c in rows}
    idx = json.load(open(T.IDX))
    cc = {k: i for i, k in enumerate(idx["cols"])}
    page = {(t[cc["sym"]], t[cc["entry_ms"]]): t[cc["pnl"]] * T.SCALE for t in idx["trades"]}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in rows["c0"]}
    miss, extra = [k for k in page if k not in mine], [k for k in mine if k not in page]
    md = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"Gate C0 vs page «База 2,5 % · плечо 5»: page {len(page)} trades, C0 {len(mine)}, missing {len(miss)}, extra {len(extra)}, max |Δ$| {md:.2e}, Σ page {sum(page.values()):+.3f}, Σ C0 {sum(mine.values()):+.3f}")
    print("Filter statistics [candidates, dropped, no_key, no_value] (no_key must be 0):")
    for c in rows:
        if c in FLAG:
            print(f"- {c} ({FLAG[c]}): {C.meta_filter(c)}")
    for c in ("c1", "c3", "c4", "d1", "d3", "d4"):
        if c in rows:
            print(f"fu counters per run sum [level used up, no entry] ({c}): {meta_sum(c, 'fu_[level_used_up,no_entry]')}")
    print()
    for h, (s, e) in HALF.items():
        print(f"\n### {h} ({s} … {e})\n")
        for c in rows:
            rr = [r for r in rows[c] if h == "ALL" or r["half"] == h]
            print(f"- **{NAMES[c]}**: " + C.fmt(C.stats(rr, s, e)) + f" · Σ without the best trade {wob(rr):+.1f}")
    st = {(c, h): C.stats([r for r in rows[c] if h == "ALL" or r["half"] == h], *HALF[h]) for c in rows for h in ("A1", "A2", "F", "ALL")}

    print("\n### Rule per cell (ΔΣ $ vs C0 > 0 AND dd ≤ 1.2 × C0 in the same half, both A1 and A2)\n\n| cell | half | ΔΣ $ | static expectation | dd $ (C0) | pass |\n|---|---|---|---|---|---|")
    passed = {}
    for c in ("c1", "c2", "c3", "c4"):
        ok_c = True
        for hi, h in enumerate(("A1", "A2")):
            s0, sc = st[("c0", h)], st[(c, h)]
            a = sc["tot"] - s0["tot"]
            ok = a > 0 and sc["dd"] <= 1.2 * s0["dd"] + C.EPS
            ok_c = ok_c and ok
            print(f"| {NAMES[c]} | {h} | {a:+.1f} | {STATIC[c][1 + hi]:+.1f} | {sc['dd']:.1f} ({s0['dd']:.1f}) | {'yes' if ok else 'no'} |")
        passed[c] = ok_c
        a = st[(c, "ALL")]["tot"] - st[("c0", "ALL")]["tot"]
        print(f"| {NAMES[c]} | ALL (info) | {a:+.1f} | {STATIC[c][0]:+.1f} | {st[(c, 'ALL')]['dd']:.1f} ({st[('c0', 'ALL')]['dd']:.1f}) | Sharpe {st[(c, 'ALL')]['sharpe']:.2f} ({st[('c0', 'ALL')]['sharpe']:.2f}) |")
    print("\nVerdict by the rule: " + "; ".join(f"{NAMES[c]} {'PASS' if passed[c] else 'FAIL'}" for c in passed)
          + f". H1 (C1): {'works' if passed['c1'] else 'does not work'}; N1 (C4): {'works' if passed['c4'] else 'does not work'}.")
    if all(("d0" in rows, "d1" in rows)):
        print("\nReference p = 1 (not part of the rule): ΔΣ vs D0 A1 / A2 / F and dd per half\n")
        for c in ("d1", "d2", "d3", "d4"):
            if c in rows:
                print(f"- {NAMES[c]}: ΔΣ " + " / ".join(f"{h} {st[(c, h)]['tot'] - st[('d0', h)]['tot']:+.1f}" for h in ("A1", "A2", "F")) + " · dd " + " / ".join(f"{h} {st[(c, h)]['dd']:.1f} ({st[('d0', h)]['dd']:.1f})" for h in ("A1", "A2")))

    print("\nDescriptive: paired-by-day block bootstrap p of H0 «ΔΣ ≤ −20 $» (circular blocks, 10 000, seed 874), not a part of the rule\n")
    for c in ("c1", "c2", "c3", "c4"):
        for h in ("A1", "A2"):
            s, e = HALF[h]
            d0 = C.daily([r for r in rows["c0"] if r["half"] == h], s, e)
            dc = C.daily([r for r in rows[c] if r["half"] == h], s, e)
            p, b = C.boot_p(dc - d0, seed=874)
            print(f"- {NAMES[c]} {h}: ΔΣ {np.sum(dc - d0):+.1f} $, p {p:.4f} (block {b})")

    # ---- removed, freed-slot trades, fu check
    print("\n### Removed and freed-slot trades, fu check\n")
    k0 = {r["key"]: r for r in rows["c0"]}
    ft = C.ftab_rows()
    for c in ("c1", "c2", "c3", "c4"):
        kc = {r["key"] for r in rows[c]}
        flag = FLAG[c]
        stat = {k for k in k0 if k in ft and C.num(ft[k][flag]) == 1}
        rem = {k for k in k0 if k not in kc}
        new = [r for r in rows[c] if r["key"] not in k0]
        rem_lv = {(k[1], ex["c0"][k][0]) for k in rem}
        same_level = [r for r in new if (r["sym"], ex[c][r["key"]][0]) in rem_lv]
        re_coin = []
        for r in new:
            prev = [k0[k] for k in rem if k0[k]["sym"] == r["sym"] and 0 <= r["ent"] - k0[k]["ent"] <= 3_600_000]
            if prev:
                re_coin.append((r, max(prev, key=lambda x: x["ent"])))
        rr = [k0[k] for k in rem]
        stops = [r for r in rr if r["kind"] == "stop"]
        print(f"- **{c}**: removed {len(rem)} C0 trades (Σ {sum(r['pnl'] for r in rr):+.1f} $, stops {len(stops)} / {sum(r['pnl'] for r in stops):+.1f} $; static set {flag} = 1: {len(stat)}; overlap {len(stat & rem)}; removed outside the static set {len(rem - stat)}; "
              f"static-set trades kept {len(stat - rem)}), new trades through freed slots {len(new)} (Σ {sum(r['pnl'] for r in new):+.1f} $); same coin ≤ 60 min after a removed trade {len(re_coin)}; "
              f"**trades on the (coin, level) of a removed trade: {len(same_level)}**")
        for r in sorted((k0[k] for k in rem), key=lambda r: r["ent"]):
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
        mon = {}
        for r in k0.values():
            mon.setdefault(month(r["ent"]), [0.0, 0.0])
        for r in rows[c]:
            mon.setdefault(month(r["ent"]), [0.0, 0.0])[0] += r["pnl"]
        for r in k0.values():
            mon[month(r["ent"])][1] += r["pnl"]
        print("    - ΔΣ by month (GMT+4): " + ", ".join(f"{m} {v[0] - v[1]:+.1f}" for m, v in sorted(mon.items())))
        rest = [r for r in rows["c0"] if r["key"] not in rem]
        print(f"    - stop share: removed {len(stops)} of {len(rr)}, kept {sum(r['kind'] == 'stop' for r in rest)} of {len(rest)}")

    rem4 = {k for k in k0 if k not in {r["key"] for r in rows["c4"]}}
    rem1 = {k for k in k0 if k not in {r["key"] for r in rows["c1"]}}

    def sm(ks):
        return f"{len(ks)} · Σ {sum(k0[k]['pnl'] for k in ks):+.1f} $ (stops {sum(k0[k]['kind'] == 'stop' for k in ks)}; A1 {sum(k0[k]['pnl'] for k in ks if k0[k]['half'] == 'A1'):+.1f}, A2 {sum(k0[k]['pnl'] for k in ks if k0[k]['half'] == 'A2'):+.1f})"
    print(f"\nOverlap of the removed C0 trades, C4 vs C1: common {sm(rem4 & rem1)}; only C4 {sm(rem4 - rem1)}; only C1 {sm(rem1 - rem4)}; C4 total {sm(rem4)}; C1 total {sm(rem1)}")
    for k in sorted(rem4 & rem1, key=lambda k: k0[k]["ent"]):
        print(f"    - common {line(k0[k])}")
    print("\nTrial counter: ≈ 370 cells looked at before (executor ≈ 302 + critic ≈ 70) + the 5 engine cells of this run (C0 .. C4; D0 .. D4 are the p = 1 reference).")


if __name__ == "__main__":
    main()
