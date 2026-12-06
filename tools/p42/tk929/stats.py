#!/usr/bin/env python3
"""TK-929 (PS-1200): far take H10 — new drawdown remedies; step 0 (H10 risk:reward, dd episodes), the cell table, the rule, months, three lines, microscope.

  python3 stats.py <engine run root (/data/tk929/run)> <out dir> [<hclose.pkl of TK-914 ver>]

Reuses tools/p42/tk918/stats.py (load, daily curve, classes, day-block bootstrap, p = 1 replay, alt f24 index) with money = engine net × 5 (500 $ margin, lev 5).
Rule (prereg PS-1200): a cell passes if on K5N AND K0N, in 2025 AND 2026: ΔΣ_cell ≥ 0,70 × ΔΣ_H10 AND dd_cell ≤ 1,5 × dd_base.
Far hit = the cell trade has more takes than the base trade; new stop = cell kind stop, base kind not stop; small minus = base non-stop trade with $ ≤ 0.
"""
import datetime as dt
import os
import sys
from collections import defaultdict

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk918"))
import stats as S  # noqa: E402

S.K = 5.0
S.RNG = np.random.default_rng(929)
MARGIN = 500.0
BASES = [("K0", "c0"), ("K0N", "cn"), ("K5N", "c5n")]
VERDICT = ("K5N", "K0N")
FAM = {"L": ["L25", "L50"], "B": ["B3e", "B3t", "B5e", "B5t"], "Y": ["Y1", "Y2"], "M": ["M0", "M1"]}
CELLS = [c for v in FAM.values() for c in v]
DESC = {"L25": "far 25 % of lot 2 only", "L50": "far 50 % of lot 2 only", "B3e": "far stop → entry after 3 NATR", "B3t": "far stop → take-1 after 3 NATR",
        "B5e": "far stop → entry after 5 NATR", "B5t": "far stop → take-1 after 5 NATR", "Y1": "exit on alt bounce 1 %", "Y2": "exit on alt bounce 2 %",
        "M0": "far only if alt24 before entry < 0", "M1": "far only if alt24 before entry ≤ −1 %"}
YRS = ("2025", "2026")


def ds(x):
    return dt.datetime.fromtimestamp(x / 1000, dt.timezone.utc).strftime("%Y-%m-%d")


def comp(v):
    """100 % reinvest by day (п. 39): account × (1 + day P&L / 500); the final % of the 500 $ start."""
    a = 1.0
    for x in v:
        a *= max(1 + x / MARGIN, 0.0)
    return 100 * (a - 1)


def episode(v, d0):
    """the max-dd episode of a daily curve: (peak day, trough day, recovery day or None)."""
    eq = np.cumsum(v)
    pk = np.maximum.accumulate(np.concatenate([[0.0], eq]))[1:]
    t = int(np.argmax(pk - eq))
    p = int(np.argmax(eq[:t + 1])) if eq[:t + 1].max() > 0 else -1
    rec = next((i for i in range(t, len(eq)) if eq[i] >= pk[t] - 1e-9), None)
    day = lambda i: (dt.date(1970, 1, 1) + dt.timedelta(days=d0 + i)).isoformat()  # noqa: E731
    return (day(p) if p >= 0 else "start", day(t), day(rec) if rec is not None else "open"), (p, t)


def lines(B, C):
    """three lines + small minuses before → after, per base-key pairs."""
    hit, ns, oth = [], [], []
    sm_b = sm_c = 0.0
    nsm = 0
    for xb, xc in S.pairs(B, C):
        d = (xc["usd"] if xc else 0) - (xb["usd"] if xb else 0)
        if xb and xb["kind"] != "stop" and xb["usd"] <= 0:
            nsm += 1
            sm_b += xb["usd"]
            sm_c += xc["usd"] if xc else 0
        if xb and xc and xc["takes"] > xb["takes"]:
            hit.append(d)
        elif xb and xc and xc["kind"] == "stop" and xb["kind"] != "stop":
            ns.append(d)
        elif abs(d) > 0.005:
            oth.append(d)
    return hit, ns, oth, (nsm, sm_b, sm_c)


