#!/usr/bin/env python3
"""TK-863 (L-705): tf=60 vs tf=30 base — lev 5 money, drawdown, Sharpe, per month, the five owner examples.

  python3 t60_report.py /data/tk863/t60 > report.md        (srv; venv python with numpy/pandas)

Trades: the 10 TK-847 windows on their owned entry days (hist/<w>/{b30,t60}), then the forward + live part 25.11 … from the bot-data run (fwd/{b30,t60});
«forced» rows (open at the end of a day) are dropped for entry days after 03.12 as on the page. Money = engine net × 5 (500 $ nominal → 2 500 $ position); % of the 500 $ margin = $ / 5.
Sharpe = mean / sd of the daily P&L (UTC days from 01.01 to the last day, zeros included, sd with n−1) × √365 (the page's `eqStats`); drawdown = max(peak − cum) of the closed-trade curve (by exit time),
% = that drawdown / (500 + peak at that moment); re-high = days between new highs of the curve (incl. the tail to the last day).
"""
import csv
import datetime as dt
import json
import os
import sys

import numpy as np

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk863/t60"
WIN = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24")]
FWD_T0, FWD_LO, D = "2026-11-05", "2026-11-25", "2026-12-03"
IDX = "/data/pages/ml/data/trades-b25/index.json"
SCALE = 5.0
MARGIN = 500.0
DAY = 86_400_000


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def load(run, t0, lo, hi, line, drop_forced_after=None):
    base = ms(t0)
    setup = {}
    p = os.path.join(run, "short-setup.csv")
    if os.path.exists(p):
        for r in csv.DictReader(open(p)):
            if r["role"] == "level":
                setup[(r["sym"], r["sig_ms"])] = int(r["px_e8"]) / 1e8
    out = []
    for r in csv.DictReader(open(os.path.join(run, "short-trades.csv"))):
        ent = base + int(r["entry_ms"])
        d = day_of(ent)
        if not (lo <= d <= hi):
            continue
        if drop_forced_after and d > drop_forced_after and r["kind"] == "forced":
            continue
        out.append(dict(line=line, sym=r["sym"], ent=ent, ext=base + int(r["exit_ms"]), kind=r["kind"], pnl=float(r["net"]) * SCALE, L=setup.get((r["sym"], r["sig_ms"])), day=d))
    return out


def collect(line):
    rows = []
    for w, t0, lo, hi in WIN:
        rows += load(f"{ROOT}/hist/{w}/{line}", t0, lo, hi, line)
    rows += load(f"{ROOT}/fwd/{line}", FWD_T0, FWD_LO, "2099-12-31", line, drop_forced_after=D)
    return rows


def stats(rows, start="2026-01-01", end=None):
    rows = sorted(rows, key=lambda r: r["ext"])
    end = end or max(r["day"] for r in rows)
    n_days = (ms(end) - ms(start)) // DAY + 1
    day = np.zeros(n_days)
    for r in rows:
        k = (ms(r["day"]) - ms(start)) // DAY
        if 0 <= k < n_days:
            day[k] += r["pnl"]
    sd = day.std(ddof=1)
    sharpe = day.mean() / sd * np.sqrt(365) if sd > 0 else float("nan")
    cum = peak = dd = 0.0
    dd_pct = 0.0
    last_hi = ms(start)
    gaps = []
    for r in rows:
        cum += r["pnl"]
        if cum > peak:
            gaps.append(r["ext"] - last_hi)
            peak, last_hi = cum, r["ext"]
        if peak - cum > dd:
            dd, dd_pct = peak - cum, (peak - cum) / (MARGIN + peak) * 100
    gaps.append(ms(end) + DAY - last_hi)
    wins = [r for r in rows if r["pnl"] > 0]
    stops = [r for r in rows if r["kind"] == "stop"]
    loss = [r for r in rows if r["pnl"] <= 0 and r["kind"] != "stop"]
    tot = sum(r["pnl"] for r in rows)
    return dict(n=len(rows), tot=tot, pct=tot / MARGIN * 100, win=len(wins), winrate=len(wins) / len(rows) * 100 if rows else 0, aw=np.mean([r["pnl"] for r in wins]) if wins else 0,
                nl=len(loss), al=np.mean([r["pnl"] for r in loss]) if loss else 0, ns=len(stops), ss=sum(r["pnl"] for r in stops), dd=dd, dd_pct=dd_pct, sharpe=sharpe,
                flat_max=max(gaps) / DAY, flat_mean=np.mean(gaps) / DAY, days=n_days)


