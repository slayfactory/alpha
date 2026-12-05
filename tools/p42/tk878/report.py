#!/usr/bin/env python3
"""TK-878: report of the pre-registered run (Chronicle PS-…): H3 = hot last hour, ALL coins, + fu — cells C0 base · C5 H3 + fu (p = 3), d0 / d5 = the same with p = 1 (reference, п. 44).

  python3 report.py /data/tk878/batch > report.md            (srv; venv python with numpy; imports cells_report.py / t60_report.py of TK-863 from CODE)

Halves: A1 = m01–m06 (entry days 01.01–30.06), A2 = wa wb wc n1 (01.07–24.11), F = forward + live 25.11–04.12 (observation only, never a part of a decision). Money = engine net × 5; % of the 500 $ margin = $ / 5.
Rule (PS-1166 for the cell): C5 passes only if, in BOTH A1 and A2: ΔΣ $ vs C0 > 0 AND max drawdown $ of the half ≤ 1.2 × C0 of the same half.
Yardstick for a skip filter (owner, 05.12 «17 % стопов … дохуя»): trades cut n / % of all; stops cut n / % of all C0 stops with the hypergeometric P (X ≥ k); $ per removed non-stop trade against the base mean of the non-stop trades;
excess over random removal = Δ + n_removed × (C0 mean $ per trade); the day-block CI of the engine ΔΣ per half (circular blocks ⌈n^{1/3}⌉ days, 10 000 draws, seed 878).
"""
import csv
import datetime as dt
import json
import math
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
REF = ["d0", "d5"]
NAMES = {"c0": "C0 base", "c5": "C5 H3 + fu", "d0": "D0 base p=1", "d5": "D5 H3 + fu p=1"}
STATIC = {"A1": 146.7, "A2": 141.3, "F": 73.0, "ALL": 360.9}  # TK-874 static replay of H3 on the 436 rows (freed slots not refilled)
TZ = dt.timezone(dt.timedelta(hours=4))


