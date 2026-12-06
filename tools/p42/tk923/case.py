#!/usr/bin/env python3
"""TK-923: the case for / against switching the paper-bot base K5N -> K0N (overheated-coin skip off). No engine run.

  python tools/p42/tk923/case.py <tk906 trades.csv> <out.md>

Input = /data/tk906/trades.csv (TK-906 join; pnl already in $ at 500 $ margin, lev 5, p = 3, simple P&L).
K0N = cell cn, K5N = cell c5n; K5N = K0N minus the h3 rows (0 trades added through slots, TK-906 / TK-921).
Months by entry day (UTC) as TK-903 / TK-904 / TK-921; dd, gap, streak by the close curve (exit day / exit time).
Big stops = kind stop; small minuses = non-stop with pnl <= 0; wins = pnl > 0.
"""
import collections
import csv
import datetime as dt
import math
import sys

YR = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}
M = 500.0


def days(a, b):
    d0, d1 = dt.date.fromisoformat(a), dt.date.fromisoformat(b)
    return [(d0 + dt.timedelta(days=i)).isoformat() for i in range((d1 - d0).days + 1)]


DAYS = {y: days(*YR[y]) for y in YR}


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return float("nan")


def utc_day(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def load(path):
    out = collections.defaultdict(list)
    for r in csv.DictReader(open(path, encoding="utf-8")):
        if r["cell"] not in ("cn", "c5n"):
            continue
        x = dict(sym=r["sym"].replace("USDT", ""), sig=int(r["sig_abs"]), ext=int(r["ext"]), day=r["day"], xday=utc_day(int(r["ext"])), kind=r["kind"],
                 pnl=float(r["pnl"]), heat=num(r["l685_n"]), bh=num(r["btc_hot"]), btc24=num(r["btc24"]), m3=num(r["m3"]), h3=r["h3"], year=r["year"])
        out[(r["year"], r["cell"])].append(x)
    return out


def f1(v):
    return f"{v:+,.1f}".replace(",", " ").replace(".", ",")


def u1(v):
    return f"{v:,.1f}".replace(",", " ").replace(".", ",")


def lines(xs):
    st = [x for x in xs if x["kind"] == "stop"]
    sm = [x for x in xs if x["kind"] != "stop" and x["pnl"] <= 0]
    wn = [x for x in xs if x["kind"] != "stop" and x["pnl"] > 0]
    return st, sm, wn


def S(xs):
    return sum(x["pnl"] for x in xs)


def nd(xs):
    return f"{len(xs)} · {f1(S(xs))}"


def daily(xs, dlist, field="day"):
    c = collections.Counter()
    for x in xs:
        c[x[field]] += x["pnl"]
    return [c.get(d, 0.0) for d in dlist]


def sharpe(v):
    n = len(v)
    if n < 2:
        return 0.0
    mu = sum(v) / n
    sd = math.sqrt(sum((a - mu) ** 2 for a in v) / (n - 1))
    return mu / sd * math.sqrt(365) if sd > 0 else 0.0


def dd_gap(v, dlist):
    """max drawdown $ and longest stretch between new highs (days, incl. the open stretch at the end) on a daily curve."""
    eq, hi, dd, hi_i, gap, gap_span = 0.0, 0.0, 0.0, -1, 0, ("", "")
    for i, a in enumerate(v):
        eq += a
        if eq > hi + 1e-9:
            hi, hi_i = eq, i
        dd = max(dd, hi - eq)
        if i - hi_i > gap:
            gap, gap_span = i - hi_i, (dlist[hi_i] if hi_i >= 0 else "start", dlist[i])
    return dd, gap, gap_span


def compound(v):
    a = 1.0
    for d in v:
        a *= 1 + d / M
    return (a - 1) * 100


def hyper_ge(N, K, n, k):
    tot = math.comb(N, n)
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / tot


def streak(xs):
    """longest run of consecutive losing trades (pnl <= 0) by exit time; its n, $, span; and the deepest $ run."""
    best, cur, best_span, cs = [], [], None, None
    for x in sorted(xs, key=lambda x: x["ext"]):
        if x["pnl"] <= 0:
            cur.append(x)
            if len(cur) > len(best):
                best = list(cur)
        else:
            cur = []
    return len(best), S(best), (best[0]["xday"], best[-1]["xday"]) if best else ("", "")


def month_rows(o, y, K0, K5):
    ms = sorted({d[:7] for d in DAYS[y]})
    o.append(f"\n### {y}\n")
    o.append("| month | K0N n | K5N n | K0N winrate | K5N winrate | K0N Σ $ | K5N Σ $ | Δ K0N − K5N $ | K0N % | K5N % | K0N Sharpe | K5N Sharpe | K0N dd $ | K5N dd $ | K0N equity compounding % | K5N equity compounding % |")
    o.append("|---|" + "---|" * 15)
    acc = {"K0N": 1.0, "K5N": 1.0}
    for m in ms + ["year"]:
        dl = [d for d in DAYS[y] if m == "year" or d.startswith(m)]
        row = [m[5:] + "." + m[2:4] if m != "year" else f"**{y}**"]
        cells = {}
        for nm, tr in (("K0N", K0), ("K5N", K5)):
            xs = [x for x in tr if m == "year" or x["day"].startswith(m)]
            v = daily(xs, dl)
            if m != "year":
                for a in v:
                    acc[nm] *= 1 + a / M
            dd, _, _ = dd_gap(v, dl)
            cells[nm] = dict(n=len(xs), wr=100 * sum(1 for x in xs if x["pnl"] > 0) / len(xs) if xs else 0.0, s=S(xs), sh=sharpe(v), dd=dd,
                             eq=(acc[nm] - 1) * 100 if m != "year" else compound(v))
        a, b = cells["K0N"], cells["K5N"]
        row += [str(a["n"]), str(b["n"]), f"{a['wr']:.0f} %", f"{b['wr']:.0f} %", f1(a["s"]), f1(b["s"]), f1(a["s"] - b["s"]),
                f1(a["s"] / 5) + " %", f1(b["s"] / 5) + " %", f"{a['sh']:.2f}".replace(".", ","), f"{b['sh']:.2f}".replace(".", ","),
                u1(a["dd"]), u1(b["dd"]), f1(a["eq"]) + " %", f1(b["eq"]) + " %"]
        o.append("| " + " | ".join(row) + " |")


def three_lines(o, title, base, rem):
    o.append(f"\n**{title}**\n")
    o.append("| year | base n | removed n (share) | big stops n · $ (expected n · $) | P(stops ≥ obs) | small minuses n · $ (expected) | wins n · $ (expected) | removed Σ $ | expected Σ $ |")
    o.append("|---|---|---|---|---|---|---|---|---|")
    for y in ("2025", "2026", "pooled"):
        B = base[y] if y != "pooled" else base["2025"] + base["2026"]
        R = rem[y] if y != "pooled" else rem["2025"] + rem["2026"]
        if not B or not R:
            o.append(f"| {y} | {len(B)} | 0 | – | – | – | – | – | – |")
            continue
        f = len(R) / len(B)
        bl, rl = lines(B), lines(R)
        e = [f"({f * len(b):.1f}".replace(".", ",") + f" · {f1(f * S(b))})" for b in bl]
        p = hyper_ge(len(B), len(bl[0]), len(R), len(rl[0]))
        o.append(f"| {y} | {len(B)} | {len(R)} ({100 * f:.1f} %) | ".replace(".", ",") + f"{nd(rl[0])} {e[0]} | " + f"{p:.3f}".replace(".", ",") + f" | {nd(rl[1])} {e[1]} | {nd(rl[2])} {e[2]} | {f1(S(R))} | {f1(f * S(B))} |")


def group_table(o, title, base, rem, keyf, order=None):
    o.append(f"\n**{title}** — removed trades by group; base stop rate = K0N stops / K0N trades in the same group\n")
    o.append("| year | group | base n | base stops (rate) | removed n | removed big stops n · $ | removed small minuses n · $ | removed wins n · $ | removed Σ $ | removed stop rate |")
    o.append("|---|---|---|---|---|---|---|---|---|---|")
    for y in ("2025", "2026"):
        gb, gr = collections.defaultdict(list), collections.defaultdict(list)
        for x in base[y]:
            gb[keyf(x)].append(x)
        for x in rem[y]:
            gr[keyf(x)].append(x)
        for g in (order or sorted(gb)):
            B, R = gb.get(g, []), gr.get(g, [])
            bs = lines(B)[0]
            rl = lines(R)
            rr = f"{100 * len(rl[0]) / len(R):.1f} %".replace(".", ",") if R else "–"
            br = f"{100 * len(bs) / len(B):.1f} %".replace(".", ",") if B else "–"
            o.append(f"| {y} | {g} | {len(B)} | {len(bs)} ({br}) | {len(R)} | {nd(rl[0])} | {nd(rl[1])} | {nd(rl[2])} | {f1(S(R))} | {rr} |")


def main(src, out):
    d = load(src)
    K0 = {y: d[(y, "cn")] for y in YR}
    K5 = {y: d[(y, "c5n")] for y in YR}
    key = lambda x: (x["sym"], x["sig"])  # noqa: E731
    k5 = {y: {key(x) for x in K5[y]} for y in YR}
    k0 = {y: {key(x) for x in K0[y]} for y in YR}
    rem = {y: [x for x in K0[y] if key(x) not in k5[y]] for y in YR}
    add = {y: [x for x in K5[y] if key(x) not in k0[y]] for y in YR}
    o = ["# TK-923 tables (generated by tools/p42/tk923/case.py from /data/tk906/trades.csv)\n",
         "Check: " + "; ".join(f"{nm} {y} {len(t[y])} tr {f1(S(t[y]))}" for nm, t in (("K0N", K0), ("K5N", K5)) for y in YR)
         + "; K5N trades not in K0N: " + ", ".join(f"{y} {len(add[y])}" for y in YR)
         + "; removed h3 ≠ 1: " + str(sum(1 for y in YR for x in rem[y] if x["h3"] not in ("1", "1.0")))]

    o.append("\n## 1. Months, K0N vs K5N (entry month; Sharpe by calendar day ×√365; dd in-month from the daily curve; compounding = cumulative from 01.01 of the year, account × (1 + day $ / 500))")
    for y in YR:
        month_rows(o, y, K0[y], K5[y])

    o.append("\n## 2. The trades the skip removes (K0N − K5N)\n")
    three_lines(o, "Three lines vs random removal of the same count", K0, rem)
    for y in YR:
        R = sorted(rem[y], key=lambda x: (x["day"], x["sig"]))
        o.append(f"\n### Removed {y} — {len(R)} trades, full list (heat = coin prints 60 min / (nc24 / 24); btc_hot = BTC $ turnover 60 min / 24 h hourly mean; btc24 = BTC 24 h %)\n")
        o.append("| # | entry day | coin | exit | $ | line | heat | btc_hot | btc24 % |")
        o.append("|---|---|---|---|---|---|---|---|---|")
        for i, x in enumerate(R, 1):
            ln = "big stop" if x["kind"] == "stop" else ("small minus" if x["pnl"] <= 0 else "win")
            o.append(f"| {i} | {x['day']} | {x['sym']} | {x['kind']} | {f1(x['pnl'])} | {ln} | {x['heat']:.2f} | {x['bh']:.2f} | {x['btc24']:+.1f} |".replace(".", ",").replace(f"| {x['day'].replace('.', ',')}", f"| {x['day']}"))

    o.append("\n## 3. What the removed trades are, 2025 vs 2026 (counts)\n")
    group_table(o, "By market regime: BTC own last hour hot (btc_hot ≥ 1,25) vs calm", K0, rem,
                lambda x: "BTC hot ≥ 1,25" if x["bh"] >= 1.25 else ("BTC calm < 1,25" if x["bh"] == x["bh"] else "undefined"), ["BTC calm < 1,25", "BTC hot ≥ 1,25", "undefined"])
    group_table(o, "By BTC 24 h move", K0, rem,
                lambda x: "BTC 24 h ≤ −2 %" if x["btc24"] <= -2 else ("BTC 24 h −2…+2 %" if x["btc24"] < 2 else "BTC 24 h ≥ +2 %"), ["BTC 24 h ≤ −2 %", "BTC 24 h −2…+2 %", "BTC 24 h ≥ +2 %"])
    group_table(o, "By coin heat (the skip fires at heat ≥ 1,25)", K0, rem,
                lambda x: "heat < 1,25" if x["heat"] < 1.25 else ("heat 1,25–2" if x["heat"] < 2 else ("heat 2–4" if x["heat"] < 4 else "heat ≥ 4")), ["heat < 1,25", "heat 1,25–2", "heat 2–4", "heat ≥ 4"])
    group_table(o, "By month", K0, rem, lambda x: x["day"][:7])
    for y in YR:
        c = collections.defaultdict(list)
        for x in rem[y]:
            c[x["sym"]].append(x)
        top = sorted(c.items(), key=lambda kv: -abs(S(kv[1])))
        o.append(f"\n**Removed {y} by coin** — {len(c)} coins for {len(rem[y])} trades; coins with ≥ 2 removed: {sum(1 for v in c.values() if len(v) >= 2)}; top 10 by |$|: "
                 + "; ".join(f"{s} {len(v)} tr {f1(S(v))} (stops {len(lines(v)[0])})" for s, v in top[:10]))
        dd_ = collections.defaultdict(list)
        for x in rem[y]:
            dd_[x["day"]].append(x)
        topd = sorted(dd_.items(), key=lambda kv: -abs(S(kv[1])))
        o.append(f"\n**Removed {y} by day** — {len(dd_)} days; top 8 by |$|: " + "; ".join(f"{k} {len(v)} tr {f1(S(v))}" for k, v in topd[:8]))

    o.append("\n## 4. Risk of switching\n")
    o.append("| base | year | n | Σ $ | % of 500 $ | compounding % | Sharpe | dd $ (close curve) | dd % of 500 $ | longest gap d (span) | longest losing streak n · $ (span) | worst month $ | worst day $ | worst trade $ | months + |")
    o.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for nm, tr in (("K0N", K0), ("K5N", K5)):
        for y in YR:
            xs = tr[y]
            v_e = daily(xs, DAYS[y])
            v_x = daily(xs, DAYS[y] + ["2027-01-01"], field="xday")[: len(DAYS[y])] if y == "2026" else daily(xs, DAYS[y], field="xday")
            dd, gap, span = dd_gap(v_x, DAYS[y])
            sn, ss, sspan = streak(xs)
            mm = collections.Counter()
            for x in xs:
                mm[x["day"][:7]] += x["pnl"]
            wm = min(mm.items(), key=lambda kv: kv[1])
            wd = min(zip(DAYS[y], v_x), key=lambda kv: kv[1])
            wt = min(xs, key=lambda x: x["pnl"])
            mpos = sum(1 for m in sorted({d[:7] for d in DAYS[y]}) if mm.get(m, 0) > 0)
            o.append(f"| {nm} | {y} | {len(xs)} | {f1(S(xs))} | {f1(S(xs) / 5)} % | {f1(compound(v_e))} % | {sharpe(v_e):.2f} | {u1(dd)} | {u1(dd / 5)} % | {gap} ({span[0]} → {span[1]}) | {sn} · {f1(ss)} ({sspan[0]} → {sspan[1]}) | {wm[0]} {f1(wm[1])} | {wd[0]} {f1(wd[1])} | {wt['sym']} {wt['day']} {f1(wt['pnl'])} | {mpos} of {len(mm) if len(mm) > 11 else 12} |".replace(f"{sharpe(v_e):.2f}", f"{sharpe(v_e):.2f}".replace(".", ",")))
    o.append("\n**What the removed money rests on** (removed Σ = what K0N gains over K5N; k = how many of the best removed trades, dropped, take that gain to ≤ 0)\n")
    o.append("| year | removed Σ $ | removed wins n · $ | top 3 wins $ (share of removed wins $) | top 10 wins $ (share) | k = trades carrying the removed Σ (best if Σ > 0, worst if < 0) | removed Σ without 3 such trades | removed Σ without 3 such days |")
    o.append("|---|---|---|---|---|---|---|---|")
    for y in YR:
        R = rem[y]
        s = S(R)
        sg = 1 if s > 0 else -1
        w = sorted((x["pnl"] for x in R if x["pnl"] > 0), reverse=True)
        tr_sorted = sorted((x["pnl"] for x in R), key=lambda p: -sg * p)
        k, acc = 0, s
        for p in tr_sorted:
            if sg * acc <= 0:
                break
            acc -= p
            k += 1
        byd = collections.Counter()
        for x in R:
            byd[x["day"]] += x["pnl"]
        top3d = sum(sorted(byd.values(), key=lambda p: -sg * p)[:3])
        o.append(f"| {y} | {f1(s)} | {len(w)} · {f1(sum(w))} | {f1(sum(w[:3]))} ({100 * sum(w[:3]) / sum(w):.0f} %) | {f1(sum(w[:10]))} ({100 * sum(w[:10]) / sum(w):.0f} %) | {k} {'best' if sg > 0 else 'worst'} | {f1(s - sum(tr_sorted[:3]))} ({'best' if sg > 0 else 'worst'} 3 out) | {f1(s - top3d)} |")
    o.append("\n**Both years chained** (daily series 2025 then 2026; compounding = 2025 × 2026; dd and gap on the close curve)\n")
    o.append("| base | Σ $ | compounding % | Sharpe | dd $ | longest gap d (span) |")
    o.append("|---|---|---|---|---|---|")
    for nm, tr in (("K0N", K0), ("K5N", K5)):
        dl = DAYS["2025"] + DAYS["2026"]
        ve = daily(tr["2025"] + tr["2026"], dl)
        vx = daily(tr["2025"] + tr["2026"], dl, field="xday")
        dd, gap, span = dd_gap(vx, dl)
        o.append(f"| {nm} | {f1(sum(ve))} | {f1(compound(ve))} % | " + f"{sharpe(ve):.2f}".replace(".", ",") + f" | {u1(dd)} | {gap} ({span[0]} → {span[1]}) |")
    open(out, "w", encoding="utf-8").write("\n".join(o) + "\n")
    print("\n".join(o))


if __name__ == "__main__":
    main(*sys.argv[1:3])
