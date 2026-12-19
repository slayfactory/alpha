"""TK-1125 gap row 14: markdown tables of the H2 csv files for the README (formatting only; every number is read from `alpha-wick msgs` output).
usage: python tools/p42/tk1125/latency_msgs_tables.py kb/task/TK-1125/latency-msgs/data/h2 > tables.md"""
import csv, sys
d = sys.argv[1]
for m, layer in (("A", "ca"), ("B", "cb")):
    acc = list(csv.DictReader(open(f"{d}/{m}/account.csv", encoding="utf-8")))
    coins = list(csv.DictReader(open(f"{d}/{m}/coins.csv", encoding="utf-8")))
    print(f"\n#### Layer `{layer}` (`ctrl-live`, month {m}): account level, V = place + amend (single calls), per part\n")
    print("Unit: messages (counts). Limits: 300 per 10 s, 1 200 per minute. Peak = busiest rolling window of the part, end time UTC. «mix / sym» = the batched bounds (batch calls of up to 5; mixed over the account, per coin).\n")
    print("| part | V10 peak (end) | V60 peak (end) | peak minute: places / amends / cancels | minutes over 1 200 of active | 10-s buckets over 300 of active | cancel weight peak (of 2 400) | V10 batched mix / sym | V60 batched mix / sym |")
    print("|---|---|---|---|---|---|---|---|---|")
    for r in acc:
        if r["kind"] != "part":
            continue
        print(f"| {r['set']} | {r['v_peak10']} ({r['v_peak10_end'][5:16]}) | {r['v_peak60']} ({r['v_peak60_end'][5:16]}) | {r['peak60_places']} / {r['peak60_amends']} / {r['peak60_cancels']} | {r['minutes_over_1200_v']} of {r['minutes_active']} | {r['buckets10_over_300_v']} of {r['buckets10_active']} | {r['cancel_weight_peak60']} | {r['v10_batched_mixed']} / {r['v10_batched_sym']} | {r['v60_batched_mixed']} / {r['v60_batched_sym']} |")
    print(f"\nBoth bases on one account at one phase (pair rows, r3 + r2 flows added second by second), month {m}:\n")
    print("| pair | V10 peak | V60 peak | minutes over 1 200 of active | 10-s buckets over 300 of active |")
    print("|---|---|---|---|---|")
    for r in acc:
        if r["kind"] == "pair":
            print(f"| {r['set']} | {r['v_peak10']} | {r['v_peak60']} | {r['minutes_over_1200_v']} of {r['minutes_active']} | {r['buckets10_over_300_v']} of {r['buckets10_active']} |")
    print(f"\nWho carries the peak minute, per part (five coins with the largest share of the account's peak minute; the largest single coin's own peak, for scale), month {m}:\n")
    print("| part | top coins, share of the peak minute | largest single coin: V60 / V10 |")
    print("|---|---|---|")
    for s in [r["set"] for r in acc if r["kind"] == "part"]:
        rs = [r for r in coins if r["set"] == s]
        top = sorted(rs, key=lambda r: -float(r["share_of_account_peak60"]))[:4]
        big = max(rs, key=lambda r: int(r["v_peak60"]))
        print(f"| {s} | " + ", ".join(f"{r['coin']} {round(float(r['share_of_account_peak60'])*100)} %" for r in top) + f" | {big['coin']} {big['v_peak60']} / {max(int(r['v_peak10']) for r in rs)} |")