def when(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%d.%m %H:%M")


def month(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%Y-%m")


def ext(cell):
    out = {}
    for w, run in [(w, f"{ROOT}/hist/{w}/{cell}") for w, *_ in T.WIN] + [("fwd", f"{ROOT}/fwd/{cell}")]:
        p = os.path.join(run, "short-trades.csv")
        if os.path.exists(p):
            for r in csv.DictReader(open(p)):
                out[(w, r["sym"], int(r["sig_ms"]))] = int(r["level"])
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


def hyper_sf(k, N, K, n):
    """P(X >= k): N trades, K stops among them, n drawn at random without replacement."""
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / math.comb(N, n)


def boot_ci(delta, B=10000, seed=878):
    n = len(delta)
    b = max(1, math.ceil(n ** (1 / 3)))
    k = math.ceil(n / b)
    rng = np.random.default_rng(seed)
    st = rng.integers(0, n, size=(B, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = delta[idx.reshape(B, -1)[:, :n]].sum(axis=1)
    lo, hi = np.percentile(sums, [2.5, 97.5])
    return lo, hi, b


def main():
    rows = {c: C.load_cell(c) for c in ["c0", "c5"] + REF if os.path.isdir(f"{ROOT}/fwd/{c}")}
    ex = {c: ext(c) for c in rows}
    idx = json.load(open(T.IDX))
    cc = {k: i for i, k in enumerate(idx["cols"])}
    page_all = {(t[cc["sym"]], t[cc["entry_ms"]]): t[cc["pnl"]] * T.SCALE for t in idx["trades"]}
    page = {k: v for k, v in page_all.items() if T.day_of(k[1]) <= C.LAST}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in rows["c0"]}
    miss, extra = [k for k in page if k not in mine], [k for k in mine if k not in page]
    md = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"Gate C0 vs page «База 2,5 % · плечо 5» (entry days ≤ {C.LAST}): page {len(page)} trades (all days {len(page_all)}), C0 {len(mine)}, missing in C0 {len(miss)}, extra in C0 {len(extra)}, max |Δ$| {md:.2e}, Σ page {sum(page.values()):+.3f}, Σ C0 {sum(mine.values()):+.3f}")
    for k in miss:
        print(f"    - page trade missing in C0: {k[0][:-4]} {when(k[1])} {page[k]:+.1f}")
    for k in extra:
        print(f"    - C0 trade not on the page: {k[0][:-4]} {when(k[1])} {mine[k]:+.1f}")
    print("Filter statistics [candidates, dropped, no_key, no_value] (no_key must be 0):")
    for c in ("c5", "d5"):
        if c in rows:
            print(f"- {c} (h3): {C.meta_filter(c)}")
    for c in ("c5", "d5"):
        if c in rows:
            print(f"fu counters per run sum [level used up, no entry] ({c}): {meta_sum(c, 'fu_[level_used_up,no_entry]')}")
    print()
    for h, (s, e) in HALF.items():
        print(f"\n### {h} ({s} … {e})\n")
        for c in rows:
            rr = [r for r in rows[c] if h == "ALL" or r["half"] == h]
            print(f"- **{NAMES[c]}**: " + C.fmt(C.stats(rr, s, e)) + f" · Σ without the best trade {wob(rr):+.1f}")
    st = {(c, h): C.stats([r for r in rows[c] if h == "ALL" or r["half"] == h], *HALF[h]) for c in rows for h in ("A1", "A2", "F", "ALL")}

    print("\n### Rule (ΔΣ $ vs C0 > 0 AND dd ≤ 1.2 × C0 in the same half, both A1 and A2)\n\n| cell | half | ΔΣ $ | static expectation (TK-874) | dd $ (C0) | pass |\n|---|---|---|---|---|---|")
    ok_c = True
    for h in ("A1", "A2"):
        s0, sc = st[("c0", h)], st[("c5", h)]
        a = sc["tot"] - s0["tot"]
        ok = a > 0 and sc["dd"] <= 1.2 * s0["dd"] + C.EPS
        ok_c = ok_c and ok
        print(f"| {NAMES['c5']} | {h} | {a:+.1f} | {STATIC[h]:+.1f} | {sc['dd']:.1f} ({s0['dd']:.1f}) | {'yes' if ok else 'no'} |")
    for h in ("F", "ALL"):
        a = st[("c5", h)]["tot"] - st[("c0", h)]["tot"]
        print(f"| {NAMES['c5']} | {h} (info) | {a:+.1f} | {STATIC[h]:+.1f} | {st[('c5', h)]['dd']:.1f} ({st[('c0', h)]['dd']:.1f}) | Sharpe {st[('c5', h)]['sharpe']:.2f} ({st[('c0', h)]['sharpe']:.2f}) |")
    print(f"\nVerdict by the rule: {NAMES['c5']} {'PASS' if ok_c else 'FAIL'} → H3 (all coins, + fu) {'works' if ok_c else 'does not work'} by the rule of PS-1166.")
    if "d0" in rows and "d5" in rows:
        print("\nReference p = 1 (not part of the rule): ΔΣ D5 vs D0 A1 / A2 / F and dd per half\n")
        print("- " + " / ".join(f"{h} {st[('d5', h)]['tot'] - st[('d0', h)]['tot']:+.1f}" for h in ("A1", "A2", "F")) + " · dd " + " / ".join(f"{h} {st[('d5', h)]['dd']:.1f} ({st[('d0', h)]['dd']:.1f})" for h in ("A1", "A2"))
              + " · D0 ALL " + C.fmt(st[("d0", "ALL")]) + " · D5 ALL " + C.fmt(st[("d5", "ALL")]))

    # ---- yardstick of a skip filter
    k0 = {r["key"]: r for r in rows["c0"]}
    kc = {r["key"] for r in rows["c5"]}
    rem = {k for k in k0 if k not in kc}
    new = [r for r in rows["c5"] if r["key"] not in k0]
    ft = C.ftab_rows()
    stat = {k for k in k0 if k in ft and C.num(ft[k]["h3"]) == 1}
    print("\n### Yardstick of the skip filter (removed = C0 trades absent from C5; new = C5 trades absent from C0, entered through freed slots)\n")
    print("| scope | C0 trades | removed n (% of C0) | C0 stops | stops cut n (% of C0 stops) | hypergeom P(X ≥ k) | removed Σ $ | removed non-stop n · Σ $ · $/trade | base non-stop $/trade | engine ΔΣ | excess over random removal (Δ + n × C0 mean) | static-cut excess (−Σ removed + n × mean) | new n · Σ $ |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for h in ("ALL", "A1", "A2", "F"):
        base = [r for r in rows["c0"] if h == "ALL" or r["half"] == h]
        rm = [k0[k] for k in rem if h == "ALL" or k0[k]["half"] == h]
        nw = [r for r in new if h == "ALL" or r["half"] == h]
        N, K = len(base), sum(r["kind"] == "stop" for r in base)
        n, ks = len(rm), sum(r["kind"] == "stop" for r in rm)
        mean = sum(r["pnl"] for r in base) / N
        ns = [r for r in base if r["kind"] != "stop"]
        base_ns = sum(r["pnl"] for r in ns) / len(ns)
        rmns = [r for r in rm if r["kind"] != "stop"]
        rm_sum = sum(r["pnl"] for r in rm)
        d = sum(r["pnl"] for r in rows["c5"] if h == "ALL" or r["half"] == h) - sum(r["pnl"] for r in base)
        p = hyper_sf(ks, N, K, n) if n else float("nan")
        rmns_avg = (sum(r["pnl"] for r in rmns) / len(rmns)) if rmns else 0
        print(f"| {h} | {N} | {n} ({n / N * 100:.1f} %) | {K} | {ks} ({ks / K * 100:.0f} %) | {p:.4f} | {rm_sum:+.1f} | {len(rmns)} · {sum(r['pnl'] for r in rmns):+.1f} · {rmns_avg:+.2f} | {base_ns:+.2f} | {d:+.1f} | {d + n * mean:+.1f} | {-rm_sum + n * mean:+.1f} | {len(nw)} · {sum(r['pnl'] for r in nw):+.1f} |")
    print("\nDay-block bootstrap (entry days, circular blocks ⌈n^{1/3}⌉, 10 000 draws, seed 878) of the engine ΔΣ C5 − C0:\n")
    for h in ("A1", "A2", "F"):
        s, e = HALF[h]
        d0 = C.daily([r for r in rows["c0"] if r["half"] == h], s, e)
        dc = C.daily([r for r in rows["c5"] if r["half"] == h], s, e)
        lo, hi, b = boot_ci(dc - d0)
        p, _ = C.boot_p(dc - d0, seed=878)
        print(f"- {h}: ΔΣ {np.sum(dc - d0):+.1f} $, 95 % CI [{lo:+.1f}; {hi:+.1f}] (block {b}), p of H0 «ΔΣ ≤ −20 $» {p:.4f}")

    # ---- removed, freed-slot trades, fu check
    rem_lv = {(k[1], ex["c0"][k]) for k in rem}
    same_level = [r for r in new if (r["sym"], ex["c5"][r["key"]]) in rem_lv]
    re_coin = []
    for r in new:
        prev = [k0[k] for k in rem if k0[k]["sym"] == r["sym"] and 0 <= r["ent"] - k0[k]["ent"] <= 3_600_000]
        if prev:
            re_coin.append((r, max(prev, key=lambda x: x["ent"])))
    rr = [k0[k] for k in rem]
    stops = [r for r in rr if r["kind"] == "stop"]
    print(f"\n### Removed and freed-slot trades, fu check\n\n- removed {len(rem)} C0 trades (Σ {sum(r['pnl'] for r in rr):+.1f} $, stops {len(stops)} / {sum(r['pnl'] for r in stops):+.1f} $; static set h3 = 1 among C0 trades: {len(stat)}; overlap {len(stat & rem)}; removed outside the static set {len(rem - stat)}; "
          f"static-set trades kept {len(stat - rem)}), new trades through freed slots {len(new)} (Σ {sum(r['pnl'] for r in new):+.1f} $); same coin ≤ 60 min after a removed trade {len(re_coin)}; **trades on the (coin, level) of a removed trade: {len(same_level)}** (must be 0)")
    for r in sorted(rr, key=lambda r: r["ent"]):
        print(f"    - removed {line(r)}{'' if (r['key'] in stat) else '  [outside the static set]'}")
    for r in sorted(new, key=lambda r: r["ent"]):
        print(f"    - new {line(r)} level {ex['c5'][r['key']]}" + ("  [same coin + level as a removed trade]" if r in same_level else ""))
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
    for r in rows["c5"]:
        mon.setdefault(month(r["ent"]), [0.0, 0.0])[0] += r["pnl"]
    for r in k0.values():
        mon[month(r["ent"])][1] += r["pnl"]
    print("    - ΔΣ by month (GMT+4): " + ", ".join(f"{m} {v[0] - v[1]:+.1f}" for m, v in sorted(mon.items())))
    wins = [r for r in rr if r["pnl"] > 0]
    print(f"    - removed wins {len(wins)} · Σ {sum(r['pnl'] for r in wins):+.1f}; ≥ 10 $: " + ", ".join(line(r) for r in sorted(wins, key=lambda r: -r["pnl"]) if r["pnl"] >= 10))
    print(f"    - stop share: removed {len(stops)} of {len(rr)}, kept {sum(r['kind'] == 'stop' for r in rows['c0'] if r['key'] in kc)} of {len(kc & set(k0))}")
    print("\nTrial counter: ≈ 375 cells looked at before (TK-874 executor ≈ 302 + critic ≈ 70 + 5 engine cells) + the 1 engine cell of this run (C5; D5 is the p = 1 reference): H3 is the form killed by the TK-874 critic on taste, never run in the engine.")


if __name__ == "__main__":
    main()
