#!/usr/bin/env python3
"""TK-1042: markdown tables from read42.json (seen data only; % of the deposit, position = deposit, no leverage, $ = pp x 5 on $500; a month = 5 / 11 months of 2025 / 2026, pooled = 16).
  python tables42.py read42.json > tables-s2.md"""
import json
import sys

J = json.load(open(sys.argv[1]))
S, P, PO, PR, EF, RM, B = J["stats"], J["paired"], J["pooled"], J["pairs"], J["eff"], J["rm"], J["b"]
CTL = lambda c: "cn_s6p0_m2" if c.endswith("_l2") else "x_e25_cn"
f2 = lambda x: "—" if x is None else f"{x:+.2f}"
f1 = lambda x: "—" if x is None else f"{x:.1f}"
iv = lambda d, lo, hi: f"{d:+.2f} [{lo:+.2f}, {hi:+.2f}]"
V = lambda s, k: f"{s['vessel'][k]['n']} / {s['vessel'][k]['pp']:+.2f}"
ORDER = ["a8_l1", "a8m_l1", "a12_l1", "a9_l1", "d03_l1", "d01_l1", "a5_l1", "a6_l1", "b1_l1", "b2_l1", "b6_l1", "b1t_l1", "b2t_l1", "b3_l1", "b4_l1", "b5_l1",
         "a8_l2", "a8m_l2", "a12_l2", "a9_l2", "a5_l2", "a6_l2"]
print("# TK-1042 stage 2 tables (measured, SEEN data only: 16 windows, entries 01.08.2025 .. 13.11.2026; no unseen row read)\n")
print("## 1. Cells against the control of their line (pp a month = % of the deposit; Δ with the 90 % 7-day-block interval; 2025 / 2026 per year)\n")
print("| cell | control | pp a month 2025 / 2026 | $ a month on $500 2025 / 2026 | Δ pooled [90 %] | Δ 2025 [90 %] | Δ 2026 [90 %] | setups differing 2025 / 2026 | перехай days 2025 / 2026 | DD % 2025 / 2026 | WR % | Sharpe | long wins n / pp | small wins n / pp | small minuses n / pp | stops n / pp |\n|" + "---|" * 16)
for c in ORDER:
    if c not in S:
        continue
    b = CTL(c)
    s5, s6 = S[c]["2025"], S[c]["2026"]
    pk = f"{c} vs {b}"
    if pk in P:
        d = P[pk]
        pooled = iv(*PO[c]) if c in PO else "—"
        d5, d6 = iv(d["2025"]["d"], d["2025"]["lo"], d["2025"]["hi"]), iv(d["2026"]["d"], d["2026"]["lo"], d["2026"]["hi"])
        dif = f"{d['2025']['differ']} / {d['2026']['differ']}"
    else:
        pooled = d5 = d6 = dif = "(stage-1 cell)"
    vs = lambda k: " ; ".join(V(s, k) for s in (s5, s6))
    print(f"| {c} | {b} | {s5['pp']:+.2f} / {s6['pp']:+.2f} | {s5['usd']:+.0f} / {s6['usd']:+.0f} | {pooled} | {d5} | {d6} | {dif} | {s5['rehigh']} / {s6['rehigh']} | {s5['dd']:.1f} / {s6['dd']:.1f} | {s5['wr']:.0f} / {s6['wr']:.0f} | {s5['sharpe']:.1f} / {s6['sharpe']:.1f} | {vs('long wins')} | {vs('small wins')} | {vs('small minuses')} | {vs('stops')} |")
for c in ("x_e25_cn", "cn_s6p0_m2"):
    s5, s6 = S[c]["2025"], S[c]["2026"]
    vs = lambda k: " ; ".join(V(s, k) for s in (s5, s6))
    print(f"| {c} (control) | — | {s5['pp']:+.2f} / {s6['pp']:+.2f} | {s5['usd']:+.0f} / {s6['usd']:+.0f} | — | — | — | — | {s5['rehigh']} / {s6['rehigh']} | {s5['dd']:.1f} / {s6['dd']:.1f} | {s5['wr']:.0f} / {s6['wr']:.0f} | {s5['sharpe']:.1f} / {s6['sharpe']:.1f} | {vs('long wins')} | {vs('small wins')} | {vs('small minuses')} | {vs('stops')} |")
