#!/usr/bin/env python3
"""TK-896 step 2 (PS-1177 §4-§6): the score scheme on K5N — ladder, lines (raw / neutral, +- w2 30), controls (L3, «R», O3), yardsticks.
  python3 s2_score.py <out dir with selected.txt> [data dir for trades-score.csv]   (srv, venv python)
Signs = selected.txt (decided on A1 only, s1_a1_signs.py). Size = x1,5 at >= +1, x1 at 0, x0,75 at -1, x0,5 at <= -2; neutral = size x c, c = 1 / mean size over A1.
"""
import csv
import datetime as dt
import sys

import numpy as np

import lib896 as X

R, C, T, DAY = X.R, X.C, X.T, X.DAY
R.SEED = 896
OUT = sys.argv[1]
DATA = sys.argv[2] if len(sys.argv) > 2 else OUT
SEL = open(f"{OUT}/selected.txt").read().strip().split(",")
HALVES = ("ALL", "A1", "A2", "F", "DEC")
P = print


def fdate(ms):
    return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%d.%m")


def gap_info(rows, h="ALL"):
    s, e = R.HALF[h]
    rs = sorted(R.pick(rows, h), key=lambda r: r["ext"])
    cum = peak = 0.0
    last = T.ms(s)
    gaps = []
    for r in rs:
        cum += r["pnl"]
        if cum > peak:
            gaps.append((last, r["ext"]))
            peak, last = cum, r["ext"]
    gaps.append((last, T.ms(e) + DAY))
    g = max(gaps, key=lambda x: x[1] - x[0])
    return (g[1] - g[0]) / DAY, fdate(g[0]), fdate(g[1])


def monthly(rows):
    o = {m: 0.0 for m in X.MONTHS}
    for r in rows:
        o[r["day"][:7]] += r["pnl"]
    return o


def peak_margin(rows):
    ev = sorted([(r["ent"], r["fac"]) for r in rows] + [(r["ext"], -r["fac"]) for r in rows], key=lambda x: (x[0], x[1]))
    cur = pk = 0.0
    for _, d in ev:
        cur += d
        pk = max(pk, cur)
    return pk * 500