def fmt(s):
    return (f"n {s['n']} · Σ {s['tot']:+.2f} $ ({s['pct']:+.1f} % margin) · win rate {s['winrate']:.0f} % ({s['win']}, avg {s['aw']:+.2f}) · losses {s['nl']} avg {s['al']:+.2f} · "
            f"stops {s['ns']} / {s['ss']:+.1f} $ · max dd {s['dd']:.2f} $ ({s['dd_pct']:.1f} %) · Sharpe {s['sharpe']:.2f} · re-high max {s['flat_max']:.0f} d, mean {s['flat_mean']:.1f} d")


def main():
    b30, t60 = collect("b30"), collect("t60")
    # gate: the b30 line = the page run (same trades, same $)
    idx = json.load(open(IDX))
    c = {k: i for i, k in enumerate(idx["cols"])}
    page = {(t[c["sym"]], t[c["entry_ms"]]): t[c["pnl"]] * SCALE for t in idx["trades"]}
    mine = {(r["sym"], r["ent"]): r["pnl"] for r in b30}
    miss = [k for k in page if k not in mine]
    extra = [k for k in mine if k not in page]
    maxdiff = max((abs(mine[k] - page[k]) for k in page if k in mine), default=0)
    print(f"Gate b30 vs page «База 2,5 % · плечо 5»: page {len(page)} trades, mine {len(mine)}, missing {len(miss)}, extra {len(extra)}, max |Δ$| {maxdiff:.2e}, Σ page {sum(page.values()):+.3f}, Σ mine {sum(mine.values()):+.3f}")
    if miss or extra:
        print("  missing:", miss[:5], "extra:", extra[:5])
    last = max(max(r["day"] for r in b30), max(r["day"] for r in t60))
    print(f"\nPeriod 01.01 … {last} (UTC entry days); lev 5 = 2 500 $ position.\n")
    for nm, rows in (("tf=30 (base)", b30), ("tf=60", t60)):
        print(f"**{nm}**: " + fmt(stats(rows, end=last)))
    a30 = [r for r in b30 if r["day"] <= D]
    a60 = [r for r in t60 if r["day"] <= D]
    print("\nArchive only (01.01–03.12, the TK-861 comparable set):")
    for nm, rows in (("tf=30", a30), ("tf=60", a60)):
        print(f"- {nm}: " + fmt(stats(rows, end=D)))
    print("\nPer month Σ $ (entry UTC day), lev 5:\n\n| month | tf=30 n | tf=30 Σ $ | tf=60 n | tf=60 Σ $ | Δ $ |\n|---|---|---|---|---|---|")
    for m in range(1, 13):
        key = f"2026-{m:02d}"
        x = [r["pnl"] for r in b30 if r["day"].startswith(key)]
        y = [r["pnl"] for r in t60 if r["day"].startswith(key)]
        if x or y:
            print(f"| {key} | {len(x)} | {sum(x):+.1f} | {len(y)} | {sum(y):+.1f} | {sum(y) - sum(x):+.1f} |")
    # overlap: are t60 trades the same entries as b30 trades?
    s30 = {(r["sym"], r["ent"] // 3_600_000) for r in b30}
    same = sum(1 for r in t60 if any((r["sym"], r["ent"] // 3_600_000 + k) in s30 for k in (-1, 0, 1)))
    print(f"\ntf=60 trades with a tf=30 trade on the same coin within ±1 h of entry: {same} of {len(t60)}; tf=60 only: {len(t60) - same}; tf=30 trades without a tf=60 twin: {len(b30) - same if same <= len(b30) else 'n/a'} (approx.)")
    print("\nThe five owner examples (entry GMT+4):")
    ex = {"USELESSUSDT": "USELESS 04.12 22:02 stop / 05.12 00:03", "ENAUSDT": "ENA 04.12 18:47", "AGTUSDT": "AGT 04.12 09:34", "BULLAUSDT": "BULLA 04.12 06:49"}
    tz = dt.timezone(dt.timedelta(hours=4))
    for sym, nm in ex.items():
        for line, rows in (("tf=30", b30), ("tf=60", t60)):
            xs = [r for r in rows if r["sym"] == sym and r["day"] >= "2026-12-04"]
            txt = "; ".join(f"{dt.datetime.fromtimestamp(r['ent'] / 1000, tz).strftime('%d.%m %H:%M')} {r['kind']} {r['pnl']:+.2f} $ (L {r['L']})" for r in xs) or "no trade"
            print(f"- {nm} · {line}: {txt}")
    # all tf=60 trades from 25.11
    print("\nAll tf=60 trades 25.11 …:")
    for r in sorted([r for r in t60 if r["day"] >= FWD_LO], key=lambda r: r["ent"]):
        print(f"- {r['sym']} {dt.datetime.fromtimestamp(r['ent'] / 1000, tz).strftime('%d.%m %H:%M')} {r['kind']} {r['pnl']:+.2f} $")


if __name__ == "__main__":
    main()