print("\n## 1b. The vessel trade in his words: Δ of each line against the control of the line (pp a month, 2025 / 2026; stops = unchanged is the price he did not name)\n")
print("| cell | long wins Δ | small wins Δ | small minuses Δ | stops Δ | NET Δ | long-win gain per 1 pp of small-minus cost 2025 / 2026 |\n|---|---|---|---|---|---|---|")
for c in ORDER:
    if c not in S:
        continue
    b = CTL(c)
    cells = []
    ratio = []
    for k in ("long wins", "small wins", "small minuses", "stops"):
        cells.append(" / ".join(f"{S[c][p]['vessel'][k]['pp'] - S[b][p]['vessel'][k]['pp']:+.2f}" for p in ("2025", "2026")))
    net = " / ".join(f"{S[c][p]['pp'] - S[b][p]['pp']:+.2f}" for p in ("2025", "2026"))
    for p in ("2025", "2026"):
        lw = S[c][p]["vessel"]["long wins"]["pp"] - S[b][p]["vessel"]["long wins"]["pp"]
        sm = S[c][p]["vessel"]["small minuses"]["pp"] - S[b][p]["vessel"]["small minuses"]["pp"]
        ratio.append(f"{lw / -sm:.2f}" if sm < -0.05 else "—")
    print(f"| {c} | " + " | ".join(cells) + f" | {net} | {' / '.join(ratio)} |")
print("\nNull (same-count month-stratified, 400 draws; decides only for LOCAL levers, printed for all; 2025 / 2026): cell: affected n, Δ pp a month, null p50 / p95, P\n")
for c in ORDER:
    pk = f"{c} vs {CTL(c)}"
    if pk in P:
        print(f"- {c}: " + " | ".join(f"{p} n {P[pk][p]['null']['n']}, Δ {P[pk][p]['null']['d']:+.2f}, p50 {P[pk][p]['null']['p50']:+.2f}, p95 {P[pk][p]['null']['p95']:+.2f}, P {P[pk][p]['null']['P']:.2f}{' (short)' if P[pk][p]['null']['short'] else ''}, own bar X {P[pk][p]['x_bar']:.1f}" for p in ("2025", "2026")))
print("\n## 2. Efficiency per touched setup (control exits by rt and the cell's trade differs; runner = cell exit not rt and not stop; pp per setup = % of the deposit): the cell and A8 on the SAME setups\n")
print("| cell | year | touched n | runners n | conversion share % | payoff per runner | deeper rt n | cost per deeper rt | break-even share % | stop-outs n | A8 same setups: share % | payoff | cost | break-even % | keeps the gain, pays less (both years) |\n|" + "---|" * 15)
for c in [x for x in ORDER if x in EF] + ["a2_l1", "a10_l1", "a11_l1"]:
    for p in ("2025", "2026"):
        e = EF[c][p]["cell"]
        a = EF[c][p]["a8_same"]
        print(f"| {c} | {p} | {e['n']} | {e['runners']} | {f1(e['share'])} | {f2(e['pay'])} | {e['deeper']} | {f2(e['cost'])} | {f1(e['be'])} | {e['stops']} | {f1(a['share'])} | {f2(a['pay'])} | {f2(a['cost'])} | {f1(a['be'])} | {EF[c]['keeps_gain_pays_less'] if p == '2025' else ''} |")
