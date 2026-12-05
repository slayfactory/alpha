#!/usr/bin/env python3
"""TK-882 report (Chronicle PS-1171): (A) the no-touch timer `tu` = T min on K0 / K5 (engine cells t02..t20 / u02..u20, p = 1 references v / w), (B) first-trade x0.5 / repeat-coin x1.5 size cells (derived from the K0 / K5 trade lists).

  python3 report.py /data/tk882/batch [touch.csv] > report.md          (srv; venv python with numpy / pandas; imports cells_report.py of TK-863 via lib882.py)

Halves: A1 = m01-m06 (entry days 01.01-30.06), A2 = wa wb wc n1 (01.07-24.11), F = 25.11-04.12 (observation), DEC = 01.12-04.12. Money = engine net x 5 (500 $ margin).
Rule (PS-1171): a cell passes against its reference only if, in BOTH A1 and A2: dSigma $ > 0 AND max drawdown $ of the half <= 1.2 x the reference's of the same half.
"""
import csv
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
TOUCH = sys.argv[2] if len(sys.argv) > 2 else "/data/tk882/static/touch.csv"
ARG = sys.argv[:2]
sys.argv = ARG
import lib882 as L  # noqa: E402

C = L.C
T = C.T
ROOT = C.ROOT
HALF = dict(C.HALF)
HALF["DEC"] = ("2026-12-01", "2026-12-04")
SEED = 882
TS = (2, 5, 10, 20)


def pick(rows, h):
    if h == "DEC":
        return [r for r in rows if r["day"] >= "2026-12-01"]
    return [r for r in rows if h == "ALL" or r["half"] == h]


def st(rows, h):
    s, e = HALF[h]
    return C.stats(pick(rows, h), s, e)


def short(s):
    return (f"{s['n']} | {s['tot']:+.1f} ({s['pct']:+.1f} %) | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd'] / 5:.1f} %) | {s['win']}·{s['aw']:+.2f} | {s['nl']}·{s['al']:+.2f} | "
            f"{s['ns']}·{s['ss']:+.1f} | {s['gmax']:.0f}/{s['gmean']:.1f}/{s['gp90']:.0f} | {s['under']:.0f} % | {s['minday']:+.1f}")


HEAD = "| cell | n | Σ $ (% of 500 $ margin) | Sharpe | dd $ (% of 500 $ margin) | wins n·avg | losses n·avg | stops n·Σ | re-high max/mean/p90 | under water | worst day |\n|---|---|---|---|---|---|---|---|---|---|---|"


def hyper_cdf(k, N, K, n):
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(0, min(k, K, n) + 1) if n - i <= N - K) / math.comb(N, n)


