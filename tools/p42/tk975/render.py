#!/usr/bin/env python3
"""TK-975: report.json → markdown tables (lines + cross-era picks, monthly tables, capacity, scaling).  python3 render.py r.json out.md"""
import json
import sys


def f1(x, nd=1):
    return "—" if x is None or x != x else f"{x:+.{nd}f}".replace(".", ",")


def pct(x):
    return "—" if x is None else f"{100 * x:.0f}"


def main(src, out):
    r = json.load(open(src))
    L = []
    L.append("### Lines: grid surface and cross-era picks (F0 = VIP 0 taker 5 / maker 2; net and Δ placebo in bps per trade)\n")
    L.append("| line (def · univ · entry) | grid A: cells n ≥ 30 · net > 0 · Δpl > 0 | grid B: same | pick | read era: n · gross · net F0 / F1 / F2 / F3 · take % · win % · Δpl [95 % CI] | neighbours net F0 > 0 / n |")
    L.append("|---|---|---|---|---|---|")
    for ln in r["lines"]:
        ga, gb = ln["grid_A"], ln["grid_B"]
        for k, p in ln["picks"].items():
            rd = p["read"]
            nb = p["neighbours"]
            nbs = f"{sum(1 for x in nb if x['net_F0'] > 0)} / {len(nb)}"
            cell = f"{k}: Z{p['z']} o{p['o']:+d} S{p['S'] or '–'} τ{p['tau']}"
            if rd:
                ci = p["read_ci_dpl"]
                rs = (f"{rd['n']} · {f1(rd['gross'])} · {f1(rd['net_F0'])} / {f1(rd['net_F1'])} / {f1(rd['net_F2'])} / {f1(rd['net_F3'])} · "
                      f"{pct(rd['take'])} · {pct(rd['win'])} · {f1(rd['dpl'])} [{f1(ci[0])}; {f1(ci[1])}]")
            else:
                rs = "no trades"
            L.append(f"| {ln['defn']} · {ln['univ']} · {ln['entry']} | {ga['cells']} · {ga['pos_net_F0']} · {ga['pos_dpl']} | "
                     f"{gb['cells']} · {gb['pos_net_F0']} · {gb['pos_dpl']} | {cell} | {rs} | {nbs} |")
    L.append("")
    L.append("### Monthly tables (whole period; F0 net; % = Σ net bps / 100 per unit of notional per trade; K5 = 5 units, ≤ 5 open)\n")
    for m in r["monthly"]:
        t = m["total"]
        if not t:
            continue
        L.append(f"**{m['line']} · {m['cell']}** — n {t['n']}, win {pct(t['win'])} %, take {pct(t['take'])} %, gross {f1(t['gross'])}, "
                 f"net F0 {f1(t['net_F0'])} (F1 {f1(t['net_F1'])}, F2 {f1(t['net_F2'])}, F3 {f1(t['net_F3'])}; stop / time at the 250-ms worst print {f1(t['s250'])}), "
                 f"placebo {f1(t['pl'])}, Δpl {f1(t['dpl'])} [{f1(m['ci_dpl_all'][0])}; {f1(m['ci_dpl_all'][1])}]; months + {m['months_pos']} of {m['months_n']}, "
                 f"monthly mean / sd {f1(m['mon_mean'], 2)} / {f1(m['mon_sd'], 2)} %, max days to a new high {m['max_days_to_high']}, "
                 f"worst trade {f1(m.get('worst_trade_bps'))} bps, max losses in a row {m.get('max_losses_row')}, max stops in a row {m.get('max_stops_row')}, "
                 f"R:R {f1(m.get('rr'), 2)}; **stops {t['stop_n']} · {f1(t['stop_usd'], 0)} $**; **small losses {t['small_n']} · {f1(t['small_usd'], 0)} $** "
                 f"(500 $ per trade); max concurrent {m.get('max_concurrent_unconstrained')}; within 1 min of a BTC event {pct(m.get('share_within_1min_of_btc_event'))} %; "
                 f"top-3 coins {', '.join(f'{c} {b:+.0f}' for c, b in m.get('top3_coins_bps', []))} bps.\n")
        L.append("| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |")
        L.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
        for mo, s in m["months"].items():
            L.append(f"| {mo} | {s['n']} | {pct(s['win'])} | {pct(s['take'])} | {f1(s['gross'])} | {f1(s['net_F0'])} | {f1(s['net_F2'])} | {f1(s['dpl'])} | "
                     f"{f1(s['pct'], 2)} | {f1(m.get('k5_pct_month', {}).get(mo), 2)} | {s['stop_n']} · {f1(s['stop_usd'], 0)} | {s['small_n']} · {f1(s['small_usd'], 0)} |")
        caps = m.get("exit_cap_usd_p10_25_50", {})
        if caps:
            L.append("\nExit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): "
                     + "; ".join(f"o {o}: {v[0] / 1e3:.0f} / {v[1] / 1e3:.0f} / {v[2] / 1e3:.0f} k$" for o, v in caps.items())
                     + f". Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): "
                     f"{m['entry_cap_usd_p25_50'][0] / 1e3:.0f} / {m['entry_cap_usd_p25_50'][1] / 1e3:.0f} k$.")
        L.append("")
    L.append("### Reach: P(take at the level, o 0) real vs matched placebo — E5, U50, no stop\n")
    L.append("| def | Z | τ s | era | n | take % real | take % placebo | gross | net F0 | Δpl |")
    L.append("|---|---|---|---|---|---|---|---|---|---|")
    for x in r.get("reach", []):
        L.append(f"| {x['defn']} | {x['z']} | {x['tau']} | {x['era']} | {x['n']} | {pct(x['take'])} | {pct(x['pl_take'])} | {f1(x['gross'])} | "
                 f"{f1(x['net_F0'])} | {f1(x['dpl'])} |")
    L.append("")
    L.append("### Scaling by count (E5 trades)\n")
    L.append("| def · univ · Z | events / month | coins / month | per coin-month |")
    L.append("|---|---|---|---|")
    for k, v in sorted(r["scaling"].items()):
        L.append(f"| {k} | {v['events_per_month']:.0f} | {v['coins_per_month']:.0f} | {v['per_coin_month']:.1f} |")
    open(out, "w").write("\n".join(L) + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
