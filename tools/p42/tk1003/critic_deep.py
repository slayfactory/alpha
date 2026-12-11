#!/usr/bin/env python3
"""TK-1003 critic, deep dive (seen data, NOT pre-registered): (A) parts of the five pre-registered pools' skipped sets; (B) what «negative in both years» can see;
(C) the nearest-to-working pools — «a next level stands beyond ours», «calm coin» (H-371), «the coin fell > 3,3 % in the hour before» — skip, half size, size up;
(D) the same pools as sizes; (E) next level x wide coin; (F) wide coins at 1,5x against a random third. Pick-on-one-year / read-on-the-other and the selection test: critic_scan.py.

  python -X utf8 tools/p42/tk1003/critic_deep.py kb/task/TK-1003/data/rows.csv docs/research/reviews/tk1003-critic-2026-12-11/critic_setup.csv > docs/research/reviews/tk1003-critic-2026-12-11/critic_deep.md"""
import copy
import os
import sys

import numpy as np

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from critic_lib import *  # noqa: E402,F401,F403
from rules import ROLL, apply_pool, edges, make_pool, pick_cells  # noqa: E402

D, miss = load_all(sys.argv[1], sys.argv[2])
WHOLE = ("2025-08-01", "2026-12-10")
PER = Y + (("2026 to 13.11", "2026-01-01", "2026-11-13"), NEW)
rng = np.random.default_rng(100302)


def P(s=""):
    print(s)


def pm(x, lo, hi, c):
    return pp_month(x, lo, hi, c)


def runs(g):
    """longest run of stops in a row / of minuses (stop or small) in a row, by entry order."""
    bs = bm = cs = cm = 0
    for r in sorted(g, key=lambda r: r["ent"]):
        cs = cs + 1 if r["cl"] == "stop" else 0
        cm = cm + 1 if r["cl"] != "win" else 0
        bs, bm = max(bs, cs), max(bm, cm)
    return bs, bm


def metrics(g, c, lo=WHOLE[0], hi=WHOLE[1]):
    m = key_metrics(g, lo, hi, c)
    mv = np.array(list(m["months"].values()))
    m["sharpe"] = float(mv.mean() / mv.std(ddof=1) * np.sqrt(12)) if len(mv) > 2 and mv.std() > 0 else float("nan")
    m["dd"] = maxdd(inp(g, lo, hi), lo, hi, c)
    m["neg_months"] = int((mv < 0).sum())
    m["runs"] = runs(inp(g, lo, hi))
    return m


def mrow(name, g, c):
    m = metrics(g, c)
    return (f"| {name} | {m['n']} | {m['stop'][0]} · {fc(m['stop'][1])} | {m['small'][0]} · {fc(m['small'][1])} | {m['win'][0]} · {fc(m['win'][1])} | {fc(m['pp'])} | {fc(m['win_rate'], 1, False)} | {fc(m['stops_mo'], 2, False)} | "
            f"{m['runs'][0]} / {m['runs'][1]} | {fc(m['worst'])} | {m['neg_months']} | {m['ge3']} of {len(m['months'])} | {m['rehigh']} | {fc(m['dd'], 2, False)} | {fc(m['sharpe'], 2, False)} |")


MH = ("| set | trades | stops n · Σ | small n · Σ | wins n · Σ | pp a month | win rate % | stops a month | max stops / minuses in a row | worst month % | months < 0 | months ≥ 3 % | перехай days | max drawdown % | Sharpe (months) |\n"
      "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")

rows0, fc0 = D["K0N"]
fc25 = inp(fc0, *Y[0][1:])
E4 = edges(fc25)
cells, A1, A2 = pick_cells(fc25, E4)
POOLS = {"A1 flat-24 h coins": make_pool(A1, E4), "A2 four kinds": make_pool(A2, E4)}
for k, (t, f) in ROLL.items():
    POOLS[k] = f

