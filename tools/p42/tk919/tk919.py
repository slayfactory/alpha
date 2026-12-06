#!/usr/bin/env python3
"""TK-919 (PS-1194): H20 — after a real loss (RL = stop or pnl ≤ −10 $) on a coin, the next trade on that coin → size ×1,5; В-261 stages 1–3.

  python3 tk919.py <tk917 out dir> <tk912 out dir> <out dir>

Rows: K0 from TK-917 (cells none / w / l / p), K0N / K5N from TK-912 (none / w / l / wl / p); gate: K0N / K5N rows of both dumps equal.
H20 flag on each cell's own list: an RL arms the coin at its exit ms; the first trade on the coin with entry > that exit is flagged and disarms; state carried 2025 → 2026.
Cells: H1 any time ×1,5; H2 within 30 d ×1,5; H1 n / H2 n budget-neutral (factor from the other year). Levers: TK-912 `levered` (sizes multiply, skips unite).
"""
import collections
import csv
import datetime as dt
import itertools
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk912"))
import h19 as H  # noqa: E402

stat, f1, f0, fsh, scaled, levered = H.stat, H.f1, H.f0, H.fsh, H.scaled, H.levered
SPAN = H.SPAN
YEARS = ["2025", "2026"]
DAY = 86400000
X_RL = -10.0
SEED = 919
BASES = ["K0", "K5N", "K0N"]
VERD = ["K0", "K5N"]
HC = ["H1", "H2", "H1 n", "H2 n"]
HDESC = {"H1": "next trade after RL ×1,5 (any time)", "H2": "next trade after RL ×1,5 (≤ 30 d)", "H1 n": "H1 budget-neutral", "H2 n": "H2 budget-neutral"}
ATOMS = ["S1", "R30", "w2 30", "l2s 2", "O3 skip", "O3 ×1,5", "P5"]
LEV = [("S1 ×1,5", ["S1"], None), ("R30 ×1,5", ["R30"], None), ("w2 30", ["w2 30"], None), ("l2s 2,0 %", ["l2s 2"], None), ("O3 skip", ["O3 skip"], None),
       ("O3 ×1,5", ["O3 ×1,5"], None), ("O3 both", ["O3 skip", "O3 ×1,5"], None), ("score neutral", [], "score neutral"), ("score raw", [], "score raw"), ("P5", ["P5"], None)]


