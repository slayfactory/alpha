#!/usr/bin/env python3
"""TK-1045 reader of the engine cells (PS-1385 sections 6, 8, 11): H-418 (19 cells, nulls N2 / N1, twins) and H-383 stage E (14 cells, controls H0 / H2 / H3).
One reader = tools/p42/tk1024/lib.py rows (first-come, entries <= 13.11.2026, % of the deposit at position = deposit, no leverage; $ = pp x 5 on $500) through `rows45.light_rows` (equality with lib.rows is gated).
Per cell and year: the four vessel lines by exit kind with n (+ the `tx` line on its own), pp a month, перехай, DD, WR, Sharpe, max stops / minuses in a row; paired against the base `x_e25_cn`:
Δ pp a month with the 90 % 7-day-block interval (q = 5, 95), affected setups, months with >= 3 affected and the share with Δ >= 0, the sum without the best month and the best coin, the same-year null p50 / p95
(N2, N1) when drawn, the own-price twin, and the label of the PS-1385 ladder (section 11, precedence 1..6). Holm / DSR info columns. Everything «seen only». Writes <out>/read_<family>.json and .md.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1024/code:/data/tk1045/code /data/tk592/venv/bin/python read45.py <family h418|h383> <run root (the dir holding <window>/<cell>)> <out dir> [nulls json]
"""
import json
import math
import os
import statistics
import sys

import numpy as np

import lib as L
import rows45 as W

R = L.R
BASE = "x_e25_cn"
MON_RATE = {"2025": 5.0, "2026": 10.4, "pooled": 15.46}        # months of the 'мало сделок' rate (protocol section 11 label 1)
N_ALL = 51                                                    # protocol-wide trial count (section 7)
FAM = {
    "h418": dict(tx_to="small", n_family=19, cells=[("b_d%dx%d" % (D, X), "D%d X%d" % (D, X)) for D in (0, 30, 60, 100) for X in (5, 10, 20, 30)] + [("t_y30", "T0 Y30"), ("t_y60", "T1 Y60"), ("t_y100", "T2 Y100")],
                 head=("b_d0x10", "b_d0x20", "b_d30x10", "b_d30x20"), hname={"b_d0x10": "B1", "b_d0x20": "B2", "b_d30x10": "B3", "b_d30x20": "B4"},
                 twin={"b_d0x10": ["t_y60"], "b_d0x20": ["t_y100"], "b_d30x10": ["t_y100"], "b_d30x20": ["t_y100"]}, nullkey={"b_d0x10": "b1", "b_d0x20": "b2", "b_d30x10": "b3", "b_d30x20": "b4"}),
    "h383": dict(tx_to="long", n_family=32, cells=[("f0a", "F0a H0 s2.5 fzf0"), ("f0b", "F0b H0 s6 fzf0"), ("f1", "F1 H1 k6 s2.5 fzf0"), ("f1k", "F1k H1 k4 s2.5 fzf0"), ("f1s", "F1s H1 k6 s6 fzf0"),
                                                  ("f2", "F2 H2 k6 s2.5 fzf0"), ("f2s", "F2s H2 k6 s6 fzf0"), ("f3", "F3 H3 k6 s2.5 fzf0"), ("f3s", "F3s H3 k6 s6 fzf0"), ("f0n", "F0n H0 s6 fzf-1"),
                                                  ("f1n", "F1n H1 k6 s6 fzf-1"), ("f1kn", "F1kn H1 k4 s6 fzf-1"), ("f2n", "F2n H2 k6 s6 fzf-1"), ("f3n", "F3n H3 k6 s6 fzf-1")],
                 head=("f1n",), hname={"f1n": "F1n"}, twin={"f1n": ["f0n", "f2n"], "f1": ["f0a", "f2"], "f1k": ["f0a", "f2"], "f1s": ["f0b", "f2s"], "f1kn": ["f0n", "f2n"]}, nullkey={"f1n": "f1n"}),
}


CTRL = {"f1": "f0a", "f1k": "f0a", "f2": "f0a", "f3": "f0a", "f1s": "f0b", "f2s": "f0b", "f3s": "f0b", "f1n": "f0n", "f1kn": "f0n", "f2n": "f0n", "f3n": "f0n"}   # arm cell -> its H0 control (same structure)


