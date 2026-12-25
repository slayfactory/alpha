# Glue: beside sums of the H-578 read over the committed raw tables (grouping and adding only; no rule rests on it).
#   python tools/p42/tk1127/settle_result.py kb/task/TK-1127/settle-pair/past-read
import csv
import sys
from collections import defaultdict

MONTHS = 23.4
LEVERAGE = 5
T_48 = 1.678

d = sys.argv[1]


def table(name):
    with open(f"{d}/{name}", encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


rows = table("rows.tsv")
settle = {(r["coin"], r["T_utc"]): r for r in table("settle.tsv")}


def of(variant):
    return [r for r in rows if r["variant"] == variant]


def by_t(rs, value=lambda r: float(r["pnl_usd"])):
    sums = defaultdict(float)
    for r in rs:
        sums[r["T_utc"]] += value(r)
    return dict(sorted(sums.items()))


def word(sums):
    v = list(sums.values())
    n, total = len(v), sum(v)
    mean = total / n
    err = (sum((x - mean) ** 2 for x in v) / (n - 1) / n) ** 0.5
    return f"n {n} sum {total:.2f} without best T {total - max(v):.2f} mean {mean:.2f} mean-t*err {mean - T_48 * err:.2f}"


named = of("x8 base")
t = by_t(named)
print("named", word(t))
print("best T", max(t, key=t.get)[:16], f"{max(t.values()):.2f}", "| worst T", min(t, key=t.get)[:16], f"{min(t.values()):.2f}")
top = sorted((float(r["pnl_usd"]) for r in named), reverse=True)
low = sorted(top)
total = sum(top)
print(f"without best contract {total - top[0]:.2f}, without two best {total - top[0] - top[1]:.2f}, best two {top[0]:.2f} {top[1]:.2f}, worst two {low[0]:.2f} {low[1]:.2f}")

half = defaultdict(dict)
for k, v in t.items():
    half[f"{k[:4]} H{1 if k[5:7] <= '06' else 2}"][k] = v
for name, v in sorted(half.items()):
    contracts = [r for r in named if r["T_utc"] in v]
    print(f"half {name}: contracts {len(contracts)} T {len(v)} above {sum(x > 0 for x in v.values())} sum {sum(v.values()):.2f}")

peak = run = fall = 0.0
start = worst = ""
at = ""
for k, v in t.items():
    run += v
    if run >= peak:
        peak, at = run, k
    if peak - run > fall:
        fall, start, worst = peak - run, at, k
print(f"largest fall by T in order {fall:.2f} from {start[:10]} to {worst[:10]}")


def beyond(r):
    return float(r["up_beyond_usd"]) + float(r["dn_beyond_usd"])


thin = [r for r in named if beyond(r) < 5000]
thin_leg = [
    r
    for r in named
    if (float(r["up_filled"]) > 0 and float(r["up_beyond_usd"]) < 5000)
    or (float(r["dn_filled"]) > 0 and float(r["dn_beyond_usd"]) < 5000)
]
for label, rs in (("under 5000 $ beyond both limits together", thin), ("a filled leg under 5000 $ beyond", thin_leg)):
    keys = {(r["coin"], r["T_utc"]) for r in rs}
    rest = [r for r in named if (r["coin"], r["T_utc"]) not in keys]
    print(f"{label}: contracts {len(rs)} sum {sum(float(r['pnl_usd']) for r in rs):.2f}; the rest: {word(by_t(rest))}")
print("contracts with no fill", sum(float(r["up_filled"]) == 0 and float(r["dn_filled"]) == 0 for r in named))


def at_average(r):
    s = settle[(r["coin"], r["T_utc"])]
    qty = 500 / ((float(r["entry_long"]) + float(r["entry_short"])) / 2)
    gap = float(s["index_average"]) - float(s["settle_price"])
    return float(r["pnl_usd"]) + qty * gap * (float(r["dn_filled"]) - float(r["up_filled"]))


print("all settled at the index average:", word(by_t(named, at_average)))
gaps = [abs(float(s["diff_pct"])) for s in settle.values()]
print(f"block against average: no print at T {sum(s['named'].startswith('no print') for s in settle.values())}, over 0.3 % {sum(g > 0.3 for g in gaps)}, over 1 % {sum(g > 1 for g in gaps)}, max {max(gaps):.2f}")


def late(r):
    s = settle[(r["coin"], r["T_utc"])]
    return max(int(s["late_buy_s"]), int(s["late_sell_s"]))


for label, keep in (("on time", lambda x: x == 0), ("1-9 s late", lambda x: 1 <= x < 10), ("10-59 s", lambda x: 10 <= x < 60), ("60 s and more", lambda x: x >= 60)):
    rs = [r for r in named if keep(late(r))]
    print(f"entry {label}: contracts {len(rs)} sum {sum(float(r['pnl_usd']) for r in rs):.2f} {[r['coin'] for r in rs] if label == '60 s and more' else ''}")
clean = [r for r in named if late(r) == 0]
print("on-time entries only:", word(by_t(clean)))

for leg, variant in ((500, "x8 base"), (1000, "x8 leg1000")):
    rs = of(variant)
    total = sum(float(r["pnl_usd"]) for r in rs)
    stands = by_t(rs, lambda r: 2 * leg / LEVERAGE + float(r["need_usd"]))
    count = by_t(rs, lambda r: 1)
    capital = max(stands.values())
    print(
        f"leg {leg}: sum {total:.2f}, a month {total / MONTHS:.2f}, max contracts at one T {max(count.values()):.0f}, "
        f"capital {capital:.2f}, {100 * total / MONTHS / capital:.1f} % a month, max need {max(float(r['need_usd']) for r in rs):.2f}, "
        f"max against {max(float(r['against_pct']) for r in rs):.2f} %"
    )
