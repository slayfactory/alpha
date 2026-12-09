#!/usr/bin/env python3
"""TK-971 (PS-1306 + PS-1308): «stop on the coin in the last W d → size ×1,5 on the next trade on that coin» (L9), read by В-267.

  python l9.py <rows-2025.csv> <rows-2026.csv> <out.md>

Input = TK-917 dumps (`/data/tk917/out/rows-{2025,2026}.csv`, cell `none`, $ = engine net × 5 at 500 $ margin, lev 5, p = 3). Size lever =
post-multiplication (the engine has no size key; fills do not depend on size): flagged trade $ × 1,5. No engine run.
Shared verdict module `tools/p42/affected.py` (imported, not copied; put it next to this file or on PYTHONPATH).
"""
import collections
import csv
import math
import sys

import numpy as np

import affected as A

DAY = A.DAY
BASES = ("K5N", "K0N")
WINS = (30, 90, 180)
MAIN = 90
YEARS = {"2025": ("2025-01-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-05")}
H2 = ("2025-07-01", "2026-01-01")
GATE = {("K5N", "2025"): 346.9, ("K5N", "2026"): 1014.5, ("K0N", "2025"): 744.5, ("K0N", "2026"): 724.4}
COUNTS = {("K5N", "2025"): (23, 38, 45), ("K5N", "2026"): (10, 19, 29), ("K0N", "2025"): (27, 48, 57), ("K0N", "2026"): (14, 28, 41)}
C_UNLEV = 1500.0
RANK = {"работает": 4, "кандидат": 3, "мало сделок": 2, "нулевая неполная": 1, "не работает": 0}
MISMATCH = [0]
REPEAT_LABEL = "= repeat coin (R30-like), not a stop effect"


def f(x, d=1):
    if x is None or (isinstance(x, float) and not math.isfinite(x)):
        return "–"
    return f"{x:+.{d}f}".replace(".", ",").replace("-", "−")


def u(x, d=1):
    return f"{x:.{d}f}".replace(".", ",")


def load(paths):
    """base -> Trades {(sym, sig_abs): row}; raw = Σ $ per year straight from the csv rows."""
    out = {b: A.Trades() for b in BASES}
    for p in paths:
        for r in csv.DictReader(open(p, encoding="utf-8")):
            if r["cell"] != "none" or r["base"] not in BASES:
                continue
            t = out[r["base"]]
            x = A.row(r["sym"], int(r["sig_abs"]), int(r["ent"]), int(r["ext"]), float(r["pnl"]))
            if r["kind"] == "stop":
                x["cl"] = "stop"
            if x["day"] != r["day"]:
                MISMATCH[0] += 1
            x.update(day=r["day"], y=r["day"][:4], mo=r["day"][:7])  # the dump's entry day (TK-945 / Fable placement)
            k = (x["sym"], x["sig"])
            if k in t:
                raise ValueError(f"duplicate setup {k}")
            t[k] = x
            t.raw[x["y"]] = t.raw.get(x["y"], 0.0) + float(r["pnl"])
    return out


def flags(t, W):
    """causal shadow history of the same base: stop flag = an engine stop exit in [ent − W, ent); repeat flag = any exit in [ent − W, ent)."""
    byc = collections.defaultdict(list)
    for k, r in t.items():
        byc[r["sym"]].append(r)
    st, rp = set(), set()
    for k, r in t.items():
        e = r["ent"]
        h = [x for x in byc[r["sym"]] if x is not r and e - W * DAY <= x["ext"] < e]
        if h:
            rp.add(k)
        if any(x["cl"] == "stop" for x in h):
            st.add(k)
    return st, rp


def boosted(t, ks, fac=1.5):
    a = A.Trades({k: dict(v) for k, v in t.items()}, raw=dict(t.raw))
    for k in ks:
        a[k]["pnl"] = t[k]["pnl"] * fac
        a.raw[t[k]["y"]] = a.raw.get(t[k]["y"], 0.0) + t[k]["pnl"] * (fac - 1)
    return a


