#!/usr/bin/env python3
"""TK-1107 Wave 1A ST-B1: «skip when another level stands below the broken one» — the stop money of the skipped set via the engine field `nxt` (the `next` role of `short-setup.csv`: «next level beyond (tn take target)»).
Stored rows only: K0N first-come rows of the TK-1036 stage-1 cell x_e25_cn (615 on 01.08.2025–13.11.2026) and, as the 17th bucket, the unseen n1 + fwd rows (24 trades, 14.11–10.12.2026; seen, used up).
Per trade: has_next, distance (level − next) / level in %. Outputs the skipped set by class (stops / small minuses / wins; n and Σ pp) by year and month, the skip's net, the plain number beside the hindsight
bound (skip only the stops of the set), the price twin (a month-stratified random cut of the same size) and the distance thirds.
  srv: PYTHONPATH=$PP /data/tk592/venv/bin/python w1a_b1.py <out dir>
"""
import collections
import csv
import os
import sys

import numpy as np

import ev_tape as T
import lib as L
import w1a_common as C

ROOT1 = "/data/tk1036/batch1/run"
MIX = "/data/tk1036/unseen/mix"


def next_levels(root, cell, windows):
    out = {}
    for w in windows:
        t0 = T.WINDOWS[w][0]
        b = T.ms_of(t0)
        p = f"{root}/{w}/{cell}/short-setup.csv"
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p, encoding="utf-8")):
            if r["role"] == "next":
                out[(w, r["sym"], int(r["level"]), b + int(r["sig_ms"]))] = int(r["px_e8"])
    return out