def vessel(rr, tx_to):
    def cat(r):
        if r["kind"] == "stop":
            return "stops"
        if r["pnl"] <= 0:
            return "small minuses"
        if r["kind"] == "tx":
            return "long wins" if tx_to == "long" else "small wins"
        return "small wins" if r["kind"] in ("rt", "be") else "long wins"
    out = {k: [0, 0.0] for k in ("long wins", "small wins", "small minuses", "stops")}
    for r in rr:
        o = out[cat(r)]
        o[0] += 1
        o[1] += r["pnl"] / 25.0
    tx = [r for r in rr if r["kind"] == "tx"]
    out["tx"] = [len(tx), sum(r["pnl"] for r in tx) / 25.0]
    out["tx+"] = [sum(1 for r in tx if r["pnl"] > 0), sum(r["pnl"] for r in tx if r["pnl"] > 0) / 25.0]
    out["tx-"] = [sum(1 for r in tx if r["pnl"] <= 0), sum(r["pnl"] for r in tx if r["pnl"] <= 0) / 25.0]
    return out


def maxdd(rr, per):
    eq = np.cumsum(R.daily_sum(rr, per))
    return float((np.maximum.accumulate(np.r_[0.0, eq])[1:] - eq).max()) if len(eq) else 0.0


def stats(rr, per, tx_to):
    x = L.sel(rr, per)
    m = R.metrics(x, per)
    mo = L.MONTHS[per]
    v = vessel(x, tx_to)
    return dict(n=len(x), pp=m["pp"], rr=m["rr"], rehigh=m["rehigh"], dd=maxdd(x, per), wr=m["wr"], sharpe=m["sharpe"], mstop=m["max_stops_row"], mmin=m["max_minus_row"],
                vessel={k: dict(n=n, pp=s / mo, avg=(s / n if n else 0.0)) for k, (n, s) in v.items()}, kinds={k: sum(1 for r in x if r["kind"] == k) for k in sorted({r["kind"] for r in x})})


def rehigh_all(rr):
    """longest stretch of days without a new equity high, whole period by EXIT day (as robust36.rehigh_and_dd; that module runs at import and cannot be imported)."""
    d = np.r_[R.daily_sum(L.sel(rr, "2025"), "2025"), R.daily_sum(L.sel(rr, "2026"), "2026")]
    eq = np.cumsum(d)
    hi, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            gap, hi, last = max(gap, i - last), v, i
    return max(gap, len(eq) - 1 - last)


def max_stops_all(rr):
    best = cur = 0
    for r in sorted(rr, key=lambda r: r["ext"]):
        cur = cur + 1 if r["kind"] == "stop" else 0
        best = max(best, cur)
    return best


def per_setup(c, b):
    """{skey: (mo, sym, per, Δ % of the deposit, differs)} over base ∪ cell."""
    cs, bs = {L.skey(r): r for r in c}, {L.skey(r): r for r in b}
    sig = lambda r: None if r is None else (r["ext"], round(r["pnl"], 6))      # noqa: E731
    out = {}
    for k in set(cs) | set(bs):
        x, y = bs.get(k), cs.get(k)
        r0 = x or y
        out[k] = (r0["mo"], r0["sym"], "2025" if r0["mo"] < "2026" else "2026", ((y["pnl"] if y else 0.0) - (x["pnl"] if x else 0.0)) / 25.0, sig(x) != sig(y))
    return out


def pooled_ci(c, b, seed):
    rng = np.random.default_rng(seed)
    s = []
    for per in L.PER:
        d = R.daily_sum(L.sel(c, per), per) - R.daily_sum(L.sel(b, per), per)
        s.append(L._draws(d, rng))
    g = (s[0] + s[1]) / (L.MONTHS["2025"] + L.MONTHS["2026"])
    return float(np.percentile(g, 5)), float(np.percentile(g, 95)), g