P("# TK-1003 critic — deep dive (seen data; nothing here is pre-registered)")
P()
P("## A. The five pre-registered pools: what the skipped trades are made of (K0N first-come, no slot re-use), and whether a few trades carry the minus")
P()
P("| pool | year | skipped trades | stops n · Σ | small n · Σ | wins n · Σ | net | top 3 wins Σ | net without them | months the skip helps / months with a skipped trade | exec Δ pp a month (re-run) |")
P("|---|---|---|---|---|---|---|---|---|---|---|")
for pk, ex in POOLS.items():
    kept, _ = apply_pool(rows0, ex)
    for y, lo, hi in Y:
        g = [r for r in inp(fc0, lo, hi) if ex(r)]
        x, s = three(g)
        top = sorted((r["pct"] for r in g), reverse=True)[:3]
        mo = {}
        for r in g:
            mo[r["mo"]] = mo.get(r["mo"], 0.0) + r["pct"]
        d = pm(lines(inp(kept, lo, hi))["net"] - lines(inp(fc0, lo, hi))["net"], lo, hi, "K0N")
        P(f"| {pk} | {y} | {s} | {fc(sum(top))} | {fc(x['net'] - sum(top))} | {sum(v < 0 for v in mo.values())} / {len(mo)} | {fc(d)} |")
P()

P("## B. What can «Σ < 0 in both years» see? (a kind of 62 + 98 trades = a quarter; trades drawn from the 639 results; its stop share raised, the rest unchanged)")
P()
allp = np.array([r["pct"] for r in fc0])
st = np.array([r["pct"] for r in fc0 if r["cl"] == "stop"])
ns = np.array([r["pct"] for r in fc0 if r["cl"] != "stop"])
P(f"Base: stop share {len(st) / len(allp) * 100:.1f} %, mean stop {fc(float(st.mean()))}, mean non-stop trade {fc(float(ns.mean()), 3)}, per trade {fc(float(allp.mean()), 3)}.")
P()
P("| the kind's true stop share | its true per-trade result | money a month if skipped (160 trades in 16,3 months) | P(Σ < 0 in 2025) | P(Σ < 0 in 2026) | P(both) = seen as «negative in both years» |")
P("|---|---|---|---|---|---|")
for mult in (1.0, 1.5, 2.0, 2.5, 3.0):
    ps = len(st) / len(allp) * mult
    res = []
    for n in (62, 98):
        isst = rng.random((4000, n)) < ps
        v = np.where(isst, rng.choice(st, (4000, n)), rng.choice(ns, (4000, n))).sum(1)
        res.append(v < 0)
    mu = ps * st.mean() + (1 - ps) * ns.mean()
    P(f"| {ps * 100:.1f} % ({mult:g}×) | {fc(float(mu), 3)} | {fc(float(-mu * 160 / 16.3))} | {res[0].mean() * 100:.0f} % | {res[1].mean() * 100:.0f} % | {(res[0] & res[1]).mean() * 100:.0f} % |")
P()

# ───────────────────────── C. candidates ─────────────────────────
CAND = {
    "NEXT: a next level stands beyond ours (below the level we break)": lambda r: r["next"] >= 1,
    "CALM: 24 h range of the coin < 35,1 % (H-371; rows without a range kept)": lambda r: r["rng24"] == r["rng24"] and r["rng24"] < 35.1,
    "FELL1H: the coin fell more than 3,33 % in the hour before the entry": lambda r: r["pre1"] == r["pre1"] and r["pre1"] <= -3.326,
    "NEXT or CALM (trade only: no next level AND wide coin)": lambda r: r["next"] >= 1 or (r["rng24"] == r["rng24"] and r["rng24"] < 35.1),
    "NEXT and CALM (skip only when both)": lambda r: r["next"] >= 1 and (r["rng24"] == r["rng24"] and r["rng24"] < 35.1),
}


