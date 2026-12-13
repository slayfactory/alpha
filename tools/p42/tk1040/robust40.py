#!/usr/bin/env python3
"""TK-1040 / owner decision В-299: the monthly table and the robustness block for ANY list of trade rows (module form of tools/p42/tk1036/robust36.py, same definitions).
Rows = dicts with sym, level, sig, w, mo (entry month), ext (exit ms), kind, pnl (engine net x 5 x size s, money = pnl / 25 % of the deposit, position = deposit, no leverage).
Conventions as robust36: P&L, n, WR, stops, small minuses, delta per ENTRY month (a setup in one list only counts 0 in the other); max DD inside the month on that month's trades ordered by exit time (peak from 0);
equity / перехай / max DD / recovery on the daily series by EXIT day 2025-08-01 .. 2026-11-13; перехай = max days without a new equity high; pp a month = % of the deposit over M = 16 months.
"""
import datetime as dt

import numpy as np

M = 16.0
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 11, 13)
NDAY = (D1 - D0).days + 1
QUARTERS = [("Q3-25 (Aug-Sep)", "2025-08", "2025-09"), ("Q4-25", "2025-10", "2025-12"), ("Q1-26", "2026-01", "2026-03"), ("Q2-26", "2026-04", "2026-06"), ("Q3-26", "2026-07", "2026-09"),
            ("Q4-26 (Oct-Nov 13)", "2026-10", "2026-11")]


def skey(r):
    return (r["w"], r["sym"], r["level"], r["sig"])


def day_idx(ms):
    return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date() - D0).days


def daily(rr):
    a = np.zeros(NDAY)
    for r in rr:
        i = day_idx(r["ext"])
        if 0 <= i < NDAY:
            a[i] += r["pnl"] / 25.0
    return a


def rehigh_and_dd(d):
    """(перехай days, max DD, DD length days, recovery days or None, days since the trough) of the daily P&L series d."""
    eq = np.cumsum(d)
    hi, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            gap, hi, last = max(gap, i - last), v, i
    gap = max(gap, NDAY - 1 - last)
    peak, pk_i, dd, dd_pk, dd_tr = 0.0, -1, 0.0, -1, -1
    for i, v in enumerate(eq):
        if v > peak + 1e-12:
            peak, pk_i = v, i
        if peak - v > dd + 1e-12:
            dd, dd_pk, dd_tr = peak - v, pk_i, i
    rec = None
    pv = eq[dd_pk] if dd_pk >= 0 else 0.0
    for j in range(dd_tr + 1, NDAY):
        if eq[j] >= pv - 1e-12:
            rec = j - dd_tr
            break
    return gap, dd, dd_tr - dd_pk, rec, (NDAY - 1 - dd_tr)


def monthly(rr, months):
    out = {}
    for m in months:
        x = sorted((r for r in rr if r["mo"] == m), key=lambda r: r["ext"])
        cum = peak = dd = 0.0
        for r in x:
            cum += r["pnl"] / 25.0
            peak = max(peak, cum)
            dd = max(dd, peak - cum)
        out[m] = dict(pnl=sum(r["pnl"] for r in x) / 25.0, n=len(x), wr=100.0 * sum(1 for r in x if r["pnl"] > 0) / len(x) if x else float("nan"),
                      stops=sum(1 for r in x if r["kind"] == "stop"), minus=sum(1 for r in x if r["kind"] != "stop" and r["pnl"] <= 0), dd=dd)
    return out


def paired_month(c, b, months):
    cs, bs = {skey(r): r for r in c}, {skey(r): r for r in b}
    d = {m: 0.0 for m in months}
    for k in set(cs) | set(bs):
        r0 = bs.get(k) or cs.get(k)
        d[r0["mo"]] += ((cs[k]["pnl"] if k in cs else 0.0) - (bs[k]["pnl"] if k in bs else 0.0)) / 25.0
    return d


def max_run(rr, pred):
    """longest run of rows (by exit time) with pred true."""
    best = cur = 0
    for r in sorted(rr, key=lambda r: r["ext"]):
        cur = cur + 1 if pred(r) else 0
        best = max(best, cur)
    return best


