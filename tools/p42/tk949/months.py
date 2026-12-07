#!/usr/bin/env python3
"""TK-949: owner metrics (В-263) per year AND month for TK-943 lines and the critic's re-checks — stops n ($), small minuses n ($),
wins n ($), Σ, new P&L highs n, longest days without a new high inside the month (on the year's curve, spans clipped to the month).

  python3 months.py <kb TK-943 dir> <B pooled preds.csv> <walkfwd csv> <stopentry.json> > months.md
"""
import csv, datetime as dt, json, sys
from collections import defaultdict
import numpy as np

KB, PRED, WF, SE = sys.argv[1:5]
DAY = 86_400_000


def mon(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m")


def mstart(m):
    return int(dt.datetime.fromisoformat(m + "-01").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def mend(m):
    y, mm = int(m[:4]), int(m[5:])
    return mstart(f"{y + (mm == 12)}-{1 if mm == 12 else mm + 1:02d}")


def curve(tr):
    """tr sorted [(t, pnl, cls)] -> (highs per month, longest span per month (days), year highs, year longest, dd)"""
    eq = hi = 0.0
    last_h = tr[0][0] if tr else 0
    spans, hm = [], defaultdict(int)
    nh, dd = 0, 0.0
    for t, p, _ in tr:
        eq += p
        if eq > hi + 1e-9:
            spans.append((last_h, t))
            hi, last_h = eq, t
            nh += 1
            hm[mon(t)] += 1
        dd = max(dd, hi - eq)
    if tr:
        spans.append((last_h, tr[-1][0]))
    lm = defaultdict(float)
    for a, b in spans:
        for m in {mon(a), mon(b)} | {mon(x) for x in range(a, b, 20 * DAY)}:
            o = (min(b, mend(m)) - max(a, mstart(m))) / DAY
            lm[m] = max(lm[m], o)
    return hm, lm, nh, max(((b - a) / DAY for a, b in spans), default=0), dd


def lines(tr):
    d = {}
    for k in ("stop", "small", "win"):
        x = [p for _, p, c in tr if c == k]
        d[k] = (len(x), sum(x))
    d["sum"] = sum(p for _, p, _ in tr)
    return d


def table(title, base, alt, years=("2025", "2026")):
    print(f"\n#### {title}\n")
    print("| month | stops n ($) | small minuses n ($) | wins n ($) | Σ $ | new highs | longest days w/o high |")
    print("|---|---|---|---|---|---|---|")
    for y in years:
        B = sorted(x for x in base if mon(x[0])[:4] == y)
        A = sorted(x for x in alt if mon(x[0])[:4] == y)
        if not B and not A:
            continue
        hb, lb, nb, gb, db = curve(B)
        ha, la, na, ga, da = curve(A)
        for m in sorted({mon(x[0]) for x in B + A}):
            a = lines([x for x in B if mon(x[0]) == m])
            b = lines([x for x in A if mon(x[0]) == m])
            c = lambda k: f"{a[k][0]} → {b[k][0]} ({a[k][1]:+.0f} → {b[k][1]:+.0f})"
            print(f"| {m} | {c('stop')} | {c('small')} | {c('win')} | {a['sum']:+.0f} → {b['sum']:+.0f} | {hb.get(m, 0)} → {ha.get(m, 0)} | {lb.get(m, 0):.0f} → {la.get(m, 0):.0f} |")
        a, b = lines(B), lines(A)
        c = lambda k: f"{a[k][0]} → {b[k][0]} ({a[k][1]:+.0f} → {b[k][1]:+.0f})"
        print(f"| **{y}** | {c('stop')} | {c('small')} | {c('win')} | **{a['sum']:+.0f} → {b['sum']:+.0f}** | **{nb} → {na}** | **{gb:.0f} → {ga:.0f}** (dd {db:.0f} → {da:.0f} $) |")


def cls_out(o, p=None):
    return {"stop": "stop", "loss": "small", "win": "win"}[o]


J = list(csv.DictReader(open(f"{KB}/join.csv")))
base = [(int(r["t"]), float(r["b_net"]), cls_out(r["out"])) for r in J]
touch = [(int(r["t_entry"]), float(r["t_net"]), "stop" if r["t_kind"] == "stop" else ("win" if float(r["t_net"]) > 0 else "small"))
         for r in J if r["t_fill"] == "1"]

# B pooled (TK-943 F2): threshold = 0.9 quantile of all out-of-fold p_B2
P = list(csv.DictReader(open(PRED)))
pv = np.array([float(r["p_B2"]) for r in P])
th = float(np.quantile(pv, 0.9))
skipP = {(r["sym"], int(r["t"])) for r in P if float(r["p_B2"]) >= th}
keptP = [(int(r["t"]), float(r["b_net"]), cls_out(r["out"])) for r in J if (r["sym"], int(r["t"])) not in skipP]
print(f"B pooled k10 reproduced: skipped {len(skipP)} (TK-943: 32 + 26 = 58)")
table("B — TK-943 pooled leave-one-month-out (trains on past AND future months), B2 loss, skip 10 %: base → filtered", base, keptP)

W = list(csv.DictReader(open(WF)))
wf_first = min(r["month"] for r in W if r["p"] not in ("", "nan"))
baseW = [x for x in base if mon(x[0]) >= wf_first]
keptW = [(int(r["t"]), float(r["pnl"]), cls_out(r["out"])) for r in W if r["month"] >= wf_first and r["skip"] == "0"]
table(f"B — expanding walk-forward (past months only, 1-day embargo), B2 loss, 50 trees, threshold from earlier predictions, k 10 % (test months ≥ {wf_first})", baseW, keptW)
# rank within the test month (uses the month's own score distribution: a look-ahead of the count only, sensitivity view)
by = defaultdict(list)
for r in W:
    if r["month"] >= wf_first:
        by[r["month"]].append(r)
keptR = []
for m, rs in by.items():
    ps = np.array([float(r["p"]) for r in rs])
    n = int(round(0.1 * len(rs)))
    cut = set(np.argsort(-ps)[:n]) if n else set()
    keptR += [(int(r["t"]), float(r["pnl"]), cls_out(r["out"])) for i, r in enumerate(rs) if i not in cut]
table(f"B — expanding walk-forward, skip the top 10 % of each test month (sensitivity; month's count known ahead)", baseW, keptR)

for d, q, lab in (("A2a-tape", 2, "A2a model, tape-priced, q 2 %"), ("A2a-none", 2, "A2a model, Δ 0 (engine touch fill), q 2 %")):
    R = json.load(open(f"{KB}/{d}/results.json"))["res"]
    tr = []
    for x in R:
        if x["q"] != q:
            continue
        for e in x["examples"]:
            p = e["model_usd"]
            tr.append((int(e["when"]), p, "stop" if e["exit"] == "stop" else ("win" if p > 0 else "small")))
    table(f"A — {lab}: base K5N → model line", base, tr)
table("A — touch line (every k5n2 touch part, no model): base K5N → touch line", base, touch)
S = json.load(open(SE))
for key, lab in (("(0, 10)", "sell-stop L−½ tick, 10 ms"), ("(0, 0)", "sell-stop L−½ tick, 0 ms (unreachable, upper bound)")):
    tr = [(x["t"], x[key][1], x[key][0]) for x in S if key in x and not x[key][2]]
    table(f"A — exchange-side {lab} (critic's check; not-broken trades): base K5N → line", base, tr)
