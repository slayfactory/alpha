#!/usr/bin/env python3
"""TK-956 C5 re-read by В-267 (PS-1274 §2 + PS-1276 + amendment 7), post-hoc: the model skip at q_lev on K0z (x0all xk623 = P(minus),
xk613 = P(stop)) and the levers (c5n vs c0z, both of batch n5) on the AFFECTED setups vs a chain-pattern engine null (batch n5:
n623_* / n613_* / nlev_*, null_c5.py v2). Shared module tools/p42/affected.py (no own affected logic).
Before any read (Fable D2a): per year the trade count n of each action line vs its null cells p5 / p50 / p95; |n − p50| > 10 % of n → that
null is void (line reported, no verdict). Levers validation (D3): traded keys of `lev` (= c0z + xk(L)) vs c5n of the same batch per year;
more than 5 % of the c5n trades unmatched (either side) → the levers' null is void.

Read months: 2025-09 … 2025-12 and 2026-01 … 2026-11-24 (owned ranges of y09 … y12, m01 … n1; y08 = Aug 2025 has no model, not read).
Per year: affected n / Δ / split (stops, small, wins n · $ separately), null p50 / p95, CI, months, drop-best, guards vs c0z; identity
(Σ affected Δ = full-line Δ from the csv rows); affected keys outside the candidate set. «Модель заменяет рычаги»: action verdict
«работает», model affected Δ ≥ levers affected Δ in both years, and vs K5N in both years: перехай ≤ K5N × 1,25, max stops in a row ≤ K5N + 1.

  python3 read_c5.py <x0all> <x3> <n5> <cand.csv> <out.json>   (+ a markdown table on stdout)
"""
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
import affected as A  # noqa: E402
from causes import W25, W26  # noqa: E402

LO25 = "2025-09-01"
WINS = [(w, t0, max(lo, LO25), hi) for w, t0, lo, hi in W25 if hi >= LO25] + [w for w in W26 if w[0] != "fwd"]
YEARS = {"2025": (A.ms(LO25), A.ms("2026-01-01")), "2026": (A.ms("2026-01-01"), A.ms("2026-11-25"))}
ACTIONS = (("xk623", "n623", "P(minus)"), ("xk613", "n613", "P(stop)"))


def sub(w):
    return "y25" if w.startswith("y") else "y26"


def load(root, cell):
    return A.load_trades(lambda w: f"{root}/{sub(w)}/{w}/{cell}", WINS)


def j(x):
    if isinstance(x, dict):
        return {str(k): j(v) for k, v in x.items() if k != "dp"}
    if isinstance(x, (list, tuple)):
        return [j(v) for v in x]
    if isinstance(x, (np.floating, np.integer)):
        return x.item()
    if isinstance(x, np.bool_):
        return bool(x)
    return x


def read(base, act, nulls, short, cand, rng):
    out = {}
    for y, (lo, hi) in YEARS.items():
        nd = [A.delta(base, n, A.affected(base, n, y)) for n in nulls]
        r = A.year_read(base, act, y, lo, hi, nd, rng, short=short)
        ad, raw = A.check_identity(base, act, y)
        ks = A.affected(base, act, y)
        r["identity"] = dict(affected=ad, full=raw, ok=abs(ad - raw) < 1e-6)
        r["outside_cand"] = sum(1 for k in ks if k not in cand)
        r["pass"] = A.year_pass(r)
        r["excess"] = r["delta"] - r["p50"]  # В-267 card 9c49ba70d: profit above chance (affected Δ − same-count null p50)
        out[y] = r
    out["verdict"] = A.verdict(out["2025"], out["2026"])
    return out


def nline(t, y):
    return sum(1 for r in t.values() if r["y"] == y)


