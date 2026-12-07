#!/usr/bin/env python3
"""TK-934 report of the PS-1205 coin rules: python report.py <rows.csv> <out dir> → tables.md, trades-<base>-<cell>-<E|B>.csv"""
import math
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib as L  # noqa: E402

RO, OUT = sys.argv[1:3]
os.makedirs(OUT, exist_ok=True)
d = pd.read_csv(RO)
d["xday"] = pd.to_datetime(d.ext, unit="ms").dt.strftime("%Y-%m-%d")
d["dE_rc"] = d.get("dE_rc", pd.Series(np.nan, index=d.index)).where(d.trig == 1).fillna(d.dE)
d["dE_tk"] = d.get("dE_tk", pd.Series(np.nan, index=d.index)).where(d.trig == 1).fillna(d.dE)
d["tk_miss"] = (d.trig == 1) & d.get("tk_lag_ms", pd.Series(np.nan, index=d.index)).isna()
PER = {"2025H2": ("2025-06-28", "2025-12-31"), "2026": ("2026-01-01", None)}
NB = 10000
rng = np.random.default_rng(934)
md = []
p = md.append
CELLS = [c for c in dict.fromkeys(d.cell) if c != "placebo"]
HOLM_M = 16  # PS-1206: 12 prereg + Xany E / B, written as 16 (conservative)


def days(per, sub):
    lo, hi = PER[per]
    hi = hi or max(sub.xday.max(), "2026-12-03")
    return pd.date_range(lo, hi).strftime("%Y-%m-%d")


def daily(sub, col, idx):
    return sub.groupby("xday")[col].sum().reindex(idx, fill_value=0.0).to_numpy()


def stats(x):
    eq = np.cumsum(x)
    peak = np.maximum.accumulate(np.concatenate([[0.0], eq]))[1:]
    dd = float((peak - eq).max())
    sh = float(x.mean() / x.std() * math.sqrt(365)) if x.std() > 0 else 0.0
    hi, last, longest = 0.0, 0, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-9:
            hi, last = v, i
        longest = max(longest, i - last)
    return float(eq[-1]), sh, dd, longest


def boot(x):
    n = len(x)
    b = max(1, math.ceil(n ** (1 / 3)))
    k = math.ceil(n / b)
    st = rng.integers(0, n - b + 1, size=(NB, k))
    ix = (st[:, :, None] + np.arange(b)[None, None, :]).reshape(NB, -1)[:, :n]
    s = x[ix].sum(axis=1)
    lo, hi = np.quantile(s, [0.025, 0.975])
    pv = 2 * min((s <= 0).mean(), (s >= 0).mean())
    return lo, hi, min(1.0, pv), s.std()


def f(v, k=1):
    return f"{v:+,.{k}f}".replace(",", " ").replace(".", ",")


def g(v, k=1):
    return f"{v:,.{k}f}".replace(",", " ").replace(".", ",")


res = []
for base in ("K0", "K5N", "K0N"):
    for cell in CELLS + ["placebo"]:
        s = d[(d.base == base) & (d.cell == cell) & (d["cov"] == 1)]
        for A in (("E",) if cell == "placebo" else ("E", "B")):
            col = "d" + A
            r = dict(base=base, cell=cell, A=A)
            pooled = []
            for per in PER:
                sp = s[s.period == per]
                ix = days(per, sp)
                x = daily(sp, col, ix)
                pooled.append(x)
                lo, hi, pv, se = boot(x)
                bx = daily(sp, "usd", ix)
                tr = sp[sp.trig == 1]
                fr = len(tr) / max(1, len(sp))
                r[per] = dict(n=len(sp), trig=len(tr), D=float(x.sum()), lo=lo, hi=hi, p=pv,
                              base=stats(bx), rule=stats(bx + x),
                              lines={ln: (int((sp.line == ln).sum()), int((tr.line == ln).sum()), fr * (sp.line == ln).sum(),
                                          float(tr[tr.line == ln].usd.sum()), float((tr[tr.line == ln].usd + tr[tr.line == ln][col]).sum()))
                                     for ln in ("stop", "minus", "win")},
                              drc=float(sp.dE_rc.sum()) if A == "E" else None, dtk=float(sp.dE_tk.sum()) if A == "E" else None,
                              tkmiss=int(sp.tk_miss.sum()))
            x = np.concatenate(pooled)
            lo, hi, pv, se = boot(x)
            dd_ = s.groupby("xday")[col].sum().sort_values(ascending=False)
            r["pool"] = dict(D=float(x.sum()), lo=lo, hi=hi, p=pv, mde=2.8 * se, wo3=float(x.sum() - dd_.head(3).sum()))
            res.append(r)

