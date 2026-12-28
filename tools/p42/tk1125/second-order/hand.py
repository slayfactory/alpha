# Glue: TK-1125 H-632 (`kb/task/TK-1125/second-order.md`), the hand check of the ten largest second lots: runs on srv, finds each lot's
# stored order and prints the raw prints (`book second-orders --show`) that decide it, to be read against the lot by eye.
# usage: python3 hand.py <lots-4ms.tsv>
import csv
import subprocess
import sys

W, H = "/tmp/tk1125-so", "/tmp/tk1125-po"
BIN, TAPE = W + "/bin/alpha-wickentry", "/data/p42-tk599/tick-store"
RANGES = {
    "2026-02-01_2026-07-31": ("fj", "/data/tk1125/newdays/2026-02-01_2026-07-31", "2026-02-01", "2026-07-31", "list3-4.h.tsv"),
    "2026-10-01_2026-12-18": ("oct", "/data/tk1125/newdays/2026-10-01_2026-12-18-warm", "2026-10-01", "2026-12-18", "list1-4.h.tsv"),
}
CELL = {"A": "9201", "B": "9202", "C": "9203"}


def table(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t"))


def prints(rng, coin, lo, hi):
    name, ctx, frm, to, crossed = RANGES[rng]
    cmd = [BIN, "book", "second-orders", "--raw", f"{H}/{name}/run4b/p0", "--news", f"{H}/{name}/new4/sn/p0",
           "--raw-cell", "9101", "--news-cell", "7101", "--row", "9201:a", "--from", frm, "--to", to,
           "--crossed", f"{H}/{name}/{crossed}", "--ticks", ctx + "/ctx-db", "--tape", TAPE, "--threads", "1",
           "--out", W + "/show", "--show", f"{coin}:{lo}:{hi}"]
    out = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout
    return [(int(t), float(p), float(u)) for t, p, u, _ in (x.split("\t") for x in out.splitlines() if x[:1].isdigit())]


def first(rows, test):
    return next((r for r in rows if test(r)), None)


def shown(t0, r):
    return "none" if r is None else f"{r[0] - t0:+d}ms {r[1]:.6g} {r[2]:.0f}$"


lots = table(sys.argv[1])
seen, picked = set(), []
for way in (True, False):
    n = 0
    for x in sorted(lots, key=lambda x: float(x["pnl"]), reverse=way):
        key = (x["coin"], x["t_in_ms"])
        if key in seen or n == 5:
            continue
        seen.add(key)
        picked.append(x)
        n += 1

for x in picked:
    name = RANGES[x["range"]][0]
    cell, coin, sd = CELL[x["row"]], x["coin"], float(x["sd"])
    t_in, p_in, stop, t_out = int(x["t_in_ms"]), float(x["p_in"]), float(x["stop"]), int(x["t_out_ms"])
    t_arrive = int(x["t_arrive_ms"])
    d = f"{W}/{name}4/gen2/p{x['grid']}"
    order = next(o for o in table(d + "/blow-orders.tsv")
                 if o["cell"] == cell and o["coin"] == coin and o["gone"] == "filled" and abs(float(o["price"]) - p_in) < p_in * 1e-9)
    fate = next(s for s in table(d + "/second.tsv") if s["cell"] == cell and s["coin"] == coin and int(s["t_in_ms"]) == t_in)
    t_blow, t_bounce = int(order["t_blow_ms"]), int(order["t_bounce_ms"])
    ref, ext, e1 = float(order["ref_price"]), float(order["extreme"]), float(fate["first_extreme"])
    old = [o for o in table(f"{H}/{name}/run4b/p{x['grid']}/blow-orders.tsv")
           if o["cell"] == "9101" and o["coin"] == coin and int(o["t_blow_ms"]) == t_blow]
    ps = prints(x["range"], coin, t_blow - 3000, t_out + 200)
    far = min if sd > 0 else max
    before = [r for r in ps if r[0] <= t_blow - 1000]
    ext_print = first(ps, lambda r: r[0] >= t_blow and abs(r[1] - ext) < ext * 1e-9)
    seen_ext = far((r[1] for r in ps if t_blow <= r[0] <= t_bounce), default=float("nan"))
    bounce = first(ps, lambda r: ext_print and r[0] >= ext_print[0] and r[0] >= t_bounce - 5 and sd * (r[1] / ext - 1) >= 0.02 - 1e-12)
    fill = first(ps, lambda r: r[0] >= t_arrive and sd * (p_in - r[1]) > p_in * 1e-12)
    hit = first(ps, lambda r: r[0] >= t_in and r[0] < t_out and sd * (stop - r[1]) >= 0)
    out = [r for r in ps if r[0] == t_out]
    net = float(x["net"])
    implied = p_in * (1 + sd * (net + 0.00049))
    print(f"## {x['row']} grid {x['grid']} {coin} {'long' if sd > 0 else 'short'} {name} blow {t_blow} pnl {float(x['pnl']):+.2f} = net {100 * net:+.2f}% x {float(x['size']):.0f}$ -> {float(x['size']) * net:+.2f}")
    print(f"  first order: " + "; ".join(f"{o['gone']} price {o['price']} extreme {o['extreme']} gone {int(o['t_gone_ms']) - t_blow:+d}ms" for o in old[-1:]) + f"; second.tsv fate {fate['fate']} E1 {e1:.6g}")
    print(f"  ref {ref:.6g} (tape {before[-1][1] if before else float('nan'):.6g}); further extreme {ext:.6g} (tape to the bounce {seen_ext:.6g}), at {shown(t_blow, ext_print)}, beyond E1 by {100 * sd * (e1 - ext) / e1:.2f}%")
    print(f"  bounce 2%: {shown(t_blow, bounce)} (order's {t_bounce - t_blow:+d}ms); price {p_in:.6g} = extreme {'+' if sd > 0 else '-'} {100 * sd * (p_in / ext - 1):.3f}%; arrive {t_arrive - t_blow:+d}ms")
    print(f"  fill print: {shown(t_blow, fill)} (lot's {t_in - t_blow:+d}ms, {t_in - t_arrive}ms after arrival)")
    print(f"  stop {stop:.6g} = {100 * sd * (p_in - stop) / p_in:.2f}% (quarter of ref-extreme {25 * abs(ext - ref) / ref:.2f}%); first print at it {shown(t_blow, hit)}")
    print(f"  out {t_out - t_blow:+d}ms: tape {', '.join(f'{r[1]:.6g}' for r in out[:4]) or 'none'}; price implied by net (fees 0.049%) {implied:.6g}; 5$ at the stop = {5 / (sd * (p_in - stop) / p_in):.0f}$")
