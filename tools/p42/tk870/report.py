#!/usr/bin/env python3
"""TK-870: report of the pre-registered run (Chronicle PS-…): H4 gate (`fu`) and H1 cells (`rm` / `rx`) — lev 5 money, A1 / A2 rule, what the run must show.

  python3 report.py /data/tk870/batch > report.md            (srv; venv python with numpy; imports cells_report.py / t60_report.py of TK-863 from the same directory)

Cells (engine runs hist/<w>/<cell>, fwd/<cell>): c0 base · f0 = TK-867 C1 (filter q1, `fu` off) · f1 = f0 + `fu=1` · m1 / m2 = `rm` 1 / 2, `rx` 0.06 % · d0 / d1 / d2 = c0 / m1 / m2 with p = 1 (reference, п. 44).
Halves: A1 = m01–m06 (entry days 01.01–30.06), A2 = wa wb wc n1 (01.07–24.11), F = forward + live 25.11–04.12 (observation only, never a part of a decision). Money = engine net × 5.
H1 rule per cell m1, m2, in BOTH A1 and A2: ΔΣ $ vs c0 > 0, max drawdown ≤ 1.2 × c0, stops count ≤ c0; H1 works if at least one cell passes. H4 gate: c0 = the page, no trade of f1 on the (coin, level) of a removed trade.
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
CELLS = ["c0", "f0", "f1", "m1", "m2"]
REF = ["d0", "d1", "d2"]
NAMES = {"c0": "C0 base", "f0": "F0 filter q1 (TK-867 C1, fu off)", "f1": "F1 filter q1 + fu=1", "m1": "M1 rm=1 rx=0.06 %", "m2": "M2 rm=2 rx=0.06 %",
         "d0": "D0 base p=1", "d1": "D1 rm=1 p=1", "d2": "D2 rm=2 p=1"}
TZ = dt.timezone(dt.timedelta(hours=4))
T7 = "/data/tk867/cells"


def when(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%d.%m %H:%M")


def ext(cell):
    """per trade: level and fees × SCALE (the money of the report is engine × 5)."""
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
    for w, *_ in T.WIN:
        p = f"{ROOT}/hist/{w}/{cell}/meta.json"
        if os.path.exists(p):
            v = json.load(open(p))["short"].get(key)
            tot = v if tot is None else [a + b for a, b in zip(tot, v)]
    p = f"{ROOT}/fwd/{cell}/meta.json"
    if os.path.exists(p):
        v = json.load(open(p))["short"].get(key)
        tot = v if tot is None else [a + b for a, b in zip(tot, v)]
    return tot


def order_events(cell):
    """rt order-log events of the cell: key (w, sym, sig_ms) -> list of (lot, event, type, note)."""
    ev = {}
    runs = [(w, f"{ROOT}/hist/{w}/{cell}") for w, *_ in T.WIN] + [("fwd", f"{ROOT}/fwd/{cell}")]
    for w, run in runs:
        p = os.path.join(run, "short-orders.csv")
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p)):
            if r["role"] == "rt":
                ev.setdefault((w, r["sym"], int(r["sig_ms"])), []).append((int(r["lot"]), r["event"], r["type"], r["note"]))
    return ev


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
    for c in ("f0", "f1"):
        print(f"- {c}: {C.meta_filter(c)}")
    print(f"fu counters per window sum [level used up, no entry] (f1): {meta_sum('f1', 'fu_[level_used_up,no_entry]')}")
    for c in ("m1", "m2", "d1", "d2"):
        if c in rows:
            print(f"rtm [filled, given up, other exit, standing at end, marketable on arrival] ({c}): {meta_sum(c, 'rtm_[filled,given_up,other_exit,standing_at_end,marketable]')}")
    print()
    for h, (s, e) in HALF.items():
        print(f"\n### {h} ({s} … {e})\n")
        for c in rows:
            rr = [r for r in rows[c] if h == "ALL" or r["half"] == h]
            fee = sum(ex[c][r["key"]][1] for r in rr if r["key"] in ex[c])
            print(f"- **{NAMES[c]}**: " + C.fmt(C.stats(rr, s, e)) + f" · fees {fee:.1f} $")
    st = {(c, h): C.stats([r for r in rows[c] if r["half"] == h], *HALF[h]) for c in rows for h in ("A1", "A2", "F")}

    # ---- H4 gate
    print("\n### H4 gate (`fu`)\n")
    k0 = {r["key"]: r for r in rows["c0"]}
    ft = C.ftab_rows()
    for c in ("f0", "f1"):
        kc = {r["key"] for r in rows[c]}
        stat = {k for k in k0 if k in ft and C.num(ft[k]["q1"]) == 1}
        rem = {k for k in k0 if k not in kc}
        new = [r for r in rows[c] if r["key"] not in k0]
        rem_lv = {(k[1], ex["c0"][k][0]) for k in rem}
        same_level = [r for r in new if (r["sym"], ex[c][r["key"]][0]) in rem_lv]
        re_coin = []
        for r in new:
            prev = [k0[k] for k in rem if k0[k]["sym"] == r["sym"] and 0 <= r["ent"] - k0[k]["ent"] <= 3_600_000]
            if prev:
                re_coin.append((r, max(prev, key=lambda x: x["ent"])))
        print(f"- **{c}**: removed {len(rem)} C0 trades (static cut set q1 = 1: {len(stat)}; overlap {len(stat & rem)}; removed outside the static set {len(rem - stat)}), new trades through freed slots {len(new)} "
              f"(Σ {sum(r['pnl'] for r in new):+.1f} $); same coin ≤ 60 min after a removed trade: {len(re_coin)}; **on the (coin, level) of a removed trade: {len(same_level)}**")
        for r in sorted(new, key=lambda r: r["ent"]):
            print(f"    - new {r['sym'][:-4]} {when(r['ent'])} {r['half']} {r['kind']} {r['pnl']:+.1f} level {ex[c][r['key']][0]}")
        for k in sorted(rem - stat, key=lambda k: k0[k]["ent"]):
            print(f"    - removed outside the static set: {k0[k]['sym'][:-4]} {when(k0[k]['ent'])} {k0[k]['half']} {k0[k]['kind']} {k0[k]['pnl']:+.1f}")
    rem0 = {k for k in k0 if k not in {r["key"] for r in rows["f0"]}}
    rem1 = {k for k in k0 if k not in {r["key"] for r in rows["f1"]}}
    print(f"\nremoved set f1 vs f0: only in f0 {len(rem0 - rem1)}, only in f1 {len(rem1 - rem0)}, common {len(rem0 & rem1)}")
    print("\n| half | ΔΣ f0 vs c0 | ΔΣ f1 vs c0 | ΔΣ f1 vs f0 | f0 n | f1 n | c0 n |\n|---|---|---|---|---|---|---|")
    for h in ("A1", "A2", "F"):
        print(f"| {h} | {st[('f0', h)]['tot'] - st[('c0', h)]['tot']:+.1f} | {st[('f1', h)]['tot'] - st[('c0', h)]['tot']:+.1f} | {st[('f1', h)]['tot'] - st[('f0', h)]['tot']:+.1f} | "
              f"{st[('f0', h)]['n']} | {st[('f1', h)]['n']} | {st[('c0', h)]['n']} |")
    print("(TK-867 model «the re-entries also removed»: C1 ΔΣ A1 +204.3, A2 +55.2.)")

    # ---- H1
    print("\n### H1 rule (`rm` / `rx`), per half: ΔΣ $ > 0, max dd ≤ 1.2 × C0, stops n ≤ C0\n\n| cell | half | ΔΣ $ | dd $ (C0) | stops n (C0) | pass |\n|---|---|---|---|---|---|")
    passed = {}
    for c in ("m1", "m2"):
        ok_c = True
        for h in ("A1", "A2"):
            s0, sc = st[("c0", h)], st[(c, h)]
            a = sc["tot"] - s0["tot"]
            ok = a > 0 and sc["dd"] <= 1.2 * s0["dd"] + C.EPS and sc["ns"] <= s0["ns"]
            ok_c = ok_c and ok
            print(f"| {NAMES[c]} | {h} | {a:+.1f} | {sc['dd']:.1f} ({s0['dd']:.1f}) | {sc['ns']} ({s0['ns']}) | {'yes' if ok else 'no'} |")
        passed[c] = ok_c
    print(f"\nH1 verdict: {'works (' + ', '.join(NAMES[c] for c in passed if passed[c]) + ' pass in A1 and A2)' if any(passed.values()) else 'does not work (no cell passes in both halves)'}")
    # paired-by-day bootstrap (descriptive, no Holm — outside the rule)
    print("\nDescriptive: paired-by-day block bootstrap p of H0 «ΔΣ ≤ −20 $» (circular blocks, 10 000, seed 870), not a part of the rule\n")
    for c in ("m1", "m2"):
        for h in ("A1", "A2"):
            s, e = HALF[h]
            d0 = C.daily([r for r in rows["c0"] if r["half"] == h], s, e)
            dc = C.daily([r for r in rows[c] if r["half"] == h], s, e)
            p, b = C.boot_p(dc - d0, seed=870)
            print(f"- {NAMES[c]} {h}: ΔΣ {np.sum(dc - d0):+.1f} $, p {p:.4f} (block {b})")
    # what changed per trade: legs by kind, fees, the fate of the maker orders
    print("\n### Exit kinds, fees and the fate of the maker orders (all halves)\n")
    for c in ("c0", "m1", "m2"):
        kinds = {}
        for r in rows[c]:
            kinds.setdefault(r["kind"], [0, 0.0])
            kinds[r["kind"]][0] += 1
            kinds[r["kind"]][1] += r["pnl"]
        print(f"- {NAMES[c]}: " + ", ".join(f"{k} {v[0]}·{v[1]:+.1f}" for k, v in sorted(kinds.items())) + f"; fees {sum(ex[c][r['key']][1] for r in rows[c]):.1f} $")
    for c in ("m1", "m2"):
        ev = order_events(c)
        c0 = {r["key"]: r for r in rows["c0"]}
        cl = {r["key"]: r for r in rows[c]}
        cnt = {"given up": [0, 0.0], "other exit": [0, 0.0], "marketable": [0, 0.0], "filled": [0, 0.0]}
        for k, evs in ev.items():
            if k not in cl or k not in c0:
                continue
            notes = {n for (_, e, _, n) in evs if e == "cancel"}
            fill = any(e == "fill" and ty == "limit" for (_, e, ty, _) in evs)
            for n in notes & set(cnt):
                cnt[n][0] += 1
                cnt[n][1] += cl[k]["pnl"] - c0[k]["pnl"]
            if fill:
                cnt["filled"][0] += 1
                cnt["filled"][1] += cl[k]["pnl"] - c0[k]["pnl"]
        print(f"- {NAMES[c]}: trades with a maker order — " + "; ".join(f"{n} {v[0]} (trade Δ$ vs C0 {v[1]:+.1f})" for n, v in cnt.items())
              + f" (a trade with two lots counts once per outcome; Δ$ of the whole trade against the same trade in C0; trades in both cells only)")
    new_m = {c: [r for r in rows[c] if r["key"] not in {x["key"] for x in rows["c0"]}] for c in ("m1", "m2")}
    gone_m = {c: [r for r in rows["c0"] if r["key"] not in {x["key"] for x in rows[c]}] for c in ("m1", "m2")}
    for c in ("m1", "m2"):
        print(f"- {NAMES[c]}: trades not in C0 {len(new_m[c])} (Σ {sum(r['pnl'] for r in new_m[c]):+.1f}), C0 trades missing {len(gone_m[c])} (Σ {sum(r['pnl'] for r in gone_m[c]):+.1f}) — portfolio ripple of the later exits")
    print("\nStatic expectation from the causes (tape, no portfolio): upper bound +31.5 $ (A1 +15.3 / A2 +16.2); at rm=1 rx=0.06 % see causes4 report.")
    print("\nTrial counter: the H1 / H4 cells of this run = 5 engine cells + 3 reference cells (p = 1); the earlier looks at these data: see the card.")


if __name__ == "__main__":
    main()
