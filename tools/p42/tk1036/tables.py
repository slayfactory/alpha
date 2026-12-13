#!/usr/bin/env python3
"""TK-1036: JSON of `read36.py` / `read_c.py` / `model.py` -> markdown tables (RULEBOOK section 5 metric set; money = % of the deposit a month, position = deposit, no leverage, $ on a $500 deposit).
  python3 tables.py <data dir>      writes <data dir>/tables-engine.md (and tables-model.md when model.json is there)
"""
import json
import os
import sys

D = sys.argv[1]
f = lambda x, w=2: "" if x is None else f"{x:+.{w}f}"  # noqa: E731
LAB = {"x_e25_cn": "L1 control (base)", "cn_s6p0_m2": "L2 control (s 6, ladder 2..10)", "a1": "A1 rt off", "a2": "A2 rk 0", "a3": "A3 rs 30 s", "a4": "A4 half lot far", "a7": "A7 rf 0.1", "a8": "A8 rf 0.5 rk 0", "a9": "A9 rf 1.0 rk 0",
       "c1_a1": "C1 add on A1", "c1_base": "C1 add on base rt", "c2a_a1": "C2a add on A1", "c2a_base": "C2a add on base rt"}


def lab(c):
    return LAB.get(c) or LAB.get(c.split("_")[0], c) + (" · L1" if c.endswith("_l1") else " · L2")


def stat_tables(r, title):
    o = [f"### {title}: money and risk, per year (pp = % of the deposit a month, position = deposit; $ = pp × 5 on $500)\n", "| cell | year | n | pp a month | $ a month | перехай, days | DD % | WR % | Sharpe | max stops in a row | max minuses in a row |", "|---|---|---|---|---|---|---|---|---|---|---|"]
    for c, s in r["stats"].items():
        for per in ("2025", "2026"):
            x = s[per]
            o.append(f"| {lab(c)} | {per} | {x['n']} | {f(x['pp'])} | {f(x['usd'], 1)} | {x['rehigh']} | {x['dd']:.1f} | {x['wr']:.0f} | {f(x['sharpe'], 1)} | {x['mstop']} | {x['mmin']} |")
    o += ["", f"### {title}: the four vessel lines by exit kind (n / average % of the deposit per trade / Σ pp a month)\n", "| cell | year | long wins | small wins | small minuses | stops | kinds |", "|---|---|---|---|---|---|---|"]
    for c, s in r["stats"].items():
        for per in ("2025", "2026"):
            v = s[per]["vessel"]
            cells = " | ".join(f"{v[k]['n']} / {f(v[k]['avg'])} / {f(v[k]['pp'])}" for k in ("long wins", "small wins", "small minuses", "stops"))
            o.append(f"| {lab(c)} | {per} | {cells} | {s[per]['kinds']} |")
    return o


def paired_table(d, title):
    o = [f"### {title}: paired against the control (Δ pp a month, 90 % 7-day-block interval; X = own noise bar 2.8/1.645 × half-width; affected = setups whose outcome differs, same-count null p50 / p95, P(null ≥ Δ); Δ without the 5 best setups)\n",
         "| pair | year | Δ pp a month | 90 % interval | X | affected n | null p50 | null p95 | P | Δ without top 5 | differ |", "|---|---|---|---|---|---|---|---|---|---|---|"]
    for k, v in d.items():
        for per in ("2025", "2026"):
            x = v[per]
            n = x["null"]
            o.append(f"| {k} | {per} | {f(x['d'])} | [{f(x['lo'])}, {f(x['hi'])}] | {x['x_bar']:.1f} | {n['n']} | {f(n['p50'], 1)} | {f(n['p95'], 1)} | {n['P']:.2f} | {f(x['top5_out'])} | {x['differ']} |")
    return o


