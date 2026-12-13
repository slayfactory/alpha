#!/usr/bin/env python3
"""TK-1045: markdown tables of the PS-1385 result from read_h418.json / read_h383.json (read45.py), stage_m.json (stage_m.py) and null_summary.json (agg_nulls45.py).
Money units: pp a month = % of the deposit, position = deposit, no leverage, VIP 3 fee, 4 ms; $ a month on the $500 deposit = pp x 5. Every label is «seen only». First number = перехай (days).

  python3 report45.py <read dir h418> <read dir h383> <stage_m.json> <null_summary.json> <out dir>
"""
import json
import sys

import numpy as np

h418, h383, smj, nsj, out = sys.argv[1:6]
R18 = json.load(open(f"{h418}/read_h418.json"))["cells"]
R83 = json.load(open(f"{h383}/read_h383.json"))["cells"]
SM = json.load(open(smj))["readings"]
NS = json.load(open(nsj))
PER = ("2025", "2026")
MON = {"2025": 5.0, "2026": 11.0}
f = lambda x, w=2: f"{x:+.{w}f}"      # noqa: E731
NAME18 = {"b_d%dx%d" % (D, X): "D%d X%d" % (D, X) for D in (0, 30, 60, 100) for X in (5, 10, 20, 30)}
NAME18.update({"t_y30": "T0 own-price Y30", "t_y60": "T1 own-price Y60", "t_y100": "T2 own-price Y100"})
HEAD18 = {"b_d0x10": "B1", "b_d0x20": "B2", "b_d30x10": "B3", "b_d30x20": "B4"}
NAME83 = {"f0a": "F0a H0 s2.5 fzf0", "f0b": "F0b H0 s6 fzf0", "f1": "F1 H1 k6 s2.5 fzf0", "f1k": "F1k H1 k4 s2.5 fzf0", "f1s": "F1s H1 k6 s6 fzf0", "f2": "F2 H2 k6 s2.5 fzf0", "f2s": "F2s H2 k6 s6 fzf0",
          "f3": "F3 H3 k6 s2.5 fzf0", "f3s": "F3s H3 k6 s6 fzf0", "f0n": "F0n H0 s6 fzf-1", "f1n": "F1n H1 k6 s6 fzf-1 (headline)", "f1kn": "F1kn H1 k4 s6 fzf-1", "f2n": "F2n H2 k6 s6 fzf-1", "f3n": "F3n H3 k6 s6 fzf-1"}


