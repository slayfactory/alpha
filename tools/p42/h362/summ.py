#!/usr/bin/env python3
"""H-362 scout: count.json / liq.json → markdown tables (events per month, mean over the full months of each year).

  python3 summ.py count.json [liq.json]
"""
import json
import sys

Y25 = [f"2025-{m:02d}" for m in range(2, 13)]     # January 2025 is warm-up for the 30-day events
Y26 = [f"2026-{m:02d}" for m in range(1, 11)]     # November 2026 ends on 24.11


def avg(d, months):
    return sum(d.get(m, 0) for m in months) / len(months)


def lo_hi(d, months):
    v = [d.get(m, 0) for m in months]
    return min(v), max(v)


def main(path, liq=None):
    z = json.load(open(path))
    c, meta = z["counts"], z["meta"]
    names = ["pdh", "pdl", "d3_up", "d3_dn", "d7_up", "d7_dn", "d30_up", "d30_dn", "hc_up", "hc_dn", "ap_up", "ap_dn", "rn", "burst",
             "fund_stamps", "fund_ge_10", "fund_ge_30", "fund_ge_50", "fund_ge_100", "fund_ge_200"]
    print("| event | all 2025 | all 2026 | min–max month | liquid 2025 | liquid 2026 | BTC 2025 | BTC 2026 |")
    print("|---|---|---|---|---|---|---|---|")
    for n in names:
        a, l, b = c.get(f"{n}|all", {}), c.get(f"{n}|liquid", {}), c.get(f"{n}|btc", {})
        lo, hi = lo_hi(a, Y25 + Y26)
        print(f"| {n} | {avg(a, Y25):.0f} | {avg(a, Y26):.0f} | {lo}–{hi} | {avg(l, Y25):.0f} | {avg(l, Y26):.0f} | {avg(b, Y25):.1f} | {avg(b, Y26):.1f} |")
    print()
    print("| funding detail (all coins, per month) | 2025 | 2026 | min–max month |")
    print("|---|---|---|---|")
    for x in (10, 30, 50, 100, 200):
        for suf in ("neg", "pos", "1h", "4h", "8h"):
            a = c.get(f"fund_ge_{x}_{suf}|all", {})
            lo, hi = lo_hi(a, Y25 + Y26)
            print(f"| ≥ {x} bps · {suf} | {avg(a, Y25):.0f} | {avg(a, Y26):.0f} | {lo}–{hi} |")
        a = c.get(f"fund_coins_ge_{x}", {})
        lo, hi = lo_hi(a, Y25 + Y26)
        print(f"| ≥ {x} bps · distinct coins | {avg(a, Y25):.0f} | {avg(a, Y26):.0f} | {lo}–{hi} |")
    print()
    for k in ("coin_months", "coin_months_liquid", "coin_months_100m", "burst_days"):
        a = c.get(k, {})
        print(f"{k}: 2025 {avg(a, Y25):.0f} · 2026 {avg(a, Y26):.0f}")
    for s in ("BTCUSDT", "ETHUSDT"):
        w = c.get(f"cme_weekends|{s}", {})
        print(s, "CME weekends", sum(w.values()), {x: sum(c.get(f"cme_ge_{x}|{s}", {}).values()) for x in (25, 50, 100)})
    last = max(v["last"] for v in meta.values())
    first = min(v["first"] for v in meta.values())
    dele = sorted((v["last"], k) for k, v in meta.items() if v["last"] < "2026-11-17")
    new = sorted((v["first"], k) for k, v in meta.items() if v["first"] > "2025-01-08")
    print(f"coins {len(meta)} · store {first} … {last} · ended before 17.11.2026: {len(dele)} · started after 08.01.2025: {len(new)}")
    print("no funding stamps:", sum(1 for v in meta.values() if v["fund"] == 0), "· funding stamps total:", sum(v["fund"] for v in meta.values()))
    by = {}
    for d, _ in dele:
        by[d[:7]] = by.get(d[:7], 0) + 1
    print("ended per month:", dict(sorted(by.items())))
    by = {}
    for d, _ in new:
        by[d[:7]] = by.get(d[:7], 0) + 1
    print("started per month:", dict(sorted(by.items())))
    if liq:
        q = json.load(open(liq))
        hours = sum(q["hours"].values())
        print(f"\nliquidations: {hours} sampled hours, {sum(q['liq_usd'].values()) / 1e6:.0f} M$")
        for x in (100_000, 500_000, 2_000_000):
            n = sum(q.get(f"burst_ge_{x}", {}).values())
            nb = sum(q.get(f"burst_ge_{x}_btc", {}).values())
            ns = sum(q.get(f"burst_ge_{x}_sell", {}).values())
            print(f"burst ≥ {x} $: {n} coin-side-minutes ({n / hours:.2f} per sampled hour), BTC {nb}, sell side {ns}")


if __name__ == "__main__":
    main(*sys.argv[1:3])
