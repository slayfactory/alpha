#!/usr/bin/env python3
"""TK-945 (В-263 critic): coin-management rows re-read by the owner's metrics — stops / small losses / wins (n · $), new P&L highs n,
longest days without a new high, dd, Σ $ — per year AND per month, base → variant, on the existing TK-917 trade dumps (no engine run).

  python review.py <rows-2025.csv> <rows-2026.csv> <out.md>

Input = `/data/tk917/out/rows-{2025,2026}.csv` (TK-912 / TK-917 dumper: K0 / K0N / K5N, cell `none`, pnl already in $ at 500 $ margin, lev 5,
flags s1 / rep (R30) / oiup / oidn / p5 from the engine `flag` step). Classes: stop = engine stop exit; small loss = non-stop pnl ≤ 0; win = pnl > 0.
Coin history is a SHADOW history: every base trade of the same base (2025 and 2026 chained) whose exit is before the entry — a bot can paper-track
a skipped signal, so a skip does not blind the rule. Skip = removal from the list (TK-917 method; p = 3 rarely binds). Size = linear rescale.
"""
import csv
import math
import sys
from collections import defaultdict
from datetime import datetime, timezone

DAY = 86400000
H = 3600000
SPAN = {"2025": ("2025-01-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-05")}
BASES = ["K0", "K5N", "K0N"]
VERDICT = ["K0", "K5N"]


def ms(d):
    return int(datetime.fromisoformat(d).replace(tzinfo=timezone.utc).timestamp() * 1000)


def f1(x):
    return f"{x:+.1f}".replace(".", ",").replace("-", "−")


def f0(x):
    return f"{x:.0f}"


def cls(r):
    return "st" if r["kind"] == "stop" else ("sm" if r["pnl"] <= 0 else "w")


def load(paths):
    rows = []
    for p in paths:
        for r in csv.DictReader(open(p, encoding="utf-8")):
            if r["cell"] != "none":
                continue
            rows.append(dict(year=r["year"], base=r["base"], sym=r["sym"], day=r["day"], ent=int(r["ent"]), ext=int(r["ext"]), kind=r["kind"],
                             pnl=float(r["pnl"]), s1=r["s1"] == "1", rep=r["rep"] == "1", oiup=r["oiup"] == "1", oidn=r["oidn"] == "1", p5=float(r["p5"])))
    return rows


def features(rs):
    """causal coin / global state at each entry from the shadow history (exits strictly before the entry)."""
    rs.sort(key=lambda r: r["ent"])
    byc = defaultdict(list)
    for r in rs:
        byc[r["sym"]].append(r)
    stops = sorted(r["ext"] for r in rs if r["kind"] == "stop")
    for r in rs:
        e = r["ent"]
        h = [x for x in byc[r["sym"]] if x["ext"] < e]
        hs = sorted(h, key=lambda x: x["ext"])
        r["f_rl7"] = any((x["kind"] == "stop" or x["pnl"] <= -10) and e - x["ext"] <= 7 * DAY for x in h)
        r["f_rl5_7"] = any((x["kind"] == "stop" or x["pnl"] <= -5) and e - x["ext"] <= 7 * DAY for x in h)
        r["f_st30"] = any(x["kind"] == "stop" and e - x["ext"] <= 30 * DAY for x in h)
        r["f_st90"] = any(x["kind"] == "stop" and e - x["ext"] <= 90 * DAY for x in h)
        r["f_stever"] = any(x["kind"] == "stop" for x in h)
        last2 = hs[-2:]
        r["f_sm2"] = len(last2) == 2 and all(x["kind"] != "stop" and x["pnl"] <= 0 for x in last2) and e - last2[-1]["ext"] <= 7 * DAY
        r["f_lastsm"] = len(hs) >= 1 and hs[-1]["kind"] != "stop" and hs[-1]["pnl"] <= 0 and e - hs[-1]["ext"] <= 7 * DAY
        s30 = sum(x["pnl"] for x in h if e - x["ext"] <= 30 * DAY)
        r["f_usd30_10"] = s30 <= -10
        r["f_usd30_30"] = s30 <= -30
        r["f_usdever_neg"] = len(h) > 0 and sum(x["pnl"] for x in h) < 0
        r["f_noprevwin"] = not any(x["pnl"] > 0 for x in h)
        r["f_ent24"] = any(0 < e - x["ent"] <= DAY for x in byc[r["sym"]] if x is not r and x["ent"] < e)
        r["f_gst6"] = any(0 < e - t <= 6 * H for t in stops)
        r["f_gst24_2"] = sum(1 for t in stops if 0 < e - t <= DAY) >= 2
        r["f_prevstop"] = len(hs) >= 1 and hs[-1]["kind"] == "stop"
        r["f_prevw"] = len(hs) >= 1 and hs[-1]["pnl"] > 0
    return rs


