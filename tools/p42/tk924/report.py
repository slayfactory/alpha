#!/usr/bin/env python3
"""TK-924 report: monthly far-take table, market regime per month, coins, similar months (pre-declared in kb/task/TK-924.md).

  python3 report.py <collect out dir> <out md dir>
"""
import datetime as dt
import math
import os
import pickle
import sys
from collections import defaultdict

import numpy as np

IN, OUTD = sys.argv[1], sys.argv[2]
EDGES = (2, 4, 6, 8, 10, 15)
BN = ["<2", "2–4", "4–6", "6–8", "8–10", "10–15", "≥15"]
NCUT = (0.00440, 0.00523)  # TK-914 frozen NATR terciles (K0N 2025)
BASES = (("K0", "c0"), ("K0N", "cn"), ("K5N", "c5n"))
MONTHS = [f"2025-{m:02d}" for m in range(1, 13)] + [f"2026-{m:02d}" for m in range(1, 13)]
REF = [m for m in MONTHS if m <= "2026-10"]  # 22 full reference months
FOCUS = ("2026-11", "2026-12")
EP = dt.date(1970, 1, 1)


def bucket(v):
    for i, e in enumerate(EDGES):
        if v < e:
            return i
    return len(EDGES)


def mon_ms(x):
    return dt.datetime.fromtimestamp(x / 1000, dt.timezone.utc).strftime("%Y-%m")


def mon_d(d):
    return (EP + dt.timedelta(int(d))).strftime("%Y-%m")


rows = pickle.load(open(f"{IN}/trades.pkl", "rb"))
coins = {}
for fn in sorted(os.listdir(f"{IN}/coins")):
    s = fn[:-4]
    r = pickle.load(open(f"{IN}/coins/{fn}", "rb"))
    coins[s] = r
    for i, t in zip(r["idx"], r["trades"]):
        rows[i]["bar"] = t
for r in rows:
    r["mon"] = mon_ms(r["ent"])
L = []
P = L.append


def fmt(v, f="{:+.0f}"):
    return "–" if v is None or (isinstance(v, float) and math.isnan(v)) else f.format(v)


# ---------------- 1. monthly far-take table ----------------
P("# TK-924 — far take H10 (f50s25t24) vs base, by entry month (UTC); money = engine net × 3 (1 500 $ position)\n")
P("Columns: base n = base trades; Σ base / Σ H10 / Δ $; hits = far take filled; new st = new far-part stops; hit/trade = hits ÷ base n; "
  "replay reach = base trades whose price fell 10 NATR60 below the entry before +2,5 % within 24 h (bar replay, first touch) ÷ base trades with bars; "
  "МПП24 NATR buckets = base trades by max fall within 24 h in NATR60 at the signal; NATR terc = base trades by NATR60 vs TK-914 cuts 0,44 / 0,523 %.\n")
