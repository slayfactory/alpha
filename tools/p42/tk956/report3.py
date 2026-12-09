#!/usr/bin/env python3
"""TK-956 step 3 reading (PS-1240 / PS-1269 / PS-1270 + the critic's reading conditions of PS-1270): compact tables from
outcome/res/report.json (offline lines, nulls, fired counts, C5) and the engine batches x3 (K5N + xk) / x0 (K0z + xk) res.json.

  python3 report3.py <outcome res dir> <x3 res.json> <x0 res.json> [out.md]

Per line and year (2025 = Sep–Dec, 2025oct = Oct–Dec, 2026 = Jan–Nov): n, Σ $, перехай d, WR, Sharpe, stops in a row, minuses in a row,
minuses n, stops n · $, small minuses n · $, wins n · $, R:R; the monthly rows of the main lines. C5: the realised skip share vs the
target q_lev per year (|Δ| > 10 pp → «не ясно», reading condition 1), the PS-1270 rule on the offline lines and on the engine lines
(engine Sharpe / перехай / per-100 rates vs the x3 K5N base; the null percentile is the offline one — the engine has no null).
"""
import json
import sys

YRS = ("2025", "2025oct", "2026")
MAIN = ("k0z-skip-stop-qlev", "k0z-skip-minus-qlev")
ENG_C5 = {"k0z-skip-stop-qlev": "xk613", "k0z-skip-minus-qlev": "xk623"}
ENG_K5N = {"skip-stop-q10": "xk511", "skip-stop-q20": "xk512", "skip-minus-q10": "xk521", "skip-minus-q20": "xk522"}


def row(name, m):
    if not m or not m.get("n"):
        return f"| {name} | 0 |" + " |" * 11
    return (f"| {name} | {m['n']} | {m['sum']:+.0f} | {m['gap']:.0f} | {m['wr']:.0f} | {m['sh']:.2f} | {m['stops_row']} | {m['minus_row']} | "
            f"{m['minus_n']} | {m['stops_n']} · {m['stops_usd']:+.0f} | {m['small_n']} · {m['small_usd']:+.0f} | {m['wins_n']} · {m['wins_usd']:+.0f} | "
            f"{m['rr']:.2f} |")


HDR = "| line | n | Σ $ | перехай d | WR % | Sharpe | stops in a row | minuses in a row | minuses n | stops n · $ | small n · $ | wins n · $ | R:R |\n|" + "---|" * 13


def rule(m, b, null_pct):
    ok = dict(sharpe=m["sh"] >= b["sh"], gap=m["gap"] <= b["gap"], stops_p100=m["stops_p100"] <= b["stops_p100"],
              small_p100=m["small_p100"] <= b["small_p100"], null95=null_pct >= 95)
    return all(ok.values()), ok


def p100(m):
    n = m.get("n") or 0
    m.setdefault("stops_p100", 100 * m["stops_n"] / n if n else 0.0)
    m.setdefault("small_p100", 100 * m["small_n"] / n if n else 0.0)
    return m


