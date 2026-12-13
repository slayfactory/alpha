#!/usr/bin/env python3
"""TK-1036 Amendment 2 (PS-1381): the ONE reading of the unseen days 14.11–10.12.2026 for A8 L1, A11 L1, A3 L1, A8 L2 (+ the controls x_e25_cn and cn_s6p0_m2 as comparison lines).

  srv: /data/tk592/venv/bin/python unseen36.py <batch1 run> <batch3 run> <unseen root> [--json out.json] > unseen.md
Rows: entry days 14.11–24.11 = window `n1` of the stored batch outputs (never read before: the stage-1 reader cut them at 13.11); entry days 25.11–10.12 = the TK-1000 archive-based `fwd`
(window values as TK-1000 newdays.py, `forced` rows after 24.11 dropped). `ev_tape.load_cell` (money = engine net x 5; position = deposit -> % of the deposit = pnl / 25), first-come flag over the joined set.
Equity = cumulative daily P&L by EXIT day (as robust36.py), 27 days; days = max days without a new equity high (the tail counts)."""
import datetime as dt
import json
import os
import sys

import numpy as np

sys.path.insert(1, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
T.FWD_FORCED_AFTER = "2026-11-24"
B1, B3, UN = sys.argv[1], sys.argv[2], sys.argv[3]
MIX = os.path.join(UN, "mix")
D0, D1 = dt.date(2026, 11, 14), dt.date(2026, 12, 10)
ND = (D1 - D0).days + 1
CELLS = [("x_e25_cn", "base L1 (control)", None), ("a8_l1", "A8 L1 (rf 0.5)", "x_e25_cn"), ("a11_l1", "A11 L1 (rf 0.4)", "x_e25_cn"), ("a3_l1", "A3 L1 (rs 30)", "x_e25_cn"),
         ("cn_s6p0_m2", "L2 control (stop 6)", None), ("a8_l2", "A8 L2 (rf 0.5)", "cn_s6p0_m2")]
PIECES = [("2026-11 (14–30)", "2026-11-14", "2026-11-30"), ("2026-12 (01–10)", "2026-12-01", "2026-12-10")]


def prep():
    os.makedirs(f"{MIX}/n1", exist_ok=True)
    if not os.path.islink(f"{MIX}/fwd"):
        os.symlink(f"{UN}/fwd", f"{MIX}/fwd")
    for c, _, _ in CELLS:
        src = f"{B3}/n1/{c}" if os.path.isdir(f"{B3}/n1/{c}") and c == "a11_l1" else f"{B1}/n1/{c}"
        assert os.path.isdir(src), src
        dst = f"{MIX}/n1/{c}"
        if not os.path.islink(dst):
            os.symlink(src, dst)


def skey(r):
    return (r["w"], r["sym"], r["level"], r["sig"])


def kind_line(r):
    if r["kind"] == "stop":
        return "stops"
    if r["pnl"] > 0:
        return "small wins" if r["kind"] in ("rt", "be") else "long wins"
    return "small minuses"


def didx(ms):
    return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date() - D0).days


def daily(rr, lo=0, hi=ND):
    a = np.zeros(hi - lo)
    for r in rr:
        i = didx(r["ext"]) - lo
        if 0 <= i < hi - lo:
            a[i] += r["pnl"] / 25.0
    return a


def rehigh_dd(d):
    n = len(d)
    eq = np.cumsum(d)
    hi, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            gap, hi, last = max(gap, i - last), v, i
    gap = max(gap, n - 1 - last)
    peak, pk_i, dd, dd_pk, dd_tr = 0.0, -1, 0.0, -1, -1
    for i, v in enumerate(eq):
        if v > peak + 1e-12:
            peak, pk_i = v, i
        if peak - v > dd + 1e-12:
            dd, dd_pk, dd_tr = peak - v, pk_i, i
    rec = None
    if dd_tr >= 0:
        pv = eq[dd_pk] if dd_pk >= 0 else 0.0
        for j in range(dd_tr + 1, n):
            if eq[j] >= pv - 1e-12:
                rec = j - dd_tr
                break
    return gap, dd, rec


def stat(rr, lo=0, hi=ND):
    x = rr
    v = {k: [0, 0.0] for k in ("long wins", "small wins", "small minuses", "stops")}
    for r in x:
        k = kind_line(r)
        v[k][0] += 1
        v[k][1] += r["pnl"] / 25.0
    gap, dd, rec = rehigh_dd(daily(x, lo, hi))
    return dict(n=len(x), pnl=sum(r["pnl"] for r in x) / 25.0, wr=100.0 * sum(1 for r in x if r["pnl"] > 0) / len(x) if x else None, v=v, gap=gap, dd=dd, rec=rec)


