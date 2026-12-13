#!/usr/bin/env python3
"""TK-1044 В-299 form on a trade list (function API; the conventions of tools/p42/tk1036/robust36.py): P&L in % of the deposit at position = deposit (no leverage), $ at $500 = % x 5;
the monthly table by ENTRY month; перехай / max DD / recovery on the daily series by EXIT day 01.08.2025 .. 13.11.2026 (470 days); monthly Sharpe = mean / std (ddof 1) x sqrt(12).
A trade list `tr` = dict of equal-length numpy arrays: mo (str 'YYYY-MM'), ext (ms), p (% of the deposit, already weighted), stop (bool), sym (str).
"""
import datetime as dt

import numpy as np

EPOCH = dt.date(1970, 1, 1)
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 11, 13)
NDAY = (D1 - D0).days + 1
M = 16.0
MONTHS = [f"{2025 + (7 + i) // 12}-{(7 + i) % 12 + 1:02d}" for i in range(16)]
QUARTERS = [("Q3-25 (Aug-Sep)", "2025-08", "2025-09"), ("Q4-25", "2025-10", "2025-12"), ("Q1-26", "2026-01", "2026-03"), ("Q2-26", "2026-04", "2026-06"), ("Q3-26", "2026-07", "2026-09"),
            ("Q4-26 (Oct-Nov 13)", "2026-10", "2026-11")]