# Holm per base over 12 cells
for base in ("K0", "K5N", "K0N"):
    rs = [r for r in res if r["base"] == base and r["cell"] != "placebo"]
    order = sorted(range(len(rs)), key=lambda i: rs[i]["pool"]["p"])
    m = len(rs)
    run = 0.0
    for k, i in enumerate(order):
        run = max(run, min(1.0, (HOLM_M - k) * rs[i]["pool"]["p"]))
        rs[i]["pool"]["holm"] = run
    for r in rs:
        a, b = r["2025H2"]["D"], r["2026"]["D"]
        if a > 0 and b > 0 and r["pool"]["holm"] < 0.05 and r["pool"]["wo3"] > 0:
            rd = "holds"
        elif a > 0 and b > 0:
            rd = "фрейминг / not shown"
        elif a < 0 and b < 0:
            rd = "costs"
        else:
            rd = "flips by period"
        r["reading"] = rd
    for r in res:
        if r["base"] == base and r["cell"] == "placebo":
            r["pool"]["holm"] = float("nan")
            r["reading"] = "placebo (descriptive)"

p("# TK-934 — coin short liquidations after the entry as an exit (PS-1205)\n")
p("Money = engine net × 5 (500 $ margin, lev 5). Δ = rule − engine; interval = day-block bootstrap 95 %; Holm over 12 cells per base. "
  "E = exit at the next minute open + 1 bp; B = stop → entry. Lines: stops / small minuses / wins — triggered n (expected at the cell's trigger rate) · engine $ → rule $.\n")
cv = d[d.cell == CELLS[0]].groupby(["base", "period"])["cov"].agg(["count", "sum"])
p("Coverage (trades with every hour of [entry, exit] alive and downloaded): " +
  "; ".join(f"{b} {pe} {int(r['sum'])} / {int(r['count'])}" for (b, pe), r in cv.iterrows()) + "\n")
for base in ("K0", "K5N", "K0N"):
    p(f"\n## {base}\n")
    b0 = [r for r in res if r["base"] == base][0]
    for per in PER:
        S, sh, dd, rh = b0[per]["base"]
        p(f"- base {per}: {b0[per]['n']} trades Σ {f(S)} $ ({f(S / 5, 1)} %), Sharpe {g(sh, 2)}, dd {g(dd)} $ ({g(dd / 5)} %), longest re-high {rh} d")
    p("")
    p("| cell | A | period | trig n (f) | stops n (exp) · $ → $ | small minuses n (exp) · $ → $ | wins n (exp) · $ → $ | Δ $ [95 %] | Σ · Sharpe · dd $ · re-high d (rule) | pooled Δ · Holm p · w/o 3 best | reading |")
    p("|---|---|---|---|---|---|---|---|---|---|---|")
    for r in [r for r in res if r["base"] == base]:
        for k, per in enumerate(PER):
            x = r[per]
            ln = x["lines"]
            cellt = lambda q: f"{ln[q][1]} ({g(ln[q][2])}) · {f(ln[q][3])} → {f(ln[q][4])}"
            S, sh, dd, rh = x["rule"]
            pl = r["pool"]
            tail = (f"{f(pl['D'])} · {g(pl['holm'], 3)} · {f(pl['wo3'])}", r["reading"]) if k == 0 else ("", "")
            p(f"| {r['cell'] if k == 0 else ''} | {r['A'] if k == 0 else ''} | {per} | {x['trig']} ({g(100 * x['trig'] / max(1, x['n']), 0)} %) | {cellt('stop')} | {cellt('minus')} | {cellt('win')} | "
              f"{f(x['D'])} [{f(x['lo'], 0)}; {f(x['hi'], 0)}] | {f(S)} · {g(sh, 2)} · {g(dd)} · {rh} | {tail[0]} | {tail[1]} |")