def sub(t, lo, hi):
    """trades with entry day in [lo, hi) (side line / month)."""
    s = A.Trades({k: v for k, v in t.items() if lo <= v["day"] < hi})
    for v in s.values():
        s.raw[v["y"]] = s.raw.get(v["y"], 0.0) + v["pnl"]
    return s


def null(t, ks, pool_keys, y, seed):
    """same-count month-stratified ×1,5 null: Δ = 0,5 × Σ $ of the drawn trades, 400 draws."""
    rng = np.random.default_rng(seed)
    pool = collections.defaultdict(list)
    for k in pool_keys:
        if t[k]["y"] == y:
            pool[t[k]["mo"]].append(k)
    cnt = collections.Counter(t[k]["mo"] for k in ks if t[k]["y"] == y)
    out, nshort = [], 0
    for _ in range(A.NULL_DRAWS):
        dr, short = A.stratified_draw(rng, pool, cnt)
        nshort += bool(short)
        out.append(0.5 * sum(t[k]["pnl"] for k in dr))
    return np.asarray(out), nshort


def yread(t, ks, rp, y, lo, hi, seed):
    act = boosted(t, ks)
    nd, sh = null(t, ks, list(t), y, seed)
    rn, rsh = null(t, ks, rp, y, seed + 1)
    r = A.year_read(t, act, y, A.ms(lo), A.ms(hi), nd, np.random.default_rng(seed + 2), short=sh)
    aff, raw = A.check_identity(t, act, y)
    r.update(ident=(aff, raw), P=float(np.mean(nd >= r["delta"])), rp50=float(np.percentile(rn, 50)), rp95=float(np.percentile(rn, 95)),
             rP=float(np.mean(rn >= r["delta"])), rshort=rsh, act=act, ks=[k for k in ks if t[k]["y"] == y])
    yk = sorted(r["ks"], key=lambda k: -0.5 * t[k]["pnl"])
    r["drop2t"] = r["delta"] - sum(max(0.0, 0.5 * t[k]["pnl"]) for k in yk[:2])
    coins = collections.defaultdict(float)
    for k in r["ks"]:
        coins[k[0]] += 0.5 * t[k]["pnl"]
    r["drop2c"] = r["delta"] - sum(max(0.0, v) for v in sorted(coins.values(), reverse=True)[:2])
    return r


def base_cell(v, r25, r26):
    """F2: «кандидат» / «работает» need Δ > repeat-null p50 in both years."""
    if v in ("кандидат", "работает") and not (r25["delta"] > r25["rp50"] and r26["delta"] > r26["rp50"]):
        return REPEAT_LABEL
    return v


def rank(v):
    return RANK.get(v, 0)


def small_ok(r25, r26):
    """PS-1306 §4 OR clause for a «мало сделок» base (+ F2)."""
    return all(r["delta"] > 0 and r["delta"] > r["p50"] and r["delta"] > r["rp50"] for r in (r25, r26))


def owner_metrics(t, lo, hi, y):
    tr = [v for v in t.values() if lo <= v["day"] < hi]
    ln = A.line(A.Trades({(v["sym"], v["sig"]): v for v in tr}), y, A.ms(lo), A.ms(hi))
    w = [v["pnl"] for v in tr if v["cl"] == "win"]
    st = [v["pnl"] for v in tr if v["cl"] == "stop"]
    sm = [v["pnl"] for v in tr if v["cl"] == "small"]
    ls = st + sm
    rr = (sum(w) / len(w)) / abs(sum(ls) / len(ls)) if w and ls and sum(ls) else float("nan")
    return dict(n=len(tr), gap=ln["gap"], wr=100 * len(w) / len(tr) if tr else float("nan"), sh=ln["sh"], ss=ln["ss"], mm=ln["mm"],
                nst=len(st), nmin=len(ls), rr=rr, nw=len(w), w=sum(w), st=sum(st), nsm=len(sm), sm=sum(sm), tot=ln["tot"], dd=ln["dd"])