def labels(r, ex):
    """protocol section 11, rules 1-3, 5, 6 mechanically (rule 4 needs the twins and is read by hand); one row per pair vs the control of its line."""
    o = ["### Reading labels (protocol section 11, rules 1-3, 5, 6; rule 4 by hand beside the wide-stop line)\n", "| cell | Δ 2025 / 2026 | > p95 | > p50 | pooled 90 % | months ≥ 3 aff. with Δ ≥ 0 | without best month / coin > 0 | перехай vs base × 1.25 | stops in a row vs base + 1 | affected n | label (amendment 1 to PS-1378, B1) |", "|---|---|---|---|---|---|---|---|---|---|---|"]
    for k, v in r["paired"].items():
        c, ctl = k.split(" vs ")
        if c.startswith("a") is False or ctl == "x_e25_cn" and c.endswith("_l2") or k not in ex:
            continue
        e = ex[k]
        a, b = v["2025"], v["2026"]
        sa, sb = r["stats"][c], r["stats"][ctl]
        up95 = [x["d"] > x["null"]["p95"] for x in (a, b)]
        up50 = [x["d"] > x["null"]["p50"] for x in (a, b)]
        both = a["d"] > 0 and b["d"] > 0
        pooled_ok = e["pooled"][1] > 0
        mo_n = sum(e["per"][y]["months_ge3"] for y in e["per"])
        mo_ok = sum(e["per"][y]["months_ge3_nonneg"] for y in e["per"])
        nb = all(e["per"][y]["no_best_month"] > 0 and e["per"][y]["no_best_coin"] > 0 for y in e["per"])
        reh = all((sa[y]["rehigh"] or 0) <= (sb[y]["rehigh"] or 0) * 1.25 for y in ("2025", "2026"))
        stp = all(sa[y]["mstop"] <= sb[y]["mstop"] + 1 for y in ("2025", "2026"))
        few = any(x["null"]["n"] < 20 for x in (a, b))
        sh = [x["null"]["n"] / sb[y]["n"] for x, y in ((a, "2025"), (b, "2026"))]          # affected share of the line (amendment 1, B1: global lever >= 0.60 in both years)
        glob = min(sh) >= 0.60
        pi = a["lo"] > 0 and b["lo"] > 0
        if few:
            lab = "few trades"
        elif both and all(up95) and pooled_ok and mo_n and mo_ok / mo_n >= 0.5 and nb and reh and stp:
            lab = "works at this definition"
        elif both and ((up95[0] and up50[1]) or (up95[1] and up50[0])):
            lab = "candidate"
        elif a["d"] < 0 and b["d"] < 0 and e["pooled"][2] < 0:
            lab = "no money at this definition"
        elif e["pooled"][1] <= 0 <= e["pooled"][2]:
            lab = "unclear (own bar X = %.1f / %.1f pp)" % (a["x_bar"], b["x_bar"])
        else:
            lab = "plus, not distinguishable from volatility (rule 4: null p95 not passed in both years; the wide-stop line beside)"
        if glob and lab.startswith("plus"):
            lab = f"not labelled: null degenerate for a global lever (affected share {sh[0]:.2f} / {sh[1]:.2f}), paired interval > 0 in both years: {'yes' if pi else 'no'}"
        elif glob and lab == "candidate":
            lab = f"candidate (flag: null degenerate, global lever, share {sh[0]:.2f} / {sh[1]:.2f}; paired interval > 0 in both years: {'yes' if pi else 'no'})"
        elif glob and lab.startswith("unclear"):
            lab += f" (global lever, share {sh[0]:.2f} / {sh[1]:.2f})"
        o.append(f"| {k} | {f(a['d'])} / {f(b['d'])} | {'yes' if all(up95) else 'no'} ({'/'.join('y' if x else 'n' for x in up95)}) | {'/'.join('y' if x else 'n' for x in up50)} | [{f(e['pooled'][1])}, {f(e['pooled'][2])}] | {mo_ok}/{mo_n} | {'yes' if nb else 'no'} | {'yes' if reh else 'no'} | {'yes' if stp else 'no'} | {a['null']['n']} / {b['null']['n']} ({sh[0]:.2f} / {sh[1]:.2f}) | {lab} |")
    return o