# (key, label, kind, fn) — kind "skip": fn → True = remove; "size": fn → factor
SKIP = [
    ("C1", "RL (stop or ≤ −10 $) on the coin in last 7 d → skip (TK-917 D2, gate)", lambda r: r["f_rl7"]),
    ("C2", "stop on the coin in last 30 d → skip", lambda r: r["f_st30"]),
    ("C3", "stop on the coin in last 90 d → skip", lambda r: r["f_st90"]),
    ("C4", "stop on the coin ever (permanent per-coin stop list) → skip", lambda r: r["f_stever"]),
    ("C5", "RL5 (stop or ≤ −5 $) in last 7 d → skip (X = −5, untested in TK-917)", lambda r: r["f_rl5_7"]),
    ("C6", "last 2 trades on the coin small losses, last ≤ 7 d ago → skip (cosmetic streak)", lambda r: r["f_sm2"]),
    ("C7", "last trade on the coin a small loss ≤ 7 d ago → skip", lambda r: r["f_lastsm"]),
    ("C8", "coin Σ $ last 30 d ≤ −10 → skip (cooldown by $ loss)", lambda r: r["f_usd30_10"]),
    ("C9", "coin Σ $ last 30 d ≤ −30 → skip", lambda r: r["f_usd30_30"]),
    ("C10", "coin Σ $ of all past trades < 0 → skip (walk-forward short list by past results)", lambda r: r["f_usdever_neg"]),
    ("C11", "coin entered in last 24 h → skip (time cooldown)", lambda r: r["f_ent24"]),
    ("C12", "any coin stopped in last 6 h → skip (global pause)", lambda r: r["f_gst6"]),
    ("C13", "≥ 2 stops (any coin) in last 24 h → skip (global pause)", lambda r: r["f_gst24_2"]),
    ("L4", "O3 skip: 24-h OI down and below 7-d mean → skip", lambda r: r["oidn"]),
]
SIZE = [
    ("L1", "R30 repeat coin → ×1,5", lambda r: 1.5 if r["rep"] else 1.0),
    ("L2", "S1 3-day rise → ×1,5", lambda r: 1.5 if r["s1"] else 1.0),
    ("L3", "S1 ∪ R30 → ×1,5", lambda r: 1.5 if (r["s1"] or r["rep"]) else 1.0),
    ("L5", "O3 ×1,5: 24-h OI up → ×1,5", lambda r: 1.5 if r["oiup"] else 1.0),
    ("L6", "O3 both: OI down skip + OI up ×1,5", lambda r: 0.0 if r["oidn"] else (1.5 if r["oiup"] else 1.0)),
    ("L7", "P5 premium: crowded short ×1,5, neutral ×0,5", lambda r: r["p5"]),
    ("L8", "R30 → ×0,5 (the stop-cut side of R30)", lambda r: 0.5 if r["rep"] else 1.0),
    ("L9", "stop on the coin in last 90 d → ×1,5 (inverse stop list, new)", lambda r: 1.5 if r["f_st90"] else 1.0),
    ("L10", "previous trade on the coin a stop → ×1,5 (new)", lambda r: 1.5 if r["f_prevstop"] else 1.0),
]


