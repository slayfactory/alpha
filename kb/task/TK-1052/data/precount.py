#!/usr/bin/env python3
"""TK-1052 pre-run counts (stored rows only, no engine run, no tick read, no strategy rule): the no-burst-in-60-s set of TK-1044 BT1 as an EXIT lever.
Inputs (all committed): kb/task/TK-1003/data/rows.csv (base x_e25_cn, K0N + e, 615 first-come trades, 16 months), kb/task/TK-1026/data/trades.csv (own-life and raw 24 h
price extremes = MFE / MAE), kb/task/TK-1044/data/probe/{bt_rows.csv, scores_tape.csv, cuts.json} (master: fire flag + delay of BT1, BURST(D), frozen B2 cut).
Money = `pct` = % of the deposit at position = deposit, no leverage; pp a month = sum % / 16 (2025: / 5, 2026: / 11).
  python kb/task/TK-1052/data/precount.py stage0 > cuts52.log   (label-blind: the rank cuts of BURST(D) at q = 20 / 30 / 40 %, writes cuts52.json, prints its sha256)
  python kb/task/TK-1052/data/precount.py stage1 > precount.md  (joins the outcomes; run only after stage0's cuts52.json is committed)
"""
import csv
import hashlib
import json
import math
import os
import sys
from collections import defaultdict

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = "kb/task/TK-1003/data/rows.csv"
MFE = "kb/task/TK-1026/data/trades.csv"
INP = "kb/task/TK-1044/data/probe"  # TK-1044 on master (8756deeb9); the v1 copies in data/inputs/ are dropped
LAST = "2026-11-13"
M = {"all": 16.0, "2025": 5.0, "2026": 11.0}


def load_scores():
    return {r["id"]: r for r in csv.DictReader(open(os.path.join(INP, "scores_tape.csv")))}


def rank_cut(vals, q):
    """The TK-1044 rule: k = round(q * n) rows at or beyond the k-th ranked value, ties included; the cut is that value (high side)."""
    v = np.sort(np.array(vals, float))[::-1]
    k = int(np.floor(q * len(v) + 0.5))
    return float(v[k - 1]), k


def stage0():
    sc = load_scores()
    vals = [float(r["burst"]) for r in sc.values() if r["tape_ok"] == "1" and r["burst"] != ""]
    out = {"n": len(vals), "rule": "BURST(t) >= cut; cut = k-th highest BURST(D) of the pooled label-blind marginal, k = floor(q n + 0.5), ties included (TK-1044 cuts44.py rule)"}
    for q in (0.2, 0.3, 0.4):
        c, k = rank_cut(vals, q)
        out[f"q{int(q * 100)}"] = {"cut": c, "k": k, "n_ge_cut": int(sum(1 for x in vals if x >= c))}
    b2 = json.load(open(os.path.join(INP, "cuts.json")))["B2"]["cut"]
    out["check_B2_equals_q30"] = abs(out["q30"]["cut"] - b2) < 1e-12
    p = os.path.join(HERE, "cuts52.json")
    open(p, "w", newline="\n").write(json.dumps(out, indent=1, sort_keys=True) + "\n")
    print(json.dumps(out, indent=1, sort_keys=True))
    print("sha256", hashlib.sha256(open(p, "rb").read()).hexdigest())


def fmt(x, d=2):
    return f"{x:+.{d}f}"


def cls(r):
    return "stop" if r["cl"] == "stop" else ("small" if r["p"] <= 0 else "win")


