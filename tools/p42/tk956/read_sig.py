#!/usr/bin/env python3
"""TK-956 step 2 read by В-267 (amendments 9 / 9b PS-1286 / PS-1288, critic reviews 11–13): the skip by the step-1 score at the signal on
K5N (batch of `build_sig.py`, base c5n of the same batch) on the AFFECTED setups vs the chain-pattern null n<line>_*. Shared module
tools/p42/affected.py via read_c5 (no own affected logic).

Before any verdict, per line: (1) flat-θ check (critic review 13): per month the realised flagged share of the scored candidates vs q; a year
with |share − q| > 10 pp → the line is «degenerate (flat θ)», no verdict; (2) n check: |n − null p50| ≤ 10 % of n per year, else that null
is void; (3) identity Σ affected Δ = full-line Δ; (4) traded keys outside the scored candidate set (expected 0; > 0 → listed, the read stops).
Lines: wf low / high × q 20 / 30 (4 looks) and the rule lines beside (same rule, «model better than rule» needs model Δ and excess > rule's
in both years). Subsets (PS-1284): full set and gap-clean (signal before the coin-day's first unrepaired gap + 30 min, store meta), and the
Jun–Nov 2026 block (2026-only, no two-year verdict); the 2026 clean read also re-weighted to the clean-2025 hour-of-day mix (critic review 15),
hour histograms of the clean subsets; a full-set «работает» / «кандидат» failing on the clean subset → «не ясно: данные»; traded keys outside
the candidate set override the verdict (STOP). Descriptive: score at the signal p10 / p50 / p90 per year, frame age, distance to L, P_norm ≥ 3 share, status per month.

  python3 read_sig.py <batch dir> <sig/cands.csv> <sigscores.csv> <store meta.jsonl> <out.json>   (+ markdown on stdout)
"""
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import c5extra as X  # noqa: E402
import read_c5 as R  # noqa: E402
from read_p1 import chance, keyline  # noqa: E402

A = R.A
WARM = 30 * 60_000
LINES = (("xk711", "wf low q20", 0.20), ("xk712", "wf low q30", 0.30), ("xk721", "wf high q20", 0.20), ("xk722", "wf high q30", 0.30),
         ("xk731", "rule low q20", 0.20), ("xk732", "rule low q30", 0.30), ("xk741", "rule high q20", 0.20), ("xk742", "rule high q30", 0.30))
HW = {}  # hour (UTC) -> weight p_clean2025(h) / p_clean2026(h)
RULE_OF = {"xk711": "xk731", "xk712": "xk732", "xk721": "xk741", "xk722": "xk742"}


def first_unrepaired(meta):
    out = {}
    for line in open(meta):
        m = json.loads(line)
        if m.get("status", "ok") != "ok":
            continue
        gs = set(m["cov"]["gaps"])
        un = sorted(a for a, b in m["cov"]["unv"] if a in gs and b - a >= WARM)
        out[(m["sym"], m["day"])] = un[0] if un else None
    return out


def subset(t, keep):
    s = A.Trades({k: v for k, v in t.items() if keep(k)})
    s.raw = None
    return s


