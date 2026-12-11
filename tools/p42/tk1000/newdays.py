#!/usr/bin/env python3
"""TK-1000: the four TK-999 lines, position = deposit (В-274), the first-come one-position set of the pages: the NEW days 14.11–10.12.2026 beside the old period 01.08.2025–13.11.2026.

  /data/tk592/venv/bin/python newdays.py <run root /data/tk1000/p/run> [--json out.json]        (srv; stdlib + ev_tape)

Rows = `ev_tape.load_cell` (money = engine net × 5 on 2 500 $; position = deposit → % of the deposit = pnl / 25), `fwd` = the extended forward window (owned entry days 25.11–10.12, `forced` rows dropped).
Per line and period: n; stops, small minuses (exit not a stop, P&L ≤ 0), wins (P&L > 0) as n and Σ % each; Σ %; 100 % compounding by entry day (account × (1 + day's P&L / 500 $)); max drawdown of that daily account (% of its peak);
longest wait for a new high of it (days, with the tail); win rate; Sharpe (daily, ×√365; old period only); longest runs of stops / minuses in a row (by entry time); R:R (average win ÷ |average loss|)."""
import json
import math
import sys
import datetime as dt

sys.path.insert(1, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

LAST = "2026-12-10"
T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", LAST)
T.FWD_FORCED_AFTER = "2026-11-24"
LINES = [("tk999-base", "x_e25_cn", "base K0N + e, stop 2,5 %"), ("tk999-sk1", "x_e25_cn_sk1", "+ stuck-short exit 60 s + one re-entry, stop 2,5 %"),
         ("tk999-s10-sk", "cn_s10p0_m1_sk", "stop 10 % + exit 60 s, no re-entry"), ("tk999-s10f-sk", "cn_s10p0_m2_sk", "stop 10 % + far take + exit 60 s, no re-entry")]
PERIODS = [("new", "2026-11-14", LAST), ("old", "2025-08-01", "2026-11-13")]


def stats(rows, lo, hi):
    d0, d1 = dt.date.fromisoformat(lo), dt.date.fromisoformat(hi)
    nd = (d1 - d0).days + 1
    S = [0.0] * nd
    for r in rows:
        S[(dt.date.fromisoformat(r["day"]) - d0).days] += r["pnl"] / 25.0
    acc, pk, dd, hi_i, gap = 1.0, 1.0, 0.0, -1, 0
    for i, x in enumerate(S):
        acc *= 1 + x / 100.0
        if acc > pk + 1e-12:
            gap, hi_i = max(gap, i - hi_i), i
        pk = max(pk, acc)
        dd = max(dd, (pk - acc) / pk * 100.0)
    gap = max(gap, nd - 1 - hi_i)
    mu = sum(S) / nd
    sd = math.sqrt(sum((x - mu) ** 2 for x in S) / (nd - 1)) if nd > 1 else 0.0
    out = dict(days=nd, n=len(rows), simple=sum(r["pnl"] for r in rows) / 25.0, comp=(acc - 1) * 100.0, dd=dd, gap=gap, sharpe=(mu / sd * math.sqrt(365)) if sd > 0 else None)
    for c in ("stop", "small", "win"):
        v = [r["pnl"] / 25.0 for r in rows if r["cl"] == c]
        out[c] = (len(v), sum(v))
    w = [r["pnl"] for r in rows if r["pnl"] > 0]
    lo_ = [r["pnl"] for r in rows if r["pnl"] < 0]
    out["rr"] = (sum(w) / len(w)) / abs(sum(lo_) / len(lo_)) if w and lo_ else None
    out["wr"] = len(w) / len(rows) * 100.0 if rows else None
    for key, f in (("max_stops_row", lambda r: r["cl"] == "stop"), ("max_minus_row", lambda r: r["pnl"] <= 0)):
        m = c = 0
        for r in sorted(rows, key=lambda r: (r["ent"], r["sym"])):
            c = c + 1 if f(r) else 0
            m = max(m, c)
        out[key] = m
    return out


def main(root, jout=None):
    res = {}
    for tag, cell, label in LINES:
        rows = [r for r in T.load_cell(root, cell) if r["fc"]]
        res[tag] = {}
        for pn, lo, hi in PERIODS:
            res[tag][pn] = stats([r for r in rows if lo <= r["day"] <= hi], lo, hi)
        res[tag]["label"] = label
        res[tag]["new_trades"] = [dict(day=r["day"], sym=r["sym"], kind=r["kind"], pct=round(r["pnl"] / 25.0, 3), w=r["w"]) for r in rows if "2026-11-14" <= r["day"] <= LAST]
    f = lambda v, d=2: "—" if v is None else f"{v:+.{d}f}".replace(".", ",")
    for pn, lo, hi in PERIODS:
        print(f"\n### {'NEW days' if pn == 'new' else 'Old period'} {lo} – {hi} (position = deposit, first-come one position, % of the deposit)\n")
        sh = pn != "new"      # the Sharpe of 27 days says nothing (critic TK-1000): only the old period carries it
        print("| line | days | trades | stops n · Σ % | small minuses n · Σ % | wins n · Σ % | Σ % simple | 100 % reinvest % | max DD % | re-high, days | win rate % |" + (" Sharpe |" if sh else "") + " stops in a row | minuses in a row | R:R |")
        print("|---|---|---|---|---|---|---|---|---|---|---|" + ("---|" if sh else "") + "---|---|---|")
        for tag, cell, label in LINES:
            s = res[tag][pn]
            print(f"| {tag} ({label}) | {s['days']} | {s['n']} | {s['stop'][0]} · {f(s['stop'][1])} | {s['small'][0]} · {f(s['small'][1])} | {s['win'][0]} · {f(s['win'][1])} | {f(s['simple'])} | {f(s['comp'], 1)} | {s['dd']:.1f} | {s['gap']} | "
                  f"{f(s['wr'], 1).lstrip('+')} | " + (f"{f(s['sharpe'])} | " if sh else "") + f"{s['max_stops_row']} | {s['max_minus_row']} | {f(s['rr']).lstrip('+')} |")
    if jout:
        json.dump(res, open(jout, "w"), ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[sys.argv.index("--json") + 1] if "--json" in sys.argv else None)