def main(outd):
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
    T.FWD_FORCED_AFTER = "2026-11-24"
    seen = L.rows(ROOT1, C.BASE)
    un = [r for r in T.load_cell(MIX, C.BASE, windows=("n1", "fwd")) if "2026-11-14" <= r["day"] <= "2026-12-10" and r["fc"]]
    nxt = next_levels(ROOT1, C.BASE, [w for w in T.WINDOWS if w not in ("n1", "fwd")])
    nxt.update(next_levels(MIX, C.BASE, ("n1", "fwd")))
    for r in seen + un:
        k = (r["w"], r["sym"], r["level"], r["sig"])
        r["nxt"] = nxt.get(k)
        r["has"] = r["nxt"] is not None
        r["dist"] = 100.0 * (r["level_e8"] - r["nxt"]) / r["level_e8"] if r["has"] and r["level_e8"] else None
        r["cl"] = C.cl_of(r["kind"], r["pnl"])
        r["pp"] = r["pnl"] / 25.0
        r["u"] = r["day"] > "2026-11-13"
    MS = sorted({r["mo"] for r in seen})
    assert len(MS) == 16
    out = []
    P = out.append
    P("# TK-1107 Wave 1A — ST-B1: skip when another level stands below the broken one (stop money of the skipped set) (m)\n")
    P("Seen data: K0N first-come trades, 16 monthly buckets 01.08.2025–13.11.2026 (615), then the 27 days 14.11–10.12.2026 as the 17th bucket (24 trades; **seen, used up**, no cut may be chosen on them). "
      "`has next` = the engine's `next` role in `short-setup.csv` of the stored cell (the field `nxt`). Money = % of the deposit (position = deposit, $500); pp a month pooled / 2025 / 2026 = Σ / 16, Σ / 5, Σ / 11. "
      "A skip removes the set from the account: its Δ = −Σ of the set. Seen, found after the look (best of 78 kinds in TK-1003): a direction.\n")
    for nm, rows_, ms in (("16 seen months", seen, MS), ("the 27 days (17th bucket)", un, None)):
        sk = [r for r in rows_ if r["has"]]
        P(f"## {nm}: {len(rows_)} trades, with a next level {len(sk)} ({100 * len(sk) / max(len(rows_), 1):.0f} %); stops {sum(1 for r in rows_ if r['cl'] == 'stop')}, "
          f"of them with a next level {sum(1 for r in sk if r['cl'] == 'stop')} (m)\n")
        rr = []
        for cl in ("stop", "small", "win"):
            for per, flt in (("2025", lambda r: r["mo"] < "2026"), ("2026", lambda r: r["mo"] >= "2026"), ("all", lambda r: True)):
                if nm.startswith("the 27") and per != "all":
                    continue
                a = [r for r in rows_ if r["cl"] == cl and flt(r)]
                b = [r for r in sk if r["cl"] == cl and flt(r)]
                rr.append([cl, per, f"{len(a)} · {sum(r['pp'] for r in a):+.2f}", f"{len(b)} · {sum(r['pp'] for r in b):+.2f}", f"{len(a) - len(b)} · {sum(r['pp'] for r in a) - sum(r['pp'] for r in b):+.2f}"])
        P(C.md_table(["class", "period", "all trades n · Σ pp", "with a next level n · Σ pp", "without n · Σ pp"], rr))
        s_all = sum(r["pp"] for r in sk)
        if ms:
            sa = sum(r["pp"] for r in sk if r["mo"] < "2026")
            sb = s_all - sa
            P(f"\nSkip Δ (= −Σ of the skipped set): **{-s_all / 16:+.2f}** pooled / 2025 {-sa / 5:+.2f} / 2026 {-sb / 11:+.2f} pp a month (plan: +1.41 · −0.13 on 17 months). The stop line of the whole 16 months: "
              f"{sum(r['pp'] for r in rows_ if r['cl'] == 'stop') / 16:+.2f} pp a month; the stops inside the skipped set: {sum(r['pp'] for r in sk if r['cl'] == 'stop') / 16:+.2f} "
              f"(n {sum(1 for r in sk if r['cl'] == 'stop')}). Hindsight bound = skip only those stops: {-sum(r['pp'] for r in sk if r['cl'] == 'stop') / 16:+.2f}; the plain skip pays the small minuses and wins of the set: "
              f"small {sum(r['pp'] for r in sk if r['cl'] == 'small') / 16:+.2f}, wins {sum(r['pp'] for r in sk if r['cl'] == 'win') / 16:+.2f} pp a month.\n")
        else:
            P(f"\n27 days: skip Δ **{-s_all:+.2f}** pp over the 27 days (stops in the set {sum(1 for r in sk if r['cl'] == 'stop')} · {sum(r['pp'] for r in sk if r['cl'] == 'stop'):+.2f}); the 27 days' own total "
              f"{sum(r['pp'] for r in rows_):+.2f}.\n")
    P("### By month (16 seen months): trades, with next, the skipped set's stops n · Σ, small minuses n · Σ, wins n · Σ, net of the set, the account's month, skip Δ (m)\n")
    rows = []
    for m in MS:
        a = [r for r in seen if r["mo"] == m]
        b = [r for r in a if r["has"]]
        cells = [m, len(a), len(b)]
        for cl in ("stop", "small", "win"):
            x = [r for r in b if r["cl"] == cl]
            cells.append(f"{len(x)} · {sum(r['pp'] for r in x):+.2f}")
        cells += [f"{sum(r['pp'] for r in b):+.2f}", f"{sum(r['pp'] for r in a):+.2f}", f"{-sum(r['pp'] for r in b):+.2f}"]
        rows.append(cells)
    P(C.md_table(["month", "trades", "with next", "stops n · Σ", "small minuses n · Σ", "wins n · Σ", "set net pp", "account pp", "skip Δ pp"], rows))
    neg = sum(1 for m in MS if -sum(r["pp"] for r in seen if r["mo"] == m and r["has"]) < 0)
    P(f"\nMonths where the skip loses: {neg} of 16. (m)\n")
    # twin: month-stratified random cut of the same size
    sk = [r for r in seen if r["has"]]
    rng = np.random.default_rng(1107)
    pool = collections.defaultdict(list)
    for r in seen:
        pool[r["mo"]].append(r)
    cnt = collections.Counter(r["mo"] for r in sk)
    obs = {"2025": -sum(r["pp"] for r in sk if r["mo"] < "2026") / 5, "2026": -sum(r["pp"] for r in sk if r["mo"] >= "2026") / 11, "pooled": -sum(r["pp"] for r in sk) / 16}
    draws = {"2025": [], "2026": [], "pooled": []}
    for _ in range(4000):
        a = b = 0.0
        for m, c in cnt.items():
            idx = rng.choice(len(pool[m]), size=c, replace=False)
            s = sum(pool[m][i]["pp"] for i in idx)
            if m < "2026":
                a += s
            else:
                b += s
        draws["2025"].append(-a / 5)
        draws["2026"].append(-b / 11)
        draws["pooled"].append(-(a + b) / 16)
    P("### The price twin: a month-stratified random cut of the same size (same count of skipped trades in every month; 4000 draws, seed 1107) (m)\n")
    P(C.md_table(["period", "observed skip Δ pp a month", "random cuts at or above the observed Δ", "random cuts above zero", "random cuts below the observed Δ"],
                 [[k, f"{obs[k]:+.2f}", f"{int(np.sum(np.array(draws[k]) >= obs[k]))} of {len(draws[k])} ({100 * np.mean(np.array(draws[k]) >= obs[k]):.2f} %)",
                   f"{int(np.sum(np.array(draws[k]) > 0))} of {len(draws[k])}", f"{int(np.sum(np.array(draws[k]) < obs[k]))} of {len(draws[k])}"] for k in ("2025", "2026", "pooled")]))
    P("")
    P("### Distance of the next level (thirds of the trades with a next level; seen): does the distance separate the stops? (m)\n")
    ds = [r for r in sk if r["dist"] is not None]
    e3 = np.percentile([r["dist"] for r in ds], [100 / 3, 200 / 3])
    rows = []
    for nm, f in ((f"near ≤ {e3[0]:.2f} %", lambda d: d <= e3[0]), (f"middle ≤ {e3[1]:.2f} %", lambda d: e3[0] < d <= e3[1]), (f"far > {e3[1]:.2f} %", lambda d: d > e3[1])):
        x = [r for r in ds if f(r["dist"])]
        cells = [nm, len(x), f"{sum(1 for r in x if r['cl'] == 'stop')} ({100 * sum(1 for r in x if r['cl'] == 'stop') / max(len(x), 1):.1f} %)", f"{sum(r['pp'] for r in x):+.2f}"]
        for per in ("2025", "2026"):
            y = [r for r in x if (r["mo"] < "2026") == (per == "2025")]
            cells.append(f"{len(y)} · {sum(1 for r in y if r['cl'] == 'stop')} stops · {sum(r['pp'] for r in y):+.2f}")
        rows.append(cells)
    nx_ = [r for r in seen if not r["has"]]
    P(C.md_table(["distance third", "trades", "stops (share)", "Σ pp (16 mo)", "2025 n · stops · Σ", "2026 n · stops · Σ"], rows))
    P(f"\nWithout a next level: {len(nx_)} trades, stops {sum(1 for r in nx_ if r['cl'] == 'stop')} ({100 * sum(1 for r in nx_ if r['cl'] == 'stop') / len(nx_):.1f} %), Σ {sum(r['pp'] for r in nx_):+.2f} pp, "
      f"With: stops {sum(1 for r in sk if r['cl'] == 'stop')} ({100 * sum(1 for r in sk if r['cl'] == 'stop') / len(sk):.1f} %). (m)\n")
    open(f"{outd}/b1.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
    print("written", f"{outd}/b1.md")


if __name__ == "__main__":
    main(sys.argv[1])