def boot_ci(delta, B=10000):
    n = len(delta)
    b = max(1, math.ceil(n ** (1 / 3)))
    k = math.ceil(n / b)
    rng = np.random.default_rng(SEED)
    st_ = rng.integers(0, n, size=(B, k))
    idx = (st_[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = delta[idx.reshape(B, -1)[:, :n]].sum(axis=1)
    lo, hi = np.percentile(sums, [2.5, 97.5])
    return lo, hi, b


def perm_p(ref, set_sum, n, B=20000):
    rng = np.random.default_rng(SEED)
    a = np.array(ref)
    if n == 0 or n > len(a):
        return float("nan")
    cnt = sum(a[rng.choice(len(a), n, replace=False)].sum() >= set_sum for _ in range(B))
    return (cnt + 1) / (B + 1)


def mech(rr):
    n = len(rr)
    if n == 0:
        return None
    stops = [r for r in rr if r["kind"] == "stop"]
    ns = [r for r in rr if r["kind"] != "stop"]
    wins = [r for r in rr if r["pnl"] > 0]
    return dict(n=n, ns=len(stops), p=len(stops) / n, ms=sum(r["pnl"] for r in stops) / len(stops) if stops else 0.0, mn=sum(r["pnl"] for r in ns) / len(ns) if ns else 0.0,
                mean=sum(r["pnl"] for r in rr) / n, nw=len(wins), aw=sum(r["pnl"] for r in wins) / len(wins) if wins else 0.0, tot=sum(r["pnl"] for r in rr))


def decomp(s, r):
    return (s["p"] - r["p"]) * (r["ms"] - r["mn"]), s["p"] * (s["ms"] - r["ms"]), (1 - s["p"]) * (s["mn"] - r["mn"])


def rule_table(cells, refs, title, extra=None):
    print(f"\n## Rule (PS-1171: in BOTH A1 and A2: ΔΣ > 0 AND dd of the half ≤ 1,2 × the reference's)\n\n| cell | reference | half | ΔΣ $ | dd $ (ref) | pass | F ΔΣ | Dec ΔΣ |\n|---|---|---|---|---|---|---|---|")
    verdict = {}
    for c, ref in refs.items():
        ok = True
        for h in ("A1", "A2"):
            a = STT[(c, h)]["tot"] - STT[(ref, h)]["tot"]
            o = a > 0 and STT[(c, h)]["dd"] <= 1.2 * STT[(ref, h)]["dd"] + C.EPS
            ok = ok and o
            f = STT[(c, "F")]["tot"] - STT[(ref, "F")]["tot"]
            d = STT[(c, "DEC")]["tot"] - STT[(ref, "DEC")]["tot"]
            print(f"| {c} | {ref} | {h} | {a:+.1f} | {STT[(c, h)]['dd']:.1f} ({STT[(ref, h)]['dd']:.1f}) | {'yes' if o else 'no'} | {f:+.1f} | {d:+.1f} |")
        verdict[c] = ok
    print("\nVerdict by the rule: " + "; ".join(f"{c} {'PASS' if v else 'FAIL'}" for c, v in verdict.items()))
    return verdict


STT = {}


def cell_tables(cells, order):
    for h in ("A1", "A2", "F", "ALL", "DEC"):
        print(f"\n### {h} ({HALF[h][0]} … {HALF[h][1]})\n\n{HEAD}")
        for c in order:
            STT[(c, h)] = st(cells[c], h)
            print(f"| {c} | {short(STT[(c, h)])} |")


def noextremum(rows):
    return sum(r["pnl"] for r in rows) - max(r["pnl"] for r in rows)


# ---------------------------------------------------------------- A
def part_a():
    names = {"c0": "K0", "c5": "K5", "d0": "D0 (K0, p = 1)", "d5": "D5 (K5, p = 1)"}
    order = ["c0"] + [f"t{t:02d}" for t in TS] + ["c5"] + [f"u{t:02d}" for t in TS]
    cells = {c: C.load_cell(c) for c in order + ["d0", "d5"] + [f"v{t:02d}" for t in TS] + [f"w{t:02d}" for t in TS]}
    print("# TK-882 run report (PS-1171)\n\n## Part A — the no-touch timer `tu` = T min (engine cells; K0 = c0, K5 = c5)\n")
    print("### Gates\n")
    k0, k5 = {r["key"]: r for r in cells["c0"]}, {r["key"]: r for r in cells["c5"]}
    idx = __import__("json").load(open(T.IDX))
    cc = {k: i for i, k in enumerate(idx["cols"])}
    page = {(t[cc["sym"]], t[cc["entry_ms"]]): t[cc["pnl"]] * T.SCALE for t in idx["trades"]}
    page = {k: v for k, v in page.items() if T.day_of(k[1]) <= C.LAST}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in cells["c0"]}
    md = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"- K0 vs the page «База 2,5 % · плечо 5»: page {len(page)}, K0 {len(mine)}, missing {sum(k not in mine for k in page)}, extra {sum(k not in page for k in mine)}, max |Δ$| {md:.2e}, Σ K0 {sum(mine.values()):+.3f}")
    print(f"- K5: {len(k5)} trades Σ {sum(r['pnl'] for r in cells['c5']):+.1f}; every K5 trade is a K0 trade: {all(k in k0 for k in k5)}")
    old = {}
    for cell in ("c0", "c5"):
        o = {}
        for w, t0, lo, hi in T.WIN:
            o[w] = open(f"/data/tk878/batch/hist/{w}/{cell}/short-trades.csv", "rb").read() == open(f"{ROOT}/hist/{w}/{cell}/short-trades.csv", "rb").read()
        old[cell] = o
    print(f"- hist windows byte-equal to the TK-878 files: c0 {sum(old['c0'].values())} / 10, c5 {sum(old['c5'].values())} / 10 (the run script gated c0 vs /data/tk861/b25, c5 d0 d5 vs TK-878)")
    for cell in ("c0", "c5"):
        f_old = {(r["sym"], r["ent"]): r["pnl"] for r in C.ld(f"/data/tk878/batch/fwd/{cell}", "fwd", T.FWD_T0, T.FWD_LO, C.LAST, drop_forced_after=T.D)}
        f_new = {(r["sym"], r["ent"]): r["pnl"] for r in C.ld(f"{ROOT}/fwd/{cell}", "fwd", T.FWD_T0, T.FWD_LO, C.LAST, drop_forced_after=T.D)}
        print(f"- forward {cell}: TK-878 {len(f_old)} trades Σ {sum(f_old.values()):+.2f}, now {len(f_new)} Σ {sum(f_new.values()):+.2f}, same keys {set(f_old) == set(f_new)}, max |Δ$| {max((abs(f_old[k] - f_new[k]) for k in f_old if k in f_new), default=0):.2e}")
    print("\n### Cells (lev 5; % of the 500 $ margin; dd = max drawdown of the closed-trade curve)\n")
    cell_tables(cells, order)
    for c in ("d0", "d5"):
        STT[(c, "ALL")] = st(cells[c], "ALL")
    print("\n### Σ without the best trade (ALL)\n\n- " + "; ".join(f"{c} {noextremum(cells[c]):+.1f}" for c in order))
    refs = {f"t{t:02d}": "c0" for t in TS}
    refs.update({f"u{t:02d}": "c5" for t in TS})
    verdict = rule_table(cells, refs, "A")
    print("\n### Reference p = 1 (п. 44, not part of the rule): ALL Σ / Sharpe / dd and ΔΣ vs its D reference per half (A1 / A2 / F)\n\n| cell | n | Σ $ | Sharpe | dd $ | ΔΣ A1 / A2 / F |\n|---|---|---|---|---|---|")
    for pref, ref in (("v", "d0"), ("w", "d5")):
        sa = st(cells[ref], "ALL")
        print(f"| {ref} | {sa['n']} | {sa['tot']:+.1f} | {sa['sharpe']:.2f} | {sa['dd']:.1f} | — |")
        for t in TS:
            c = f"{pref}{t:02d}"
            sa = st(cells[c], "ALL")
            print(f"| {c} | {sa['n']} | {sa['tot']:+.1f} | {sa['sharpe']:.2f} | {sa['dd']:.1f} | " + " / ".join(f"{st(cells[c], h)['tot'] - st(cells[ref], h)['tot']:+.1f}" for h in ("A1", "A2", "F")) + " |")
    # mechanism: trade by trade against the reference
    touch = {}
    if os.path.exists(TOUCH):
        for r in csv.DictReader(open(TOUCH)):
            touch[(r["w"], r["sym"], int(r["sig"]))] = r["touch_min"] not in ("", "nan")
    print("\n### What the timer changed, trade by trade against the reference (matched by window / coin / signal; K0 reference trade classes: stop / never touched non-stop / touched-later non-stop)\n")
    print("| cell | exits by tu (trades) | mean $ of tu exits | ref stops: n → still stop / tu / other, Σ ref → Σ cell | ref non-stops never touched: n, Σ ref → Σ cell | ref non-stops touched later: n, Σ ref → Σ cell | trades only in cell: n, Σ | only in ref: n, Σ | ΔΣ ALL (check) |\n|---|---|---|---|---|---|---|---|---|")
    for c, ref in refs.items():
        a, b = {r["key"]: r for r in cells[ref]}, {r["key"]: r for r in cells[c]}
        com = [k for k in a if k in b]
        tu = [r for r in cells[c] if r["kind"] == "tu"]
        stp = [k for k in com if a[k]["kind"] == "stop"]
        nt = [k for k in com if a[k]["kind"] != "stop" and not touch.get(k, True)]
        tl = [k for k in com if a[k]["kind"] != "stop" and touch.get(k, True)]
        so = [r for k, r in b.items() if k not in a]
        ro = [r for k, r in a.items() if k not in b]
        f = lambda ks: f"{len(ks)}, {sum(a[k]['pnl'] for k in ks):+.1f} → {sum(b[k]['pnl'] for k in ks):+.1f}"
        print(f"| {c} | {len(tu)} | {(sum(r['pnl'] for r in tu) / len(tu) if tu else 0):+.2f} | {len(stp)} → {sum(b[k]['kind'] == 'stop' for k in stp)} / {sum(b[k]['kind'] == 'tu' for k in stp)} / {sum(b[k]['kind'] not in ('stop', 'tu') for k in stp)}, "
              f"{sum(a[k]['pnl'] for k in stp):+.1f} → {sum(b[k]['pnl'] for k in stp):+.1f} | {f(nt)} | {f(tl)} | {len(so)}, {sum(r['pnl'] for r in so):+.1f} | {len(ro)}, {sum(r['pnl'] for r in ro):+.1f} | {sum(r['pnl'] for r in cells[c]) - sum(r['pnl'] for r in cells[ref]):+.1f} |")
    print("\n### Tu exits by half (K0 cells): n and Σ $ of the trades that exited by `tu`\n")
    for t in TS:
        c = f"t{t:02d}"
        print(f"- {c}: " + ", ".join(f"{h} {sum(r['kind'] == 'tu' for r in cells[c] if r['half'] == h)} trades Σ {sum(r['pnl'] for r in cells[c] if r['half'] == h and r['kind'] == 'tu'):+.1f}" for h in ("A1", "A2", "F")))
    return cells