# timing of the signal vs the stop
p("\n## Timing — how long before the stop the signal comes (stops with a trigger, decision = event time)\n")
p("| base | cell | period | stops triggered / stops | s before stop: p10 · p25 · p50 · p75 | < 60 s | exit price bp from entry: p25 · p50 · p75 | share of entry→stop done at exit p50 | Δ E on these stops $ |")
p("|---|---|---|---|---|---|---|---|---|")
for base in ("K0", "K5N", "K0N"):
    for cell in CELLS:
        for per in PER:
            s = d[(d.base == base) & (d.cell == cell) & (d["cov"] == 1) & (d.period == per) & (d.line == "stop")]
            t = s[s.trig == 1]
            if not len(t):
                continue
            q = t.s_before_stop.quantile([0.1, 0.25, 0.5, 0.75]).to_numpy()
            e = t.exit_bp.quantile([0.25, 0.5, 0.75]).to_numpy()
            sh = (t.exit_bp / t.stop_bp).median()
            p(f"| {base} | {cell} | {per} | {len(t)} / {len(s)} | {g(q[0], 0)} · {g(q[1], 0)} · {g(q[2], 0)} · {g(q[3], 0)} | {int((t.s_before_stop < 60).sum())} | "
              f"{g(e[0], 0)} · {g(e[1], 0)} · {g(e[2], 0)} | {g(sh, 2)} | {f(t.dE.sum())} |")

# sensitivity: CHD receive time
p("\n## Sensitivity — decision at the CHD receive time (rule E)\n")
p("| base | cell | 2025H2 Δ: next-minute open (prereg) · CHD receive time · first tick after decision | 2026 Δ: the same | triggers without ticks |")
p("|---|---|---|---|---|")
for r in [r for r in res if r["A"] == "E" and r["cell"] != "placebo"]:
    a, b = r["2025H2"], r["2026"]
    p(f"| {r['base']} | {r['cell']} | {f(a['D'])} · {f(a['drc'])} · {f(a['dtk'])} | {f(b['D'])} · {f(b['drc'])} · {f(b['dtk'])} | {a['tkmiss'] + b['tkmiss']} |")

# months, K5N
p("\n## Months — K5N, Δ $ by exit month (E | B)\n")
s5 = d[(d.base == "K5N") & (d["cov"] == 1)].copy()
s5["mon"] = s5.xday.str[:7]
mons = sorted(s5.mon.unique())
p("| cell | " + " | ".join(mons) + " |")
p("|---|" + "---|" * len(mons))
for cell in CELLS:
    s = s5[s5.cell == cell].groupby("mon")[["dE", "dB"]].sum()
    p(f"| {cell} | " + " | ".join(f"{f(s.dE.get(m, 0), 0)} / {f(s.dB.get(m, 0), 0)}" for m in mons) + " |")
bm = s5[s5.cell == CELLS[0]].groupby("mon").usd.sum()
p("| base Σ | " + " | ".join(f(bm.get(m, 0), 0) for m in mons) + " |")

# trade lists
for (base, cell), s in d[(d.trig == 1) & (d.cell != "placebo")].groupby(["base", "cell"]):
    s = s.assign(entry_utc=pd.to_datetime(s.ent, unit="ms").dt.strftime("%Y-%m-%d %H:%M:%S"),
                 dec_utc=pd.to_datetime(s.t_dec, unit="ms").dt.strftime("%Y-%m-%d %H:%M:%S"),
                 rule_E=s.usd + s.dE, rule_B=s.usd + s.dB)
    s[["base", "cell", "period", "sym", "entry_utc", "dec_utc", "dec_s_after_ent", "wsum", "line", "kind", "takes", "usd", "dE", "rule_E", "dB", "rule_B",
       "s_before_stop", "exit_bp", "stop_bp", "B_amb", "dE_tk", "exit_bp_tk", "tk_lag_ms"]].round(3).to_csv(f"{OUT}/trades-{base}-{cell}.csv", index=False)

open(f"{OUT}/tables.md", "w").write("\n".join(md) + "\n")
pd.DataFrame([dict(base=r["base"], cell=r["cell"], A=r["A"], D25=r["2025H2"]["D"], D26=r["2026"]["D"], pool=r["pool"]["D"], lo=r["pool"]["lo"],
                   hi=r["pool"]["hi"], holm=r["pool"]["holm"], wo3=r["pool"]["wo3"], mde=r["pool"]["mde"], reading=r["reading"]) for r in res]).to_csv(
    f"{OUT}/verdicts.csv", index=False)
print("\n".join(md[:3]))