def dsr_info(c, b):
    """info: Sharpe of the paired daily difference (x sqrt 365), deflated for N_ALL trials (Bailey-Lopez de Prado), whole period, exit-day series."""
    d = np.r_[R.daily_sum(L.sel(c, "2025"), "2025") - R.daily_sum(L.sel(b, "2025"), "2025"), R.daily_sum(L.sel(c, "2026"), "2026") - R.daily_sum(L.sel(b, "2026"), "2026")]
    T = len(d)
    sd = d.std(ddof=1)
    if sd <= 0:
        return None
    sr = d.mean() / sd
    z = (d - d.mean()) / sd
    sk, ku = float((z ** 3).mean()), float((z ** 4).mean())
    nd = statistics.NormalDist()
    out = {}
    for tag, N in (("N51", N_ALL),):
        sig_sr = math.sqrt((1 - sk * sr + (ku - 1) / 4 * sr * sr) / (T - 1))
        g = 0.5772156649
        sr0 = sig_sr * ((1 - g) * nd.inv_cdf(1 - 1 / N) + g * nd.inv_cdf(1 - 1 / (N * math.e)))
        out[tag] = dict(sr_ann=float(sr * math.sqrt(365)), dsr=float(nd.cdf((sr - sr0) / sig_sr)))
    return out


def cell_read(name, rr, base, tx_to, nulls, twins, ctrl=None):
    res = dict(stats={p: stats(rr, p, tx_to) for p in L.PER}, paired={}, extra={})
    ps = per_setup(rr, base)
    for per in L.PER:
        sel = lambda x: x[2] == per      # noqa: E731
        lo, hi = L.interval(rr, base, per, 1045 + 7 * len(name))
        d = L.pp(rr, per) - L.pp(base, per)
        aff = [k for k, v in ps.items() if sel(v) and v[4]]
        res["paired"][per] = dict(d=d, lo=lo, hi=hi, half=(hi - lo) / 2, x_bar=(hi - lo) / 2 * 2.8 / 1.645, aff=len(aff), aff_rate=len(aff) * 12.0 / MON_RATE[per],
                                  top5_out=L.top_out(rr, base, per, 5), worst5_out=L.top_out(rr, base, per, 5, True))
    if ctrl is not None:        # the setups the RULE acts on = outcome differs from the H0 control of the same far-part structure (protocol section 11 pre-states «мало сделок» for the fzf 0 arms by the touch counts)
        pc = per_setup(rr, ctrl)
        res["rule"] = {per: sum(1 for v in pc.values() if v[2] == per and v[4]) for per in L.PER}
    plo, phi, g = pooled_ci(rr, base, 4500 + len(name))
    dp = (res["paired"]["2025"]["d"] * L.MONTHS["2025"] + res["paired"]["2026"]["d"] * L.MONTHS["2026"]) / 16.0
    naff = res["paired"]["2025"]["aff"] + res["paired"]["2026"]["aff"]
    res["pooled"] = dict(d=dp, lo=plo, hi=phi, aff=naff, aff_rate=naff * 12.0 / MON_RATE["pooled"], p_boot=float((g <= 0).mean()))
    months = {}
    coins = {}
    for k, (mo, sym, per, dv, df) in ps.items():
        m = months.setdefault(mo, [0, 0.0])
        m[0] += int(df)
        m[1] += dv
        coins[sym] = coins.get(sym, 0.0) + dv
    mm = {m: v for m, v in months.items() if v[0] >= 3}
    best_m = max(v[1] for v in months.values()) if months else 0.0
    best_c = max(coins.values()) if coins else 0.0
    tot = sum(v[1] for v in months.values())
    res["extra"] = dict(months_ge3=len(mm), months_ge3_nonneg=sum(1 for v in mm.values() if v[1] >= -1e-12), months_all_nonneg=sum(1 for v in months.values() if v[1] >= -1e-12), n_months=len(months),
                        wo_best_month=(tot - best_m) / 16.0, wo_best_coin=(tot - best_c) / 16.0, rehigh=rehigh_all(rr), mstop_all=max_stops_all(rr), month_delta={m: v[1] for m, v in sorted(months.items())},
                        month_aff={m: v[0] for m, v in sorted(months.items())}, dsr=dsr_info(rr, base))
    res["null"] = {}
    for kind, nd in (nulls or {}).items():
        res["null"][kind] = {per: dict(n=len(nd[per]), p50=float(np.percentile(nd[per], 50)), p95=float(np.percentile(nd[per], 95)), P=float((np.asarray(nd[per]) >= res["paired"][per]["d"] - 1e-12).mean()))
                             for per in L.PER}
    return res