def main(run, out, pkl=None):
    os.makedirs(out, exist_ok=True)
    f24 = S.alt_index(pkl)
    data = {}
    for b, cb in BASES:
        data[(b, "base")] = S.load(run, cb)
        data[(b, "h10")] = S.load(run, cb + "h10")
        for c in CELLS:
            data[(b, c)] = S.load(run, cb + c)
    res = {}
    T = ["# TK-929 — all cells (money = engine net × 5, 500 $ margin at lev 5; dd also in % of the margin)\n",
         "| base | year | cell | n | Σ $ | ΔΣ $ [95 %] | ΔΣ / ΔΣ_H10 | Sharpe | dd $ (% margin) | dd / base | re-high max d | compounding % | far hits n·Δ$ | new stops n·Δ$ | other n·Δ$ | small minuses n: base → cell $ | wins n·$ | losses n·$ | stops n·$ | p = 1 Δ (model) | rule |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    MON = ["# TK-929 — months (exit month): base Σ $, H10 Δ $ and Δ $ of every cell\n"]
    Z = ["# TK-929 step 0 — H10 (far 50 % of every lot to 10 NATR, 24 h, 2,5 % stop) risk:reward and its dd episodes (money × 5)\n",
         "| base | year | far hits n · mean Δ $ | new far stops n · mean Δ $ | break-even reach % | actual reach % | margin pp | other n·Δ $ | small minuses n: base → H10 $ | dd base → H10 $ (% margin) |",
         "|---|---|---|---|---|---|---|---|---|---|"]
    ZE = ["\n## H10 max-dd episodes (peak → trough → recovery), the changed trades inside\n"]
    for b, cb in BASES:
        for y in YRS:
            B = data[(b, "base")][y]
            H = data[(b, "h10")][y]
            allrows = [list(B.values()), list(H.values())] + [list(data[(b, c)][y].values()) for c in CELLS]
            d0, d1 = S.span(y, allrows)
            vb = S.daily(B.values(), d0, d1)
            mb = S.curve(vb)
            monb = defaultdict(float)
            for x in B.values():
                monb[ds(x["ext"])[:7]] += x["usd"]
            wb_, lb_, sb_ = S.classes(B.values())
            pb = S.p1(B.values())
            res[(b, y, "base")] = dict(m=mb, comp=comp(vb))
            T.append(f"| {b} | {y} | base | {len(B)} | {mb['tot']:+.1f} | – | – | {mb['sh']:.2f} | {mb['dd']:.1f} ({mb['dd'] / MARGIN * 100:.0f} %) | 1,00 | {mb['gmax']} | "
                     f"{comp(vb):+.0f} | – | – | – | – | {wb_[0]}·{wb_[1]:+.0f} | {lb_[0]}·{lb_[1]:+.0f} | {sb_[0]}·{sb_[1]:+.0f} | n {pb[0]} Σ {pb[1]:+.0f} | – |")
            months = sorted(set(monb) | {ds(x["ext"])[:7] for rows in allrows for x in rows})
            MON.append(f"\n## {b} {y}\n\n| cell | " + " | ".join(m[2:] for m in months) + " | + / − |\n|---|" + "---|" * (len(months) + 1))
            MON.append("| base Σ | " + " | ".join(f"{monb.get(m, 0):+.0f}" for m in months) + " | – |")
            vh = S.daily(H.values(), d0, d1)
            dh = float(vh.sum() - vb.sum())
            for c in ["h10"] + CELLS:
                C = data[(b, c)][y]
                vc = S.daily(C.values(), d0, d1)
                mc = S.curve(vc)
                ci = S.boot(vc - vb, [2.5, 97.5])
                monc = defaultdict(float)
                for x in C.values():
                    monc[ds(x["ext"])[:7]] += x["usd"]
                md = {m: monc.get(m, 0) - monb.get(m, 0) for m in months}
                mp = sum(1 for v in md.values() if v > 0.005)
                mn = sum(1 for v in md.values() if v < -0.005)
                hit, ns, oth, sm = lines(B, C)
                w_, l_, s_ = S.classes(C.values())
                pc = S.p1(C.values())
                d = mc["tot"] - mb["tot"]
                ddr = mc["dd"] / mb["dd"]
                kr = d / dh if c != "h10" else 1.0
                ok = kr >= 0.70 - 1e-9 and ddr <= 1.5 + 1e-9
                res[(b, y, c)] = dict(m=mc, d=d, ci=ci, ddr=ddr, kr=kr, ok=ok, mon=md, comp=comp(vc), hit=hit, ns=ns, oth=oth, sm=sm, v=vc, d0=d0)
                T.append(f"| {b} | {y} | {c} | {len(C)} | {mc['tot']:+.1f} | {d:+.0f} [{ci[0]:+.0f}; {ci[1]:+.0f}] | {kr:.2f} | {mc['sh']:.2f} | "
                         f"{mc['dd']:.1f} ({mc['dd'] / MARGIN * 100:.0f} %) | {ddr:.2f} | {mc['gmax']} | {comp(vc):+.0f} | {len(hit)}·{sum(hit):+.0f} | {len(ns)}·{sum(ns):+.0f} | "
                         f"{len(oth)}·{sum(oth):+.0f} | {sm[0]}: {sm[1]:+.0f} → {sm[2]:+.0f} | {w_[0]}·{w_[1]:+.0f} | {l_[0]}·{l_[1]:+.0f} | {s_[0]}·{s_[1]:+.0f} | "
                         f"{pc[1] - pb[1]:+.0f} | {'–' if c == 'h10' else 'pass' if ok else 'fail'} |")
                MON.append(f"| {c} | " + " | ".join(f"{md[m]:+.0f}" for m in months) + f" | {mp} / {mn} |")
            # step 0
            r = res[(b, y, "h10")]
            ah, an = np.mean(r["hit"]), np.mean(r["ns"])
            be = -an / (ah - an)
            reach = len(r["hit"]) / (len(r["hit"]) + len(r["ns"]))
            Z.append(f"| {b} | {y} | {len(r['hit'])} · {ah:+.1f} | {len(r['ns'])} · {an:+.1f} | {100 * be:.1f} | {100 * reach:.1f} | {100 * (reach - be):+.1f} | "
                     f"{len(r['oth'])}·{sum(r['oth']):+.0f} | {r['sm'][0]}: {r['sm'][1]:+.0f} → {r['sm'][2]:+.0f} | {mb['dd']:.0f} → {r['m']['dd']:.0f} ({r['m']['dd'] / MARGIN * 100:.0f} %) |")
            (pk, tr, rc), (ip, it) = episode(r["v"], d0)
            lo_ms = S.ms(pk) if pk != "start" else 0
            hi_ms = S.ms(tr) + S.DAY
            ins = []
            for xb, xc in S.pairs(B, H):
                x = xc or xb
                if not lo_ms <= x["ext"] < hi_ms:
                    continue
                dd_ = (xc["usd"] if xc else 0) - (xb["usd"] if xb else 0)
                kind = "hit" if xb and xc and xc["takes"] > xb["takes"] else "newstop" if xb and xc and xc["kind"] == "stop" and xb["kind"] != "stop" else "other"
                ins.append((kind, dd_, x["sym"], ds(x["ent"])))
            g = defaultdict(lambda: [0, 0.0])
            for k, v, _, _ in ins:
                if abs(v) > 0.005:
                    g[k][0] += 1
                    g[k][1] += v
            hv = S.daily(H.values(), d0, d1)
            bv = vb
            sl = slice(max(ip, 0) + 1, it + 1)
            worst = sorted((t for t in ins if t[0] == "newstop"), key=lambda t: t[1])[:5]
            ZE.append(f"- **{b} {y}**: {pk} → {tr} (recovered {rc}), H10 −{r['m']['dd']:.0f} $; base over the same days {bv[sl].sum():+.0f} $, H10 {hv[sl].sum():+.0f} $; "
                      f"changed trades exiting inside: far hits {g['hit'][0]}·{g['hit'][1]:+.0f}, new stops {g['newstop'][0]}·{g['newstop'][1]:+.0f}, other {g['other'][0]}·{g['other'][1]:+.0f}; "
                      f"worst new stops: " + ", ".join(f"{s[:-4]} {e[5:]} {v:+.0f}" for _, v, s, e in worst))
    # rule
    V = ["# TK-929 — the rule per cell (PS-1200: on K5N AND K0N, 2025 AND 2026: ΔΣ ≥ 0,70 × ΔΣ_H10 AND dd ≤ 1,5 × base dd)\n",
         "| cell | remedy | " + " | ".join(f"{b} 2025 · 2026: ΔΣ (× H10) dd ×" for b, _ in BASES) + " | pass |", "|---|---|" + "---|" * (len(BASES) + 1)]
    passed = []
    for c in CELLS:
        cl = []
        okb = {}
        for b, _ in BASES:
            r5, r6 = res[(b, "2025", c)], res[(b, "2026", c)]
            okb[b] = r5["ok"] and r6["ok"]
            cl.append(f"{r5['d']:+.0f} ({r5['kr']:.2f}) {r5['ddr']:.2f} · {r6['d']:+.0f} ({r6['kr']:.2f}) {r6['ddr']:.2f}")
        both = all(okb[b] for b in VERDICT)
        if both:
            passed.append(c)
        V.append(f"| {c} | {DESC[c]} | " + " | ".join(cl) + f" | {'**yes**' if both else 'no'} |")
    hr = " · ".join(f"{b} {res[(b, '2025', 'h10')]['d']:+.0f} / {res[(b, '2026', 'h10')]['d']:+.0f} (dd × {res[(b, '2025', 'h10')]['ddr']:.2f} / {res[(b, '2026', 'h10')]['ddr']:.2f})" for b, _ in BASES)
    V.append(f"\nH10 ΔΣ 2025 / 2026: {hr}. Passed: " + (", ".join(passed) if passed else "none"))
    # best cell (for the microscope): passing → best min keep ratio; else the best min over the 4 verdict base-years of min(kr / 0,7, 1,5 / ddr)
    score = lambda c: min(min(res[(b, y, c)]["kr"] / 0.7, 1.5 / res[(b, y, c)]["ddr"]) for b in VERDICT for y in YRS)  # noqa: E731
    best = max(CELLS, key=score)
    V.append(f"Closest to the rule (min over K5N / K0N × 2 years of min(keep / 0,70; 1,5 / dd ×)): {best} {score(best):.2f}; "
             + ", ".join(f"{c} {score(c):.2f}" for c in sorted(CELLS, key=score, reverse=True)))
    for best in [best] + [c for c in os.environ.get("MICRO", "").split(",") if c and c != best]:
        MI = [f"# TK-929 — microscope of {best} ({DESC[best]}) vs base and H10\n"]
        TL = [f"# TK-929 — {best}: every changed trade vs base (money × 5)\n", "| base | year | coin | entry (UTC) | base $ | base exit | H10 $ | cell $ | cell exit | Δ vs base $ | Δ vs H10 $ | far hit | new stop | f24 alt % |",
              "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
        for b, _ in BASES:
            for y in YRS:
                B, H, C = data[(b, "base")][y], data[(b, "h10")][y], data[(b, best)][y]
                r = res[(b, y, best)]
                rows = []
                for k in sorted(set(B) | set(C) | set(H)):
                    xb, xh, xc = B.get(k), H.get(k), C.get(k)
                    d = (xc["usd"] if xc else 0) - (xb["usd"] if xb else 0)
                    dhh = (xc["usd"] if xc else 0) - (xh["usd"] if xh else 0)
                    x = xb or xc or xh
                    rows.append(dict(sym=x["sym"], ent=x["ent"], sig=x["sig"], d=d, dh=dhh, b=xb, h=xh, c=xc, hit=bool(xb and xc and xc["takes"] > xb["takes"]),
                                     ns=bool(xb and xc and xc["kind"] == "stop" and xb["kind"] != "stop"), f=f24(x["sig"]) if f24 else float("nan")))
                dsrt = sorted((q["d"] for q in rows), reverse=True)
                tot = sum(dsrt)
                coin = defaultdict(float)
                for q in rows:
                    coin[q["sym"]] += q["d"]
                tc = sorted(coin.items(), key=lambda kv: -kv[1])
                (pk, tr, rc), _ = episode(r["v"], r["d0"])
                MI.append(f"## {b} {y}: ΔΣ {tot:+.1f} $ [{r['ci'][0]:+.0f}; {r['ci'][1]:+.0f}] (H10 {res[(b, y, 'h10')]['d']:+.0f}), Sharpe {r['m']['sh']:.2f} "
                          f"(base {res[(b, y, 'base')]['m']['sh']:.2f}, H10 {res[(b, y, 'h10')]['m']['sh']:.2f}), dd {r['m']['dd']:.0f} $ = {r['m']['dd'] / MARGIN * 100:.0f} % "
                          f"(base {res[(b, y, 'base')]['m']['dd']:.0f}, H10 {res[(b, y, 'h10')]['m']['dd']:.0f}), dd episode {pk} → {tr} ({rc}), re-high max {r['m']['gmax']} d, "
                          f"compounding {r['comp']:+.0f} % (base {res[(b, y, 'base')]['comp']:+.0f}, H10 {res[(b, y, 'h10')]['comp']:+.0f})\n")
                MI.append(f"- three lines vs base: far hits {len(r['hit'])}·{sum(r['hit']):+.0f}, new stops {len(r['ns'])}·{sum(r['ns']):+.0f}, other {len(r['oth'])}·{sum(r['oth']):+.0f}; "
                          f"small minuses {r['sm'][0]}: {r['sm'][1]:+.0f} → {r['sm'][2]:+.0f}")
                MI.append(f"- w/o top 3 / top 10 trades: {tot - sum(dsrt[:3]):+.1f} / {tot - sum(dsrt[:10]):+.1f}; worst 3: {', '.join(f'{v:+.0f}' for v in dsrt[-3:])}")
                MI.append("- top 5 coins: " + ", ".join(f"{s[:-4]} {v:+.0f}" for s, v in tc[:5]) + f"; w/o them {tot - sum(v for _, v in tc[:5]):+.1f}")
                MI.append("- months Δ: " + ", ".join(f"{m[2:]} {v:+.0f}" for m, v in sorted(r["mon"].items())) + "\n")
                for q in sorted(rows, key=lambda q: q["ent"]):
                    if abs(q["d"]) <= 0.005 and abs(q["dh"]) <= 0.005:
                        continue
                    xb, xh, xc = q["b"], q["h"], q["c"]
                    TL.append(f"| {b} | {y} | {q['sym'][:-4]} | {dt.datetime.fromtimestamp(q['ent'] / 1000, dt.timezone.utc).strftime('%m-%d %H:%M')} | "
                              f"{xb['usd'] if xb else 0:+.1f} | {xb['kind'] if xb else 'extra'} | {xh['usd'] if xh else 0:+.1f} | {xc['usd'] if xc else 0:+.1f} | {xc['kind'] if xc else 'gone'} | "
                              f"{q['d']:+.1f} | {q['dh']:+.1f} | {'yes' if q['hit'] else ''} | {'yes' if q['ns'] else ''} | {100 * q['f']:+.2f} |")
        open(f"{out}/micro-{best}.md", "w").write("\n".join(MI) + "\n")
        open(f"{out}/trades-{best}.md", "w").write("\n".join(TL) + "\n")
    open(f"{out}/cells.md", "w").write("\n".join(T) + "\n")
    open(f"{out}/rule.md", "w").write("\n".join(V) + "\n")
    open(f"{out}/months.md", "w").write("\n".join(MON) + "\n")
    open(f"{out}/step0.md", "w").write("\n".join(Z + ZE) + "\n")
    print("\n".join(Z + ZE))
    print("\n".join(V))


if __name__ == "__main__":
    main(*sys.argv[1:4])