def main():
    r = json.load(open(f"{D}/engine-read.json"))
    o = ["# TK-1036 engine batch (param-only cells, frozen binary alpha-tk999.65dcbf12, 16 windows, G-off 16/16 on both controls)\n"]
    o += stat_tables(r, "A family") + [""] + paired_table(r["paired"], "A family") + ["", "### Pair reads of the critic (L1 / L2)\n"]
    o += paired_table(r["pairs"], "pair reads")[2:]
    o += ["", "### Paired trade list by group: Σ Δ pp a month and n of setups by (retest group of TK-1029 × the control's exit kind); `none` = no retest, `K` = retest while the control trade is open, `R` = retest after its exit (ex-post labels, descriptions only)\n", "| pair | group / control exit | 2025 n | 2025 Δ | 2026 n | 2026 Δ | cell exit kinds (both years) |", "|---|---|---|---|---|---|---|"]
    for k, v in r["groups"].items():
        for g in sorted({g for p in v.values() for g in p}):
            a, b = v["2025"].get(g), v["2026"].get(g)
            ks = {}
            for x in (a, b):
                for kk, n in (x or {}).get("kinds", {}).items():
                    ks[kk] = ks.get(kk, 0) + n
            o.append(f"| {k} | {g} | {a['n'] if a else 0} | {f(a['d']) if a else ''} | {b['n'] if b else 0} | {f(b['d']) if b else ''} | {ks} |")
    if os.path.exists(f"{D}/engine-extras.json"):
        o += [""] + labels(r, json.load(open(f"{D}/engine-extras.json")))
    if os.path.exists(f"{D}/engine-read-c.json"):
        c = json.load(open(f"{D}/engine-read-c.json"))
        o += [""] + stat_tables(c, "C family (add-on lot)") + [""] + paired_table(c["paired"], "C family")
        o += ["", "### C family: exposure-neutral read (Δ minus 0.5 × the control's own P&L on the setups the add changed; pp a month)\n", "| pair | year | setups changed | Δ | control on the same | excess |", "|---|---|---|---|---|---|"]
        for k, v in c["excess"].items():
            for per in ("2025", "2026"):
                x = v[per]
                o.append(f"| {k} | {per} | {x['n_changed']} | {f(x['delta'])} | {f(x['control_on_same'])} | {f(x['excess'])} |")
    open(f"{D}/tables-engine.md", "w", encoding="utf-8").write("\n".join(o) + "\n")
    if os.path.exists(f"{D}/knee-read.json"):
        k = json.load(open(f"{D}/knee-read.json"))
        z = ["# TK-1036 amendment 1 (B5): the titration A2 (rf 0.2) - A10 (rf 0.3) - A11 (rf 0.4) - A8 (rf 0.5), all rk 0, on L1; frozen binary, 7 threads, G-off 16/16, A2 / A8 byte-equal to stage 1 on 16 / 16\n"]
        z += stat_tables(k, "knee cells") + [""] + paired_table(k["paired"], "knee cells vs the base") + [""] + paired_table(k["pairs"], "pair reads (neighbour − neighbour)")
        z += ["", "Pooled 16 months vs the base, pp a month [90 %]: " + "; ".join(f"{c} {v[0]:+.2f} [{v[1]:+.2f}, {v[2]:+.2f}]" for c, v in k["pooled"].items())]
        open(f"{D}/tables-knee.md", "w", encoding="utf-8").write("\n".join(z) + "\n")
    if os.path.exists(f"{D}/model.json"):
        m = json.load(open(f"{D}/model.json"))
        q = ["# TK-1036 model readings (stage M): bracket model on ticks, 20 readings × maker / taker entry; real = R pool (the entry fill at / after our exit); twins T0 / T2 / N3\n",
             f"Gate: {m['gate']}\n", "Fills: " + str(m["pool"]), "",
             "| reading | line | set | year | n | mean % per trade | Σ pp a month (own count) | take n / Σ | stop n / Σ | time n / Σ | cut n / Σ | wins n / avg | losses n / avg | real − twin 90 % |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
        for key, x in m["readings"].items():
            rid, ln = key.split("|")
            for s in ("real", "T0", "T2", "N3"):
                for per in ("2025", "2026", "all"):
                    a = x[s][per]
                    if not a["n"]:
                        continue
                    kd = a["kinds"]
                    iv = x["vs"].get(s) if s != "real" and per == "all" else None
                    q.append(f"| {rid} | {ln} | {s} | {per} | {a['n']} | {f(a['mean'], 3)} | {f(a['pp'])} | {kd['take'][0]} / {f(kd['take'][1], 1)} | {kd['stop'][0]} / {f(kd['stop'][1], 1)} | {kd['time'][0]} / {f(kd['time'][1], 1)} | {kd['cut'][0]} / {f(kd['cut'][1], 1)} | {a['win'][0]} / {f(a['win'][1])} | {a['loss'][0]} / {f(a['loss'][1])} | {('[' + f(iv[0], 3) + ', ' + f(iv[1], 3) + ']') if iv else ''} |")
        open(f"{D}/tables-model.md", "w", encoding="utf-8").write("\n".join(q) + "\n")


if __name__ == "__main__":
    main()
