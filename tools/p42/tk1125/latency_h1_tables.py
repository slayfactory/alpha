"""TK-1125 gap row 12: markdown tables of the `alpha-wick latency` csv files for the README (formatting and selection only; every number is read from the csv).
usage: python tools/p42/tk1125/latency_h1_tables.py kb/task/TK-1125/latency-msgs/data/h1 > tables.md"""
import csv, sys
d = sys.argv[1]
def rd(m, name):
    return list(csv.DictReader(open(f"{d}/{m}/{name}-{m}.csv", encoding="utf-8")))
def f(x, n=2):
    return f"{float(x):.{n}f}"
for m, span in (("A", "14.10 – 13.11.2026"), ("B", "14.09 – 13.10.2026")):
    summ, cp, coins, mono = rd(m, "summary"), rd(m, "ceiling-parts"), rd(m, "coins"), rd(m, "monotone")
    print(f"\n### Month {m} ({span})\n")
    print("Step 0, the ceiling: stored 4 ms fills whose entry print lies [2, 4) / [3, 4) / [4, 6) ms after a grid second (the prints a 4 → 2 / 3 / 6 ms move can re-assign), per part; unit: fills.\n")
    print("| part | fills | u in [2,4) | u in [3,4) | u in [4,6) | coins [2,4) | coins [3,4) | coins [4,6) |")
    print("|---|---|---|---|---|---|---|---|")
    for r in cp:
        print(f"| {r['part']} | {r['fills']} | {r['u_2_4']} | {r['u_3_4']} | {r['u_4_6']} | {r['coins_2_4']} | {r['coins_3_4']} | {r['coins_4_6']} |")
    print("\nThe count statement (LAT-COUNT), each latency against 4 ms, changed root events over the 8 parts (distinct = counted once over the parts), the number of coins that carry events, and the money of the changed events summed over coins (each coin's mean over the 8 parts). Unit: events; money in $ last.\n")
    print("| lat (ms) | events (all parts) | distinct | LOST | GAINED | EXIT-MOVED | CROSSING | coins with ≥ 1 | coins with ≥ 5 | coins in table | money of the events, $ | ex CROSSING, $ |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted(summ, key=lambda r: -int(r["lat"])):
        print(f"| {r['lat']} | {r['events']} | {r['events_distinct']} | {r['lost']} | {r['gained']} | {r['exit_moved']} | {r['crossing_events']} | {r['coins_with_ge1']} | {r['coins_with_ge5']} | {r['coins_total']} | {f(r['d_usd_sum_over_coins_of_part_mean'])} | {f(r['d_usd_sum_ex_crossing'])} |")
    print(f"\nPer coin that carries at least one changed event (month {m}): unit % of the coin's capital (mean over the 8 parts), $ last. «ex X» = without CROSSING events.\n")
    print("| lat | coin | capital $ | events (distinct) | LOST / GAINED / EXIT-MOVED | CROSSING | parts with an event | ceiling [2,4) / [3,4) / [4,6) | % of capital | % ex X | $ | $ ex X |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    rows = [r for r in coins if int(r["events"]) > 0]
    for r in sorted(rows, key=lambda r: (-int(r["lat"]), r["coin"])):
        print(f"| {r['lat']} | {r['coin']} | {f(r['capital_usd'],0)} | {r['events']} ({r['events_distinct']}) | {r['lost']} / {r['gained']} / {r['exit_moved']} | {r['crossing_events']} | {r['parts_with_event']} | {r['ceiling_u_2_4']} / {r['ceiling_u_3_4']} / {r['ceiling_u_4_6']} | {f(r['d_pct_mean_parts'],3)} | {f(r['d_pct_mean_parts_ex_crossing'],3)} | {f(r['d_usd_mean_parts'])} | {f(r['d_usd_mean_parts_ex_crossing'])} |")
    print(f"\nThe monotone view (month {m}): the coins that carry an event at any latency, the latencies side by side, the money of the changed events in the file's unit (see the header).\n")
    if mono:
        keys = list(mono[0].keys())
        print("| " + " | ".join(keys) + " |")
        print("|" + "---|" * len(keys))
        for r in mono:
            print("| " + " | ".join(r[k] for k in keys) + " |")
