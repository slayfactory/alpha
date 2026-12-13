#!/usr/bin/env python3
"""TK-1042 step R0b (PS-1382 §4; a description, not a trial; seen rows, entries <= 13.11.2026, no engine run):
(a) per entry month and per year: the runner share of A8 L1 / L2 on the stored TK-1036 stage-1 rows (control rt exit -> A8 exit kind not rt and not stop = «runner»), payoff per runner, cost per deeper rt exit;
(b) the dip depth below the level before the base rt exit of the 441 rt setups (lowest print between the fill and the rt exit, % of the level; tick store, one process), bins, A8's runner share / payoff / cost per bin,
    and the reach of the rw cells: rt exits that fall inside [first print <= L (1 - rwd), + rw min] for rwd 1 / 0.3 / 0.1 (the touched ceiling of A5 / A6 / D03 / D01).
  srv: PYTHONPATH=/data/tk1042/code:/data/tk1036/code:/data/tk1029/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python r0b.py /data/tk1036/batch1/run > r0b.md
"""
import collections
import sys

import numpy as np

import collect as C
import lib as L

ROOT = sys.argv[1]
PAIRS = (("a8_l1", "x_e25_cn"), ("a8_l2", "cn_s6p0_m2"))
BE = 0.27
assert L.LAST_DAY == "2026-11-13", L.LAST_DAY


def rows(cell):
    rr = L.rows(ROOT, cell)
    assert rr and max(r["day"] for r in rr) <= "2026-11-13"
    return rr


def per_of(r):
    return "2025" if r["mo"] < "2026" else "2026"


def trans(cell, ctl):
    """touched control-rt setups -> list of (setup key, row control, row cell, d pp, class)."""
    c, b = {L.skey(r): r for r in rows(cell)}, {L.skey(r): r for r in rows(ctl)}
    out = []
    for k, br in b.items():
        if br["kind"] != "rt" or k not in c:
            continue
        cr = c[k]
        cls = "stop" if cr["kind"] == "stop" else "deeper" if cr["kind"] == "rt" else "runner"
        out.append((k, br, cr, (cr["pnl"] - br["pnl"]) / 25.0, cls))
    return out


def summ(xs):
    n = len(xs)
    run = [x for x in xs if x[4] == "runner"]
    dp = [x for x in xs if x[4] == "deeper"]
    st = [x for x in xs if x[4] == "stop"]
    pay = sum(x[3] for x in run) / len(run) if run else float("nan")
    cost = sum(x[3] for x in dp) / len(dp) if dp else float("nan")
    return dict(n=n, runners=len(run), share=100.0 * len(run) / n if n else float("nan"), pay=pay, deeper=len(dp), cost=cost, stops=len(st), net=sum(x[3] for x in xs),
                be=100.0 * -cost / (pay - cost) if run and dp and pay - cost > 0 else float("nan"))


def row(lab, s):
    return f"| {lab} | {s['n']} | {s['runners']} | {s['share']:.1f} | {s['pay']:+.2f} | {s['deeper']} | {s['cost']:+.2f} | {s['stops']} | {s['net']:+.2f} |"


HEAD = "| {} | control rt n | runners n | runner share % | payoff per runner pp | deeper rt n | cost per deeper rt pp | stop-outs n | Σ Δ pp |\n|---|---|---|---|---|---|---|---|---|"
T = {c: trans(c, b) for c, b in PAIRS}
print("# TK-1042 R0b (a): runner share of A8 by entry month (stored stage-1 rows; seen; break-even runner share = cost / (payoff + cost) ≈ 27 %; pp = % of the deposit per setup / per period)\n")
for c, b in PAIRS:
    print(f"## {c} vs {b}\n")
    print(HEAD.format("period"))
    for per in ("2025", "2026"):
        print(row(per, summ([x for x in T[c] if per_of(x[1]) == per])))
    print(row("pooled", summ(T[c])))
    for m in sorted({x[1]["mo"] for x in T[c]}):
        print(row(m, summ([x for x in T[c] if x[1]["mo"] == m])))
    print()

# (b) dip depth before the base rt exit
base = {L.skey(r): r for r in rows("x_e25_cn")}
need = {(c, x[0]): x[1] for c, _ in PAIRS for x in T[c]}
dip, brk = {}, {}
for k, br in need.items():          # k = (cell, setup key)
    lv = br["level_e8"]
    t, p, okd = C.path(per_of(br), br["sym"], br["ent"], br["ext"] + 1)
    if not len(t) or not lv:
        dip[k] = None
        continue
    dip[k] = max(0.0, (lv - int(p.min())) / lv * 100.0)
    for d in (1.0, 0.3, 0.1):
        idx = np.nonzero(p <= lv * (1 - d / 100.0))[0]
        brk[(k, d)] = int(t[idx[0]]) if len(idx) else None
print("# R0b (b): dip depth below the level before the base rt exit (lowest print between the fill and the rt exit, % of the level)\n")
BINS = [(0.0, 0.1), (0.1, 0.3), (0.3, 1.0), (1.0, 1e9)]
for c, b in PAIRS:
    print(f"## {c} vs {b}: by dip depth\n")
    print(HEAD.format("dip bin %"))
    for per in ("2025", "2026", "pooled"):
        for lo, hi in BINS:
            xs = [x for x in T[c] if (per == "pooled" or per_of(x[1]) == per) and dip.get((c, x[0])) is not None and lo <= dip[(c, x[0])] < hi]
            print(row(f"{per} [{lo:g}, {'∞' if hi > 1e8 else format(hi, 'g')})", summ(xs)))
    miss = sum(1 for x in T[c] if dip.get((c, x[0])) is None)
    print(f"\nno tick path for {miss} setups (excluded from the bins)\n")
print("## Reach of the rw cells: base rt exits that fall inside the window [first print ≤ L × (1 − rwd), + rw min] (the touched ceiling), L1 setups\n")
print("| cell | rwd % | rw min | rt exits inside the window 2025 / 2026 | of 441 | A8 L1 runners among them 2025 / 2026 |\n|---|---|---|---|---|---|")
a8 = {x[0]: x for x in T["a8_l1"]}
for nm, d, w in (("A5", 1.0, 5), ("A6", 1.0, 15), ("D03", 0.3, 15), ("D01", 0.1, 15)):
    ins = collections.defaultdict(list)
    for (c_, k), br in need.items():
        if c_ != "a8_l1":
            continue
        tb = brk.get(((c_, k), d))
        if tb is not None and tb <= br["ext"] <= tb + w * 60_000:
            ins[per_of(br)].append((c_, k))
    rn = {per: sum(1 for k in ins[per] if a8[k[1]][4] == "runner") for per in ("2025", "2026")}
    print(f"| {nm} | {d:g} | {w} | {len(ins['2025'])} / {len(ins['2026'])} | {sum(len(v) for v in ins.values())} | {rn['2025']} / {rn['2026']} |")