def months_of(lo, hi):
    out, d = [], lo[:7]
    while f"{d}-01" < hi:
        out.append(d)
        y, m = int(d[:4]), int(d[5:])
        d = f"{y + (m == 12)}-{1 if m == 12 else m + 1:02d}"
    return out


def nxt(mo):
    y, m = int(mo[:4]), int(mo[5:])
    return f"{y + (m == 12)}-{1 if m == 12 else m + 1:02d}-01"


def unlev(t, lo, hi):
    """F1: month Σ $ / 5 / 1 500 $ in %; also without the 2 best coins of the line."""
    mo = months_of(lo, hi)
    s = {m: 0.0 for m in mo}
    coin = collections.defaultdict(float)
    per = collections.defaultdict(lambda: collections.defaultdict(float))
    for v in t.values():
        if lo <= v["day"] < hi:
            s[v["mo"]] += v["pnl"]
            coin[v["sym"]] += v["pnl"]
            per[v["sym"]][v["mo"]] += v["pnl"]
    best2 = sorted(coin, key=lambda c: -coin[c])[:2]
    s2 = {m: s[m] - sum(per[c][m] for c in best2) for m in mo}
    pct = {m: 100 * s[m] / 5 / C_UNLEV for m in mo}
    pct2 = {m: 100 * s2[m] / 5 / C_UNLEV for m in mo}
    return pct, pct2, best2


def pct_summary(pct):
    v = list(pct.values())
    comp = 100 * (np.prod([1 + x / 100 for x in v]) - 1)
    wo = sorted(v)[:-1] if len(v) > 1 else v
    return dict(pos=sum(x >= 0 for x in v), n=len(v), worst=min(v), mean=float(np.mean(v)), simple=sum(v), comp=comp,
                gap7=7 - float(np.mean(v)), mean_wo_best=float(np.mean(wo)))


def peak_notional(t, ks):
    ev = []
    for k, v in t.items():
        n = 750.0 if k in ks else 500.0
        ev += [(v["ent"], n), (v["ext"], -n)]
    cur = pk = 0.0
    for _, n in sorted(ev, key=lambda e: (e[0], e[1])):
        cur += n
        pk = max(pk, cur)
    return pk