def stage1():
    sc = load_scores()
    fire = {r["id"]: r for r in csv.DictReader(open(os.path.join(INP, "bt_rows.csv")))}
    mfe = {(r["sym"], r["sig"]): r for r in csv.DictReader(open(MFE))}
    rows = [r for r in csv.DictReader(open(SRC)) if r["cell"] == "K0N" and r["fc"] == "1" and r["day"] <= LAST]
    for r in rows:
        r["p"] = float(r["pct"]); r["mo"] = r["day"][:7]; r["yr"] = r["day"][:4]
        r["id"] = f'{r["sym"]}_{r["sig"]}'
        r["ent_i"], r["ext_i"], r["sig_i"] = int(r["ent"]), int(r["ext"]), int(r["sig"])
        r["fire"] = int(fire[r["id"]]["fire"]); r["delay"] = float(fire[r["id"]]["delay"]) / 1000.0 if fire[r["id"]]["delay"] != "" else float("inf"); r["burst"] = float(sc[r["id"]]["burst"]) if sc[r["id"]]["burst"] != "" else float("nan")
        r["c"] = cls(r)
        r["hold_s"] = (r["ext_i"] - r["sig_i"]) / 1000.0
        x = mfe[(r["sym"], r["sig"])]
        e8 = float(x["e8"])
        r["mae"] = max(0.0, (float(x["life_pmax"]) - e8) / e8 * 100); r["mfe"] = max(0.0, (e8 - float(x["life_pmin"])) / e8 * 100)
        r["mae24"] = max(0.0, (float(x["h24_pmax"]) - e8) / e8 * 100); r["mfe24"] = max(0.0, (e8 - float(x["h24_pmin"])) / e8 * 100)
        r["h24ok"] = x["h24_full"] == "1"
        r["tmax_s"] = float(x["life_tmax"]) * 60.0
    n = len(rows)
    b2 = json.load(open(os.path.join(INP, "cuts.json")))["B2"]["cut"]
    nf = [r for r in rows if r["fire"] == 0]
    fi = [r for r in rows if r["fire"] == 1]
    print(f"# TK-1052 pre-run counts (stored rows, no run, no tick read): the no-burst-in-60-s set of TK-1044 BT1 as an exit lever\n")
    print(f"Base `x_e25_cn` (K0N + e, stop 2,5 %), {n} trades, 16 months; money = % of the deposit, position = deposit, no leverage; pp a month = Σ / 16 (2025 / 5, 2026 / 11). Burst cut = B2 of TK-1044 `cuts.json` = {b2:.4f} (top 30 % of BURST(D)).\n")

    def sums(xs):
        s = {c: (sum(1 for r in xs if r["c"] == c), sum(r["p"] for r in xs if r["c"] == c)) for c in ("stop", "small", "win")}
        return s, sum(r["p"] for r in xs)

    def line(name, xs):
        s, t = sums(xs)
        return (f"| {name} | {len(xs)} | {s['stop'][0]} · {fmt(s['stop'][1])} | {s['small'][0]} · {fmt(s['small'][1])} | {s['win'][0]} · {fmt(s['win'][1])} | {fmt(t)} | {fmt(t / 16)} |")

    print("## A. Sets by BT1 fire flag (fire = a seller burst ≥ the B2 cut at some print in (D, D + 60 s]); base outcomes, n · Σ % of the deposit\n")
    print("| set | n | stops n · % | small minuses n · % | wins n · % | NET % | pp a month |\n|---|---|---|---|---|---|---|")
    print(line("all 615 (base)", rows)); print(line("no-burst (fire = 0)", nf)); print(line("fired (fire = 1)", fi))
    for y in ("2025", "2026"):
        print(line(f"no-burst {y}", [r for r in nf if r["yr"] == y]))
    ns, nt = sums(nf); a, at = sums(rows)
    print(f"\nStop enrichment of the no-burst set: stops {ns['stop'][0]} of {len(nf)} = {100 * ns['stop'][0] / len(nf):.1f} % vs {100 * a['stop'][0] / n:.1f} % of all = {(ns['stop'][0] / len(nf)) / (a['stop'][0] / n):.2f}×; the set holds {100 * len(nf) / n:.1f} % of the trades, {100 * ns['stop'][0] / a['stop'][0]:.1f} % of the stops, {100 * ns['stop'][1] / a['stop'][1]:.1f} % of the stop money.\n")
    hi = [r for r in rows if r["burst"] >= b2]
    print(f"BURST(D) ≥ cut: {len(hi)} rows, of which fire = 1: {sum(r['fire'] for r in hi)}; BURST(D) < cut: {n - len(hi)} rows, of which fire = 0 (the no-burst set): {sum(1 for r in rows if r['burst'] < b2 and r['fire'] == 0)} (the burst already at D covers the set's complement mostly; the lever reads «no acceleration AFTER D» only on the low-BURST(D) rows).\n")

    print("## B. Which trades are still open at D + N (a market exit at D + N exists only for them); N = 30 / 60 / 120 s; classes of the BASE outcome; the reachable-set test: stop share of the open no-burst set vs the open fired set (Fisher exact, one-sided: no-burst higher)\n")
    print("| N s | open all | open no-burst | stops | small minuses | wins | Σ base % of the open no-burst | mean per trade % | stops share no-burst-open | stops share fired-open | stops share all-open | enrichment vs fired-open | Fisher p |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    openset = {}
    firedset = {}
    for N in (30, 60, 120):
        oa = [r for r in rows if r["hold_s"] > N + 0.004]
        if N == 120:
            print(f"| {N} | {len(oa)} | не посчитано (BT1 flags only to 60 s; R1) | | | | | | | | | | |")
            continue
        # NB(N) = no burst by D + N: fire == 0 or the first burst print came later than N s after D (stored delay, ms); the 60-s flag alone is right only at N = 60 (FIX 1)
        on = [r for r in oa if r["fire"] == 0 or r["delay"] > N]
        of_ = [r for r in oa if r["fire"] == 1 and r["delay"] <= N]
        openset[N] = on; firedset[N] = of_
        s, t = sums(on); sa, _ = sums(oa); sf, tf = sums(of_)
        sh_n = s["stop"][0] / len(on); sh_a = sa["stop"][0] / len(oa); sh_f = sf["stop"][0] / len(of_)
        k1, n1, k2, n2 = s["stop"][0], len(on), sf["stop"][0], len(of_)
        K, NN = k1 + k2, n1 + n2
        pv = sum(math.comb(K, j) * math.comb(NN - K, n1 - j) for j in range(k1, min(K, n1) + 1)) / math.comb(NN, n1)
        print(f"| {N} | {len(oa)} | {len(on)} | {s['stop'][0]} · {fmt(s['stop'][1])} | {s['small'][0]} · {fmt(s['small'][1])} | {s['win'][0]} · {fmt(s['win'][1])} | {fmt(t)} | {fmt(t / len(on), 3)} | {100 * sh_n:.1f} % | {100 * sh_f:.1f} % ({len(of_)} open, Σ {fmt(tf)}) | {100 * sh_a:.1f} % | {sh_n / sh_f:.2f}× vs fired-open, {sh_n / sh_a:.2f}× vs all-open (the action null) | {pv:.2f} |")
    print("\nOpen no-burst set NB(N) by year (2025 / 2026; the «мало сделок» rule is < 20 affected setups a year): " + "; ".join(f"N = {N}: {sum(1 for r in openset[N] if r['yr'] == '2025')} / {sum(1 for r in openset[N] if r['yr'] == '2026')}, stops {sum(1 for r in openset[N] if r['yr'] == '2025' and r['c'] == 'stop')} / {sum(1 for r in openset[N] if r['yr'] == '2026' and r['c'] == 'stop')}" for N in (30, 60)) + "; N = 120: не посчитано (flags only to 60 s; R1)")
    print("\n**Split by BURST(D) (critic FIX 7): the tape inside low-BURST(D) is the set the lever acts on; the high-BURST(D) rows fire at the first print, so those still open at D + N are the stop-richest group.** Open at D + N, base classes:\n")
    print("| N s | group | n | stops | stop share | Σ base % | ratio vs the other low-BURST(D) group |\n|---|---|---|---|---|---|---|")
    for N in (30, 60):
        oa = [r for r in rows if r["hold_s"] > N + 0.004]
        lo_nb = [r for r in openset[N] if r["burst"] < b2]
        lo_fa = [r for r in firedset[N] if r["burst"] < b2]
        hi_o = [r for r in firedset[N] if r["burst"] >= b2]  # 1 more high-BURST(D) row at N = 60 has no burst at all (sits in the no-burst set, not in low-BURST(D))
        sh = lambda xs: sum(1 for r in xs if r["c"] == "stop") / len(xs)
        for nm, xs, rt in (("low-BURST(D), no burst by D + N", lo_nb, f"{sh(lo_nb) / sh(lo_fa):.2f}×"), ("low-BURST(D), burst AFTER D (fired-after-D)", lo_fa, ""), ("high-BURST(D), fired at the break, still open", hi_o, "")):
            print(f"| {N} | {nm} | {len(xs)} | {sum(1 for r in xs if r['c'] == 'stop')} | {100 * sh(xs):.1f} % | {fmt(sum(r['p'] for r in xs))} | {rt} |")
    print("\nReading: against ALL open trades (the action: a random exit) the no-burst set is ≈ 0,97× (N = 60); inside low-BURST(D) (the tape) it is 1,45× (N = 60) / 1,55× (N = 30). Both are true, they answer different questions: the high-BURST(D) open rows are just as stop-rich, so the action null does not see the tape's information.\n")
    o120 = [r for r in rows if r["hold_s"] > 120.004]
    print(f"All base trades open at D + 120 s: {len(o120)}, Σ base {fmt(sum(r['p'] for r in o120))} % = {fmt(sum(r['p'] for r in o120) / 16)} pp a month; the trades closed within 120 s: {n - len(o120)}, Σ {fmt(sum(r['p'] for r in rows if r['hold_s'] <= 120.004))} % (where the base money is made). Never-errs oracle on the stops open at D + 60 s (exit at 0 only the stops): +{-sum(r['p'] for r in openset[60] if r['c'] == 'stop'):.2f} % = +{-sum(r['p'] for r in openset[60] if r['c'] == 'stop') / 16:.2f} pp a month.")
    print("\n0-price proxy (NOT a ceiling or a bound; critic FIX 2): an exit at the ENTRY price (0 %, fee ignored) of every open no-burst trade changes NET by −Σ base % of the open no-burst set (column above), pp a month = that / 16; the D + N price can move the real exit either way (wins keep part of the gain, stops under water lose part of the saving), the run reads it.\n")

    print("## C. The open no-burst set at N = 60: long wins vs stops (base outcome)\n")
    on = openset[60]
    wins = sorted([r for r in on if r["c"] == "win"], key=lambda r: -r["p"])
    print("| class | n | Σ % | mean % | median hold min (hold ≥ 10 min n) |\n|---|---|---|---|---|")
    for c, nm in (("stop", "stops"), ("small", "small minuses"), ("win", "wins")):
        xs = [r for r in on if r["c"] == c]
        if xs:
            print(f"| {nm} | {len(xs)} | {fmt(sum(r['p'] for r in xs))} | {fmt(np.mean([r['p'] for r in xs]), 3)} | {np.median([r['hold_s'] for r in xs]) / 60:.1f} ({sum(1 for r in xs if r['hold_s'] >= 600)}) |")
    print("\nWins of the open no-burst set by size (% of deposit): " + " · ".join(f"{lo}–{hi_}: n {sum(1 for r in wins if lo <= r['p'] < hi_)} Σ {fmt(sum(r['p'] for r in wins if lo <= r['p'] < hi_))}" for lo, hi_ in ((0, 0.2), (0.2, 0.5), (0.5, 1.0), (1.0, 99))))
    allw = sorted([r for r in rows if r["c"] == "win"], key=lambda r: -r["p"])
    top = allw[:20]
    print(f"\nLong wins named: base wins with hold ≥ 10 min = {sum(1 for r in allw if r['hold_s'] >= 600)} (Σ {fmt(sum(r['p'] for r in allw if r['hold_s'] >= 600))}), of them in the open no-burst set (N = 60): {sum(1 for r in wins if r['hold_s'] >= 600)} (Σ {fmt(sum(r['p'] for r in wins if r['hold_s'] >= 600))}); top 20 base wins (Σ {fmt(sum(r['p'] for r in top))}) in the open no-burst set: {sum(1 for r in top if r in on)} (Σ {fmt(sum(r['p'] for r in top if r in on))}); largest win in the set {wins[0]['p']:+.2f} %.\n")
    sp = sorted([r for r in on if r["c"] == "stop"], key=lambda r: r["hold_s"])
    print("Stops of the open no-burst set (N = 60), hold s: " + ", ".join(f"{r['hold_s']:.0f}" for r in sp) + f"; stops in the no-burst set that end before 60 s: {sum(1 for r in nf if r['c'] == 'stop' and r['hold_s'] <= 60.004)} (not reachable by an exit at D + 60 s).\n")

    print("## D. Open no-burst set by month (N = 60): the 0-price proxy −Σ base % (an exit at the entry price), pp a month = Σ / 16\n")
    print("| month | open no-burst n | stops | Σ base % | proxy % |\n|---|---|---|---|---|")
    mons = sorted({r["mo"] for r in rows}); cm = []
    for m in mons:
        xs = [r for r in on if r["mo"] == m]
        s_ = sum(r["p"] for r in xs); cm.append(-s_)
        print(f"| {m} | {len(xs)} | {sum(1 for r in xs if r['c'] == 'stop')} | {fmt(s_)} | {fmt(-s_)} |")
    cm = np.array(cm)
    print(f"\nMonths with proxy ≥ 0: {int((cm >= 0).sum())} of {len(cm)}; worst month {cm.min():+.2f} %; best month {cm.max():+.2f} %; worst 3 consecutive {min(cm[i:i + 3].sum() for i in range(len(cm) - 2)):+.2f} %; by quarter of the entry: " + "; ".join(f"{q}: {fmt(-sum(r['p'] for r in on if (r['yr'] + 'Q' + str((int(r['mo'][5:7]) - 1) // 3 + 1)) == q))}" for q in sorted({r['yr'] + 'Q' + str((int(r['mo'][5:7]) - 1) // 3 + 1) for r in on})) + "\n")
    y25 = -sum(r["p"] for r in on if r["yr"] == "2025"); y26 = -sum(r["p"] for r in on if r["yr"] == "2026"); sn = -sum(r["p"] for r in on if r["mo"] in ("2025-09", "2025-10", "2025-11"))
    print(f"Proxy by year (critic FIX 2): 2025 {fmt(y25)} % (5 months; Sep–Nov alone {fmt(sn)} %), 2026 {fmt(y26)} % (11 months); pooled {fmt(y25 + y26)} % = {fmt((y25 + y26) / 16)} pp a month. At the proxy H1 already fails «Δ > 0 in both years».\n")
    sl = sorted(on, key=lambda r: r["p"])
    print(f"Proxy without its 3 largest stops: {fmt(-sum(r['p'] for r in on) - sum(-r['p'] for r in sl[:3]))} % (the 3 largest stops carry {fmt(sum(-r['p'] for r in sl[:3]))} %); by coin: {len({r['sym'] for r in on})} coins, the 3 coins with the most stop money: " + ", ".join(f"{k} {fmt(-v)}" for k, v in sorted(((s, sum(r['p'] for r in on if r['sym'] == s)) for s in {r['sym'] for r in on}), key=lambda t: t[1])[:3]) + "\n")

    print("## E. MFE / MAE (МПП / МПУ, В-293): no-burst vs fired vs all; % of the entry fill, a short: MAE = max rise, MFE = max fall; own life (the exit rules on, censored at the 2,5 % stop) and raw 24 h (no stop, no take; trades with a full 24 h window)\n")
    print("| set | n | own MAE mean | own MFE mean | MAE ≥ 1 % share | MFE ≥ 1 % share | 24 h MAE mean | 24 h MFE mean | MFE / MAE 24 h | 24 h MAE ≥ 6 % share | 24 h MFE ≥ 6 % share |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for nm, xs in (("no-burst", nf), ("fired", fi), ("all", rows), ("open no-burst N=60", on)):
        z = [r for r in xs if r["h24ok"]]
        print(f"| {nm} | {len(xs)} | {np.mean([r['mae'] for r in xs]):.2f} | {np.mean([r['mfe'] for r in xs]):.2f} | {100 * np.mean([r['mae'] >= 1 for r in xs]):.0f} % | {100 * np.mean([r['mfe'] >= 1 for r in xs]):.0f} % | {np.mean([r['mae24'] for r in z]):.1f} | {np.mean([r['mfe24'] for r in z]):.1f} | {np.mean([r['mfe24'] for r in z]) / np.mean([r['mae24'] for r in z]):.2f} | {100 * np.mean([r['mae24'] >= 6 for r in z]):.0f} % | {100 * np.mean([r['mfe24'] >= 6 for r in z]):.0f} % |")
    print(f"\nOwn-life MAE of the 18-class stops is the stop itself (≥ 2,5 % by construction); the open no-burst stops: MAE mean {np.mean([r['mae'] for r in on if r['c'] == 'stop']):.2f} %, MFE mean before the stop {np.mean([r['mfe'] for r in on if r['c'] == 'stop']):.2f} % (a stop that first went ≥ 1 % into profit: {sum(1 for r in on if r['c'] == 'stop' and r['mfe'] >= 1)} of {sum(1 for r in on if r['c'] == 'stop')}); open no-burst wins: MAE mean {np.mean([r['mae'] for r in on if r['c'] == 'win']):.2f} %, MFE mean {np.mean([r['mfe'] for r in on if r['c'] == 'win']):.2f} %; wins whose own-life MAE ≥ 1 % (an exit at the entry price at a dip would have cut them): {sum(1 for r in on if r['c'] == 'win' and r['mae'] >= 1)} of {sum(1 for r in on if r['c'] == 'win')}.\n")

    print("## F. Forward sample size (how many affected setups the unseen days will give)\n")
    per_m = len(on) / 16.0; st_m = sum(1 for r in on if r["c"] == "stop") / 16.0
    print(f"Open no-burst setups (N = 60): {len(on)} in 16 months = {per_m:.1f} a month ({per_m / 30.4:.2f} a day), stops among them {st_m:.2f} a month. Months to reach n affected setups: 20 → {20 / per_m:.1f}, 30 → {30 / per_m:.1f}, 60 → {60 / per_m:.1f}; months to reach 10 / 20 affected stops: {10 / st_m:.0f} / {20 / st_m:.0f}. RULEBOOK §4 «мало сделок» = < 20 affected setups a year: the forward read is a tally, not a bar, for the first months.\n")

    print("## G. Seen-data blindness of the bar (guess): random-removal null of the same count on the base rows, 2000 draws, month-stratified, Δ = −Σ base % of the removed set (the 0-price proxy form), p5 / p50 / p95 pp a month\n")
    rng = np.random.default_rng(1052)
    pool = defaultdict(list)
    for r in rows:
        if r["hold_s"] > 60.004:
            pool[r["mo"]].append(r["p"])
    cnt = defaultdict(int)
    for r in on:
        cnt[r["mo"]] += 1
    d = np.empty(2000)
    for i in range(2000):
        s = 0.0
        for m, k in cnt.items():
            s += rng.choice(pool[m], size=min(k, len(pool[m])), replace=False).sum()
        d[i] = -s / 16
    obs = -sum(r["p"] for r in on) / 16
    print(f"Observed 0-price proxy {obs:+.2f} pp a month (the open no-burst set, N = 60); null of random open trades with the same monthly counts: p5 {np.percentile(d, 5):+.2f} · p50 {np.percentile(d, 50):+.2f} · p95 {np.percentile(d, 95):+.2f}; share of draws ≥ observed: {(d >= obs).mean():.3f}. The proxy is an exit at 0 %, NOT an upper bound: the D + N price can move it either way; it is not a result.\n")


if __name__ == "__main__":
    {"stage0": stage0, "stage1": stage1}[sys.argv[1] if len(sys.argv) > 1 else "stage1"]()