mon = {}
for name, b in BASES:
    P(f"\n## {name}\n")
    P("| month | base n | Σ base | Σ H10 | Δ | hits | new st | hit / trade % | replay reach % (n) | МПП24 NATR " + " · ".join(BN) + " | NATR terc low · mid · high | far level % (10 NATR) p25 / p75 |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for m in MONTHS:
        rs = [r for r in rows if r["base"] == b and r["mon"] == m]
        if not rs:
            continue
        rb = [r for r in rs if r["inb"]]
        hits = sum(r["hit"] for r in rs)
        ns = sum(r["ns"] for r in rs)
        sb, sc = sum(r["bu"] for r in rs), sum(r["cu"] for r in rs)
        bk = [0] * 7
        nt = [0, 0, 0]
        rr = [0, 0]
        lv = []
        for r in rb:
            bar = r.get("bar")
            if not bar or bar["f"] is None:
                continue
            mpp, mpu, res, _nb = bar["f"]
            nat = bar["natr"]
            bk[bucket(mpp / nat)] += 1
            nt[0 if nat < NCUT[0] else 1 if nat < NCUT[1] else 2] += 1
            rr[0] += res == "take"
            rr[1] += 1
            lv.append(1000 * nat)
        q = np.percentile(lv, [25, 75]) if lv else (np.nan, np.nan)
        mon[(name, m)] = dict(n=len(rb), sb=sb, sc=sc, d=sc - sb, hits=hits, ns=ns, rr=rr, bk=bk, nt=nt)
        P(f"| {m} | {len(rb)} | {sb:+.0f} | {sc:+.0f} | {sc - sb:+.0f} | {hits} | {ns} | {100 * hits / max(len(rb), 1):.1f} | "
          f"{100 * rr[0] / max(rr[1], 1):.1f} ({rr[0]}/{rr[1]}) | {' · '.join(map(str, bk))} | {' · '.join(map(str, nt))} | {q[0]:.1f} / {q[1]:.1f} |")
open(f"{OUTD}/months.md", "w").write("\n".join(L) + "\n")

# ---------------- 2. regime per month ----------------
L.clear()
reg = defaultdict(dict)
# BTC
btc = coins["BTCUSDT"]["days"]
for m in MONTHS:
    ds = sorted(d for d in btc if mon_d(d) == m)
    if not ds:
        continue
    hc = np.concatenate([btc[d][6] for d in ds])
    hc = hc[np.isfinite(hc)]
    lr = np.diff(np.log(hc))
    reg[m]["btc_rv"] = 100 * lr.std() * math.sqrt(24 * 365)
    reg[m]["btc_rng"] = 100 * np.mean([(btc[d][1] - btc[d][2]) / btc[d][0] for d in ds])
    reg[m]["btc_ret"] = 100 * (btc[ds[-1]][3] / btc[ds[0]][0] - 1)
    reg[m]["days"] = len(ds)
# alt universe (all contracts except BTC)
per = defaultdict(lambda: defaultdict(list))
for s, r in coins.items():
    if s == "BTCUSDT":
        continue
    bym = defaultdict(list)
    for d, v in r["days"].items():
        bym[mon_d(d)].append((d, v))
    for m, lst in bym.items():
        if m not in MONTHS or len(lst) < 5:
            continue
        lst.sort()
        hc = np.concatenate([v[6] for _, v in lst])
        hc = hc[np.isfinite(hc) & (hc > 0)]
        if len(hc) < 48:
            continue
        lr = np.diff(np.log(hc))
        per[m]["rv"].append(100 * lr.std() * math.sqrt(24 * 365))
        per[m]["rng"].append(100 * np.mean([(v[1] - v[2]) / v[0] for _, v in lst]))
        per[m]["ret"].append(100 * (lst[-1][1][3] / lst[0][1][0] - 1))
        na = [v[5] for _, v in lst if np.isfinite(v[5])]
        if na:
            per[m]["natr"].append(100 * np.median(na))
            rn = [(v[1] - v[2]) / v[0] / v[5] for _, v in lst if np.isfinite(v[5]) and v[5] > 0 and v[0] > 0]
            if rn:
                per[m]["rng_natr"].append(float(np.mean(rn)))
        per[m]["vol"].append(np.mean([v[4] for _, v in lst]))
    for (m, tag), a in r["sup"].items():
        if m in MONTHS:
            per[m]["sup_" + tag].append(a)
for m in MONTHS:
    if m not in per:
        continue
    p = per[m]
    reg[m]["n_coins"] = len(p["rv"])
    reg[m]["alt_rv"] = float(np.median(p["rv"]))
    reg[m]["alt_rng"] = float(np.median(p["rng"]))
    reg[m]["alt_ret"] = float(np.median(p["ret"]))
    reg[m]["alt_down"] = 100 * float(np.mean(np.array(p["ret"]) < 0))
    reg[m]["alt_natr"] = float(np.median(p["natr"]))
    reg[m]["rng_natr"] = float(np.median(p["rng_natr"]))
    reg[m]["alt_vol"] = float(np.sum(p["vol"])) / 1e9
    for tag in ("all", "hi"):
        if not p["sup_" + tag]:
            continue
        S_ = np.sum(p["sup_" + tag], axis=0)
        sfx = "" if tag == "all" else "_hi"
        reg[m]["dn10" + sfx] = 100 * S_[1] / S_[0]
        reg[m]["dn10s" + sfx] = 100 * S_[2] / S_[0]
        reg[m]["up10" + sfx] = 100 * S_[3] / S_[0]
        reg[m]["dn5" + sfx] = 100 * S_[4] / S_[0]
        reg[m]["up5" + sfx] = 100 * S_[5] / S_[0]
        reg[m]["sup_bk" + sfx] = S_[6:6 + 7]
        reg[m]["coin_h" + sfx] = int(S_[0])
    if "coin_h_hi" in reg[m]:
        reg[m]["hi_share"] = 100 * reg[m]["coin_h_hi"] / reg[m]["coin_h"]
for name, b in BASES:
    for m in MONTHS:
        if (name, m) in mon:
            reg[m][f"n_{name}"] = mon[(name, m)]["n"]
KEYS = [("btc_rv", "BTC RV ann. %", "{:.0f}"), ("btc_rng", "BTC daily range %", "{:.2f}"), ("btc_ret", "BTC month %", "{:+.1f}"),
        ("alt_rv", "alt RV ann. % (median coin)", "{:.0f}"), ("alt_rng", "alt daily range %", "{:.2f}"), ("alt_ret", "alt month % (median coin)", "{:+.1f}"),
        ("alt_down", "coins down in month %", "{:.0f}"), ("alt_natr", "alt NATR60 % (median coin)", "{:.3f}"), ("rng_natr", "daily range / NATR60", "{:.1f}"),
        ("alt_vol", "universe quote vol $bn / day", "{:.1f}"), ("dn10", "coin-hours with 10-NATR fall in 24 h %", "{:.2f}"),
        ("dn10s", "… before +2,5 % %", "{:.2f}"), ("up10", "coin-hours with 10-NATR rise in 24 h %", "{:.2f}"),
        ("dn5", "coin-hours with ≥ 5 % fall in 24 h %", "{:.1f}"), ("up5", "coin-hours with ≥ 5 % rise in 24 h %", "{:.1f}"),
        ("hi_share", "coin-hours with NATR60 ≥ 0,4 % (tradable) %", "{:.2f}"),
        ("dn10_hi", "NATR ≥ 0,4 % hours: 10-NATR fall in 24 h %", "{:.1f}"), ("dn10s_hi", "… before +2,5 % %", "{:.1f}"),
        ("up10_hi", "NATR ≥ 0,4 % hours: 10-NATR rise in 24 h %", "{:.1f}"), ("dn5_hi", "NATR ≥ 0,4 % hours: ≥ 5 % fall %", "{:.1f}"),
        ("n_coins", "coins", "{:.0f}"),
        ("n_K0", "base trades K0", "{:.0f}"), ("n_K5N", "base trades K5N", "{:.0f}")]
P("# TK-924 — market regime per month (Binance minute bars, 639 contracts; BTC = BTCUSDT perp; alt = every other contract, median over coins)\n")
P("Flag: «OUT↑ / OUT↓» = outside [min; max] of the 22 reference months Jan 2025 – Oct 2026; otherwise rank among 23 (1 = lowest). Dec 2026 = 01–05/06.12.\n")
P("| metric | " + " | ".join(m[2:] for m in MONTHS if m in reg) + " | Nov 26 flag | Dec 26 flag | ref min … max |")
P("|---|" + "---|" * (sum(1 for m in MONTHS if m in reg) + 3))
flags = {}
for k, lab, f in KEYS:
    vals = [reg[m].get(k) for m in MONTHS if m in reg]
    ref = [reg[m][k] for m in REF if k in reg[m]]
    fl = []
    for m in FOCUS:
        v = reg[m].get(k)
        if v is None or not ref:
            fl.append("–")
            continue
        if v > max(ref):
            fl.append("OUT↑")
        elif v < min(ref):
            fl.append("OUT↓")
        else:
            fl.append(f"rank {1 + sum(x < v for x in ref)}/23")
        flags[(k, m)] = fl[-1]
    P(f"| {lab} | " + " | ".join(fmt(v, f) for v in vals) + f" | {fl[0]} | {fl[1]} | {fmt(min(ref), f)} … {fmt(max(ref), f)} |")
for sfx, lab in (("", "every coin-hour"), ("_hi", "coin-hours with NATR60 ≥ 0,4 %")):
    P(f"\n## Universe МПП24 in NATR60 from {lab} (share of coin-hours per bucket, %)\n")
    P("| month | coin-hours | " + " | ".join(BN) + " |")
    P("|---|---|" + "---|" * 7)
    for m in MONTHS:
        if m in reg and "sup_bk" + sfx in reg[m]:
            bk = reg[m]["sup_bk" + sfx]
            P(f"| {m} | {reg[m]['coin_h' + sfx]} | " + " | ".join(f"{100 * x / bk.sum():.1f}" for x in bk) + " |")
open(f"{OUTD}/regime.md", "w").write("\n".join(L) + "\n")

# ---------------- 3. coins ----------------
L.clear()
P("# TK-924 — far hits per coin: who carried far moves Jan 2025 – Oct 2026 and what they did in Nov–Dec 2026\n")
PRE = lambda m: m <= "2026-10"
for name, b in BASES:
    rs = [r for r in rows if r["base"] == b]
    pre = [r for r in rs if PRE(r["mon"])]
    post = [r for r in rs if r["mon"] in FOCUS]
    hc = defaultdict(int)
    tc = defaultdict(int)
    for r in pre:
        hc[r["sym"]] += r["hit"]
        tc[r["sym"]] += r["inb"]
    tot = sum(hc.values())
    top = sorted(hc, key=lambda s: -hc[s])
    cum = np.cumsum([hc[s] for s in top])
    n50 = int(np.searchsorted(cum, tot / 2) + 1)
    post_syms = defaultdict(lambda: [0, 0, 0.0])
    for r in post:
        a = post_syms[r["sym"]]
        a[0] += r["inb"]
        a[1] += r["hit"]
        a[2] += r["cu"] - r["bu"]
    car = [s for s in top if hc[s] > 0]
    post_car = sum(post_syms[s][0] for s in post_syms if s in hc and hc[s] > 0)
    post_new = sum(v[0] for s, v in post_syms.items() if s not in tc)
    P(f"\n## {name}\n")
    P(f"- Jan 2025 – Oct 2026: {sum(r['inb'] for r in pre)} base trades, {tot} far hits on {len(car)} coins; half of the hits on the top {n50} coins; "
      f"top 10 coins {sum(hc[s] for s in top[:10])} hits ({100 * sum(hc[s] for s in top[:10]) / max(tot, 1):.0f} %).")
    P(f"- Nov–Dec 2026: {sum(r['inb'] for r in post)} base trades on {len(post_syms)} coins, {sum(r['hit'] for r in post)} hits; "
      f"trades on coins that had ≥ 1 earlier hit: {post_car}; on coins never traded before Nov 2026: {post_new}.")
    P("\n| coin | trades → Oct 26 | hits → Oct 26 | hit / trade % | Nov–Dec 26 trades | hits | Δ $ | coin 10-NATR-fall share of coin-hours: Jan 25–Oct 26 → Nov–Dec 26 % |")
    P("|---|---|---|---|---|---|---|---|")
    for s in top[:15]:
        sp = coins.get(s, {}).get("sup", {})
        aa = [v for (m, tg), v in sp.items() if tg == "all" and PRE(m) and m >= "2025-01"]
        a = np.sum(aa, axis=0) if aa else None
        z = [v for (m, tg), v in sp.items() if tg == "all" and m in FOCUS]
        bz = np.sum(z, axis=0) if z else None
        f1 = f"{100 * a[1] / a[0]:.2f}" if a is not None and np.ndim(a) and a[0] else "–"
        f2 = f"{100 * bz[1] / bz[0]:.2f}" if bz is not None and bz[0] else "–"
        v = post_syms.get(s, [0, 0, 0.0])
        P(f"| {s[:-4]} | {tc[s]} | {hc[s]} | {100 * hc[s] / max(tc[s], 1):.0f} | {v[0]} | {v[1]} | {v[2]:+.0f} | {f1} → {f2} |")
    P("\nNov–Dec 2026 trades by coin (base n · hits · Δ $): " + ", ".join(f"{s[:-4]} {v[0]}·{v[1]}·{v[2]:+.0f}" for s, v in sorted(post_syms.items(), key=lambda x: -x[1][0])))
    # expected hits in Nov–Dec from the Jan–Oct 2026 per-trade hit rate and from 2025 + 2026
    for lab, sel in (("Jan–Oct 2026", lambda m: "2026-01" <= m <= "2026-10"), ("Jan 2025 – Oct 2026", PRE)):
        rr = [r for r in rs if sel(r["mon"]) and r["inb"]]
        p = sum(r["hit"] for r in rr) / len(rr)
        for m in FOCUS:
            n = sum(r["inb"] for r in rs if r["mon"] == m)
            k = sum(r["hit"] for r in rs if r["mon"] == m)
            lam = n * p
            cdf = sum(math.exp(-lam) * lam ** i / math.factorial(i) for i in range(k + 1))
            P(f"- {m}: {n} trades, {k} hits; expected at the {lab} hit rate {100 * p:.1f} % → {lam:.1f}; P(≤ {k} | Poisson) = {cdf:.3f}")
    nd = sum(r["inb"] for r in rs if r["mon"] in FOCUS)
    kd = sum(r["hit"] for r in rs if r["mon"] in FOCUS)
    rr = [r for r in rs if PRE(r["mon"]) and r["inb"]]
    p = sum(r["hit"] for r in rr) / len(rr)
    lam = nd * p
    P(f"- Nov + Dec 2026 together: {nd} trades, {kd} hits, expected {lam:.1f}; P(≤ {kd}) = {sum(math.exp(-lam) * lam ** i / math.factorial(i) for i in range(kd + 1)):.4f}")
    # rolling 2-month windows: how often is a 2-month hit count this low (whole history)
    seq = [(m, sum(r['inb'] for r in rs if r['mon'] == m), sum(r['hit'] for r in rs if r['mon'] == m)) for m in MONTHS]
    seq = [x for x in seq if x[1]]
    two = [(seq[i][0] + "+" + seq[i + 1][0][5:], seq[i][1] + seq[i + 1][1], seq[i][2] + seq[i + 1][2]) for i in range(len(seq) - 1)]
    P("- 2-month windows, hits ÷ trades %: " + ", ".join(f"{a} {100 * c / b:.0f}" for a, b, c in two))
open(f"{OUTD}/coins.md", "w").write("\n".join(L) + "\n")

# ---------------- 4. similar months ----------------
L.clear()
VK = ["btc_rv", "btc_ret", "alt_rv", "alt_rng", "alt_ret", "alt_vol"]
ms_ = [m for m in MONTHS if m in reg and all(k in reg[m] for k in VK)]
A = np.array([[reg[m][k] for k in VK] for m in ms_])
Z = (A - A.mean(0)) / A.std(0)
P("# TK-924 — similar months (pre-declared vector, z-scored over all months: " + ", ".join(VK) + ")\n")
for m in FOCUS:
    i = ms_.index(m)
    dist = sorted(((float(np.linalg.norm(Z[i] - Z[j])), ms_[j]) for j in range(len(ms_)) if ms_[j] not in FOCUS), key=lambda x: x[0])
    P(f"\n## {m}: z = " + ", ".join(f"{k} {Z[i][n]:+.1f}" for n, k in enumerate(VK)) + "\n")
    P("| rank | month | distance | z vector | " + " | ".join(f"{n} n · hits · hit/trade % · Δ $" for n, _ in BASES) + " |")
    P("|---|---|---|---|" + "---|" * len(BASES))
    show = dist[:5] + [x for x in dist if x[1].startswith("2025")][:2]
    seen = set()
    for rk, (dd, mm) in enumerate(show):
        if mm in seen:
            continue
        seen.add(mm)
        j = ms_.index(mm)
        cells = []
        for name, _ in BASES:
            x = mon.get((name, mm))
            cells.append(f"{x['n']} · {x['hits']} · {100 * x['hits'] / max(x['n'], 1):.1f} · {x['d']:+.0f}" if x else "–")
        P(f"| {1 + [d[1] for d in dist].index(mm)} | {mm} | {dd:.2f} | " + ", ".join(f"{Z[j][n]:+.1f}" for n in range(len(VK))) + " | " + " | ".join(cells) + " |")
    x = [mon.get((name, m)) for name, _ in BASES]
    P(f"| — | **{m}** | 0 | — | " + " | ".join(f"{y['n']} · {y['hits']} · {100 * y['hits'] / max(y['n'], 1):.1f} · {y['d']:+.0f}" if y else "–" for y in x) + " |")
open(f"{OUTD}/similar.md", "w").write("\n".join(L) + "\n")
print("ok; days-mismatch store vs fwd cache:", {s: r["neq"] for s, r in coins.items() if r.get("neq")})