def day_idx(ms):
    return int(ms // 86_400_000) - (D0 - EPOCH).days


def daily(tr):
    a = np.zeros(NDAY)
    for e, p in zip(tr["ext"], tr["p"]):
        j = day_idx(e)
        if 0 <= j < NDAY:
            a[j] += p
    return a


def rehigh_and_dd(d):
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


def runs(tr):
    """max stops in a row and max minuses (stop or small) in a row, trades by exit time."""
    o = np.argsort(tr["ext"], kind="stable")
    rs = rm = bs = bm = 0
    for i in o:
        rs = rs + 1 if tr["stop"][i] else 0
        rm = rm + 1 if tr["p"][i] <= 0 else 0
        bs, bm = max(bs, rs), max(bm, rm)
    return bs, bm


def summary(tr):
    """the metric set of RULEBOOK section 5: net, перехай, DD, WR, Sharpe, stops / small minuses / wins n and %, averages with counts."""
    p, st = np.asarray(tr["p"], float), np.asarray(tr["stop"], bool)
    n = len(p)
    gap, dd, dd_len, rec, since = rehigh_and_dd(daily(tr))
    mo = monthly(tr, MONTHS)
    v = np.array([mo[m]["pnl"] for m in MONTHS])
    sd = float(np.std(v, ddof=1))
    win, sm = (~st) & (p > 0), (~st) & (p <= 0)
    loss = p <= 0
    bs, bm = runs(tr)
    return dict(n=n, net=float(p.sum()), pp=float(p.sum()) / M, usd_month=float(p.sum()) / M * 5, gap=gap, dd=dd, dd_usd=dd * 5, dd_len=dd_len, rec=rec, since=since,
                wr=100.0 * float((p > 0).sum()) / max(n, 1), sharpe=float(v.mean() / sd * np.sqrt(12)) if sd > 0 else float("nan"),
                n_stop=int(st.sum()), s_stop=float(p[st].sum()), n_small=int(sm.sum()), s_small=float(p[sm].sum()), n_win=int(win.sum()), s_win=float(p[win].sum()),
                avg_win=float(p[win].mean()) if win.any() else float("nan"), avg_loss=float(p[loss].mean()) if loss.any() else float("nan"), n_loss=int(loss.sum()),
                max_stops_row=bs, max_minus_row=bm, nonneg=int((v >= 0).sum()), worst=float(v.min()), mean=float(v.mean()), sd=sd)


def monthly(tr, months=MONTHS):
    out = {}
    mo_a = np.asarray(tr["mo"])
    for m in months:
        ix = np.flatnonzero(mo_a == m)
        ix = ix[np.argsort(np.asarray(tr["ext"])[ix], kind="stable")]
        cum = peak = dd = 0.0
        for i in ix:
            cum += tr["p"][i]
            peak, dd = max(peak, cum), max(dd, peak - cum)
        p = np.asarray(tr["p"], float)[ix]
        st = np.asarray(tr["stop"], bool)[ix]
        out[m] = dict(pnl=float(p.sum()), n=int(len(ix)), wr=100.0 * float((p > 0).sum()) / len(ix) if len(ix) else float("nan"), stops=int(st.sum()), minus=int(((~st) & (p <= 0)).sum()), dd=dd)
    return out


def block(tr, base_mon=None):
    """the robustness block of one trade list (base_mon = the base's monthly dict, for 'months beating the base')."""
    mon = monthly(tr)
    v = [mon[m]["pnl"] for m in MONTHS]
    r3 = [sum(v[i:i + 3]) for i in range(len(v) - 2)]
    i3 = int(np.argmin(r3))
    gap, dd, dd_len, rec, since = rehigh_and_dd(daily(tr))
    p = np.asarray(tr["p"], float)
    srt = np.sort(p)[::-1]
    coin = {}
    for s, x in zip(tr["sym"], p):
        coin[s] = coin.get(s, 0.0) + x
    top5c = sorted(coin, key=lambda s: -coin[s])[:5]
    tot = float(p.sum())
    sd = float(np.std(v, ddof=1))
    q = {}
    for lab, a, z in QUARTERS:
        ms = [m for m in MONTHS if a <= m <= z]
        q[lab] = (sum(mon[m]["pnl"] for m in ms), sum(mon[m]["n"] for m in ms), sum(mon[m]["stops"] for m in ms))
    return dict(mon=mon, v=v, tot=tot / M, nonneg=sum(1 for x in v if x >= 0), beat=None if base_mon is None else sum(1 for m in MONTHS if mon[m]["pnl"] > base_mon[m]["pnl"]),
                worst=min(v), worst_m=MONTHS[v.index(min(v))], w3=r3[i3], w3_m=f"{MONTHS[i3]}..{MONTHS[i3 + 2]}", gap=gap, dd=dd, dd_len=dd_len, rec=rec, since=since,
                mean=float(np.mean(v)), sd=sd, sh=float(np.mean(v) / sd * np.sqrt(12)) if sd > 0 else float("nan"), no5=(tot - srt[:5].sum()) / M, no10=(tot - srt[:10].sum()) / M,
                no5c=(tot - sum(coin[s] for s in top5c)) / M, top5c=top5c, n=len(p), q=q)


def md_monthly(name, tr, base_tr=None):
    """markdown monthly table of one list; Δ vs the base per entry month when base_tr is given (matched by month totals)."""
    mon = monthly(tr)
    bm = monthly(base_tr) if base_tr is not None else None
    s = [f"**{name}: by entry month** (P&L % of the deposit, position = deposit; n; stops n; small minuses n; max DD inside the month on that month's trades by exit time)\n",
         "| month | P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % |\n|---|---|---|---|---|---|---|---|"]
    for m in MONTHS:
        x = mon[m]
        s.append(f"| {m} | {x['pnl']:+.1f} | {'—' if bm is None else format(x['pnl'] - bm[m]['pnl'], '+.2f')} | {x['wr']:.0f} | {x['n']} | {x['stops']} | {x['minus']} | {x['dd']:.1f} |")
    return "\n".join(s) + "\n"


def md_block(cols, base_mon):
    """markdown robustness block for {name: trade list}."""
    B = {k: block(t, None if k == "base" else base_mon) for k, t in cols.items()}
    names = list(cols)
    rows = [("pp a month, 16 months", lambda b: f"{b['tot']:+.2f}"), ("months ≥ 0 (of 16)", lambda b: str(b["nonneg"])), ("months beating the base (of 16)", lambda b: "—" if b["beat"] is None else str(b["beat"])),
            ("worst month", lambda b: f"{b['worst']:+.1f} ({b['worst_m']})"), ("worst 3-month window", lambda b: f"{b['w3']:+.1f} ({b['w3_m']})"),
            ("перехай, days (max without a new equity high, exit-day axis)", lambda b: str(b["gap"])), ("max DD % (daily, exit day)", lambda b: f"{b['dd']:.1f}"),
            ("recovery after the max DD, days", lambda b: str(b["rec"]) if b["rec"] is not None else f"not recovered (trough {b['since']} d before the end)"),
            ("monthly mean / std, pp", lambda b: f"{b['mean']:+.2f} / {b['sd']:.2f}"), ("monthly Sharpe", lambda b: f"{b['sh']:.2f}"),
            ("without the top 5 trades, pp a month", lambda b: f"{b['no5']:+.2f}"), ("without the top 10 trades", lambda b: f"{b['no10']:+.2f}"), ("without the top 5 coins", lambda b: f"{b['no5c']:+.2f}")]
    s = ["| measure | " + " | ".join(names) + " |", "|---|" + "---|" * len(names)]
    for nm, f in rows:
        s.append(f"| {nm} | " + " | ".join(f(B[k]) for k in names) + " |")
    s += ["", "Each quarter separately (P&L % / n / stops):", "", "| quarter | " + " | ".join(names) + " |", "|---|" + "---|" * len(names)]
    for lab, _, _ in QUARTERS:
        s.append(f"| {lab} | " + " | ".join(f"{B[k]['q'][lab][0]:+.1f} / {B[k]['q'][lab][1]} / {B[k]['q'][lab][2]}" for k in names) + " |")
    return "\n".join(s) + "\n", B
