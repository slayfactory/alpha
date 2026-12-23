# Glue: TK-1125 PS-1510 C, the lots of one cell in two stored passes beside each other: every column of fills.tsv but ep / pos / lot.
# A lot that went is shown with the blows of its coin and side in the minute before it (blow-orders.tsv of the new pass); a new lot with its
# R (rr-lots.tsv) and exit kind. Computes nothing else.  usage: diff.py OLD_DIR NEW_DIR CELL OUT.tsv
import collections
import csv
import datetime
import sys

old, new, cell, out = sys.argv[1:5]
DROP = {"ep", "pos", "lot"}
GRIDS = ["0", "500", "250", "750"]


def rows(path):
    with open(path) as f:
        return [r for r in csv.DictReader(f, delimiter="\t") if r.get("cell", cell) == cell]


def key(r):
    return tuple(sorted((k, v) for k, v in r.items() if k not in DROP))


def when(ms):
    return datetime.datetime.utcfromtimestamp(int(ms) / 1000).strftime("%m-%d %H:%M:%S.%f")[:-3]


lines = []
for g in GRIDS:
    a, b = rows(f"{old}/p{g}/fills.tsv"), rows(f"{new}/p{g}/fills.tsv")
    have = collections.Counter(map(key, b))
    had = collections.Counter(map(key, a))
    gone, came = [], []
    for r in a:
        if have[key(r)] > 0:
            have[key(r)] -= 1
        else:
            gone.append(r)
    for r in b:
        if had[key(r)] > 0:
            had[key(r)] -= 1
        else:
            came.append(r)
    orders = rows(f"{new}/p{g}/blow-orders.tsv")
    rr = {(r["coin"], r["sd"], r["t_in_ms"]): r for r in rows(f"{new}/p{g}/rr-lots.tsv")}
    old_rr = {(r["coin"], r["sd"], r["t_in_ms"]): r for r in rows(f"{old}/p{g}/rr-lots.tsv")}
    old_orders = rows(f"{old}/p{g}/blow-orders.tsv")
    for what, lots, table, books in (("gone", gone, old_rr, old_orders), ("new", came, rr, orders)):
        for r in lots:
            k = (r["coin"], r["sd"], r["t_in_ms"])
            own = [o for o in books if o["coin"] == r["coin"] and o["sd"] == r["sd"] and o["t_gone_ms"] == r["t_in_ms"]]
            t_blow = int(own[0]["t_blow_ms"]) if own else int(r["t_in_ms"])
            before = [o for o in orders if o["coin"] == r["coin"] and o["sd"] == r["sd"] and 0 < t_blow - int(o["t_blow_ms"]) <= 60_000]
            lines.append({
                "grid": g, "what": what, "coin": r["coin"], "sd": r["sd"], "t_in_utc": when(r["t_in_ms"]), "t_in_ms": r["t_in_ms"],
                "blow_pct": own[0]["blow_pct"] if own else "", "r": table.get(k, {}).get("net_r", ""), "how": r["how"],
                "net_usd_model": r["net_usd"], "blows_in_the_minute_before": ";".join(when(o["t_blow_ms"]) for o in before),
            })
    print(f"grid {g}: old {len(a)} new {len(b)} same {len(a) - len(gone)} gone {len(gone)} came {len(came)}")
head = ["grid", "what", "coin", "sd", "t_in_utc", "t_in_ms", "blow_pct", "r", "how", "net_usd_model", "blows_in_the_minute_before"]
with open(out, "w", newline="") as f:
    w = csv.DictWriter(f, head, delimiter="\t", lineterminator="\n")
    w.writeheader()
    w.writerows(lines)