def main(res_dir, x3, x0, out=None):
    rep = json.load(open(f"{res_dir}/report.json"))
    e3, e0 = json.load(open(x3)), json.load(open(x0))
    L = []
    # target vs realised skip share (reading condition 1)
    L.append("## C5 — skip share: realised vs target q_lev\n\n| line | year | K0z n | skipped n | realised % | target q_lev % | Δ pp | ok |\n|---|---|---|---|---|---|---|---|")
    k0 = rep["lines"]["k0z-base"]
    share_ok = {}
    for name in MAIN:
        for yr in YRS:
            months = [mo for mo in rep["qlev"] if (mo[:4] == yr[:4]) and (yr != "2025oct" or mo >= "2025-10") and mo in k0 and k0[mo]["n"]]
            n0 = sum(k0[mo]["n"] for mo in months)
            tgt = sum(rep["qlev"][mo]["q"] * k0[mo]["n"] for mo in months) / n0 if n0 else float("nan")
            sk = rep["fired"][name][yr]["n"]
            real = sk / k0[yr]["n"] if k0[yr]["n"] else float("nan")
            d = (real - tgt) * 100
            share_ok[(name, yr)] = abs(d) <= 10
            L.append(f"| {name} | {yr} | {k0[yr]['n']} | {sk} | {real * 100:.1f} | {tgt * 100:.1f} | {d:+.1f} | {'yes' if abs(d) <= 10 else 'NO → не ясно'} |")
    # C5 rule: offline and engine
    L.append("\n## C5 — rule (PS-1270) per year\n\n| line | source | year | Sharpe ≥ | перехай ≤ | stops/100 ≤ | small/100 ≤ | ≥ p95 null | fired stops | pass |\n|---|---|---|---|---|---|---|---|---|---|")
    verdict = {}
    for name in MAIN:
        for src in ("offline", "engine"):
            n_pass = 0
            for yr in ("2025", "2026"):
                if src == "offline":
                    m, b = rep["lines"][name][yr], rep["base"][yr]
                else:
                    m, b = p100(dict(e0[ENG_C5[name]][yr])), p100(dict(e3["c5n"][yr]))
                npct = rep["null"][name][yr]["sum"]["pct_better"]
                ps, ok = rule(m, b, npct)
                ps = ps and share_ok[(name, yr)]
                n_pass += ps
                fs = rep["fired"][name][yr]["stops"]
                L.append(f"| {name} | {src} | {yr} | {ok['sharpe']} | {ok['gap']} | {ok['stops_p100']} | {ok['small_p100']} | {ok['null95']} ({npct:.0f}) | "
                         f"{fs}{' мало стопов' if fs < 5 else ''} | {ps} |")
            verdict[(name, src)] = "работает" if n_pass == 2 else ("не ясно" if n_pass == 1 else "не работает")
    L.append("\n" + "; ".join(f"{n} {s}: **{v}**" for (n, s), v in verdict.items()))
    L.append("\nReading condition 2: K0z m01–m06 = the TK-947 rebuilt universe, K5N = the old one (≈ +4–5 trades in 2026).")
    # the levers' reference
    lv = rep["levers_vs_random"]
    L.append("\n## Levers vs a same-count random K0z skip (percentile the K5N line beats)\n\n| year | Σ | stops n | small n | stops $ | small $ | stops/100 | small/100 |\n|---|---|---|---|---|---|---|---|")
    for yr in YRS:
        v = lv[yr]
        L.append(f"| {yr} | " + " | ".join(f"{v[k]['pct_better']:.0f}" for k in ("sum", "stops_n", "small_n", "stops_cost", "small_cost", "stops_p100", "small_p100")) + " |")
    # key metrics per year: engine lines
    for title, rows in (("Engine x3 (K5N + model skip)", [("K5N c5n", e3["c5n"])] + [(f"{k} ({v})", e3[v]) for k, v in ENG_K5N.items() if v in e3]),
                        ("Engine x0 (K0z + model skip)", [("K0z c0z", e0["c0z"])] + [(f"{k}", e0[k]) for k in sorted(e0) if k.startswith("xk")])):
        L.append(f"\n## {title} — per year\n\n{HDR}")
        for yr in YRS:
            for nm, t in rows:
                if yr in t:
                    L.append(row(f"{nm} {yr}", t[yr]))
    # offline lines per year (incl. beside lines) with the null percentiles and fired counts
    L.append(f"\n## Offline lines per year (post-multiplication, no slot freeing)\n\n{HDR}")
    for yr in YRS:
        L.append(row(f"K5N base {yr}", rep["base"][yr]))
        for nm in sorted(rep["lines"]):
            L.append(row(f"{nm} {yr}", rep["lines"][nm][yr]))
    L.append("\n## Null percentiles (% of 1 000 same-count random draws the line beats) and fired counts\n\n| line | year | Σ | stops n | small n | stops $ | small $ | fired n | fired stops | fired small | fired wins |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for nm in sorted(rep["null"]):
        for yr in YRS:
            v, fdc = rep["null"][nm][yr], rep["fired"][nm][yr]
            L.append(f"| {nm} | {yr} | " + " | ".join(f"{v[k]['pct_better']:.0f}" for k in ("sum", "stops_n", "small_n", "stops_cost", "small_cost"))
                     + f" | {fdc['n']} | {fdc['stops']} | {fdc['small']} | {fdc['wins']} |")
    # months of the main lines (engine)
    L.append(f"\n## Months — engine: K5N, K0z, C5 main lines\n\n{HDR}")
    mos = sorted(k for k in e3["c5n"] if len(k) == 7)
    for mo in mos:
        for nm, t in (("K5N", e3["c5n"]), ("K0z", e0["c0z"]), ("K0z skip stop qlev", e0.get("xk613", {})), ("K0z skip minus qlev", e0.get("xk623", {}))):
            if mo in t:
                L.append(row(f"{nm} {mo}", t[mo]))
    txt = "\n".join(L) + "\n"
    if out:
        open(out, "w").write(txt)
    print(txt)


if __name__ == "__main__":
    main(*sys.argv[1:5])