def main_table(R, names, fam):
    L = ["| cell | label (seen only) | Δ pp a month 2025 | 2026 | pooled [90 % interval] | $ a month pooled | affected 2025 · 2026 | null p50 / p95 2025 · 2026 (N2 or N3t) | N1 p95 2025 · 2026 | перехай days (base 49) | max stops in a row (base) | Holm p (family) | DSR N51 |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    b = R["x_e25_cn"]["extra"]
    for c, nm in names.items():
        x = R[c]
        P, pl = x["paired"], x["pooled"]
        nl = x["null"].get("n2") or x["null"].get("n3t")
        n1 = x["null"].get("n1")
        rule = f" (rule {x['rule']['2025']} · {x['rule']['2026']})" if "rule" in x else ""
        L.append(f"| {c} ({nm}) | {x['label']['text']}{(' · rule-affected count, information (basis chosen after the first table, not a label): ' + x['label_rule_info']['text']) if 'label_rule_info' in x else ''} | {f(P['2025']['d'])} | {f(P['2026']['d'])} | {f(pl['d'])} [{f(pl['lo'])}; {f(pl['hi'])}] | {f(pl['d'] * 5, 1)} | {P['2025']['aff']} · {P['2026']['aff']}{rule} | "
                 + (f"{f(nl['2025']['p50'])} / {f(nl['2025']['p95'])} · {f(nl['2026']['p50'])} / {f(nl['2026']['p95'])} (n {nl['2025']['n']})" if nl else "—") + " | "
                 + (f"{f(n1['2025']['p95'])} · {f(n1['2026']['p95'])}" if n1 else "—")
                 + f" | {x['extra']['rehigh']} | {x['extra']['mstop_all']} ({b['mstop_all']}) | {x['holm_p_family']:.2f} | " + (f"{x['extra']['dsr']['N51']['dsr']:.2f}" if x["extra"]["dsr"] else "—") + " |")
    return "\n".join(L)


def vessel_table(R, names):
    L = ["| cell | year | NET pp a month (n) | long wins n · avg % · pp | small wins | small minuses | stops | tx (cover / cap) n · Σ pp (n+ / n−) | g long wins | g small wins | g small minuses | g stops | g NET |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in ["x_e25_cn"] + list(names):
        for p in PER:
            s = R[c]["stats"][p]
            v = s["vessel"]
            bv = R["x_e25_cn"]["stats"][p]["vessel"]
            g = lambda k: v[k]["pp"] - bv[k]["pp"]      # noqa: E731
            gn = s["pp"] - R["x_e25_cn"]["stats"][p]["pp"]
            cell = lambda k: f"{v[k]['n']} · {v[k]['avg']:+.3f} · {v[k]['pp']:+.2f}"      # noqa: E731
            L.append(f"| {c} | {p} | {s['pp']:+.2f} ({s['n']}) | {cell('long wins')} | {cell('small wins')} | {cell('small minuses')} | {cell('stops')} | {v['tx']['n']} · {v['tx']['pp']:+.2f} ({v['tx+']['n']} / {v['tx-']['n']}) | "
                     + ("— | — | — | — | —" if c == "x_e25_cn" else f"{g('long wins'):+.2f} | {g('small wins'):+.2f} | {g('small minuses'):+.2f} | {g('stops'):+.2f} | {gn:+.2f}") + " |")
    return "\n".join(L)


def metric_table(R, names):
    L = ["| cell | year | pp a month | $ a month | перехай days | DD % of the deposit | WR % | Sharpe (daily x sqrt 365) | max stops in a row | max minuses in a row | n | R:R |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in ["x_e25_cn"] + list(names):
        for p in PER:
            s = R[c]["stats"][p]
            L.append(f"| {c} | {p} | {s['pp']:+.2f} | {s['pp'] * 5:+.1f} | {s['rehigh']} | {s['dd']:.1f} | {s['wr']:.0f} | {s['sharpe'] if s['sharpe'] is None else round(s['sharpe'], 2)} | {s['mstop']} | {s['mmin']} | {s['n']} | "
                     + (f"{s['rr']:.2f}" if s["rr"] else "—") + " |")
    return "\n".join(L)


def null_table():
    L = ["| null | head | draws | 2025 p5 / p50 / p95 | 2026 p5 / p50 / p95 |", "|---|---|---|---|---|"]
    for k, v in NS.items():
        for h, y in v.items():
            q = lambda x: " / ".join(f"{np.percentile(x, p):+.2f}" for p in (5, 50, 95))      # noqa: E731
            L.append(f"| {k.upper()} | {h} | {len(y['2025'])} | {q(y['2025'])} | {q(y['2026'])} |")
    return "\n".join(L)


def stage_m_table():
    L = ["| reading | touched n 2025 · 2026 | H0 / H1 / H2 / H3 pp a month 2025 | 2026 | H1 − H2 2025 [90 %] | 2026 [90 %] | pooled [90 %] | H1 − H3 2025 · 2026 | H1 − H0 2025 · 2026 | N3t p5 / p50 / p95 2025 · 2026 | N3 (info) p5 / p50 / p95 2025 · 2026 | label (seen only) |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in SM:
        a, p = r["arms"], r["pair"]
        nt, n3 = r["null"]["N3t"], r["null"].get("N3")
        arms = lambda y: " / ".join(f"{a[x][y]['pp']:+.2f}" for x in ("H0", "H1", "H2", "H3"))      # noqa: E731
        q = lambda d, y: f"{d[y]['p5']:+.2f} / {d[y]['p50']:+.2f} / {d[y]['p95']:+.2f}"      # noqa: E731
        L.append(f"| {r['hor']} h · k {r['k']} · S {r['S']} | {r['n']['2025']} · {r['n']['2026']} | {arms('2025')} | {arms('2026')} | {f(p['H1-H2']['2025']['d'])} [{f(p['H1-H2']['2025']['lo'])}; {f(p['H1-H2']['2025']['hi'])}] | "
                 f"{f(p['H1-H2']['2026']['d'])} [{f(p['H1-H2']['2026']['lo'])}; {f(p['H1-H2']['2026']['hi'])}] | {f(p['H1-H2']['pooled']['d'])} [{f(p['H1-H2']['pooled']['lo'])}; {f(p['H1-H2']['pooled']['hi'])}] | "
                 f"{f(p['H1-H3']['2025']['d'])} · {f(p['H1-H3']['2026']['d'])} | {f(p['H1-H0']['2025']['d'])} · {f(p['H1-H0']['2026']['d'])} | {q(nt, '2025')} · {q(nt, '2026')} | "
                 + (f"{q(n3, '2025')} · {q(n3, '2026')}" if n3 else "—") + f" | {r['label']['text']} |")
    return "\n".join(L)


T = {"h418_main.md": main_table(R18, NAME18, "h418"), "h418_vessel.md": vessel_table(R18, {c: n for c, n in NAME18.items() if c in HEAD18 or c.startswith("t_y")}), "h418_metrics.md": metric_table(R18, {c: n for c, n in NAME18.items() if c in HEAD18 or c.startswith("t_y")}),
     "h383_main.md": main_table(R83, NAME83, "h383"), "h383_vessel.md": vessel_table(R83, NAME83), "h383_metrics.md": metric_table(R83, NAME83), "nulls.md": null_table(), "stage_m.md": stage_m_table()}
for k, v in T.items():
    open(f"{out}/{k}", "w", encoding="utf-8").write(v + "\n")
print("written", list(T))