def ddmm(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%d.%m.%y %H:%M")


def load(path, bases):
    out = collections.defaultdict(list)
    for r in csv.DictReader(open(path)):
        if r["base"] not in bases:
            continue
        x = dict(year=r["year"], base=r["base"], cell=r["cell"], w=r["w"], sym=r["sym"], sig=int(r["sig"]), ent=int(r["ent"]), ext=int(r["ext"]), day=r["day"],
                 kind=r["kind"], pnl=float(r["pnl"]), h2=r["h2"], s1=r["s1"] == "1", rep=r["rep"] == "1", oiup=r["oiup"] == "1", oidn=r["oidn"] == "1",
                 size=float(r["size"]), p5=float(r["p5"]))
        x["key"] = (x["w"], x["sym"], x["sig"])
        x["rl"] = x["kind"] == "stop" or x["pnl"] <= X_RL
        out[(x["base"], x["cell"])].append(x)
    return out


def flag(rows):
    """H20 flags in place on a two-year list of one (base, cell)."""
    g = collections.defaultdict(list)
    for r in rows:
        r["h20"] = False
        r["gap_d"] = float("nan")
        r["rlref"] = None
        g[r["sym"]].append(r)
    for sym, rs in g.items():
        ev = sorted([(r["ext"], 0, i) for i, r in enumerate(rs)] + [(r["ent"], 1, i) for i, r in enumerate(rs)])
        armed = None
        for t, k, i in ev:
            r = rs[i]
            if k == 0:
                if r["rl"]:
                    armed = r
            elif armed is not None and r["ent"] > armed["ext"]:
                r["h20"] = True
                r["gap_d"] = (r["ent"] - armed["ext"]) / DAY
                r["rlref"] = armed
                armed = None


def hm(cell, r, fac):
    """size multiplier of an H20 cell for row r; fac[(cell, year)] = neutral factor."""
    base = cell.split()[0]
    hit = r["h20"] and (base == "H1" or r["gap_d"] <= 30)
    m = 1.5 if hit else 1.0
    if cell.endswith(" n"):
        m *= fac[(cell, r["year"])]
    return m


def hcell(cell, rows, fac):
    return scaled(rows, fac=lambda r: hm(cell, r, fac))


def yr(rows, y):
    return [r for r in rows if r["year"] == y]


def boot(dv, rng, n=2000):
    L = len(dv)
    bl = max(1, math.ceil(L ** (1 / 3)))
    nb = math.ceil(L / bl)
    st = rng.integers(0, L - bl + 1, size=(n, nb))
    idx = (st[:, :, None] + np.arange(bl)[None, None, :]).reshape(n, -1)[:, :L]
    s = dv[idx].sum(axis=1)
    return np.percentile(s, 5), np.percentile(s, 95)


def tot(rows):
    return sum(r["pnl"] for r in rows)


def exposure(rows, mult):
    """peak concurrent margin $ (500 $ × m per open position)."""
    ev = []
    for r, m in zip(rows, mult):
        if m > 0:
            ev.append((r["ent"], 1, 500 * m))
            ev.append((r["ext"], 0, -500 * m))
    ev.sort()
    c = mx = 0.0
    for _, _, d in ev:
        c += d
        mx = max(mx, c)
    return mx


def main():
    d17, d12, outd = sys.argv[1:4]
    os.makedirs(outd, exist_ok=True)
    rng = np.random.default_rng(SEED)
    rows = collections.defaultdict(list)
    a17 = collections.defaultdict(list)
    a12 = collections.defaultdict(list)
    for y in YEARS:
        for k, v in load(f"{d17}/rows-{y}.csv", BASES).items():
            a17[k] += v
        for k, v in load(f"{d12}/rows-{y}.csv", ["K0N", "K5N"]).items():
            a12[k] += v
    o = []
    W = o.append
    W("# TK-919 — H20: the next trade on a coin after a real loss → ×1,5 (PS-1194, В-261 stages 1–3)\n")
    W("Found on these data (TK-917 serial finding, both years seen). Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L. RL = stop or pnl ≤ −10 $.\n")
    # gate
    gate = []
    for k in a17:
        if k[0] == "K0":
            rows[k] = a17[k]
            continue
        sig = lambda rs: sorted((r["year"], r["sym"], r["ent"], r["ext"], round(r["pnl"], 6), r["kind"]) for r in rs)  # noqa: E731
        gate.append(f"{k[0]} {k[1]}: {'equal' if sig(a17[k]) == sig(a12.get(k, [])) else 'DIFFERENT'} ({len(a17[k])} rows)")
    for k, v in a12.items():
        rows[k] = v
    W("Gate (TK-917 dump vs TK-912 dump, K0N / K5N): " + "; ".join(gate) + ".\n")
    for k in rows:
        rows[k].sort(key=lambda r: (r["ent"], r["sym"]))
        flag(rows[k])
    # frozen lever factors for K0 (TK-903 / TK-905 method: 2026 A1 base rows)
    k0a1 = [r for r in rows[("K0", "none")] if r["year"] == "2026" and r["h2"] == "A1"]
    H.CN["K0"] = 1.0 / np.mean([r["size"] for r in k0a1])
    H.P5F["K0"] = len(k0a1) / sum(r["p5"] for r in k0a1)
    W(f"Lever factors: score neutral K0 {H.CN['K0']:.4f} (computed, 2026 A1, {len(k0a1)} rows), K0N {H.CN['K0N']}, K5N {H.CN['K5N']}; P5 K0 {H.P5F['K0']:.4f} (computed), K0N {H.P5F['K0N']}, K5N {H.P5F['K5N']}.\n")
    # neutral factors (other year, base none list)
    fac = {}
    for b in BASES:
        for c in ("H1", "H2"):
            for y in YEARS:
                oth = "2026" if y == "2025" else "2025"
                rs = yr(rows[(b, "none")], oth)
                fac[(b, c + " n", y)] = len(rs) / sum(hm(c, r, {}) for r in rs)
        for y in ("2024",):
            for c in ("H1", "H2"):
                rs = rows[(b, "none")]
                fac[(b, c + " n", y)] = len(rs) / sum(hm(c, r, {}) for r in rs)
    F = {b: {(c, y): fac[(b, c, y)] for c in ("H1 n", "H2 n") for y in YEARS} for b in BASES}
    W("Neutral factors (from the other year): " + "; ".join(f"{b} H1 n {F[b][('H1 n', '2025')]:.4f} / {F[b][('H1 n', '2026')]:.4f}, H2 n {F[b][('H2 n', '2025')]:.4f} / {F[b][('H2 n', '2026')]:.4f}" for b in BASES)
      + ". Frozen for 2024 (2025 + 2026 pooled): " + "; ".join(f"{b} H1 n {fac[(b, 'H1 n', '2024')]:.4f}, H2 n {fac[(b, 'H2 n', '2024')]:.4f}" for b in BASES) + ".\n")

    # ============================================================ stage 1
    W("\n## Stage 1 — H20 alone (verdict: K0 AND K5N; K0N context)\n")
    W("Rule: ΔΣ > 0 in 2025 AND 2026, dd ≤ 1,2 × base dd each year.\n")
    S1 = {}
    for b in BASES:
        base = rows[(b, "none")]
        p1 = rows.get((b, "p"))
        W(f"\n### {b}\n")
        for y in YEARS:
            s = stat(yr(base, y), y)
            fl = [r for r in yr(base, y) if r["h20"]]
            fl30 = [r for r in fl if r["gap_d"] <= 30]
            W(f"- {y} base: {s['n']} trades, Σ {f1(s['tot'])} $ ({f1(s['tot'] / 5)} %), Sharpe {fsh(s['sh'])}, dd {f0(s['dd'])} $, gap {s['gap']:.0f} d, stops {s['ns']} · {f1(s['ss'])}. "
              f"Flagged H1: {len(fl)} trades, RL {sum(r['rl'] for r in fl)}, stops {sum(r['kind'] == 'stop' for r in fl)}, wins {sum(r['pnl'] > 0 for r in fl)}, Σ at ×1 {f1(tot(fl))}; "
              f"H2: {len(fl30)}, RL {sum(r['rl'] for r in fl30)}, Σ {f1(tot(fl30))}.")
        W("")
        W("| cell | boosted 25 · 26 | ΔΣ 2025 [90 %] | ΔΣ 2026 [90 %] | Σ 25 / 26 | Sharpe 25 / 26 | dd 25 / 26 (limit) | gap d 25 / 26 | placebo P 25 / 26 | p = 1 Δ 25 / 26 | Δ w/o top 3 25 / 26 | holds |")
        W("|---|---|---|---|---|---|---|---|---|---|---|---|")
        for c in HC:
            cs, dl, ci, pl, p1d, wo, nb = {}, {}, {}, {}, {}, {}, {}
            for y in YEARS:
                by = yr(base, y)
                m = np.array([hm(c, r, F[b]) for r in by])
                pn = np.array([r["pnl"] for r in by])
                d = (m - 1) * pn
                cs[y] = stat(hcell(c, by, F[b]), y)
                s0 = stat(by, y)
                dl[y] = d.sum()
                dv = np.zeros((H.ms(SPAN[y][1]) - H.ms(SPAN[y][0])) // DAY + 1)
                for r, x in zip(by, d):
                    dv[(H.ms(r["day"]) - H.ms(SPAN[y][0])) // DAY] += x
                ci[y] = boot(dv, rng)
                draws = np.array([((rng.permutation(m) - 1) * pn).sum() for _ in range(2000)])
                pl[y] = (draws >= dl[y] - 1e-9).mean()
                wo[y] = d.sum() - np.sort(d)[-3:].sum()
                nb[y] = int((m > 1.0001 * (m.min())).sum()) if c.endswith(" n") else int((m > 1).sum())
                p1d[y] = sum((hm(c, r, F[b]) - 1) * r["pnl"] for r in yr(p1, y)) if p1 else float("nan")
                cs[y]["lim"] = 1.2 * s0["dd"]
            hold = all(dl[y] > 0 and cs[y]["dd"] <= cs[y]["lim"] + 1e-9 for y in YEARS)
            S1[(b, c)] = dict(dl=dl, cs=cs, hold=hold)
            W(f"| {c} — {HDESC[c]} | {nb['2025']} · {nb['2026']} | {f1(dl['2025'])} [{f1(ci['2025'][0])}; {f1(ci['2025'][1])}] | {f1(dl['2026'])} [{f1(ci['2026'][0])}; {f1(ci['2026'][1])}] "
              f"| {f1(cs['2025']['tot'])} / {f1(cs['2026']['tot'])} | {fsh(cs['2025']['sh'])} / {fsh(cs['2026']['sh'])} | {f0(cs['2025']['dd'])} / {f0(cs['2026']['dd'])} "
              f"({f0(cs['2025']['lim'])} / {f0(cs['2026']['lim'])}) | {cs['2025']['gap']:.0f} / {cs['2026']['gap']:.0f} | {pl['2025']:.3f} / {pl['2026']:.3f} "
              f"| {f1(p1d['2025'])} / {f1(p1d['2026'])} | {f1(wo['2025'])} / {f1(wo['2026'])} | {'**yes**' if hold else 'no'} |")
    W("\n### Stage 1 verdict table (K0 AND K5N)\n")
    W("| cell | K0 | K5N | K0N (context) | verdict |\n|---|---|---|---|---|")
    for c in HC:
        hv = [S1[(b, c)]["hold"] for b in VERD]
        v = "holds on both (найдено на этих данных)" if all(hv) else "не ясно (one base)" if any(hv) else "не работает"
        W(f"| {c} | {'yes' if hv[0] else 'no'} | {'yes' if hv[1] else 'no'} | {'yes' if S1[('K0N', c)]['hold'] else 'no'} | {v} |")

    # ============================================================ microscope
    mic = ["# TK-919 microscope — every boosted trade, months, risk\n"]
    M = mic.append
    for b in BASES:
        base = rows[(b, "none")]
        for c in ("H1", "H2"):
            M(f"\n## {b} · {c} ({HDESC[c]})\n")
            bs = [r for r in base if hm(c, r, {}) > 1]
            for y in YEARS:
                s = [r for r in bs if r["year"] == y]
                wins = [r for r in s if r["pnl"] > 0]
                nsl = [r for r in s if r["pnl"] <= 0 and r["kind"] != "stop"]
                st = [r for r in s if r["kind"] == "stop"]
                d = sorted(s, key=lambda r: -r["pnl"])
                dsum = 0.5 * tot(s)
                coins = collections.Counter()
                for r in s:
                    coins[r["sym"]] += 0.5 * r["pnl"]
                M(f"**{y}:** {len(s)} boosted trades on {len(coins)} coins; at ×1 Σ {f1(tot(s))} $ → Δ (×1,5) {f1(dsum)} $; wins {len(wins)} · {f1(tot(wins))}, non-stop losses {len(nsl)} · {f1(tot(nsl))}, "
                  f"stops {len(st)} · {f1(tot(st))}, RL {sum(r['rl'] for r in s)}. Δ rests on: " + "; ".join(f"{r['sym'][:-4]} {ddmm(r['ent'])} {f1(0.5 * r['pnl'])}" for r in d[:3])
                  + f" → Δ without them {f1(dsum - 0.5 * tot(d[:3]))}; worst 3: " + "; ".join(f"{r['sym'][:-4]} {ddmm(r['ent'])} {f1(0.5 * r['pnl'])}" for r in d[-3:])
                  + "; top coins of Δ: " + "; ".join(f"{k[:-4]} {f1(v)}" for k, v in coins.most_common(3)) + ".\n")
            M("| # | year | coin | RL (exit, $ ×1, kind) | days since RL | entry | $ ×1 | $ ×1,5 | Δ $ | exit | R30 flag |")
            M("|---|---|---|---|---|---|---|---|---|---|---|")
            for i, r in enumerate(bs, 1):
                a = r["rlref"]
                M(f"| {i} | {r['year']} | {r['sym'][:-4]} | {ddmm(a['ext'])} {f1(a['pnl'])} {a['kind']} | {r['gap_d']:.1f} | {ddmm(r['ent'])} | {f1(r['pnl'])} | {f1(1.5 * r['pnl'])} | {f1(0.5 * r['pnl'])} | {r['kind']} | {'yes' if r['rep'] else ''} |")
            # months
            for y in YEARS:
                M(f"\n**{b} · {c} · {y} by month** (trades · wins · Σ $ · % of 500 $ · stops; boosted n · Δ $)\n")
                M("| month | base | " + c + " | boosted n · Δ $ |\n|---|---|---|---|")
                by = yr(base, y)
                cel = hcell(c, by, F[b])
                for mo in sorted({r["day"][:7] for r in by}):
                    cells = []
                    for rs in (by, cel):
                        t = [r for r in rs if r["day"][:7] == mo]
                        cells.append(f"{len(t)} · {sum(r['pnl'] > 0 for r in t)} · {f1(tot(t))} · {f1(tot(t) / 5)} % · {sum(r['kind'] == 'stop' for r in t)}")
                    bm = [r for r in by if r["day"][:7] == mo and hm(c, r, {}) > 1]
                    M(f"| {mo} | {cells[0]} | {cells[1]} | {len(bm)} · {f1(0.5 * tot(bm))} |")
            # risk
            M(f"\n**Risk first ({b} · {c}, ×1,5 = 750 $ margin, lev 5):**")
            for y in YEARS:
                by = yr(base, y)
                st = [r for r in by if hm(c, r, {}) > 1 and r["kind"] == "stop"]
                allst = [r for r in by if r["kind"] == "stop"]
                worst = min(allst, key=lambda r: r["pnl"]) if allst else None
                mn = min((r for r in by if hm(c, r, {}) > 1), key=lambda r: r["pnl"], default=None)
                e0 = exposure(by, [1.0] * len(by))
                e1 = exposure(by, [hm(c, r, {}) for r in by])
                M(f"- {y}: stops among boosted {len(st)}" + (": " + "; ".join(f"{r['sym'][:-4]} {ddmm(r['ent'])} {f1(r['pnl'])} → {f1(1.5 * r['pnl'])} $ ({f1(1.5 * r['pnl'] / 5)} % of margin)" for r in st) if st else "")
                  + f". If a boosted trade stops: base stop mean {f1(np.mean([r['pnl'] for r in allst]))} $ → ×1,5 {f1(1.5 * np.mean([r['pnl'] for r in allst]))} $ ({f1(1.5 * np.mean([r['pnl'] for r in allst]) / 5)} %), "
                  f"worst base stop {worst['sym'][:-4]} {f1(worst['pnl'])} → ×1,5 {f1(1.5 * worst['pnl'])} $ ({f1(1.5 * worst['pnl'] / 5)} %). Worst boosted trade: {mn['sym'][:-4]} {f1(mn['pnl'])} → {f1(1.5 * mn['pnl'])} $. "
                  f"Peak open margin {e0:.0f} → {e1:.0f} $.")

    # ============================================================ stage 2
    W("\n## Stage 2 — H20 + each В-259 lever (sizes multiply, skips unite; H20 flags on the lever's engine cell list)\n")
    W("«adds» = Σ(L + H20) − Σ(L) > 0 in both years AND dd ≤ 1,2 × dd(L) each year.\n")
    S2 = {}
    for b in BASES:
        W(f"\n### {b}\n")
        W("| lever | lever alone Σ 25 / 26 · dd 25 / 26 | + H1: Δ 25 / 26 · dd | + H2 | + H1 n | + H2 n | adds H1 / H2 / H1 n / H2 n |\n|---|---|---|---|---|---|---|")
        for nm, sub, ex in [("none", [], None)] + LEV:
            rc = {c: rows[(b, c)] for c in ("none", "w", "l", "wl") if rows.get((b, c))}
            lv = levered(rc, b, sub, ex)
            if lv is None:
                W(f"| {nm} | not available |")
                continue
            sa = {y: stat(yr(lv, y), y) for y in YEARS}
            cells, adds = [], []
            for c in HC:
                hv = hcell(c, lv, F[b])
                sh = {y: stat(yr(hv, y), y) for y in YEARS}
                d = {y: sh[y]["tot"] - sa[y]["tot"] for y in YEARS}
                ok = all(d[y] > 0 and sh[y]["dd"] <= 1.2 * sa[y]["dd"] + 1e-9 for y in YEARS)
                S2[(b, nm, c)] = (d, ok)
                cells.append(f"{f1(d['2025'])} / {f1(d['2026'])} · {f0(sh['2025']['dd'])} / {f0(sh['2026']['dd'])}")
                adds.append("yes" if ok else "no")
            W(f"| {nm} | {f1(sa['2025']['tot'])} / {f1(sa['2026']['tot'])} · {f0(sa['2025']['dd'])} / {f0(sa['2026']['dd'])} | " + " | ".join(cells) + f" | {' / '.join(adds)} |")
    # R30 special
    W("\n### R30 overlap — does H20 add beyond the repeat-coin lever?\n")
    W("| base | year | H1 trades · of them R30 | H2 trades · of them R30 | R30 set n · Σ ×1 | R30 ∩ H1: n · Σ · wins / nsl / stops | R30 \\ H1: n · Σ · wins / nsl / stops | H1 \\ R30: n · Σ · stops |")
    W("|---|---|---|---|---|---|---|---|")
    for b in BASES:
        for y in YEARS:
            by = yr(rows[(b, "none")], y)
            h1 = [r for r in by if r["h20"]]
            h2 = [r for r in h1 if r["gap_d"] <= 30]
            rp = [r for r in by if r["rep"]]
            inn = [r for r in rp if r["h20"]]
            out = [r for r in rp if not r["h20"]]
            hno = [r for r in h1 if not r["rep"]]

            def wls(rs):
                return f"{sum(r['pnl'] > 0 for r in rs)} / {sum(r['pnl'] <= 0 and r['kind'] != 'stop' for r in rs)} / {sum(r['kind'] == 'stop' for r in rs)}"
            W(f"| {b} | {y} | {len(h1)} · {sum(r['rep'] for r in h1)} | {len(h2)} · {sum(r['rep'] for r in h2)} | {len(rp)} · {f1(tot(rp))} | {len(inn)} · {f1(tot(inn))} · {wls(inn)} "
              f"| {len(out)} · {f1(tot(out))} · {wls(out)} | {len(hno)} · {f1(tot(hno))} · {sum(r['kind'] == 'stop' for r in hno)} |")
    W("\nR30 + H20 two ways — stack (×2,25 on the overlap) and union (×1,5 on R30 ∪ H20, no stacking); Δ vs R30 alone, dd vs 1,2 × dd(R30):\n")
    W("| base | cell | stack Δ 25 / 26 · dd 25 / 26 | union Δ 25 / 26 · dd 25 / 26 | union adds |\n|---|---|---|---|---|")
    for b in BASES:
        rc = {"none": rows[(b, "none")]}
        r30 = levered(rc, b, ["R30"])
        sa = {y: stat(yr(r30, y), y) for y in YEARS}
        for c in ("H1", "H2"):
            st_ = hcell(c, r30, F[b])
            un = scaled(rows[(b, "none")], fac=lambda r: 1.5 if (r["rep"] or hm(c, r, {}) > 1) else 1.0)
            ss = {y: stat(yr(st_, y), y) for y in YEARS}
            su = {y: stat(yr(un, y), y) for y in YEARS}
            du = {y: su[y]["tot"] - sa[y]["tot"] for y in YEARS}
            ok = all(du[y] > 0 and su[y]["dd"] <= 1.2 * sa[y]["dd"] + 1e-9 for y in YEARS)
            S2[(b, "R30 union", c)] = (du, ok)
            W(f"| {b} | {c} | {f1(ss['2025']['tot'] - sa['2025']['tot'])} / {f1(ss['2026']['tot'] - sa['2026']['tot'])} · {f0(ss['2025']['dd'])} / {f0(ss['2026']['dd'])} "
              f"| {f1(du['2025'])} / {f1(du['2026'])} · {f0(su['2025']['dd'])} / {f0(su['2026']['dd'])} | {'yes' if ok else 'no'} |")
        W(f"| {b} | R30 alone | Σ {f1(sa['2025']['tot'])} / {f1(sa['2026']['tot'])} · dd {f0(sa['2025']['dd'])} / {f0(sa['2026']['dd'])} | | |")

    # ============================================================ stage 3
    W("\n## Stage 3 — H20 × all lever combinations of {" + ", ".join(ATOMS) + "} (best-of-many flagged)\n")
    ntr = 0
    for b in BASES:
        res = {}
        for k in range(len(ATOMS) + 1):
            for sub in itertools.combinations(ATOMS, k):
                rc = {c: rows[(b, c)] for c in ("none", "w", "l", "wl") if rows.get((b, c))}
                lv = levered(rc, b, list(sub))
                if lv is None:
                    continue
                res[(sub, "none")] = {y: stat(yr(lv, y), y) for y in YEARS}
                for c in HC:
                    res[(sub, c)] = {y: stat(yr(hcell(c, lv, F[b]), y), y) for y in YEARS}
        subs = sorted({s for s, _ in res}, key=lambda s: (len(s), s))
        ntr += len(subs) * len(HC) if b in VERD else 0
        W(f"\n### {b}: {len(subs)} subsets × 4 H20 cells\n")
        W("| cell | subsets where H20 adds (Δ > 0 both years, dd ≤ 1,2 × dd(L)) | Δ > 0 2025 / 2026 / both | ΔΣ over subsets 2025 / 2026 | worst subset Δ (worse year) |\n|---|---|---|---|---|")
        for c in HC:
            ad = u5 = u6 = bo = 0
            s5 = s6 = 0.0
            worst = None
            for s in subs:
                a = {y: res[(s, c)][y]["tot"] - res[(s, "none")][y]["tot"] for y in YEARS}
                ok = all(a[y] > 0 and res[(s, c)][y]["dd"] <= 1.2 * res[(s, "none")][y]["dd"] + 1e-9 for y in YEARS)
                ad += ok
                u5 += a["2025"] > 0
                u6 += a["2026"] > 0
                bo += a["2025"] > 0 and a["2026"] > 0
                s5 += a["2025"]
                s6 += a["2026"]
                mn = min(a.values())
                if worst is None or mn < worst[0]:
                    worst = (mn, s)
            W(f"| {c} | {ad} of {len(subs)} | {u5} / {u6} / {bo} | {f1(s5)} / {f1(s6)} | {f1(worst[0])} ({' + '.join(worst[1]) or 'none'}) |")
        W("\nTop 6 by the worse year's Σ (best-of-many, found on these data):\n")
        W("| levers | H20 | Σ 2025 · Sharpe · dd | Σ 2026 · Sharpe · dd | same levers without H20: Σ 25 / 26 · dd |\n|---|---|---|---|---|")
        rk = sorted(res, key=lambda k: -min(res[k][y]["tot"] for y in YEARS))
        for s, c in rk[:6]:
            st = res[(s, c)]
            nh = res[(s, "none")]
            W(f"| {' + '.join(s) or 'none'} | {c} | {f1(st['2025']['tot'])} · {fsh(st['2025']['sh'])} · {f0(st['2025']['dd'])} | {f1(st['2026']['tot'])} · {fsh(st['2026']['sh'])} · {f0(st['2026']['dd'])} "
              f"| {f1(nh['2025']['tot'])} / {f1(nh['2026']['tot'])} · {f0(nh['2025']['dd'])} / {f0(nh['2026']['dd'])} |")
        bn = max((k for k in res if k[1] == "none"), key=lambda k: min(res[k][y]["tot"] for y in YEARS))
        W(f"\nBest without H20: {' + '.join(bn[0]) or 'none'} — Σ {f1(res[bn]['2025']['tot'])} / {f1(res[bn]['2026']['tot'])}, dd {f0(res[bn]['2025']['dd'])} / {f0(res[bn]['2026']['dd'])}; "
          f"the same subset with each H20 cell: " + "; ".join(f"{c} {f1(res[(bn[0], c)]['2025']['tot'])} / {f1(res[(bn[0], c)]['2026']['tot'])}" for c in HC) + ".")
    W(f"\nTrial counter: stage 1 = 8 looks on K0 + K5N (+ 4 K0N); stage 2 = 10 levers × 4 cells × 2 bases + R30 union 2 × 2 = 84 (+ K0N); stage 3 = {ntr} on K0 + K5N; family TK-917 (57), TK-871 (102), TK-882 (≈ 506).")
    open(f"{outd}/tk919.md", "w").write("\n".join(o) + "\n")
    open(f"{outd}/microscope.md", "w").write("\n".join(mic) + "\n")
    with open(f"{outd}/boosted.csv", "w") as f:
        f.write("base,year,sym,ent,ext,kind,pnl,gap_d,rl_ext,rl_pnl,rl_kind,rep\n")
        for b in BASES:
            for r in rows[(b, "none")]:
                if r["h20"]:
                    a = r["rlref"]
                    f.write(f"{b},{r['year']},{r['sym']},{r['ent']},{r['ext']},{r['kind']},{r['pnl']:.5f},{r['gap_d']:.3f},{a['ext']},{a['pnl']:.5f},{a['kind']},{int(r['rep'])}\n")
    print("\n".join(o))


if __name__ == "__main__":
    main()