def null(rows, k, c, base_net, draws=1000):
    ent = [r["ent"] for r in rows]
    ext = [r["ext"] for r in rows]
    pct = [r["pct"] for r in rows]
    pid = [[lo <= r["day"] <= hi for _, lo, hi in Y] for r in rows]
    N = len(rows)
    out = np.zeros((draws, 2))
    for d in range(draws):
        drop = set(rng.choice(N, k, replace=False).tolist())
        busy, tot = -1, [0.0, 0.0]
        for i in range(N):
            if i in drop or ent[i] < busy:
                continue
            busy = ext[i]
            for j in (0, 1):
                if pid[i][j]:
                    tot[j] += pct[i]
        out[d] = [pm(tot[j] - base_net[j], Y[j][1], Y[j][2], c) for j in (0, 1)]
    return out


P("## C. Nearest-to-working pools — skip, against trading everything")
P()
for name, ex in CAND.items():
    P(f"### {name}")
    P()
    P("| cell | period | everything: n · stops · small · wins · net | skipped trades: n · stops · small · wins · net | per trade skipped / kept | stops cut % / trades cut % | Δ pp a month (first-come re-run) | random cut of the same size: Δ ≥ pool |")
    P("|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        rows, base = D[c]
        kept, _ = apply_pool(rows, ex)
        k = sum(1 for r in rows if ex(r))
        nl = null(rows, k, c, [lines(inp(base, lo, hi))["net"] for _, lo, hi in Y]) if name.startswith(("NEXT:", "CALM", "FELL")) else None
        for j, (lab_, lo, hi) in enumerate(PER):
            b = inp(base, lo, hi)
            if not b:
                continue
            xb, sb = three(b)
            sk = [r for r in b if ex(r)]
            kp = [r for r in b if not ex(r)]
            xs, ss = three(sk)
            d = pm(lines(inp(kept, lo, hi))["net"] - xb["net"], lo, hi, c)
            pv = f"{(np.sum(nl[:, j] >= d) + 1) / (len(nl) + 1) * 100:.0f} % of 1 000" if nl is not None and j < 2 else ""
            sc = xs["stop"][0] / xb["stop"][0] * 100 if xb["stop"][0] else float("nan")
            P(f"| {c} | {lab_} | {sb.replace(' | ', ' · ', 1).replace(' | ', ' ; ')} | {ss.replace(' | ', ' · ', 1).replace(' | ', ' ; ')} | {fc(xs['net'] / xs['n'], 3) if xs['n'] else '—'} / {fc(sum(r['pct'] for r in kp) / len(kp), 3) if kp else '—'} | {sc:.0f} / {len(sk) / len(b) * 100:.0f} | {fc(d)} | {pv} |")
    P()
    P(MH)
    for c in CELLS:
        rows, base = D[c]
        kept, drop = apply_pool(rows, ex)
        P(mrow(f"{c} everything", base, c))
        P(mrow(f"{c} pool kept", kept, c))
        P(mrow(f"{c} only the skipped", drop, c))
    P()

# months of NEXT and CALM, K0N
P("### Months, K0N: everything · skipped by NEXT (n · stops · Σ) · kept by NEXT · skipped by CALM (n · stops · Σ) · kept by CALM")
P()
P("| month | everything | NEXT skipped | NEXT kept | CALM skipped | CALM kept |")
P("|---|---|---|---|---|---|")
exN, exC = list(CAND.values())[0], list(CAND.values())[1]
kN, _ = apply_pool(rows0, exN)
kC, _ = apply_pool(rows0, exC)
helpN = helpC = 0
ms = months_of(*WHOLE, "K0N")
for m in ms:
    b = [r for r in fc0 if r["mo"] == m]
    sN = [r for r in b if exN(r)]
    sC = [r for r in b if exC(r)]
    vN, vC = sum(r["pct"] for r in kN if r["mo"] == m), sum(r["pct"] for r in kC if r["mo"] == m)
    vb = sum(r["pct"] for r in b)
    helpN += vN > vb + 1e-9
    helpC += vC > vb + 1e-9
    P(f"| {m} | {len(b)} · {sum(r['cl'] == 'stop' for r in b)} st · {fc(vb)} | {len(sN)} · {sum(r['cl'] == 'stop' for r in sN)} st · {fc(sum(r['pct'] for r in sN))} | {fc(vN)} | {len(sC)} · {sum(r['cl'] == 'stop' for r in sC)} st · {fc(sum(r['pct'] for r in sC))} | {fc(vC)} |")
P()
P(f"Months in which the skip beats trading everything: NEXT {helpN} of {len(ms)}, CALM {helpC} of {len(ms)}.")
P()

# what NEXT rests on; day bootstrap
P("### NEXT — what it rests on (K0N first-come)")
P()
for y, lo, hi in Y + (("whole", *WHOLE),):
    g = inp(fc0, lo, hi)
    a = [r for r in g if exN(r)]
    b = [r for r in g if not exN(r)]
    days = sorted({r["day"] for r in g})
    sa = {d: [0.0, 0] for d in days}
    sb = {d: [0.0, 0] for d in days}
    for r in a:
        sa[r["day"]][0] += r["pct"]
        sa[r["day"]][1] += 1
    for r in b:
        sb[r["day"]][0] += r["pct"]
        sb[r["day"]][1] += 1
    A = np.array([sa[d] for d in days])
    B = np.array([sb[d] for d in days])
    ix = rng.integers(0, len(days), (4000, len(days)))
    da = A[ix].sum(1)
    db = B[ix].sum(1)
    ok = (da[:, 1] > 0) & (db[:, 1] > 0)
    diff = da[ok, 0] / da[ok, 1] - db[ok, 0] / db[ok, 1]
    sta, stb = sum(r["cl"] == "stop" for r in a), sum(r["cl"] == "stop" for r in b)
    worst = sorted(a, key=lambda r: r["pct"])[:3]
    best = sorted(a, key=lambda r: -r["pct"])[:3]
    P(f"- {y}: next level beyond {len(a)} trades, per trade {fc(sum(r['pct'] for r in a) / len(a), 3)}, stops {sta} ({sta / len(a) * 100:.1f} %); no next level {len(b)} trades, {fc(sum(r['pct'] for r in b) / len(b), 3)}, stops {stb} ({stb / len(b) * 100:.1f} %); "
      f"difference {fc(sum(r['pct'] for r in a) / len(a) - sum(r['pct'] for r in b) / len(b), 3)} [{fc(float(np.percentile(diff, 5)), 3)}; {fc(float(np.percentile(diff, 95)), 3)}] (bootstrap by days, 90 %); "
      f"Σ of the skipped {fc(sum(r['pct'] for r in a))}; without its 3 worst trades {fc(sum(r['pct'] for r in a) - sum(r['pct'] for r in worst))}; without its 3 best {fc(sum(r['pct'] for r in a) - sum(r['pct'] for r in best))}.")
P()
P("Distance to the next level (trades with a next level; thirds of the whole window; K0N): per trade and stop share by year.")
P()
gN = [r for r in fc0 if exN(r) and r["next_dist_pct"] == r["next_dist_pct"]]
e3 = np.percentile([r["next_dist_pct"] for r in gN], [100 / 3, 200 / 3])
P(f"| distance of the next level from ours | 2025 n · stops · Σ · per trade | 2026 n · stops · Σ · per trade |")
P("|---|---|---|")
for nm, f in ((f"near, ≤ {e3[0]:.2f} %", lambda r: r["next_dist_pct"] <= e3[0]), (f"middle, ≤ {e3[1]:.2f} %", lambda r: e3[0] < r["next_dist_pct"] <= e3[1]), (f"far, > {e3[1]:.2f} %", lambda r: r["next_dist_pct"] > e3[1])):
    cs = []
    for _, lo, hi in Y:
        g = [r for r in inp(gN, lo, hi) if f(r)]
        cs.append(f"{len(g)} · {sum(r['cl'] == 'stop' for r in g)} · {fc(sum(r['pct'] for r in g))} · {fc(sum(r['pct'] for r in g) / len(g), 3) if g else '—'}")
    P(f"| {nm} | {cs[0]} | {cs[1]} |")
P()
P("NEXT × FELL1H (K0N first-come): n · stops · Σ % · per trade.")
P()
P("| | 2025 | 2026 |")
P("|---|---|---|")
exF = list(CAND.values())[2]
for nm, f in (("no next level, did not fall 3,3 % in the hour", lambda r: not exN(r) and not exF(r)), ("no next level, fell", lambda r: not exN(r) and exF(r)),
              ("next level, did not fall", lambda r: exN(r) and not exF(r)), ("next level, fell", lambda r: exN(r) and exF(r))):
    cs = []
    for _, lo, hi in Y:
        g = [r for r in inp(fc0, lo, hi) if f(r)]
        cs.append(f"{len(g)} · {sum(r['cl'] == 'stop' for r in g)} · {fc(sum(r['pct'] for r in g))} · {fc(sum(r['pct'] for r in g) / len(g), 3) if g else '—'}")
    P(f"| {nm} | {cs[0]} | {cs[1]} |")
P()

# ───────────────────────── size direction ─────────────────────────
P("## D. The opposite direction and size — the same trades, weights instead of a skip (no slot change; K0N / K5N)")
P()


def weighted(g, wf):
    out = []
    for r in g:
        q = dict(r)
        q["pct"] = r["pct"] * wf(r)
        out.append(q)
    return out


isN = exN
isC = exC
isW = lambda r: r["rng24"] == r["rng24"] and r["rng24"] >= 35.1
SCH = {
    "everything at 1×": lambda r: 1.0,
    "next level beyond → half size": lambda r: 0.5 if isN(r) else 1.0,
    "next level beyond → skip (same trades, no re-run)": lambda r: 0.0 if isN(r) else 1.0,
    "calm coin → half size": lambda r: 0.5 if isC(r) else 1.0,
    "wide coin → 1,5× (leverage on a third of the trades, В-274)": lambda r: 1.5 if isW(r) else 1.0,
    "wide coin 1,5× and calm coin 0,5×": lambda r: 1.5 if isW(r) else 0.5 if isC(r) else 1.0,
    "no next level → 1,5× (leverage, В-274)": lambda r: 1.0 if isN(r) else 1.5,
    "no next level 1,5× and next level 0,5×": lambda r: 0.5 if isN(r) else 1.5,
    "next level 0,5× and calm 0,5× (both → 0,25×)": lambda r: (0.5 if isN(r) else 1.0) * (0.5 if isC(r) else 1.0),
    "coin that stopped in the last 183 days → 1,5× (leverage)": lambda r: 1.5 if r["ps183"] >= 1 else 1.0,
}
for c in CELLS:
    base = D[c][1]
    P(f"### {c}")
    P()
    P("| sizes | pp a month 2025 · 2026 · 14.11–10.12 | Δ to 1× 2025 · 2026 | stops Σ % 2025 · 2026 | worst month % | months < 0 | months ≥ 3 % | перехай days | max drawdown % | Sharpe (months) | pp a month per 1 % of drawdown |")
    P("|---|---|---|---|---|---|---|---|---|---|---|")
    b0 = [pm(lines(inp(base, lo, hi))["net"], lo, hi, c) for _, lo, hi in Y]
    for nm, wf in SCH.items():
        g = weighted(base, wf)
        v = [pm(lines(inp(g, lo, hi))["net"], lo, hi, c) for _, lo, hi in Y + (NEW,)]
        st_ = [lines(inp(g, lo, hi))["stop"][1] for _, lo, hi in Y]
        m = metrics(g, c)
        P(f"| {nm} | {fc(v[0])} · {fc(v[1])} · {fc(v[2])} | {fc(v[0] - b0[0])} · {fc(v[1] - b0[1])} | {fc(st_[0])} · {fc(st_[1])} | {fc(m['worst'])} | {m['neg_months']} | {m['ge3']} of {len(m['months'])} | {m['rehigh']} | {fc(m['dd'], 2, False)} | {fc(m['sharpe'], 2, False)} | {fc(m['pp'] / m['dd'], 2, False)} |")
    P()

P("## E. Next level × wide coin (K0N first-come): n · stops · Σ % · per trade, by year; K5N Σ beside")
P()
P("| | 2025 | 2026 | 14.11–10.12 | K5N 2025 · 2026 |")
P("|---|---|---|---|---|")
for nm, f in (("no next level, wide coin", lambda r: not isN(r) and isW(r)), ("no next level, calm coin", lambda r: not isN(r) and not isW(r)),
              ("next level, wide coin", lambda r: isN(r) and isW(r)), ("next level, calm coin", lambda r: isN(r) and not isW(r))):
    cs = []
    for _, lo, hi in Y + (NEW,):
        g = [r for r in inp(fc0, lo, hi) if f(r)]
        cs.append(f"{len(g)} · {sum(r['cl'] == 'stop' for r in g)} · {fc(sum(r['pct'] for r in g))} · {fc(sum(r['pct'] for r in g) / len(g), 3) if g else '—'}")
    k5 = [sum(r["pct"] for r in inp(D["K5N"][1], lo, hi) if f(r)) for _, lo, hi in Y]
    P(f"| {nm} | {cs[0]} | {cs[1]} | {cs[2]} | {fc(k5[0])} · {fc(k5[1])} |")
P()

# random third at 1,5x against the wide coins at 1,5x; random subset of the NEXT size skipped is in section C
P("## F. Is «wide coin → 1,5×» more than leverage on any third? (2 000 random sets of the same number of trades at 1,5×, K0N / K5N)")
P()
for c in CELLS:
    base = D[c][1]
    wide = [isW(r) for r in base]
    k = sum(wide)
    pct = np.array([r["pct"] for r in base])
    yi = [np.array([lo <= r["day"] <= hi for r in base]) for _, lo, hi in Y]
    div = [ndays(lo, hi, c) / DAY for _, lo, hi in Y]
    obs = [float((pct * 0.5 * np.array(wide))[yi[j]].sum() / div[j]) for j in (0, 1)]
    g = weighted(base, lambda r: 1.5 if isW(r) else 1.0)
    dd_obs = maxdd(g, *WHOLE, c)
    sim, dds = [], []
    for _ in range(2000):
        m = np.zeros(len(base), bool)
        m[rng.choice(len(base), k, replace=False)] = True
        sim.append([float((pct * 0.5 * m)[yi[j]].sum() / div[j]) for j in (0, 1)])
        gg = [dict(r, pct=r["pct"] * (1.5 if m[i] else 1.0)) for i, r in enumerate(base)]
        dds.append(maxdd(gg, *WHOLE, c))
    sim, dds = np.array(sim), np.array(dds)
    P(f"- {c}: wide coins {k} trades at 1,5× add {fc(obs[0])} / {fc(obs[1])} pp a month (2025 / 2026), max drawdown {fc(dd_obs, 2, False)} %; a random {k} trades at 1,5× add {fc(float(sim[:, 0].mean()))} [{fc(float(np.percentile(sim[:, 0], 5)))}; {fc(float(np.percentile(sim[:, 0], 95)))}] / "
      f"{fc(float(sim[:, 1].mean()))} [{fc(float(np.percentile(sim[:, 1], 5)))}; {fc(float(np.percentile(sim[:, 1], 95)))}], max drawdown {fc(float(dds.mean()), 2, False)} [{fc(float(np.percentile(dds, 5)), 2, False)}; {fc(float(np.percentile(dds, 95)), 2, False)}]; "
      f"random ≥ wide in both years: {((sim[:, 0] >= obs[0]) & (sim[:, 1] >= obs[1])).mean() * 100:.1f} %; in 2025 {(sim[:, 0] >= obs[0]).mean() * 100:.1f} %, in 2026 {(sim[:, 1] >= obs[1]).mean() * 100:.1f} %.")
P()