def main(bd, candcsv, scores, meta, outp):
    C = {(r["sym"], int(r["sig_abs"])): r for r in csv.DictReader(open(candcsv))}
    S = {(r["sym"], int(r["sig_abs"])): r for r in csv.DictReader(open(scores))}
    scored = {k for k, r in S.items() if r["s_wf"] not in ("", "nan")}
    cj = json.load(open(f"{bd}/counts.json"))
    dropped = set(cj.get("dropped_lines", []))  # build_sig: rule lines dropped when the rule ties at the signal (> 90 %)
    LINES = tuple(ln for ln in globals()["LINES"] if ln[0] not in dropped)
    flags = {nm: set() for nm, _, _ in LINES}
    for r in csv.DictReader(open(f"{bd}/flags.csv")):
        for nm, _, _ in LINES:
            if r[nm] == "1":
                flags[nm].add((r["sym"], int(r["sig_abs"])))
    fu = first_unrepaired(meta)
    clean = {k for k in C if fu.get((k[0], A.day_of(k[1]))) is None or k[1] < fu[(k[0], A.day_of(k[1]))] + WARM}
    out = dict(pre={}, desc={}, lines={})

    def hour(k):
        return (k[1] // 3_600_000) % 24
    hist = {y: np.bincount([hour(k) for k in clean if C[k]["month"][:4] == y], minlength=24).astype(float) for y in R.YEARS}
    pm = {y: h / h.sum() if h.sum() else h for y, h in hist.items()}
    HW.clear()
    HW.update({h: float(pm["2025"][h] / pm["2026"][h]) if pm["2026"][h] > 0 else 0.0 for h in range(24)})
    out["desc"]["clean_hour_hist"] = {y: [int(x) for x in h] for y, h in hist.items()}
    out["desc"]["hour_weights_2026"] = HW.copy()
    print("clean hour histogram (UTC) 2025", out["desc"]["clean_hour_hist"]["2025"])
    print("clean hour histogram (UTC) 2026", out["desc"]["clean_hour_hist"]["2026"])
    # descriptive: score at the signal, frame age, distance, wall
    for y in R.YEARS:
        rs = [S[k] for k in scored if C[k]["month"][:4] == y]
        f = lambda c: np.array([float(r[c]) for r in rs if r[c] not in ("", "nan")])  # noqa: E731
        out["desc"][y] = {c: [float(x) for x in np.percentile(f(c), [10, 50, 90])] if len(f(c)) else None for c in ("s_wf", "s_rule", "age_ms", "dist_bps", "P_norm")}
        out["desc"][y]["P_norm_ge3"] = float(np.mean(f("P_norm") >= 3)) if len(f("P_norm")) else None
        out["desc"][y]["n_scored"], out["desc"][y]["clean_share"] = len(rs), float(np.mean([k in clean for k in C if C[k]["month"][:4] == y]))
    out["desc"]["status_month"] = cj.get("status_month")
    # (1) flat θ
    degenerate = {}
    for nm, lab, q in LINES:
        sh = {}
        for m in sorted({C[k]["month"] for k in C}):
            ks = [k for k in scored if C[k]["month"] == m]
            if cj["theta"][nm].get(m) is None or not ks:
                continue
            sh[m] = sum(k in flags[nm] for k in ks) / len(ks)
        yr = {y: [v for m, v in sh.items() if m[:4] == y] for y in R.YEARS}
        degenerate[nm] = {y: bool(v) and abs(float(np.mean(v)) - q) > 0.10 for y, v in yr.items()}
        out["pre"][f"flat_{nm}"] = dict(share_month=sh, degenerate=degenerate[nm])
        print("flat-θ", lab, {m: round(v, 2) for m, v in sh.items()}, degenerate[nm])
    base_all = R.load(bd, "c5n")
    ndraw = cj["draws"]
    rng = np.random.default_rng(1288)
    for sub_nm, keep in (("full", lambda k: True), ("clean", lambda k: k in clean), ("jun_nov_2026", lambda k: C.get(k, {}).get("month", "") >= "2026-06")):
        for nm, lab, q in LINES:
            act_all = R.load(bd, nm)
            nulls_all = [R.load(bd, f"n{nm[2:]}_{d:03d}") for d in range(ndraw)]
            base, act = (base_all, act_all) if sub_nm == "full" else (subset(base_all, keep), subset(act_all, keep))
            nulls = nulls_all if sub_nm == "full" else [subset(n, keep) for n in nulls_all]
            void = {}
            for y in R.YEARS:
                ns = np.array([R.nline(n, y) for n in nulls])
                na = R.nline(act, y)
                p50 = float(np.percentile(ns, 50)) if len(ns) else 0.0
                void[y] = na > 0 and abs(na - p50) > 0.1 * na
                out["pre"][f"n_{sub_nm}_{nm}_{y}"] = dict(n=na, null_p50=p50, void=void[y])
            if sub_nm == "full":
                r = R.read(base, act, nulls, 0, set(C), rng)
                outside = {y: sorted(f"{k[0]} {k[1]}" for k, v in act.items() if v["y"] == y and k not in scored and k not in C) for y in R.YEARS}
                r["traded_outside_cand"] = outside
            else:  # subsets: the affected read without the raw-csv identity (no csv rows per subset)
                r = {}
                for y, (lo, hi) in R.YEARS.items():
                    nd = [A.delta(base, n, A.affected(base, n, y)) for n in nulls]
                    v = A.year_read(base, act, y, lo, hi, nd, rng, short=0)
                    v["pass"] = A.year_pass(v)
                    v["excess"] = v["delta"] - v["p50"]
                    r[y] = v
                r["verdict"] = A.verdict(r["2025"], r["2026"]) if sub_nm == "clean" else "2026-only block (no two-year verdict)"
                if sub_nm == "clean":  # critic review 15 (1): 2026 clean re-weighted to the clean-2025 hour-of-day mix (same weights on action and nulls)
                    lo, hi = R.YEARS["2026"]
                    ks = A.affected(base, act, "2026")
                    dw = sum(HW.get(hour(k), 0.0) * ((act[k]["pnl"] if k in act else 0.0) - (base[k]["pnl"] if k in base else 0.0)) for k in ks)
                    nw = []
                    for n in nulls:
                        kn = A.affected(base, n, "2026")
                        nw.append(sum(HW.get(hour(k), 0.0) * ((n[k]["pnl"] if k in n else 0.0) - (base[k]["pnl"] if k in base else 0.0)) for k in kn))
                    hwk = np.array([HW.get(hour(k), 0.0) for k in ks])
                    kish = float(hwk.sum() ** 2 / (hwk ** 2).sum()) if (hwk > 0).any() else 0.0  # Fable 3rd pass T5: Kish effective n
                    r["2026_hourw"] = dict(delta=dw, p50=float(np.percentile(nw, 50)), p95=float(np.percentile(nw, 95)), excess=dw - float(np.percentile(nw, 50)),
                                           kish_n=kish, few=kish < 30)
            r["label"], r["null_void"] = lab, void
            if sub_nm == "full" and any(r["traded_outside_cand"].values()):
                r["verdict"] = "STOP: traded keys outside the candidate set"
            elif any(degenerate[nm].values()):
                r["verdict"] = "degenerate (flat θ)"
            elif any(void.values()):
                r["verdict"] = "нулевая недействительна (n)"
            if sub_nm == "full":
                r["key"] = {y: dict(act=keyline(act, y, lo, hi), k5n=keyline(base, y, lo, hi)) for y, (lo, hi) in R.YEARS.items()}
                r["months"] = X.per_month(act)
                r["chance"] = chance(base, nulls)
            out["lines"][f"{sub_nm}:{nm}"] = r
    for nm, _, _ in LINES:  # critic review 15 (3): a full-set pass that fails on the gap-clean subset → «не ясно: данные»
        f, c = out["lines"][f"full:{nm}"], out["lines"][f"clean:{nm}"]
        if f["verdict"] in ("работает", "кандидат") and c["verdict"] not in ("работает", "кандидат"):
            f["verdict_data"] = f"не ясно: данные (full «{f['verdict']}», clean «{c['verdict']}»)"
    for nm, rl in RULE_OF.items():
        if rl in dropped:
            out["lines"][f"full:{nm}"]["better_than_rule"] = "rule line dropped (ties at the signal)"
            continue
        m, r = out["lines"][f"full:{nm}"], out["lines"][f"full:{rl}"]
        m["better_than_rule"] = all(m[y]["delta"] > r[y]["delta"] and m[y]["excess"] > r[y]["excess"] for y in R.YEARS)
    json.dump(R.j(out), open(outp, "w"), indent=1, ensure_ascii=False)
    print("desc", json.dumps(R.j({y: out["desc"][y] for y in R.YEARS})))
    print("| subset | line | year | affected n | Δ $ | Δ − p50 | null p50 / p95 | CI 95 % | stops Δ n · $ | small Δ n · $ | wins Δ n · $ | verdict |")
    print("|" + "---|" * 12)
    for key, r in out["lines"].items():
        sub_nm = key.split(":")[0]
        for y in R.YEARS:
            v = r[y]
            s = v["split"]
            cl = lambda c: f"{s['added'][c][0] - s['removed'][c][0]:+d} · {s['by_cls'][c]:+.0f}"  # noqa: E731
            print(f"| {sub_nm} | {r['label']} | {y} | {v['n']} | {v['delta']:+.0f} | {v['excess']:+.0f} | {v['p50']:+.0f} / {v['p95']:+.0f} | "
                  f"{v['ci'][0]:+.0f} … {v['ci'][1]:+.0f} | {cl('stop')} | {cl('small')} | {cl('win')} | {r['verdict'] if y == '2026' else ''} |")
    print("\n| line | year | n | перехай d | win rate % | Sharpe | max stops row | max minuses row | stops n · $ | small n · $ | R:R | Σ $ |")
    print("|" + "---|" * 12)
    for y in R.YEARS:
        first = out["lines"]["full:xk711"]["key"][y]["k5n"]
        rows = [("K5N (c5n)", first)] + [(out["lines"][f"full:{nm}"]["label"], out["lines"][f"full:{nm}"]["key"][y]["act"]) for nm, _, _ in LINES]
        for lab, k in rows:
            print(f"| {lab} | {y} | {k['n']} | {k['gap']:.0f} | {k['wr']:.1f} | {k['sh']:.2f} | {k['ss']} | {k['mm']} | {k['stops'][0]} · {k['stops'][1]:+.0f} | "
                  f"{k['small'][0]} · {k['small'][1]:+.0f} | {k['rr']:.2f} | {k['tot']:+.0f} |")
    print("\n| line | 2026 clean, hour-weighted to clean 2025: Δ $ | null p50 / p95 | excess | Kish n_eff | full verdict (data check) | traded outside cand 2025 / 2026 |")
    print("|---|---|---|---|---|---|---|")
    for nm, lab, _ in LINES:
        c, f = out["lines"][f"clean:{nm}"], out["lines"][f"full:{nm}"]
        hw = c["2026_hourw"]
        o = f["traded_outside_cand"]
        print(f"| {lab} | {hw['delta']:+.0f} | {hw['p50']:+.0f} / {hw['p95']:+.0f} | {hw['excess']:+.0f} | {hw['kish_n']:.0f}{' (мало сделок)' if hw['few'] else ''} | "
              f"{f.get('verdict_data', f['verdict'])} | "
              f"{len(o['2025'])} / {len(o['2026'])}{' ' + str(o['2025'][:5] + o['2026'][:5]) if o['2025'] or o['2026'] else ''} |")
    print("\nmodel better than rule:", {nm: out["lines"][f"full:{nm}"]["better_than_rule"] for nm in RULE_OF})
    print("rule tie share at the signal:", cj.get("rule_tie_share"), "dropped lines:", sorted(dropped) or "none", "θ scale:", cj.get("theta_scale"))
    print("Wording (Fable 3rd pass T3): the score is the 2-s eat label at ≈ 17–30 bps from L, where the label has little support — a wf fail reads "
          "«нет информации на ≈ 28 bps», not «стенка не важна»; the hold-or-break label at L is not tested.")
    print("chance of «кандидат» or better:", {nm: round(out["lines"][f"full:{nm}"]["chance"], 3) for nm, _, _ in LINES})


if __name__ == "__main__":
    main(*sys.argv[1:6])
