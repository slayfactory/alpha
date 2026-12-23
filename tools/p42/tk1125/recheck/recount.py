# Glue: TK-1125 PS-1508, a second path for the reader's sums of chosen cells from the stored walk and day file; a check, no number rests on it.
# python3 -I recount.py /data/tk1125/recheck/walk.tsv /data/tk1125/blow-elsewhere/days.tsv 1700 1723 1728
"""Sum R a grid (every lot) and one 500 $ deposit, fine step and every contract. Charge: per day-volume band over cell 1700."""
import csv
import math
import sys

walk, days_path, cells = sys.argv[1], sys.argv[2], [int(c) for c in sys.argv[3:]]
days = {}
with open(days_path) as f:
    for r in csv.DictReader(f, delimiter="\t"):
        days.setdefault((r["sym"], int(r["day"])), (float(r["usd"]), int(r["step_e8"])))
rows = {c: [] for c in cells + [1700]}
with open(walk) as f:
    for r in csv.DictReader(f, delimiter="\t"):
        c = int(r["cell"])
        if c in rows and r["coin"] != "LYNUSDT":
            rows[c].append(r)


def band(u):
    return 5 if u is None else sum(u >= x for x in (5e6, 20e6, 70e6, 850e6))


def known(r):
    if r["status"] == "walked":
        return float(r["real_net_bps"])
    return float(r["net_bps"]) if r["status"] in ("maker", "zero_leg") else None


def vol(r):
    # the fill's day stands in for the blow's: they differ only across midnight
    d = int(r["t_in_ms"]) // 86_400_000
    v = days.get((r["coin"], d - 1))
    return v[0] if v else None


def quarter(v):
    v = sorted(v)
    n = math.ceil(len(v) / 4)
    return sum(v[-n:]) / n if n else 0.0


gaps = {}
for r in rows[1700]:
    if known(r) is not None:
        gaps.setdefault(band(vol(r)), []).append(float(r["net_bps"]) - known(r))
every = quarter([x for v in gaps.values() for x in v])
gaps = {b: quarter(v) for b, v in gaps.items()}


def lot(r):
    w = known(r)
    bps = w if w is not None else float(r["net_bps"]) - gaps.get(band(vol(r)), every)
    if w is not None and r["own_px"] and r["real_px"]:
        bps += int(r["sd"]) * (float(r["own_px"]) - float(r["real_px"])) / float(r["p_in"]) * 1e4
    d = int(r["t_in_ms"]) // 86_400_000
    v = days.get((r["coin"], d)) or days.get((r["coin"], d - 1))
    fine = v is not None and v[1] / 1e8 / float(r["p_in"]) < 1e-4
    size = float(r["notional_usd"])
    return {"phase": int(r["phase"]), "t": int(r["t_in_ms"]), "out": int(r["t_out_ms"]), "coin": r["coin"], "size": size, "usd": bps * size / 1e4, "fine": fine}


def book(lots):
    total, held, phase, dd = 0.0, [], None, {}
    taken = []
    for x in sorted(lots, key=lambda x: (x["phase"], x["t"], x["coin"])):
        if x["phase"] != phase:
            held, phase = [], x["phase"]
        held = [h for h in held if h[0] > x["t"]]
        if sum(h[1] for h in held) + x["size"] <= 500 + 1e-9:
            held.append((x["out"], x["size"]))
            taken.append(x)
    total = sum(x["usd"] for x in taken) / 4
    for p in (0, 250, 500, 750):
        cum = top = fall = 0.0
        for x in sorted((x for x in taken if x["phase"] == p), key=lambda x: x["out"]):
            cum += x["usd"]
            top = max(top, cum)
            fall = max(fall, top - cum)
        dd[p] = fall
    return total, sum(dd.values()) / 4, len(taken) / 4


for c in cells:
    # a lot that left in parts has a row a part: the sizes and $ add up, it is gone with the last part
    one = {}
    for r in rows[c]:
        x = lot(r)
        k = (x["phase"], x["coin"], r["sd"], x["t"], r["pos"])
        if k in one:
            y = one[k]
            y["size"], y["usd"], y["out"] = y["size"] + x["size"], y["usd"] + x["usd"], max(y["out"], x["out"])
        else:
            one[k] = x
    lots = list(one.values())
    for name, v in (("all", lots), ("fine", [x for x in lots if x["fine"]])):
        usd, fall, n = book(v)
        print(f"cell {c} {name}: lots {len(v) / 4:.2f} sum_r {sum(x['usd'] for x in v) / 20:.4f} | book usd {usd:.4f} dd {fall:.4f} trades {n:.2f}")