def main(x0all, x3, n5, candcsv, outp):
    cand = {(r["sym"], int(r["sig_abs"])) for r in csv.DictReader(open(candcsv))}
    cj = json.load(open(f"{n5}/counts.json"))
    ndraw = cj["draws"]
    base = load(x0all, "c0z")
    base5 = load(n5, "c0z")
    assert {k: (v["ent"], v["ext"], v["pnl"]) for k, v in base.items()} == {k: (v["ent"], v["ext"], v["pnl"]) for k, v in base5.items()}, "c0z x0all != n5"
    k5n = load(n5, "c5n")
    k5x3 = load(x3, "c5n")
    lev = load(n5, "lev")
    rng = np.random.default_rng(1274)
    res, pre = {}, {}
    for y in YEARS:
        a, b = {k for k, r in lev.items() if r["y"] == y}, {k for k, r in k5n.items() if r["y"] == y}
        pre[f"lev_{y}"] = dict(c5n=len(b), lev=len(a), both=len(a & b), lev_only=len(a - b), c5n_only=len(b - a), c5n_x3=nline(k5x3, y),
                               ok=len(a ^ b) <= 0.05 * len(b))
        print("levers validation", y, pre[f"lev_{y}"])
    for cell, npre, lab in ACTIONS + (("levers", "nlev", "levers K5N vs K0z"), ("lev", "nlev", "levers as a skip (c0z + xk(L))")):
        act = {"levers": k5n, "lev": lev}.get(cell) or load(x0all, cell)
        nulls = [load(n5, f"{npre}_{d:03d}") for d in range(ndraw)]
        void = {}
        for y in YEARS:
            ns = np.array([nline(n, y) for n in nulls])
            na = nline(act, y)
            p5, p50, p95 = np.percentile(ns, [5, 50, 95])
            void[y] = abs(na - p50) > 0.1 * na or (cell in ("levers", "lev") and not pre[f"lev_{y}"]["ok"])
            pre[f"{cell}_{y}"] = dict(n=na, null_p5=p5, null_p50=p50, null_p95=p95, void=void[y])
            print("n check", cell, y, pre[f"{cell}_{y}"])
        res[cell] = read(base, act, nulls, 0, cand, rng)
        res[cell]["label"] = lab
        res[cell]["null_void"] = void
        if any(void.values()):
            res[cell]["verdict"] = "нулевая недействительна (n или проверка рычагов)"
    # critic review 8 (1): the like-for-like lev line and the c5n line must agree, else the levers' verdict is unclear
    if res["levers"]["verdict"] != res["lev"]["verdict"]:
        res["levers"]["verdict_note"] = f"не ясно: c5n «{res['levers']['verdict']}» vs lev «{res['lev']['verdict']}»"
    res["pre"] = pre
    for cell, _, _ in ACTIONS:
        r = res[cell]
        rep = {}
        for y, (lo, hi) in YEARS.items():
            kl, al = A.line(k5n, y, lo, hi), r[y]["act_line"]
            rep[y] = dict(ge_levers=r[y]["delta"] >= res["levers"][y]["delta"] and r[y]["excess"] >= res["levers"][y]["excess"], gap_k5n=al["gap"] <= 1.25 * kl["gap"], ss_k5n=al["ss"] <= kl["ss"] + 1,
                          k5n_gap=kl["gap"], k5n_ss=kl["ss"])
        ok = r["verdict"] == "работает" and all(v["ge_levers"] and v["gap_k5n"] and v["ss_k5n"] for v in rep.values())
        r["replaces_levers"] = dict(years=rep, ok=ok)
    json.dump(j(res), open(outp, "w"), indent=1, ensure_ascii=False)
    print("| line | year | affected n | Δ $ | Δ − p50 $ | null p50 / p95 | CI 95 % | stops Δ n · $ | small Δ n · $ | wins Δ n · $ | months ≥ 3 (share ≥ 0) | "
          "drop month / coin | перехай act / base | stops row act / base | identity | outside cand | verdict |")
    print("|" + "---|" * 17)
    for cell, r in res.items():
        if cell == "pre":
            continue
        for y in YEARS:
            v = r[y]
            s = v["split"]
            cl = lambda c: f"{s['added'][c][0] - s['removed'][c][0]:+d} · {s['by_cls'][c]:+.0f}"  # noqa: E731
            print(f"| {r['label']} | {y} | {v['n']} | {v['delta']:+.0f} | {v['excess']:+.0f} | {v['p50']:+.0f} / {v['p95']:+.0f} | {v['ci'][0]:+.0f} … {v['ci'][1]:+.0f} | "
                  f"{cl('stop')} | {cl('small')} | {cl('win')} | {v['n_months']} ({v['month_share']:.2f}) | {v['drop_month']:+.0f} / {v['drop_coin']:+.0f} | "
                  f"{v['act_line']['gap']:.0f} / {v['base_line']['gap']:.0f} | {v['act_line']['ss']} / {v['base_line']['ss']} | "
                  f"{'ok' if v['identity']['ok'] else 'MISMATCH'} | {v['outside_cand']} | {r['verdict'] if y == '2026' else ''} |")
    for cell, _, _ in ACTIONS:
        print(cell, "replaces levers:", res[cell]["replaces_levers"])


if __name__ == "__main__":
    main(*sys.argv[1:6])