def curve(rs, fac, y):
    """new highs n, longest days without a new high (to the year end), dd $ on the exit-ordered curve of the year."""
    a, b = (ms(x) for x in SPAN[y])
    cum = peak = dd = 0.0
    last, gap, nh = a, 0, 0
    hi_month = defaultdict(int)
    for r, f in sorted(zip(rs, fac), key=lambda z: z[0]["ext"]):
        if f == 0:
            continue
        cum += r["pnl"] * f
        if cum > peak + 1e-9:
            gap = max(gap, r["ext"] - last)
            peak, last = cum, r["ext"]
            nh += 1
            hi_month[datetime.fromtimestamp(r["ext"] / 1000, timezone.utc).strftime("%m")] += 1
        dd = max(dd, peak - cum)
    gap = max(gap, b - last)
    return nh, gap / DAY, dd, hi_month


def lines(rs, fac):
    o = {"st": [0, 0.0], "sm": [0, 0.0], "w": [0, 0.0]}
    for r, f in zip(rs, fac):
        if f == 0:
            continue
        c = o[cls(r)]
        c[0] += 1
        c[1] += r["pnl"] * f
    return o


def hyper_p(N, K, n, k):
    tot = math.comb(N, n)
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / tot


def stat(rs, fac, y):
    L = lines(rs, fac)
    nh, gap, dd, hm = curve(rs, fac, y)
    return dict(L=L, S=sum(v[1] for v in L.values()), nh=nh, gap=gap, dd=dd, hm=hm, n=sum(1 for f in fac if f != 0))


def months(rs, fac):
    m = defaultdict(lambda: {"st": [0, 0.0], "sm": [0, 0.0], "w": [0, 0.0]})
    for r, f in zip(rs, fac):
        if f == 0:
            continue
        c = m[r["day"][5:7]][cls(r)]
        c[0] += 1
        c[1] += r["pnl"] * f
    return m