print("\n## 2b. Selection read for the window cells (a description added after the first look at section 2; no new trial): A8 on the setups the cell touches vs A8 on the rest of ITS touched set\n")
print("Inside the window the cell decides exactly as A8, so section 2 cannot separate them; what the window changes is WHICH setups are touched. Per year: touched n (share of A8's touched set), A8 conversion share / payoff per runner / cost per deeper rt / net pp per setup on the touched set and on the rest.\n")
print("| cell | year | touched n (% of A8's) | A8 on touched: share % | payoff | cost | net pp per setup | A8 on the rest: n | share % | payoff | cost | net pp per setup | cell Σ Δ as % of A8's Σ Δ |\n|" + "---|" * 13)
for c in ("a5_l1", "a6_l1", "d03_l1", "d01_l1", "a5_l2", "a6_l2"):
    for p in ("2025", "2026"):
        t, al = EF[c][p]["a8_same"], EF[c][p]["a8_all"]
        rn, dp = al["runners"] - t["runners"], al["deeper"] - t["deeper"]
        n_r = al["n"] - t["n"]
        pay_r = (al["pay"] * al["runners"] - t["pay"] * t["runners"]) / rn if rn else None
        cost_r = (al["cost"] * al["deeper"] - (t["cost"] or 0) * t["deeper"]) / dp if dp else None
        net_t = t["net"] / t["n"] if t["n"] else None
        net_r = (al["net"] - t["net"]) / n_r if n_r else None
        print(f"| {c} | {p} | {t['n']} ({100.0 * t['n'] / al['n']:.0f} %) | {f1(t['share'])} | {f2(t['pay'])} | {f2(t['cost'])} | {f2(net_t)} | {n_r} | {f1(100.0 * rn / n_r if n_r else None)} | {f2(pay_r)} | {f2(cost_r)} | {f2(net_r)} | {100.0 * EF[c][p]['cell']['net'] / al['net']:.0f} % |")
print("\n## 3. Pair reads (Δ pp a month, 90 % interval; own pooled interval)\n")
print("| pair | 2025 | 2026 | pooled |\n|---|---|---|---|")
for k, v in PR.items():
    print(f"| {k} | {iv(v['2025']['d'], v['2025']['lo'], v['2025']['hi'])} | {iv(v['2026']['d'], v['2026']['lo'], v['2026']['hi'])} | {iv(*v['pooled'])} |")
print("\n## 4. A8m (maker return exit rm 1, rx 0.06 %): Δ vs A8 on the same setups by the fate of the maker limit (n, Σ Δ pp a month; fees saved pp a month)\n")
print("| cell | year | fate | n | Δ vs A8 pp a month | fees saved pp a month |\n|---|---|---|---|---|---|")
for c, d in RM.items():
    for p in ("2025", "2026"):
        for fate, v in d[p].items():
            if isinstance(v, dict):
                print(f"| {c} | {p} | {fate} | {v['n']} | {v['d_pp_month']:+.2f} | {v['fees_saved_pp'] / {'2025': 5.0, '2026': 11.0}[p]:+.2f} |")
        print(f"| {c} | {p} | all (fees saved total) | | | {d[p]['fees_saved_total_pp_month']:+.2f} |")
print("\n## 5. Re-sell cells B: against A8 setup by setup on the R-pool (control rt exit, band entry at or after the exit); re-entry P&L credited to its parent setup\n")
print("| cell | year | R-pool n | B − A8 pp a month [90 %] | B − control | A8 − control | re-entries (fills) n | E per fill pp | stop-first n | fees per fill pp | knock-in setups n / pp a month | displaced setups n / pp a month |\n|" + "---|" * 12)
for c, d in B.items():
    for p in ("2025", "2026"):
        x = d[p]
        print(f"| {c} | {p} | {x['rpool_n']} | {iv(x['b_minus_a8_pp_month'], x['lo'], x['hi'])} | {x['b_minus_ctl_pp_month']:+.2f} | {x['a8_minus_ctl_pp_month']:+.2f} | {x['fills']} | {f2(x['E_pp_per_fill'])} | {x['stop_first']} | {f2(x['fees_pp_per_fill'])} | {x['knock_in_n']} / {x['knock_in_pp_month']:+.2f} | {x['knock_out_n']} / {x['knock_out_pp_month']:+.2f} |")
    print(f"| {c} | unmatched re-entries | {d['unmatched']} | | | | | | | | | |")