def label(name, r, rb, fam, skip1=False):
    """the PS-1385 ladder, section 11, precedence 1..6; returns (label number, text, why)."""
    P, pl = r["paired"], r["pooled"]
    tw = [rb[t] for t in fam["twin"].get(name, []) if t in rb]
    nl = r["null"]
    why = []
    ra = {p: (r["rule"][p] if "rule" in r else P[p]["aff"]) * 12.0 / MON_RATE[p] for p in L.PER}
    rp = ((r["rule"]["2025"] + r["rule"]["2026"]) if "rule" in r else pl["aff"]) * 12.0 / MON_RATE["pooled"]
    if not skip1 and (rp < 20 or any(ra[p] < 20 for p in L.PER)):
        return 1, "мало сделок", f"{'rule-affected (vs the H0 control)' if 'rule' in r else 'affected'} rate pooled {rp:.1f} · 2025 {ra['2025']:.1f} · 2026 {ra['2026']:.1f} a year (< 20 in at least one)"
    beaten = bool(tw) and all(all(P[p]["d"] > t["paired"][p]["d"] for p in L.PER) for t in tw)
    thr = {}
    for p in L.PER:
        ks = [k for k in ("n2", "n1", "n3t") if k in nl]
        thr[p] = (max(nl[k][p]["p50"] for k in ks), max(nl[k][p]["p95"] for k in ks)) if ks else None
    nulled = all(thr[p] is not None for p in L.PER)
    pos = all(P[p]["d"] > 0 for p in L.PER)
    ex = r["extra"]
    base_rh = rb[BASE]["extra"]["rehigh"] if BASE in rb else None
    ci_one = any(P[p]["lo"] > 0 for p in L.PER)
    frac_ok = ex["months_ge3"] > 0 and ex["months_ge3_nonneg"] / ex["months_ge3"] >= 0.5
    rob = ex["wo_best_month"] > 0 and ex["wo_best_coin"] > 0
    risk = (base_rh is None or ex["rehigh"] <= base_rh * 1.25) and ex["mstop_all"] <= (rb[BASE]["extra"]["mstop_all"] + 1 if BASE in rb else 99)
    if nulled and pos and all(P[p]["d"] > thr[p][1] for p in L.PER) and ci_one and frac_ok and rob and risk and beaten:
        return 2, "works at this definition", "both years > null p95, CI > 0 in one year, months / best month / coin / risk bars hold, twin beaten"
    if pos and tw and not beaten:
        return 3, "not better than an own-price bounce cover" if fam["tx_to"] == "small" else "not better than H0 / H2", "net > 0 in both years and the twin is not beaten"
    if nulled and pos and beaten and ((P["2025"]["d"] > thr["2025"][1] and P["2026"]["d"] > thr["2026"][0]) or (P["2026"]["d"] > thr["2026"][1] and P["2025"]["d"] > thr["2025"][0])):
        return 4, "candidate", "Δ > 0 in both years, > p95 in one and > p50 in the other, twin beaten"
    if all(P[p]["d"] < 0 for p in L.PER) and pl["hi"] < 0:
        return 5, "no money at this definition", "ΔNET < 0 in both years, pooled interval below 0"
    if nulled and all(P[p]["d"] <= thr[p][0] for p in L.PER):
        return 5, "no money at this definition", "ΔNET <= null p50 in both years"
    if pl["lo"] <= 0 <= pl["hi"]:
        return 6, f"unclear (sees >= {(pl['hi'] - pl['lo']) / 2 * 2.8 / 1.645:.2f} pp a month)", "the pooled interval contains 0"
    if (P["2025"]["d"] > 0) != (P["2026"]["d"] > 0):
        return 6, "unclear (year split)", "one year above, one below"
    return 6, "unclear", "everything else" + ("" if nulled else " (no null drawn for this cell: the null clauses of labels 2 and 4 are not evaluated)")


def holm(ps):
    """Holm-adjusted p-values (info) of a list of raw p."""
    idx = sorted(range(len(ps)), key=lambda i: ps[i])
    out = [0.0] * len(ps)
    m = len(ps)
    run = 0.0
    for r, i in enumerate(idx):
        run = max(run, min(1.0, (m - r) * ps[i]))
        out[i] = run
    return out