def block(rr, base, months):
    """the robustness block of one list; `base` = the base list of the same line (months beaten, paired); all pp = % of the deposit a month over 16 months."""
    mon = monthly(rr, months)
    bm = monthly(base, months)
    v = [mon[m]["pnl"] for m in months]
    r3 = [sum(v[i:i + 3]) for i in range(len(v) - 2)]
    i3 = int(np.argmin(r3))
    gap, dd, dd_len, rec, since = rehigh_and_dd(daily(rr))
    srt = sorted(rr, key=lambda r: -r["pnl"])
    coin = {}
    for r in rr:
        coin[r["sym"]] = coin.get(r["sym"], 0.0) + r["pnl"]
    top5c = sorted(coin, key=lambda s: -coin[s])[:5]
    tot = sum(r["pnl"] for r in rr)
    sd = float(np.std(v, ddof=1))
    d = daily(rr)
    return dict(v=v, tot=tot / 25.0 / M, nonneg=sum(1 for x in v if x >= 0), beat=sum(1 for m in months if mon[m]["pnl"] > bm[m]["pnl"]), worst=min(v), worst_m=months[v.index(min(v))],
                w3=r3[i3], w3_m=f"{months[i3]}..{months[i3 + 2]}", gap=gap, dd=dd, dd_len=dd_len, rec=rec, since=since, mean=float(np.mean(v)), sd=sd,
                sh=float(np.mean(v) / sd * np.sqrt(12)) if sd > 0 else float("nan"), sh_day=float(d.mean() / d.std(ddof=1) * np.sqrt(365)) if d.std() > 0 else float("nan"),
                no5=(tot - sum(r["pnl"] for r in srt[:5])) / 25.0 / M, no10=(tot - sum(r["pnl"] for r in srt[:10])) / 25.0 / M, no5c=(tot - sum(coin[s] for s in top5c)) / 25.0 / M,
                top5c=top5c, n=len(rr), stops=sum(1 for r in rr if r["kind"] == "stop"), minus=sum(1 for r in rr if r["kind"] != "stop" and r["pnl"] <= 0),
                run_stop=max_run(rr, lambda r: r["kind"] == "stop"), run_minus=max_run(rr, lambda r: r["pnl"] <= 0), mon=mon)


def month_table(rr, base, months, extra=None, label=""):
    """markdown monthly table of list rr vs base (В-299 headline): P&L %, delta vs base, WR, n, stops n, small minuses n, max DD in month; extra = {month: 'text'} adds a last column."""
    mon, bm, dm = monthly(rr, months), monthly(base, months), paired_month(rr, base, months)
    h = "| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % |" + (" list / cut |" if extra else "")
    out = [f"**{label}**\n", h, "|---|---|---|---|---|---|---|---|---|" + ("---|" if extra else "")]
    for m in months:
        x = mon[m]
        out.append(f"| {m} | {bm[m]['pnl']:+.1f} | {x['pnl']:+.1f} | {dm[m]:+.2f} | {x['wr']:.0f} | {x['n']} | {x['stops']} | {x['minus']} | {x['dd']:.1f} |" + (f" {extra.get(m, '')} |" if extra else ""))
    return "\n".join(out)


def block_table(cols, B):
    """markdown robustness block; cols = [names], B = {name: block()}."""
    rows = [("pp a month, 16 months", lambda b: f"{b['tot']:+.2f}"), ("months ≥ 0 (of 16)", lambda b: str(b["nonneg"])), ("months beating the base (of 16)", lambda b: str(b["beat"])),
            ("worst month", lambda b: f"{b['worst']:+.1f} ({b['worst_m']})"), ("worst 3-month window", lambda b: f"{b['w3']:+.1f} ({b['w3_m']})"),
            ("перехай, days (max without a new equity high, exit-day axis)", lambda b: str(b["gap"])), ("max DD % (daily, exit day)", lambda b: f"{b['dd']:.1f}"),
            ("recovery after the max DD, days", lambda b: str(b["rec"]) if b["rec"] is not None else f"not recovered ({b['since']} d since trough)"),
            ("monthly mean / std, pp", lambda b: f"{b['mean']:+.2f} / {b['sd']:.2f}"), ("monthly Sharpe (mean / std × √12)", lambda b: f"{b['sh']:.2f}"),
            ("daily Sharpe (× √365)", lambda b: f"{b['sh_day']:.2f}"), ("n trades · stops n · small minuses n", lambda b: f"{b['n']} · {b['stops']} · {b['minus']}"),
            ("max stops / minuses in a row", lambda b: f"{b['run_stop']} / {b['run_minus']}"), ("without the top 5 trades, pp a month", lambda b: f"{b['no5']:+.2f}"),
            ("without the top 10 trades", lambda b: f"{b['no10']:+.2f}"), ("without the top 5 coins", lambda b: f"{b['no5c']:+.2f}")]
    out = ["| measure | " + " | ".join(cols) + " |", "|---|" + "---|" * len(cols)]
    for nm, f in rows:
        out.append(f"| {nm} | " + " | ".join(f(B[c]) for c in cols) + " |")
    return "\n".join(out)


def quarter_table(cols, rows_by, base, months):
    out = ["| quarter | " + " | ".join(f"{c} P&L / Δ / n / stops" for c in cols) + " |", "|---|" + "---|" * len(cols)]
    mon = {c: monthly(rows_by[c], months) for c in cols}
    dm = {c: paired_month(rows_by[c], base, months) for c in cols}
    for q, a, z in QUARTERS:
        ms = [m for m in months if a <= m <= z]
        out.append(f"| {q} ({len(ms)} mo) | " + " | ".join(
            f"{sum(mon[c][m]['pnl'] for m in ms):+.1f} / {sum(dm[c][m] for m in ms):+.1f} / {sum(mon[c][m]['n'] for m in ms)} / {sum(mon[c][m]['stops'] for m in ms)}" for c in cols) + " |")
    return "\n".join(out)