HEAD = ("| line | n | Σ $ | % margin | Sharpe | dd $ (% margin) | longest days to a new high (dates) / mean / p90 | wins n·avg | non-stop losses n·avg | stops n·Σ | Σ A1 | Σ A2 | Σ F | Σ Dec | ΔΣ A1 | ΔΣ A2 | dd A1 / A2 | rule | mean size A1 / A2 | worst loss $ | peak margin $ |\n"
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")


def line(name, rows, ref):
    a = {h: R.st(rows, h) for h in HALVES}
    d = {h: R.tot(rows, h) - R.tot(ref, h) for h in HALVES}
    r1 = {h: R.st(ref, h) for h in ("A1", "A2")}
    ok = d["A1"] > 0 and d["A2"] > 0 and a["A1"]["dd"] <= 1.2 * r1["A1"]["dd"] + 1e-9 and a["A2"]["dd"] <= 1.2 * r1["A2"]["dd"] + 1e-9
    s = a["ALL"]
    gm, g0, g1 = gap_info(rows)
    ms = [np.mean([r["fac"] for r in R.pick(rows, h)]) for h in ("A1", "A2")]
    txt = (f"| {name} | {s['n']} | {s['tot']:+.1f} | {s['tot'] / 5:+.1f} % | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd'] / 5:.1f} %) | {gm:.0f} ({g0}–{g1}) / {s['gmean']:.1f} / {s['gp90']:.0f} | {s['win']}·{s['aw']:+.2f} | {s['nl']}·{s['al']:+.2f} | "
           f"{s['ns']}·{s['ss']:+.1f} | {a['A1']['tot']:+.1f} | {a['A2']['tot']:+.1f} | {a['F']['tot']:+.1f} | {a['DEC']['tot']:+.1f} | {d['A1']:+.1f} | {d['A2']:+.1f} | {a['A1']['dd']:.1f} / {a['A2']['dd']:.1f} | {'**yes**' if ok else 'no'} | "
           f"{ms[0]:.2f} / {ms[1]:.2f} | {min(r['pnl'] for r in rows):+.1f} | {peak_margin(rows):.0f} |")
    return txt, ok


# ------------------------------------------------------------------ data
rows = X.load()
for r in rows:
    r["score"] = X.score(r, SEL)
    r["size"] = X.size_of(r["score"])
cn = 1.0 / np.mean([r["size"] for r in rows if r["half"] == "A1"])
for r in rows:
    r["size_n"] = r["size"] * cn
base = R.mk(rows)
sized = X.with_size
f_rs = lambda r: 1.5 if (r["f_S1"] or r["f_R30"]) else 1.0  # noqa: E731
f_o3 = lambda r: 1.5 if r["f_OIup"] else 1.0  # noqa: E731


def o3(w30):
    return [dict(r, pnl=(r["pnl30"] if w30 else r["pnl"]) * f_o3(r), fac=f_o3(r)) for r in rows if not r["f_OIdn"]]


L = {
    "K5N": base,
    "«R» (S1 or R30) ×1,5": sized(rows, f_rs),
    "L3 = «R» + w2 30": sized(rows, f_rs, True),
    "O3 = skip OIdn + OIup ×1,5": o3(False),
    "O3 + w2 30": o3(True),
    "SCORE raw": sized(rows, lambda r: r["size"]),
    "SCORE raw + w2 30": sized(rows, lambda r: r["size"], True),
    "SCORE neutral": sized(rows, lambda r: r["size_n"]),
    "SCORE neutral + w2 30": sized(rows, lambda r: r["size_n"], True),
}
P(f"Signs in the score (A1 decision): {', '.join(SEL)}; good = {[n for n, sg, _, _ in X.SIGNS if sg > 0 and n in SEL]}, warning = {[n for n, sg, _, _ in X.SIGNS if sg < 0 and n in SEL]}.")
P(f"Mean size over A1 = {1 / cn:.4f} → neutral factor c = {cn:.4f}; mean size A2 raw {np.mean([r['size'] for r in rows if r['half'] == 'A2']):.3f}, neutral {np.mean([r['size_n'] for r in rows if r['half'] == 'A2']):.3f}.\n")

# ------------------------------------------------------------------ controls
P("## Controls (must equal TK-893 / TK-894)\n")
CTRL = {"«R» (S1 or R30) ×1,5": (1542.5, None), "L3 = «R» + w2 30": (1724.9, (943.6, 841.0)), "O3 = skip OIdn + OIup ×1,5": (1667.4, None)}
bad = False
for nm, (tot, hh) in CTRL.items():
    got = R.tot(L[nm])
    s = R.st(L[nm], "ALL")
    okc = abs(got - tot) < 0.1 and (hh is None or (abs(R.tot(L[nm], 'A1') - hh[0]) < 0.1 and abs(R.tot(L[nm], 'A2') - hh[1]) < 0.1))
    bad |= not okc
    P(f"- {nm}: Σ {got:+.1f} (published {tot:+.1f}) Sharpe {s['sharpe']:.2f} dd {s['dd']:.1f} → {'OK' if okc else '**MISMATCH**'}")
P(f"- K5N: Σ {R.tot(base):+.1f} (published +1 111,1), n {len(base)}, dd A1 / A2 {R.st(base, 'A1')['dd']:.1f} / {R.st(base, 'A2')['dd']:.1f} (87,5 / 64,3)\n")
if bad:
    P("**CONTROL MISMATCH — stop**")

# ------------------------------------------------------------------ ladder
P("## Ladder (K5N P&L at ×1; levels = the four size classes; score from the signs above)\n")
CLS = [("≥ +1", lambda s: s >= 1), ("0", lambda s: s == 0), ("−1", lambda s: s == -1), ("≤ −2", lambda s: s <= -2)]


def ladder(h):
    rs = R.pick(base, h)
    return [(nm, [r for r in rs if fn(r["score"])]) for nm, fn in CLS]


verdict = {}
for h in ("A1", "A2", "ALL"):
    P(f"\n### {h}\n\n| level | n | Σ $ at ×1 | mean $/trade | stops n (share) | wins n·avg | non-stop losses n·avg | size |\n|---|---|---|---|---|---|---|---|")
    mean, share = [], []
    for (nm, x), sz in zip(ladder(h), ("×1,5", "×1", "×0,75", "×0,5")):
        if not x:
            P(f"| {nm} | 0 | | | | | | {sz} |")
            mean.append(None)
            share.append(None)
            continue
        k = sum(r["kind"] == "stop" for r in x)
        w = [r["pnl"] for r in x if r["pnl"] > 0]
        lo_ = [r["pnl"] for r in x if r["pnl"] <= 0 and r["kind"] != "stop"]
        m = np.mean([r["pnl"] for r in x])
        mean.append((m, len(x)))
        share.append((k / len(x), len(x)))
        P(f"| {nm} | {len(x)} | {sum(r['pnl'] for r in x):+.1f} | {m:+.2f} | {k} ({k / len(x) * 100:.1f} %) | {len(w)}·{np.mean(w) if w else 0:+.2f} | {len(lo_)}·{np.mean(lo_) if lo_ else 0:+.2f} | {sz} |")
    if h != "ALL":
        mm = [x for x in mean if x and x[1] >= 10]
        ss = [x for x in share if x and x[1] >= 10]
        ok_m = all(mm[i][0] >= mm[i + 1][0] - 1e-12 for i in range(len(mm) - 1))
        ok_s = all(ss[i][0] <= ss[i + 1][0] + 1e-12 for i in range(len(ss) - 1))
        verdict[h] = (ok_m, ok_s)
        P(f"\nMonotone in {h} (levels with n ≥ 10; high → low score): mean $/trade non-increasing: **{'yes' if ok_m else 'NO'}**; stop share non-decreasing: **{'yes' if ok_s else 'NO'}**.")
P("\n### Raw score values (descriptive)")
for h in ("A1", "A2"):
    P(f"\n{h}: | score | n | mean $/trade | stops |\n|---|---|---|---|")
    for sc in range(-3, 4):
        x = [r for r in R.pick(base, h) if r["score"] == sc]
        if x:
            P(f"| {sc:+d} | {len(x)} | {np.mean([r['pnl'] for r in x]):+.2f} | {sum(r['kind'] == 'stop' for r in x)} |")
ladder_ok = all(all(v) for v in verdict.values())
P(f"\n**Ladder verdict: A1 {verdict['A1']} · A2 {verdict['A2']} → {'MONOTONE in both halves' if ladder_ok else 'NOT monotone → scheme fails (PS-1177 §4)'}**\n")

# ------------------------------------------------------------------ lines
P("## Lines on K5N (ALL = 01.01–04.12; money = engine net × 5; ΔΣ vs K5N; rule: ΔΣ > 0 in A1 and A2, dd of the half ≤ 1,2 × K5N's = 105,0 / 77,2)\n")
P(HEAD)
res = {}
for nm, rs in L.items():
    t, ok = line(nm, rs, base)
    res[nm] = ok
    P(t)
P("\n## Yardsticks — score vs K5N\n\n| line | half | ΔΣ | shuffled-size mean ΔΣ | excess | one-sided p | day-block CI of ΔΣ (95 %) |\n|---|---|---|---|---|---|---|")
rng = np.random.default_rng(896)
for nm, key in (("SCORE raw", "size"), ("SCORE neutral", "size_n")):
    for h in ("A1", "A2", "ALL"):
        rs = R.pick(base, h)
        p = np.array([r["pnl"] for r in rs])
        f = np.array([r[key] for r in rs])
        act = (p * (f - 1)).sum()
        perms = np.array([rng.permutation(f) for _ in range(10000)])
        sh = (p[None, :] * (perms - 1)).sum(axis=1)
        pv = ((sh >= act).sum() + 1) / 10001
        ci = "—"
        if h != "ALL":
            lo, hi = R.boot_ci(C.daily(R.pick(L[nm], h), *R.HALF[h]) - C.daily(R.pick(base, h), *R.HALF[h]))
            ci = f"[{lo:+.1f}; {hi:+.1f}]"
        P(f"| {nm} | {h} | {act:+.1f} | {sh.mean():+.1f} | {act - sh.mean():+.1f} | {pv:.4f} | {ci} |")
P("\nWith w2 30 on top and vs the stack lines (day-block CI of ΔΣ, A1 / A2):\n\n| pair | ΔΣ A1 | CI A1 | ΔΣ A2 | CI A2 |\n|---|---|---|---|---|")
for a, b in (("SCORE raw + w2 30", "K5N"), ("SCORE neutral + w2 30", "K5N"), ("SCORE raw + w2 30", "L3 = «R» + w2 30"), ("SCORE neutral + w2 30", "L3 = «R» + w2 30"), ("SCORE raw", "O3 = skip OIdn + OIup ×1,5"),
             ("SCORE neutral", "O3 = skip OIdn + OIup ×1,5"), ("SCORE raw + w2 30", "O3 + w2 30"), ("SCORE neutral + w2 30", "O3 + w2 30")):
    cells = []
    for h in ("A1", "A2"):
        dd_ = C.daily(R.pick(L[a], h), *R.HALF[h]) - C.daily(R.pick(L[b], h), *R.HALF[h])
        lo, hi = R.boot_ci(dd_)
        cells.append(f"{R.tot(L[a], h) - R.tot(L[b], h):+.1f} | [{lo:+.1f}; {hi:+.1f}]")
    P(f"| {a} vs {b} | {cells[0]} | {cells[1]} |")
P("\nΣ without the best trade: " + "; ".join(f"{nm} {sum(r['pnl'] for r in rs) - max(r['pnl'] for r in rs):+.1f}" for nm, rs in L.items()))

# ------------------------------------------------------------------ leave-one-sign-out (observation)
P("\n## Observation: the score without one sign (never used to edit the scheme)\n\n| dropped sign | raw ΔΣ A1 / A2 | raw Σ | raw dd A1 / A2 | neutral ΔΣ A1 / A2 | neutral Σ |\n|---|---|---|---|---|---|")
for drop in SEL:
    nm = [s for s in SEL if s != drop]
    for r in rows:
        r["_sz"] = X.size_of(X.score(r, nm))
    c2 = 1.0 / np.mean([r["_sz"] for r in rows if r["half"] == "A1"])
    raw = sized(rows, lambda r: r["_sz"])
    neu = sized(rows, lambda r: r["_sz"] * c2)
    P(f"| {drop} | {R.tot(raw, 'A1') - R.tot(base, 'A1'):+.1f} / {R.tot(raw, 'A2') - R.tot(base, 'A2'):+.1f} | {R.tot(raw):+.1f} | {R.st(raw, 'A1')['dd']:.1f} / {R.st(raw, 'A2')['dd']:.1f} | "
      f"{R.tot(neu, 'A1') - R.tot(base, 'A1'):+.1f} / {R.tot(neu, 'A2') - R.tot(base, 'A2'):+.1f} | {R.tot(neu):+.1f} |")

# ------------------------------------------------------------------ monthly
P("\n## Monthly Σ $ (entry month; December = 01.12–04.12)\n\n| line | " + " | ".join(m[5:] for m in X.MONTHS) + " | Σ | months > 0 of 11 (01–11) |\n|---|" + "---|" * (len(X.MONTHS) + 2))
for nm, rs in L.items():
    mo = monthly(rs)
    P(f"| {nm} | " + " | ".join(f"{mo[m]:+.1f}" for m in X.MONTHS) + f" | {sum(mo.values()):+.1f} | {sum(v > 0 for k, v in mo.items() if k != '2026-12')} (worst {min(v for k, v in mo.items() if k != '2026-12'):+.1f}) |")
mo0 = monthly(base)
for nm in ("SCORE neutral + w2 30", "SCORE raw + w2 30", "L3 = «R» + w2 30", "O3 = skip OIdn + OIup ×1,5"):
    mo = monthly(L[nm])
    P(f"\n{nm} above K5N in {sum(mo[m] > mo0[m] for m in X.MONTHS if m != '2026-12')} of 11 full months.")

# ------------------------------------------------------------------ trades file
with open(f"{DATA}/trades-score.csv", "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["sym", "day", "half", "kind", "pnl_k5n", "pnl_w30", "score", "size", "size_neutral"] + ["f_" + n for n, *_ in X.SIGNS])
    for r in sorted(rows, key=lambda r: r["ent"]):
        w.writerow([r["sym"], r["day"], r["half"], r["kind"], f"{r['pnl']:.4f}", f"{r['pnl30']:.4f}", r["score"], r["size"], f"{r['size_n']:.4f}"] + [int(r["f_" + n]) for n, *_ in X.SIGNS])
P("\nPASS summary: " + "; ".join(f"{nm}: {'yes' if ok else 'no'}" for nm, ok in res.items()))