# ---------------------------------------------------------------- B
def part_b(cells):
    print("\n## Part B — first-trade ×0,5 / repeat-coin ×1,5 (derived size cells)\n")
    bs = {}
    for nm, cell in (("K0", "c0"), ("K5", "c5")):
        main, warm = L.cell_rows(cell)
        L.add_flags(main, warm)
        bs[nm] = main
    k0 = {r["key"]: r for r in bs["K0"]}
    print(f"- warm-up trades (12.12–31.12.2025, history only): K0 {sum(1 for _ in L.cell_rows('c0')[1])}, K5 {sum(1 for _ in L.cell_rows('c5')[1])}; the brief's literal «since 01.01» count on K0: first {sum(r['first_0101'] for r in bs['K0'])} / repeat {sum(not r['first_0101'] for r in bs['K0'])} (critic 213 / 223)")
    for nm in ("K0", "K5"):
        for x in ("inf", "30"):
            fl = f"first_{x}"
            print(f"- {nm} X = {x}: first {sum(r[fl] for r in bs[nm])} / repeat {sum(not r[fl] for r in bs[nm])}")
    cells_b = {}
    spec = {}
    for nm in ("K0", "K5"):
        cells_b[nm] = bs[nm]
        for x, xl in (("inf", "∞"), ("30", "30")):
            fl = f"first_{x}"
            for tag, fac, sel in ((f"F{xl}×0,5", 0.5, True), (f"R{xl}×1,5", 1.5, False)):
                c = f"{nm}·{tag}"
                cells_b[c] = [dict(r, pnl=r["pnl"] * (fac if bool(r[fl]) == sel else 1.0), fac=fac if bool(r[fl]) == sel else 1.0) for r in bs[nm]]
                spec[c] = (nm, fl, sel, fac)
    for c, (nm, fl, sel, fac) in spec.items():
        d = sum(r["pnl"] for r in cells_b[c]) - sum(r["pnl"] for r in bs[nm])
        ss = sum(r["pnl"] for r in bs[nm] if bool(r[fl]) == sel)
        assert abs(d - (fac - 1) * ss) < 1e-6, (c, d, ss)
    print("- size cell Σ = K Σ + (factor − 1) × Σ of the flagged set, to 1e-6 $: OK for all eight cells\n")
    print("### Cells (lev 5)\n")
    order = ["K0"] + [c for c in cells_b if c.startswith("K0·")] + ["K5"] + [c for c in cells_b if c.startswith("K5·")]
    cell_tables(cells_b, order)
    print("\n### Σ without the best trade (ALL)\n\n- " + "; ".join(f"{c} {noextremum(cells_b[c]):+.1f}" for c in order))
    verdict = rule_table(cells_b, {c: v[0] for c, v in spec.items()}, "B")
    print("\n### The sized sets: set vs the rest of the reference (per half; stop = kind stop; $ at ×1)\n")
    print("| set | ref | scope | set n | set stops | set Σ $ | set $/trade | rest n | rest stops | rest $/trade | set wins n·avg | rest wins n·avg | win rate set / rest | stop rate set / rest | mean stop set / rest | mean non-stop set / rest | Δ$/trade = stop-rate + stop-size + non-stop effect |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for c, (nm, fl, sel, fac) in spec.items():
        for h in ("A1", "A2", "F", "ALL"):
            sub_ = [r for r in bs[nm] if h == "ALL" or r["half"] == h]
            ss = [r for r in sub_ if bool(r[fl]) == sel]
            rr = [r for r in sub_ if bool(r[fl]) != sel]
            a, b = mech(ss), mech(rr)
            if not a or not b:
                print(f"| {c} | {nm} | {h} | {len(ss)} | | | | {len(rr)} | | | | | | | | | |")
                continue
            e = decomp(a, b)
            print(f"| {c} | {nm} | {h} | {a['n']} | {a['ns']} | {a['tot']:+.1f} | {a['mean']:+.2f} | {b['n']} | {b['ns']} | {b['mean']:+.2f} | {a['nw']}·{a['aw']:+.2f} | {b['nw']}·{b['aw']:+.2f} | {a['nw'] / a['n'] * 100:.0f} % / {b['nw'] / b['n'] * 100:.0f} % | "
                  f"{a['p'] * 100:.1f} % / {b['p'] * 100:.1f} % | {a['ms']:+.1f} / {b['ms']:+.1f} | {a['mn']:+.2f} / {b['mn']:+.2f} | {a['mean'] - b['mean']:+.2f} = {e[0]:+.2f} + {e[1]:+.2f} + {e[2]:+.2f} |")
    print("\n### Yardstick: excess over random sizing, permutation p, stop enrichment (hypergeometric P(X ≤ k)), day-block CI of ΔΣ\n")
    print("| cell | scope | ΔΣ $ (= (f − 1) × set Σ) | random expectation (f − 1) × n × mean_ref | excess over random | permutation p (set Σ, one-sided in the direction of the cell) | stops in set k of K, P(X ≤ k) | ΔΣ day-block 95 % CI |\n|---|---|---|---|---|---|---|---|")
    for c, (nm, fl, sel, fac) in spec.items():
        for h in ("A1", "A2", "ALL"):
            sub_ = [r for r in bs[nm] if h == "ALL" or r["half"] == h]
            ss = [r for r in sub_ if bool(r[fl]) == sel]
            n, tot = len(ss), sum(r["pnl"] for r in ss)
            mean = sum(r["pnl"] for r in sub_) / len(sub_)
            N, K = len(sub_), sum(r["kind"] == "stop" for r in sub_)
            k = sum(r["kind"] == "stop" for r in ss)
            ex = (fac - 1) * (tot - n * mean)
            p = perm_p([r["pnl"] for r in sub_], tot, n) if fac > 1 else 1 - perm_p([r["pnl"] for r in sub_], tot, n) + 1 / 20001
            hp = hyper_cdf(k, N, K, n) if n else float("nan")
            if h == "ALL":
                ci = "—"
            else:
                s0, e0 = HALF[h]
                sz = [dict(r, pnl=r["pnl"] * (fac if bool(r[fl]) == sel else 1.0)) for r in sub_]
                lo, hi, b = boot_ci(C.daily(sz, s0, e0) - C.daily(sub_, s0, e0))
                ci = f"[{lo:+.1f}; {hi:+.1f}] (block {b})"
            print(f"| {c} | {h} | {(fac - 1) * tot:+.1f} | {(fac - 1) * n * mean:+.1f} | {ex:+.1f} | {p:.4f} | {k} of {K}, {hp:.4f} | {ci} |")
    print("\n### Sets by coin and by month (K5 and K0, ×1 $; coin share of the set Σ)\n")
    import datetime as dt
    for nm in ("K0", "K5"):
        for x in ("inf", "30"):
            fl = f"first_{x}"
            for lab, sel in (("repeat", False), ("first", True)):
                ss = [r for r in bs[nm] if bool(r[fl]) == sel]
                tot = sum(r["pnl"] for r in ss)
                by = {}
                for r in ss:
                    b = by.setdefault(r["sym"][:-4], [0, 0.0, 0])
                    b[0] += 1
                    b[1] += r["pnl"]
                    b[2] += r["kind"] == "stop"
                top = sorted(by.items(), key=lambda kv: -kv[1][1])[:5]
                mon = {}
                for r in ss:
                    m = dt.datetime.fromtimestamp(r["ent"] / 1000, T.TZ if hasattr(T, "TZ") else dt.timezone(dt.timedelta(hours=4))).strftime("%Y-%m")
                    mon[m] = mon.get(m, 0.0) + r["pnl"]
                print(f"- **{nm} {lab} X={x}** {len(ss)} trades, {len(by)} coins, Σ {tot:+.1f}; top coins (n·Σ·stops, share of Σ): " + ", ".join(f"{k} {v[0]}·{v[1]:+.1f}·{v[2]} ({v[1] / tot * 100:.0f} %)" for k, v in top)
                      + f"; Σ without the best coin {tot - top[0][1][1]:+.1f}; positive months {sum(v > 0 for v in mon.values())} of {len(mon)}")
    print("\n### Risk of the ×1,5 repeat trades (owner: risk first; lev 5, margin held at 500 $)\n")
    print("| cell | set n | stops n (×1,5) | loss per stop $ (% of 500 $ margin): mean / worst, ×1,5 | the same at ×1 | max dd $ (%) cell vs ref | worst day $ cell vs ref | peak simultaneous exposure (Σ size × 500 $ margin) cell vs ref |\n|---|---|---|---|---|---|---|---|")

    def peak(rows):
        ev = []
        for r in rows:
            f = r.get("fac", 1.0)
            ev += [(r["ent"], 1, f), (r["ext"], 0, -f)]
        ev.sort()
        cur = pk = 0.0
        for _, _, d in ev:
            cur += d
            pk = max(pk, cur)
        return pk

    for c, (nm, fl, sel, fac) in spec.items():
        if fac < 1:
            continue
        ss = [r for r in bs[nm] if bool(r[fl]) == sel]
        stp = [r["pnl"] for r in ss if r["kind"] == "stop"]
        m1, w1 = (sum(stp) / len(stp), min(stp)) if stp else (float("nan"), float("nan"))
        print(f"| {c} | {len(ss)} | {len(stp)} | {m1 * fac:+.1f} ({m1 * fac / 5:+.1f} %) / {w1 * fac:+.1f} ({w1 * fac / 5:+.1f} %) | {m1:+.1f} ({m1 / 5:+.1f} %) / {w1:+.1f} ({w1 / 5:+.1f} %) | {STT[(c, 'ALL')]['dd']:.1f} ({STT[(c, 'ALL')]['dd'] / 5:.1f} %) vs {STT[(nm, 'ALL')]['dd']:.1f} | "
              f"{STT[(c, 'ALL')]['minday']:+.1f} vs {STT[(nm, 'ALL')]['minday']:+.1f} | {peak(cells_b[c]) * 500:.0f} $ vs {peak(bs[nm]) * 500:.0f} $ |")
    print("\n### Reference p = 1 (п. 44, not part of the rule): the same flags on the D0 / D5 trades (flag of the same candidate in the K list)\n\n| cell | n | Σ $ | dd $ | ΔΣ A1 / A2 / F vs its D reference |\n|---|---|---|---|---|")
    for nm, dcell in (("K0", "d0"), ("K5", "d5")):
        d = C.load_cell(dcell)
        sa = st(d, "ALL")
        print(f"| {dcell} | {sa['n']} | {sa['tot']:+.1f} | {sa['dd']:.1f} | — |")
        kk = {r["key"]: r for r in bs[nm]}
        for c, (n2, fl, sel, fac) in spec.items():
            if n2 != nm:
                continue
            rr = [dict(r, pnl=r["pnl"] * (fac if r["key"] in kk and bool(kk[r["key"]][fl]) == sel else 1.0)) for r in d]
            sa = st(rr, "ALL")
            print(f"| {dcell}·{c.split('·')[1]} | {sa['n']} | {sa['tot']:+.1f} | {sa['dd']:.1f} | " + " / ".join(f"{st(rr, h)['tot'] - st(d, h)['tot']:+.1f}" for h in ("A1", "A2", "F")) + f" (trades of D not in the K list: {sum(r['key'] not in kk for r in d)}) |")
    print("\n### Per cell ALL: the five worst days and the five worst trades\n")
    for c in order:
        by = {}
        for r in cells_b[c]:
            by[r["day"]] = by.get(r["day"], 0.0) + r["pnl"]
        wd = sorted(by.items(), key=lambda kv: kv[1])[:5]
        wt = sorted(cells_b[c], key=lambda r: r["pnl"])[:5]
        print(f"- **{c}** worst days: " + ", ".join(f"{d[5:]} {v:+.1f}" for d, v in wd) + "; worst trades: " + ", ".join(f"{r['sym'][:-4]} {r['kind']} {r['pnl']:+.1f}" for r in wt))
    print("\nTrial counter: ≈ 482 looked at before + 16 timer cells + 8 size cells here + ≈ 40 static looks; found on these data.")


if __name__ == "__main__":
    cells = part_a()
    part_b(cells)