def main():
    p25, p26, out = sys.argv[1:4]
    allr = load([p25, p26])
    W = []
    w = W.append
    summ = []
    res = {}
    for b in BASES:
        rs = features([r for r in allr if r["base"] == b])
        for y in ("2025", "2026"):
            ry = [r for r in rs if r["year"] == y]
            base = stat(ry, [1.0] * len(ry), y)
            bm = months(ry, [1.0] * len(ry))
            res[(b, y, "base")] = (base, bm, ry, [1.0] * len(ry))
            for key, lab, fn in SKIP:
                fac = [0.0 if fn(r) else 1.0 for r in ry]
                res[(b, y, key)] = (stat(ry, fac, y), months(ry, fac), ry, fac)
                fh = [0.5 if fn(r) else 1.0 for r in ry]
                res[(b, y, key + "h")] = (stat(ry, fh, y), months(ry, fh), ry, fh)
            for key, lab, fn in SIZE:
                fac = [fn(r) for r in ry]
                res[(b, y, key)] = (stat(ry, fac, y), months(ry, fac), ry, fac)
    # gates
    w("## Gates\n")
    for b, y, k, exp in [("K0", "2025", "base", 539.7), ("K0", "2026", "base", 666.5), ("K5N", "2025", "base", 346.9), ("K5N", "2026", "base", 1014.5),
                         ("K0N", "2025", "base", 744.5), ("K0N", "2026", "base", 724.4)]:
        s = res[(b, y, k)][0]["S"]
        w(f"- {b} {y} base Σ {f1(s)} (TK-904 / TK-903 {f1(exp)}) — {'PASS' if abs(s - exp) < 0.1 else 'FAIL'}")
    for b, y, exp in [("K0", "2025", 44.0), ("K0", "2026", -18.6), ("K5N", "2025", -51.1), ("K5N", "2026", -18.4)]:
        d = res[(b, y, "C1")][0]["S"] - res[(b, y, "base")][0]["S"]
        w(f"- C1 = TK-917 D2 {b} {y} ΔΣ {f1(d)} (TK-917 {f1(exp)}) — {'PASS' if abs(d - exp) < 0.15 else 'FAIL'}")
    for b, y, exp in [("K5N", "2025", 87.3), ("K5N", "2026", 230.3), ("K0N", "2025", 188.1), ("K0N", "2026", 300.8)]:
        d = res[(b, y, "L1")][0]["S"] - res[(b, y, "base")][0]["S"]
        w(f"- L1 = R30 {b} {y} ΔΣ {f1(d)} (TK-922 {f1(exp)}) — {'PASS' if abs(d - exp) < 0.15 else 'FAIL'}")
    w("")
    w("Classes: **st** = stop exit, **sm** = small loss (non-stop, pnl ≤ 0), **w** = win (pnl > 0); n · $. **hi** = new P&L highs n (year curve from 0, by exit); "
      "**gap** = longest days without a new high (incl. to the year end); dd $. Skip = trades removed (shadow history, causal). ×0,5 twin = the same trigger as a half size.")
    labels = {k: l for k, l, _ in SKIP} | {k: l for k, l, _ in SIZE}

    def row(b, y, k):
        s = res[(b, y, k)][0]
        L = s["L"]
        return (f"{s['n']} | {L['st'][0]} · {f1(L['st'][1])} | {L['sm'][0]} · {f1(L['sm'][1])} | {L['w'][0]} · {f1(L['w'][1])} | {f1(s['S'])} | "
                f"{s['nh']} | {s['gap']:.0f} | {s['dd']:.0f}")

    # per-year summary tables
    for b in BASES:
        w(f"\n## {b} — per year, base → variant\n")
        w("| var | year | trades | st n · $ | sm n · $ | w n · $ | Σ $ | hi n | gap d | dd $ | ΔΣ | Δst n | Δsm n | Δw n | stops cut % / trades cut % · P(≥ cut) | ×0,5 twin ΔΣ · dd · hi · gap |")
        w("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for k in ["base"] + [k for k, _, _ in SKIP] + [k for k, _, _ in SIZE]:
            for y in ("2025", "2026"):
                s, bs = res[(b, y, k)][0], res[(b, y, "base")][0]
                d = s["S"] - bs["S"]
                ds = s["L"]["st"][0] - bs["L"]["st"][0]
                dm = s["L"]["sm"][0] - bs["L"]["sm"][0]
                dw = s["L"]["w"][0] - bs["L"]["w"][0]
                enr, tw = "", ""
                if k != "base" and k in {kk for kk, _, _ in SKIP}:
                    N, K = bs["n"], bs["L"]["st"][0]
                    n_cut, k_cut = N - s["n"], -ds
                    P = hyper_p(N, K, n_cut, k_cut) if n_cut else 1.0
                    enr = f"{k_cut / max(K, 1) * 100:.0f} / {n_cut / N * 100:.0f} · {P:.3f}".replace(".", ",")
                    h = res[(b, y, k + "h")][0]
                    tw = f"{f1(h['S'] - bs['S'])} · {h['dd']:.0f} · {h['nh']} · {h['gap']:.0f}"
                w(f"| {k} | {y} | {row(b, y, k)} | {f1(d) if k != 'base' else ''} | {ds:+d} | {dm:+d} | {dw:+d} | {enr} | {tw} |")
    # months, verdict bases
    for b in VERDICT:
        w(f"\n## {b} — by month, base → variant (st / sm / w n, Σ $, hi n)\n")
        for y in ("2025", "2026"):
            bm = res[(b, y, "base")][1]
            bh = res[(b, y, "base")][0]["hm"]
            mm = sorted(bm)
            w(f"\n### {b} {y}\n")
            w("| var | " + " | ".join(mm) + " | months st+sm cut / Δ$ > 0 / Δ$ < 0 |")
            w("|---|" + "---|" * (len(mm) + 1))

            def cell(m, hm, mo):
                c = m.get(mo, {"st": [0, 0.0], "sm": [0, 0.0], "w": [0, 0.0]})
                return f"{c['st'][0]}/{c['sm'][0]}/{c['w'][0]} {f1(sum(v[1] for v in c.values()))} h{hm.get(mo, 0)}"
            w("| base | " + " | ".join(cell(bm, bh, mo) for mo in mm) + " | |")
            for k in [k for k, _, _ in SKIP] + [k for k, _, _ in SIZE]:
                m, hm = res[(b, y, k)][1], res[(b, y, k)][0]["hm"]
                cut = pos = neg = 0
                for mo in mm:
                    c0, c1 = bm[mo], m.get(mo, {"st": [0, 0.0], "sm": [0, 0.0], "w": [0, 0.0]})
                    if c1["st"][0] + c1["sm"][0] < c0["st"][0] + c0["sm"][0]:
                        cut += 1
                    d = sum(v[1] for v in c1.values()) - sum(v[1] for v in c0.values())
                    pos += d > 0.05
                    neg += d < -0.05
                w(f"| {k} | " + " | ".join(cell(m, hm, mo) for mo in mm) + f" | {cut} / {pos} / {neg} |")
    w("\n## Variant labels\n")
    for k, l in labels.items():
        w(f"- **{k}** — {l}")
    # removed-trade lists for skip cells on the verdict bases
    w("\n## Removed trades per skip cell (verdict bases): stops removed (coin date $) and the removed non-stop $\n")
    for b in VERDICT:
        for k, _, fn in SKIP:
            for y in ("2025", "2026"):
                ry = res[(b, y, "base")][2]
                cut = [r for r in ry if fn(r)]
                st = [r for r in cut if r["kind"] == "stop"]
                ns = [r for r in cut if r["kind"] != "stop"]
                top = sorted(ns, key=lambda r: -r["pnl"])[:3]
                w(f"- {b} {k} {y}: cut {len(cut)} — stops {len(st)} · {f1(sum(r['pnl'] for r in st))} ("
                  + ", ".join(f"{r['sym'][:-4]} {r['day'][5:]} {f1(r['pnl'])}" for r in st[:12]) + ("…" if len(st) > 12 else "")
                  + f"); non-stop {len(ns)} · {f1(sum(r['pnl'] for r in ns))} (wins {sum(r['pnl'] > 0 for r in ns)}; top: "
                  + ", ".join(f"{r['sym'][:-4]} {r['day'][5:]} {f1(r['pnl'])}" for r in top) + ")")
    # serial-dependence diagnostics: next trade after stop / small loss / win, and longer windows
    w("\n## Coin state at entry → outcome of the trade (stop rate vs base rate, both years, shadow history)\n")
    w("| base | year | state | n | stops (exp) | sm | w | Σ $ | $/trade vs base $/trade |")
    w("|---|---|---|---|---|---|---|---|---|")
    for b in BASES:
        rs = [r for r in allr if r["base"] == b]
        for y in ("2025", "2026", "both"):
            ry = [r for r in rs if y == "both" or r["year"] == y]
            br = sum(r["kind"] == "stop" for r in ry) / len(ry)
            bpt = sum(r["pnl"] for r in ry) / len(ry)
            for nm, fk in [("prev trade stop", "f_prevstop"), ("prev trade win", "f_prevw"), ("last trade small loss ≤ 7 d", "f_lastsm"),
                           ("stop in last 30 d", "f_st30"), ("stop in last 90 d", "f_st90"), ("stop ever", "f_stever"), ("coin Σ$ 30 d ≤ −10", "f_usd30_10"),
                           ("coin Σ$ ever < 0", "f_usdever_neg"), ("no past win on the coin", "f_noprevwin"), ("entered ≤ 24 h ago", "f_ent24"),
                           ("any stop ≤ 6 h", "f_gst6"), ("≥ 2 stops ≤ 24 h", "f_gst24_2"), ("R30", "rep"), ("S1", "s1"), ("OI up", "oiup"), ("OI down skip", "oidn")]:
                g = [r for r in ry if r[fk]]
                if not g:
                    w(f"| {b} | {y} | {nm} | 0 | | | | | |")
                    continue
                st = sum(r["kind"] == "stop" for r in g)
                sm = sum(r["kind"] != "stop" and r["pnl"] <= 0 for r in g)
                ww = sum(r["pnl"] > 0 for r in g)
                w(f"| {b} | {y} | {nm} | {len(g)} | {st} ({br * len(g):.1f}) | {sm} | {ww} | {f1(sum(r['pnl'] for r in g))} | {sum(r['pnl'] for r in g) / len(g):+.2f} vs {bpt:+.2f} |".replace(".", ","))
    # cross-year coin persistence: coins with a stop in 2025 → their 2026 trades
    w("\n## Cross-year coin persistence (verdict bases): coins by 2025 outcome → their 2026 trades\n")
    w("| base | 2025 group | coins | 2026 trades | st (exp) | sm | w | Σ $ 2026 |")
    w("|---|---|---|---|---|---|---|---|")
    for b in BASES:
        r25 = [r for r in allr if r["base"] == b and r["year"] == "2025"]
        r26 = [r for r in allr if r["base"] == b and r["year"] == "2026"]
        br = sum(r["kind"] == "stop" for r in r26) / len(r26)
        cs = defaultdict(lambda: dict(st=0, s=0.0, n=0))
        for r in r25:
            c = cs[r["sym"]]
            c["n"] += 1
            c["st"] += r["kind"] == "stop"
            c["s"] += r["pnl"]
        groups = [("had a stop in 2025", lambda c: c["st"] >= 1), ("no stop in 2025", lambda c: c["st"] == 0),
                  ("Σ 2025 < 0", lambda c: c["s"] < 0), ("Σ 2025 ≥ 0", lambda c: c["s"] >= 0)]
        for nm, fn in groups:
            coins = {k for k, v in cs.items() if fn(v)}
            g = [r for r in r26 if r["sym"] in coins]
            st = sum(r["kind"] == "stop" for r in g)
            w(f"| {b} | {nm} | {len(coins)} | {len(g)} | {st} ({br * len(g):.1f}) | {sum(r['kind'] != 'stop' and r['pnl'] <= 0 for r in g)} | {sum(r['pnl'] > 0 for r in g)} | {f1(sum(r['pnl'] for r in g))} |".replace(".", ","))
        g = [r for r in r26 if r["sym"] not in cs]
        st = sum(r["kind"] == "stop" for r in g)
        w(f"| {b} | not traded in 2025 | {len({r['sym'] for r in g})} | {len(g)} | {st} ({br * len(g):.1f}) | {sum(r['kind'] != 'stop' and r['pnl'] <= 0 for r in g)} | {sum(r['pnl'] > 0 for r in g)} | {f1(sum(r['pnl'] for r in g))} |".replace(".", ","))
    # two stops on one coin at any distance vs a shuffle of stop labels within year
    import random
    rnd = random.Random(945)
    w("\n## Coins with ≥ 2 stops at any distance vs shuffle of the stop labels within the year (10 000 shuffles)\n")
    w("| base | year | stops | coins with ≥ 2 stops | shuffle mean | P(shuffle ≤ obs) |")
    w("|---|---|---|---|---|---|")
    for b in BASES:
        for y in ("2025", "2026"):
            ry = [r for r in allr if r["base"] == b and r["year"] == y]
            syms = [r["sym"] for r in ry]
            lab = [r["kind"] == "stop" for r in ry]

            def c2(lb):
                cnt = defaultdict(int)
                for s, l in zip(syms, lb):
                    if l:
                        cnt[s] += 1
                return sum(v >= 2 for v in cnt.values())
            obs = c2(lab)
            sims = []
            lb = lab[:]
            for _ in range(10000):
                rnd.shuffle(lb)
                sims.append(c2(lb))
            w(f"| {b} | {y} | {sum(lab)} | {obs} | {sum(sims) / len(sims):.1f} | {sum(s <= obs for s in sims) / len(sims):.3f} |".replace(".", ","))
    # where the R30 stops come from: R30 trades split by the previous trade on the coin
    w("\n## R30 trades split by the previous trade on the same coin (shadow history): n · stops (expected at the base-year rate) · Σ $\n")
    w("| base | year | prev stop | prev small loss | prev win | no prev in the history |")
    w("|---|---|---|---|---|---|")
    for b in BASES:
        rs = features([r for r in allr if r["base"] == b])
        byc = defaultdict(list)
        for r in sorted(rs, key=lambda r: r["ext"]):
            byc[r["sym"]].append(r)
        for y in ("2025", "2026"):
            ry = [r for r in rs if r["year"] == y]
            br = sum(r["kind"] == "stop" for r in ry) / len(ry)
            g = defaultdict(list)
            for r in ry:
                if not r["rep"]:
                    continue
                h = [x for x in byc[r["sym"]] if x["ext"] < r["ent"]]
                k = "none" if not h else ("st" if h[-1]["kind"] == "stop" else ("sm" if h[-1]["pnl"] <= 0 else "w"))
                g[k].append(r)

            def c(z):
                return f"{len(z)} · {sum(r['kind'] == 'stop' for r in z)} ({br * len(z):.1f}) · {f1(sum(r['pnl'] for r in z))}"
            w(f"| {b} | {y} | {c(g['st'])} | {c(g['sm'])} | {c(g['w'])} | {c(g['none'])} |")
    # excess over a random ×1,5 of the same size (within the base-year): pure ×1,5 levers and the inverse stop-list family
    import numpy as np
    rng = np.random.default_rng(945)
    fam = [("L1 R30", lambda r: r["rep"]), ("L2 S1", lambda r: r["s1"]), ("L3 S1 ∪ R30", lambda r: r["s1"] or r["rep"]), ("L5 OI up", lambda r: r["oiup"]),
           ("L9a stop ≤ 30 d", lambda r: r["f_st30"]), ("L9 stop ≤ 90 d", lambda r: r["f_st90"]), ("L9c stop ever", lambda r: r["f_stever"]),
           ("L10 prev trade stop", lambda r: r["f_prevstop"]), ("L11 coin Σ$ 30 d ≤ −10", lambda r: r["f_usd30_10"])]
    w("\n## Size levers ×1,5: excess over a random ×1,5 of the same n (10 000 draws, seed 945; P = share of random Δ ≥ actual); boosted stops n (expected)\n")
    w("| lever | base | year | n | Δ $ | random Δ $ | excess $ | P | boosted st (exp) · $ at ×1 | Δ w/o top 3 boosted |")
    w("|---|---|---|---|---|---|---|---|---|---|")
    feat = {}
    for b in BASES:
        feat[b] = features([r for r in allr if r["base"] == b])
    for nm, fn in fam:
        for b in BASES:
            for y in ("2025", "2026"):
                ry = [r for r in feat[b] if r["year"] == y]
                pn = np.array([r["pnl"] for r in ry])
                bo = np.array([bool(fn(r)) for r in ry])
                k = int(bo.sum())
                d = 0.5 * pn[bo].sum()
                keys = rng.random((10000, len(pn)))
                sel = np.argpartition(keys, k, axis=1)[:, :k]
                pl = 0.5 * pn[sel].sum(axis=1)
                stn = sum(1 for r, x in zip(ry, bo) if x and r["kind"] == "stop")
                br = sum(r["kind"] == "stop" for r in ry) / len(ry)
                sts = sum(r["pnl"] for r, x in zip(ry, bo) if x and r["kind"] == "stop")
                top = sorted(pn[bo], reverse=True)[:3]
                w(f"| {nm} | {b} | {y} | {k} | {f1(d)} | {f1(pl.mean())} | **{f1(d - pl.mean())}** | {(pl >= d).mean():.3f} | {stn} ({br * k:.1f}) · {f1(sts)} | {f1(d - 0.5 * sum(top))} |")
    open(out, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