def main():
    rows = load(sys.argv[1:3])
    W = []
    o = W.append
    o("# TK-971 — L9 «stop on the coin in the last W d → ×1,5» read by В-267 (PS-1306 + amendment PS-1308)\n")
    o("Rows: TK-917 dumps, $ = net × 5 (500 $ margin, lev 5, p = 3). ×1,5 = flagged trade $ × 1,5 (no engine; extra half lot has no depth / slippage — boosted-stop $ optimistic). Nulls: 400 month-stratified draws, seeds 971 (all trades) / 972 (repeat-coin trades).\n")
    o("## Gates\n")
    fl = {}
    gate_ok = True
    for b in BASES:
        t = rows[b]
        for y in YEARS:
            s = t.raw.get(y, 0.0)
            ok = abs(s - GATE[(b, y)]) < 0.06
            gate_ok &= ok
            o(f"- {b} {y} base Σ {f(s)} (TK-903 / TK-904 {f(GATE[(b, y)])}) — {'PASS' if ok else 'FAIL'}")
        for w in WINS:
            fl[(b, w)] = flags(t, w)
        for y in YEARS:
            got = tuple(sum(1 for k in fl[(b, w)][0] if t[k]["y"] == y) for w in WINS)
            ok = got == COUNTS[(b, y)]
            gate_ok &= ok
            o(f"- {b} {y} flagged n W30 / W90 / W180 {got} (PS-1306 §1 {COUNTS[(b, y)]}) — {'PASS' if ok else 'FAIL'}")
    if not gate_ok:
        o("\n**GATE FAIL — nothing read.**")
        open(sys.argv[3], "w", encoding="utf-8").write("\n".join(W) + "\n")
        sys.exit(1)

    R = {}
    for b in BASES:
        t = rows[b]
        for w in WINS:
            st, rp = fl[(b, w)]
            for y, (lo, hi) in YEARS.items():
                R[(b, w, y)] = yread(t, sorted(st), rp, y, lo, hi, 971)
            ts = sub(t, *H2)
            sth = [k for k in st if k in ts]
            R[(b, w, "2025H2")] = yread(ts, sorted(sth), [k for k in rp if k in ts], "2025", H2[0], H2[1], 971)

    for b in BASES:
        for w in WINS:
            for y in YEARS:
                a, raw = R[(b, w, y)]["ident"]
                if abs(a - raw) > 1e-6:
                    raise SystemExit(f"identity FAIL {b} W{w} {y}: {a} vs {raw}")
    o("- check_identity (affected Δ = full-line Δ from the csv) — PASS in 12 of 12 cells\n")

    o("## Main table — affected Δ vs nulls (per base, W, year)\n")
    o("| base | W | year | n | stops in set (exp.) | Δ $ | null p50 / p95 | P | repeat-null p50 / p95 | P rep | CI 95 % | months Δ≥0 / elig. | − best month | − best coin | − 2 best trades | − 2 best coins |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for b in BASES:
        t = rows[b]
        for w in WINS:
            for y in ("2025", "2026", "2025H2"):
                r = R[(b, w, y)]
                yy = "2025" if y == "2025H2" else y
                pool = [v for v in t.values() if v["y"] == yy and (y != "2025H2" or v["day"] >= H2[0])]
                rate = sum(v["cl"] == "stop" for v in pool) / len(pool)
                nst = sum(t[k]["cl"] == "stop" for k in r["ks"])
                el = r["n_months"]
                pos = round(r["month_share"] * el) if el else 0
                o(f"| {b} | {w}{' (main)' if w == MAIN else ''} | {'Jul–Dec 2025 (side)' if y == '2025H2' else y} | {r['n']} | {nst} ({u(rate * r['n'])}) | {f(r['delta'])} | {f(r['p50'], 0)} / {f(r['p95'], 0)} | {u(r['P'], 3)} | {f(r['rp50'], 0)} / {f(r['rp95'], 0)} | {u(r['rP'], 3)} | [{f(r['ci'][0], 0)}; {f(r['ci'][1], 0)}] | {pos} / {el} | {f(r['drop_month'], 0)} | {f(r['drop_coin'], 0)} | {f(r['drop2t'], 0)} | {f(r['drop2c'], 0)} |")
    o("")

    o("## Verdicts (В-267 module + PS-1306 §4 + PS-1308 F2 / F3 / F4)\n")
    bv = {}
    for b in BASES:
        r25, r26 = R[(b, MAIN, "2025")], R[(b, MAIN, "2026")]
        vf_mod = A.verdict(r25, r26)
        vf = base_cell(vf_mod, r25, r26)
        sc = {y: {w: R[(b, w, y)]["delta"] - R[(b, w, y)]["p50"] for w in WINS} for y in YEARS}
        p25 = max(WINS, key=lambda w: sc["2025"][w])
        p26 = max(WINS, key=lambda w: sc["2026"][w])
        c25, c26 = R[(b, p26, "2025")], R[(b, p25, "2026")]
        vc_mod = A.verdict(c25, c26)
        vc = base_cell(vc_mod, c25, c26)
        worst = min((vf, (r25, r26)), (vc, (c25, c26)), key=lambda z: rank(z[0]))
        bv[b] = worst
        s25 = ", ".join("W%d %s" % (w, f(sc["2025"][w], 0)) for w in WINS)
        s26 = ", ".join("W%d %s" % (w, f(sc["2026"][w], 0)) for w in WINS)
        o(f"- **{b}** fixed W90: module «{vf_mod}» → after F2 «{vf}». Cross pick (score Δ − null p50): on 2025 W{p25} ({s25}) → read 2026; on 2026 W{p26} ({s26}) → read 2025; module «{vc_mod}» → after F2 «{vc}». **Base verdict = «{worst[0]}»** (the less favourable).")
    v5, (k25, k26) = bv["K5N"]
    v0, (n25, n26) = bv["K0N"]
    if v5 == "работает" and v0 == "работает":
        lv = "работает"
    elif rank(v5) >= 3 and rank(v0) >= 3:
        lv = "кандидат"
    elif (rank(v5) >= 3 and v0 == "мало сделок" and small_ok(n25, n26)) or (rank(v0) >= 3 and v5 == "мало сделок" and small_ok(k25, k26)):
        lv = "кандидат"
    else:
        lv = "не работает"
    if lv == "работает" and "мало сделок" in (v5, v0):
        lv = "кандидат"
    o(f"- K5N «мало сделок» OR clause (Δ > 0, > null p50, > repeat-null p50 both years): {small_ok(k25, k26) if v5 == 'мало сделок' else 'n/a'}; K0N: {small_ok(n25, n26) if v0 == 'мало сделок' else 'n/a'}.")
    pm = R[("K5N", MAIN, "2025")]["P"], R[("K5N", MAIN, "2026")]["P"], R[("K0N", MAIN, "2025")]["P"], R[("K0N", MAIN, "2026")]["P"]
    o(f"- Sidak over the 3 windows on the W90 P (K5N 2025 / 2026, K0N 2025 / 2026): {' / '.join(u(1 - (1 - p) ** 3, 3) for p in pm)}.")
    o(f"\n**Lever verdict: «{lv}»** — 4-cell cap (F7): «кандидат in-sample, false+ not excluded»; the lever and W were found on these rows, no result here is a true positive.\n")

    o("## F5 — few coins / few trades (W90)\n")
    o("| base | year | Δ | − 2 best trades | − 2 best coins | null p50 | repeat-null p50 | label |")
    o("|---|---|---|---|---|---|---|---|")
    for b in BASES:
        for y in YEARS:
            r = R[(b, MAIN, y)]
            bad = min(r["drop2t"], r["drop2c"]) <= max(r["p50"], r["rp50"])
            o(f"| {b} | {y} | {f(r['delta'])} | {f(r['drop2t'])} | {f(r['drop2c'])} | {f(r['p50'])} | {f(r['rp50'])} | {'держится на 2 монетах / 2 сделках' if bad else 'holds'} |")
    o("")

    o("## F4 — overlap K5N ∩ K0N (W90) and forward months\n")
    for y in YEARS:
        s5 = {k for k in fl[("K5N", MAIN)][0] if rows["K5N"][k]["y"] == y}
        s0 = {k for k in fl[("K0N", MAIN)][0] if rows["K0N"][k]["y"] == y}
        ov = s5 & s0
        d_ov = 0.5 * sum(rows["K0N"][k]["pnl"] for k in ov)
        d_only = 0.5 * sum(rows["K0N"][k]["pnl"] for k in s0 - s5)
        o(f"- {y}: K5N {len(s5)}, K0N {len(s0)}, overlap {len(ov)}; K0N Δ on the overlap {f(d_ov)} $, K0N-only ({len(s0 - s5)}) {f(d_only)} $; K5N-only {len(s5 - s0)}.")
    n26 = R[("K5N", MAIN, "2026")]["n"]
    mo26 = (A.ms("2026-12-05") - A.ms("2026-01-01")) / DAY / 30.44
    rate = n26 / mo26
    o(f"- K5N 2026 rate {u(rate, 2)} affected / month → {u(12 * rate)} per 12 months; 20 affected need {u(20 / rate)} months of forward trading.\n")

    for b in BASES:
        t = rows[b]
        st = set(fl[(b, MAIN)][0])
        act = R[(b, MAIN, "2025")]["act"]
        o(f"## {b} — owner key metrics, base → base + L9 (W90)\n")
        o("| period | n | перехай d | win rate % | Sharpe | max stops in a row | max minuses in a row | stops n · $ | small losses n · $ | wins n · $ | R:R | Σ $ |")
        o("|---|---|---|---|---|---|---|---|---|---|---|---|")
        for y, (lo, hi) in YEARS.items():
            for lab, a, bb in [(y, lo, hi)] + [(m, f"{m}-01", nxt(m)) for m in months_of(lo, hi)]:
                mb, ma = owner_metrics(t, a, bb, y), owner_metrics(act, a, bb, y)
                if mb["n"] == 0:
                    continue
                bold = "**" if lab == y else ""
                o(f"| {bold}{lab}{bold} | {mb['n']} | {u(mb['gap'], 0)} → {u(ma['gap'], 0)} | {u(mb['wr'])} | {u(mb['sh'], 2)} → {u(ma['sh'], 2)} | {mb['ss']} | {mb['mm']} | {mb['nst']} · {f(mb['st'], 0)} → {f(ma['st'], 0)} | {mb['nsm']} · {f(mb['sm'], 0)} → {f(ma['sm'], 0)} | {mb['nw']} · {f(mb['w'], 0)} → {f(ma['w'], 0)} | {u(mb['rr'], 2)} → {u(ma['rr'], 2)} | {f(mb['tot'], 0)} → {f(ma['tot'], 0)} |")
        o("")
        o(f"### {b} — F1 unleveraged % per month (Σ $ / 5 / 1 500 $), base → base + L9\n")
        o("| month | base % | + L9 % | Δ pp | base % w/o 2 best coins | + L9 % w/o 2 best coins |")
        o("|---|---|---|---|---|---|")
        for y, (lo, hi) in YEARS.items():
            pb, pb2, cb = unlev(t, lo, hi)
            pa, pa2, ca = unlev(act, lo, hi)
            for m in pb:
                o(f"| {m} | {f(pb[m], 2)} | {f(pa[m], 2)} | {f(pa[m] - pb[m], 2)} | {f(pb2[m], 2)} | {f(pa2[m], 2)} |")
            sb, sa, sb2, sa2 = pct_summary(pb), pct_summary(pa), pct_summary(pb2), pct_summary(pa2)
            o(f"| **{y}** months ≥ 0 | {sb['pos']} / {sb['n']} | {sa['pos']} / {sa['n']} | | {sb2['pos']} / {sb2['n']} | {sa2['pos']} / {sa2['n']} |")
            o(f"| **{y}** worst month % | {f(sb['worst'], 2)} | {f(sa['worst'], 2)} | | {f(sb2['worst'], 2)} | {f(sa2['worst'], 2)} |")
            o(f"| **{y}** mean month % | {f(sb['mean'], 2)} | {f(sa['mean'], 2)} | {f(sa['mean'] - sb['mean'], 2)} | {f(sb2['mean'], 2)} | {f(sa2['mean'], 2)} |")
            o(f"| **{y}** mean w/o best month % | {f(sb['mean_wo_best'], 2)} | {f(sa['mean_wo_best'], 2)} | | | |")
            o(f"| **{y}** gap to 7 % / month, pp | {u(sb['gap7'], 2)} | {u(sa['gap7'], 2)} | | | |")
            o(f"| **{y}** year simple / compounded % | {f(sb['simple'], 1)} / {f(sb['comp'], 1)} | {f(sa['simple'], 1)} / {f(sa['comp'], 1)} | | | |")
            o(f"| {y} best 2 coins (base · + L9) | {', '.join(cb)} | {', '.join(ca)} | | | |")
        o(f"\nPer 500 $ position the % is × 3 of the table. Peak concurrent notional: base {u(peak_notional(t, set()), 0)} $, + L9 {u(peak_notional(t, st), 0)} $ (×1,5 lot = 750 $).\n")
        o(f"### {b} — F6 affected set per month (W90): extra $ of the ×1,5 (= 0,5 × trade $)\n")
        o("| month | n | boosted stops n · $ (optimistic) | boosted small losses n · $ | boosted wins n · $ | expected stops |")
        o("|---|---|---|---|---|---|")
        for y in YEARS:
            pool = [v for v in t.values() if v["y"] == y]
            rate = sum(v["cl"] == "stop" for v in pool) / len(pool)
            ks = R[(b, MAIN, y)]["ks"]
            g = collections.defaultdict(lambda: {c: [0, 0.0] for c in A.CLS})
            for k in ks:
                g[t[k]["mo"]][t[k]["cl"]][0] += 1
                g[t[k]["mo"]][t[k]["cl"]][1] += 0.5 * t[k]["pnl"]
            tot = {c: [0, 0.0] for c in A.CLS}
            for m in sorted(g):
                x = g[m]
                n = sum(x[c][0] for c in A.CLS)
                for c in A.CLS:
                    tot[c][0] += x[c][0]
                    tot[c][1] += x[c][1]
                o(f"| {m} | {n} | {x['stop'][0]} · {f(x['stop'][1])} | {x['small'][0]} · {f(x['small'][1])} | {x['win'][0]} · {f(x['win'][1])} | {u(rate * n, 2)} |")
            o(f"| **{y}** | {len(ks)} | {tot['stop'][0]} · {f(tot['stop'][1])} | {tot['small'][0]} · {f(tot['small'][1])} | {tot['win'][0]} · {f(tot['win'][1])} | {u(rate * len(ks), 2)} |")
        o("")
        o(f"### {b} — side line: money at equal risk (W90, 100 % reinvest on 500 $)\n")
        for y in YEARS:
            e = R[(b, MAIN, y)]["eqr"]
            o(f"- {y}: base {f(e['base_pct'], 1)} %; L9 scaled to base dd ×{u(e['dd']['f'], 3)} → {f(e['dd']['usd'], 0)} $ / {f(e['dd']['pct'], 1)} %; to base daily SD ×{u(e['sd']['f'], 3)} → {f(e['sd']['usd'], 0)} $ / {f(e['sd']['pct'], 1)} %; dd {u(R[(b, MAIN, y)]['base_line']['dd'], 1)} → {u(R[(b, MAIN, y)]['act_line']['dd'], 1)} $.")
        o("")
        o(f"### {b} — trade list of the affected trades (W90)\n")
        o("| entry day | coin | class | $ base → ×1,5 | days since the coin's stop |")
        o("|---|---|---|---|---|")
        for y in YEARS:
            for k in sorted(R[(b, MAIN, y)]["ks"], key=lambda k: t[k]["ent"]):
                v = t[k]
                last = max(x["ext"] for x in t.values() if x["sym"] == v["sym"] and x["cl"] == "stop" and x["ext"] < v["ent"])
                o(f"| {v['day']} | {v['sym']} | {v['cl']} | {f(v['pnl'])} → {f(1.5 * v['pnl'])} | {u((v['ent'] - last) / DAY)} |")
        o("")

    o("## F7 — limits\n")
    o("- Rows predate the TK-947 universe fix: 2026 Jan–Jun missed 53 later-delisted coins (+5 / +4 trades, 0 stops on K0 / K5N); gate stays TK-903 / TK-904.")
    for b in BASES:
        t = rows[b]
        o(f"- {b} truncated history (entry within W d of 01.01.2025): " + ", ".join(
            f"W{w} {sum(1 for v in t.values() if v['y'] == '2025' and v['ent'] < A.ms('2025-01-01') + w * DAY)} trades of which flagged {sum(1 for k in fl[(b, w)][0] if t[k]['y'] == '2025' and t[k]['ent'] < A.ms('2025-01-01') + w * DAY)}" for w in WINS))
    o("- Booking: ×1,5 = net × 1,5; no depth / queue / slippage for the extra half lot (boosted-stop $ optimistic).")
    o("- 4-cell cap: «кандидат in-sample, false+ not excluded».")
    open(sys.argv[3], "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