def main():
    prep()
    rows = {}
    for c, _, _ in CELLS:
        rr = [r for r in T.load_cell(MIX, c, ["n1", "fwd"]) if r["fc"]]
        rr = [r for r in rr if "2026-11-14" <= r["day"] <= "2026-12-10"]
        rows[c] = rr
    res = {}
    out = []
    P = out.append
    P("# TK-1036 Amendment 2 (PS-1381): the unseen days 14.11–10.12.2026, read ONCE (measured; % of the deposit $500, position = deposit, no leverage, fee VIP 3 maker 1.4 / taker 3.5 bps)\n")
    P(f"Rows: n1 entry days 14.11–24.11 (stored batch outputs) + archive `fwd` entry days 25.11–10.12; first-come one position; {ND} days; money in pp of the deposit = pnl / 25; max days = longest wait for a new equity high on the cumulative daily P&L by exit day, tail counted.\n")
    P("## 1. The 27 days, by line (the first number = max days to a new equity high)\n")
    P("| line | max days to new high | P&L pp | Δ vs control pp (paired by setup) | n | WR % | long wins n / pp | small wins n / pp | small minuses n / pp | stops n / pp | max DD pp | recovery after max DD, days |\n|---|---|---|---|---|---|---|---|---|---|---|---|")
    pair = {}
    for c, label, ctl in CELLS:
        s = stat(rows[c])
        res[c] = s
        d = "—"
        if ctl:
            a, b = {skey(r): r for r in rows[c]}, {skey(r): r for r in rows[ctl]}
            dv = sum(((a[k]["pnl"] if k in a else 0.0) - (b[k]["pnl"] if k in b else 0.0)) / 25.0 for k in set(a) | set(b))
            pair[c] = dv
            d = f"{dv:+.2f}"
        v = s["v"]
        P(f"| {label} | {s['gap']} | {s['pnl']:+.2f} | {d} | {s['n']} | {s['wr']:.0f} | " + " | ".join(f"{v[k][0]} / {v[k][1]:+.2f}" for k in v) + f" | {s['dd']:.2f} | {'—' if s['rec'] is None else s['rec']} |")
    P("\n## 2. The monthly form (В-299) on the two calendar pieces (by ENTRY day; max DD in the piece on that piece's trades by exit day)\n")
    P("| line | piece | P&L % | Δ vs control | WR % | n | stops n | small minuses n | max DD in piece % |\n|---|---|---|---|---|---|---|---|---|")
    mon = {}
    for c, label, ctl in CELLS:
        for pn, lo, hi in PIECES:
            x = [r for r in rows[c] if lo <= r["day"] <= hi]
            i0, i1 = (dt.date.fromisoformat(lo) - D0).days, (dt.date.fromisoformat(hi) - D0).days + 1
            s = stat(x, i0, i1)
            d = "—"
            if ctl:
                a = {skey(r): r for r in x}
                b = {skey(r): r for r in rows[ctl] if lo <= r["day"] <= hi}
                dv = sum(((a[k]["pnl"] if k in a else 0.0) - (b[k]["pnl"] if k in b else 0.0)) / 25.0 for k in set(a) | set(b))
                d = f"{dv:+.2f}"
            mon[(c, pn)] = s
            P(f"| {label} | {pn} | {s['pnl']:+.2f} | {d} | {'—' if s['wr'] is None else format(s['wr'], '.0f')} | {s['n']} | {s['v']['stops'][0]} | {s['v']['small minuses'][0]} | {s['dd']:.2f} |")
    P("\n## 3. Robustness items measurable on 27 days\n")
    P("| line | worst day pp (by exit day) | worst 3-day window pp | best 5 trades pp | P&L without the 5 best trades | best coin | P&L without the best coin |\n|---|---|---|---|---|---|---|")
    for c, label, ctl in CELLS:
        d = daily(rows[c])
        r3 = [d[i:i + 3].sum() for i in range(len(d) - 2)]
        srt = sorted(rows[c], key=lambda r: -r["pnl"])
        tot = sum(r["pnl"] for r in rows[c]) / 25.0
        b5 = sum(r["pnl"] for r in srt[:5]) / 25.0
        coin = {}
        for r in rows[c]:
            coin[r["sym"]] = coin.get(r["sym"], 0.0) + r["pnl"] / 25.0
        bc = max(coin, key=lambda s: coin[s])
        P(f"| {label} | {d.min():+.2f} | {min(r3):+.2f} | {b5:+.2f} | {tot - b5:+.2f} | {bc} {coin[bc]:+.2f} | {tot - coin[bc]:+.2f} |")
    P("\nNot measurable on 27 days (two calendar pieces): months ≥ 0 of 16, months beating the base, worst month, worst 3-month window, quarters, monthly Sharpe, the rf neighbourhood beyond A11.\n")
    P("## 4. The signs of the reading rule (Amendment 2 §4; signs, not a test)\n")
    a8, bs = res["a8_l1"], res["x_e25_cn"]
    a11, a3 = res["a11_l1"], res["a3_l1"]
    l2, a82 = res["cn_s6p0_m2"], res["a8_l2"]
    sg = lambda x: "up" if x > 0.005 else "down" if x < -0.005 else "flat"
    P(f"- (a) vessel signs, A8 L1 − base (seen data: long wins up, small minuses worse, stops unchanged): long wins {a8['v']['long wins'][1] - bs['v']['long wins'][1]:+.2f} pp ({sg(a8['v']['long wins'][1] - bs['v']['long wins'][1])}; n {a8['v']['long wins'][0]} vs {bs['v']['long wins'][0]}), small minuses {a8['v']['small minuses'][1] - bs['v']['small minuses'][1]:+.2f} pp ({sg(a8['v']['small minuses'][1] - bs['v']['small minuses'][1])}; n {a8['v']['small minuses'][0]} vs {bs['v']['small minuses'][0]}), stops {a8['v']['stops'][1] - bs['v']['stops'][1]:+.2f} pp ({sg(a8['v']['stops'][1] - bs['v']['stops'][1])}; n {a8['v']['stops'][0]} vs {bs['v']['stops'][0]}).")
    P(f"- (b) ramp, P&L pp: base {bs['pnl']:+.2f}, A11 (rf 0.4) {a11['pnl']:+.2f}, A8 (rf 0.5) {a8['pnl']:+.2f}; A8 ≥ A11 ≥ base: {'yes' if a8['pnl'] >= a11['pnl'] >= bs['pnl'] else 'no'}.")
    P(f"- (c) A8 L2 − L2 control: {a82['pnl'] - l2['pnl']:+.2f} pp (P&L {a82['pnl']:+.2f} vs {l2['pnl']:+.2f}); paired {pair['a8_l2']:+.2f}.")
    P(f"- (d) A3 L1 − base: {a3['pnl'] - bs['pnl']:+.2f} pp (P&L {a3['pnl']:+.2f} vs {bs['pnl']:+.2f}); paired {pair['a3_l1']:+.2f}.")
    P("\n## 5. The setups where A8 L1 and A11 L1 differ from the base (one print: day, coin, base pp, A8 pp, A11 pp, kind in A8)\n")
    P("| day | coin | base pp | A8 pp | A8 kind | A11 pp | A11 kind |\n|---|---|---|---|---|---|---|")
    k0, k8, k11 = ({skey(r): r for r in rows[c]} for c in ("x_e25_cn", "a8_l1", "a11_l1"))
    for k in sorted(set(k0) | set(k8) | set(k11), key=lambda k: (k0.get(k) or k8.get(k) or k11[k])["ent"]):
        f = lambda m: None if k not in m else m[k]["pnl"] / 25.0
        x0, x8, x11 = f(k0), f(k8), f(k11)
        if x0 is not None and x8 is not None and x11 is not None and abs(x0 - x8) < 1e-9 and abs(x0 - x11) < 1e-9:
            continue
        r0 = k0.get(k) or k8.get(k) or k11[k]
        g = lambda x: "—" if x is None else f"{x:+.2f}"
        P(f"| {r0['day']} | {r0['sym']} | {g(x0)} | {g(x8)} | {k8[k]['kind'] if k in k8 else '—'} | {g(x11)} | {k11[k]['kind'] if k in k11 else '—'} |")
    P(f"\nSetups common to all three lines with the same P&L: {sum(1 for k in set(k0) & set(k8) & set(k11) if abs(k0[k]['pnl'] - k8[k]['pnl']) < 1e-9 and abs(k0[k]['pnl'] - k11[k]['pnl']) < 1e-9)} of {len(set(k0) | set(k8) | set(k11))}.")
    print("\n".join(out))
    if "--json" in sys.argv:
        jf = sys.argv[sys.argv.index("--json") + 1]
        json.dump(dict(res={c: {k: v for k, v in s.items()} for c, s in res.items()}, pair=pair, mon={f"{c}|{p}": s for (c, p), s in mon.items()}), open(jf, "w"), default=str)


main()