def main(family, root, out, nulls_json=None):
    fam = FAM[family]
    os.makedirs(out, exist_ok=True)
    base = W.light_rows(root, BASE)
    ok, na, nb = W.check_equal(root, BASE) if os.path.exists(f"{root}/m02/{BASE}/short-orders.csv") else (None, 0, 0)
    nulls = json.load(open(nulls_json)) if nulls_json and os.path.exists(nulls_json) else {}
    rows = {c: W.light_rows(root, c) for c, _ in fam["cells"]}
    rb = {}
    for c, lab in fam["cells"]:
        nl = {k: nulls[k][fam["nullkey"][c]] for k in ("n2", "n1", "n3t") if k in nulls and c in fam["nullkey"] and fam["nullkey"][c] in nulls[k]}
        rb[c] = cell_read(c, rows[c], base, fam["tx_to"], nl, fam["twin"].get(c), rows.get(CTRL.get(c)) if family == "h383" else None)
    rb[BASE] = dict(stats={p: stats(base, p, fam["tx_to"]) for p in L.PER}, extra=dict(rehigh=rehigh_all(base), mstop_all=max_stops_all(base)))
    ps = [rb[c]["pooled"]["p_boot"] for c, _ in fam["cells"]]
    hp = holm(ps)
    for (c, lab), h in zip(fam["cells"], hp):
        rb[c]["holm_p_family"] = h
        n, txt, why = label(c, rb[c], rb, fam)
        rb[c]["label"] = dict(n=n, text=txt + " (seen only)", why=why)
        if family == "h383" and c in ("f1n", "f1kn", "f2n", "f3n"):      # fzf -1 arms: the label of record is on the REGISTERED basis (PS-1385 section 11 label 1 = engine touch count, >= 20 a year at +6R: 93 of 105, G0-d), result critic FIX 1; the rule-affected count (basis chosen after the first table) is an information line only
            rb[c]["label_rule_info"] = dict(n=n, text=txt + " (seen only)", why=why + " [information, basis chosen after the first table, not a label]")
            n2, t2, w2 = label(c, rb[c], rb, fam, skip1=True)
            rb[c]["label"] = dict(n=n2, text=t2 + " (seen only)", why=w2)
    json.dump(dict(family=family, reader_equal=[ok, na, nb], cells=rb), open(f"{out}/read_{family}.json", "w"), indent=1, default=float)
    print(f"reader equality {ok} ({na} / {nb}); base n {len(base)}")
    f = lambda x, w=2: f"{x:+.{w}f}"      # noqa: E731
    print("| cell | label | Δ pp/mo 2025 | 2026 | pooled [90 %] | affected 2025 · 2026 (rate/yr) | null N2 p50 / p95 2025 · 2026 | N1 p95 2025 · 2026 | stops n·pp (Δ) | small minuses n·pp (Δ) | tx n+/n- Σ | перехай (base) | max stops row | Holm p | DSR N51 |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for c, lab in fam["cells"]:
        x = rb[c]
        P, pl = x["paired"], x["pooled"]
        sv = {p: x["stats"][p]["vessel"] for p in L.PER}
        bv = {p: rb[BASE]["stats"][p]["vessel"] for p in L.PER}
        n2 = x["null"].get("n2")
        n1 = x["null"].get("n1")
        sn = (f"{sv['2025']['stops']['n'] + sv['2026']['stops']['n']}·{f(sv['2025']['stops']['pp'] * 5 + sv['2026']['stops']['pp'] * 11, 1).replace('+', '')}")
        print(f"| {c} ({lab}) | {x['label']['text']} | {f(P['2025']['d'])} | {f(P['2026']['d'])} | {f(pl['d'])} [{f(pl['lo'])}; {f(pl['hi'])}] | {P['2025']['aff']} · {P['2026']['aff']} ({pl['aff_rate']:.0f})" + (f" · rule {x['rule']['2025']} · {x['rule']['2026']}" if "rule" in x else "") + " | "
              + (f"{f(n2['2025']['p50'])} / {f(n2['2025']['p95'])} · {f(n2['2026']['p50'])} / {f(n2['2026']['p95'])}" if n2 else "—") + " | "
              + (f"{f(n1['2025']['p95'])} · {f(n1['2026']['p95'])}" if n1 else "—") + f" | {sn} | "
              + f"{sv['2025']['small minuses']['n'] + sv['2026']['small minuses']['n']} | {sv['2025']['tx+']['n'] + sv['2026']['tx+']['n']}/{sv['2025']['tx-']['n'] + sv['2026']['tx-']['n']} | {x['extra']['rehigh']} ({rb[BASE]['extra']['rehigh']}) | {x['extra']['mstop_all']} | {x['holm_p_family']:.2f} | "
              + (f"{x['extra']['dsr']['N51']['dsr']:.2f}" if x["extra"]["dsr"] else "—") + " |")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None)
