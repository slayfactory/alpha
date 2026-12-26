# TK-1125: counts only (no $ is computed). Trades a month after the one 500 $ deposit a grid (recheck::grant), and blows of 5 %
# a month, over the stored files of the two runs. usage (on srv): python3 -I months.py <out dir> <from> <to>
# prints: trades <clock> <cell> <set> <side> <month|total> <trades a grid>  /  blows <month|total> <count>
import collections
import datetime
import glob
import sys

DAY = 86400000
GMT4 = 4 * 3600000
OUT = "LYNUSDT"
root, lo, hi = sys.argv[1], sys.argv[2], sys.argv[3]
epoch = datetime.date(1970, 1, 1)
first = (datetime.date.fromisoformat(lo) - epoch).days
last = (datetime.date.fromisoformat(hi) - epoch).days
end = (last + 1) * DAY - GMT4 - 1
GRIDS = (0, 500, 250, 750)


def table(path):
    with open(path) as f:
        head = f.readline().rstrip("\n").split("\t")
        for line in f:
            yield dict(zip(head, line.rstrip("\n").split("\t")))


def month(t):
    return datetime.datetime.fromtimestamp((t + GMT4) / 1000, datetime.timezone.utc).strftime("%Y-%m")


ticks = {}
for p in glob.glob(root + "/ctx-db/*/ticks.tsv"):
    with open(p) as f:
        for line in f:
            c = line.rstrip("\n").split("\t")
            if len(c) >= 3 and c[1].isdigit():
                ticks[(c[0], int(c[1]))] = float(c[2])

blows = set()
for g in GRIDS:
    for r in table(f"{root}/run/p{g}/blow-orders.tsv"):
        t = int(r["t_blow_ms"])
        if int(r["cell"]) == 1504 and r["coin"] != OUT and first <= t // DAY <= last:
            blows.add((r["coin"], r["sd"], t))
by = collections.Counter(month(min(t, end)) for _, _, t in blows)
for m in sorted(by):
    print("blows", m, by[m], sep="\t")
print("blows", "total", len(blows), sep="\t")

for clock, walk, runs, cell in (("usual", "walk.tsv", "run", 1504), ("one", "walk-news.tsv", "sn", 3404)):
    blow_of = {}
    for g in GRIDS:
        for r in table(f"{root}/{runs}/p{g}/blow-orders.tsv"):
            if r["gone"] == "filled" and int(r["cell"]) == cell:
                blow_of[(int(r["phase"]), r["job"], r["coin"], r["sd"], int(r["t_gone_ms"]))] = int(r["t_blow_ms"])
    lots = {}
    for r in table(f"{root}/{walk}"):
        if int(r["cell"]) != cell or r["coin"] == OUT:
            continue
        k = (int(r["phase"]), r["job"], r["coin"], r["sd"], int(r["t_in_ms"]))
        size, t_out = float(r["notional_usd"]), int(r["t_out_ms"])
        if k in lots:
            lots[k][0] += size
            lots[k][1] = max(lots[k][1], t_out)
        else:
            lots[k] = [size, t_out, float(r["p_in"])]
    live = []
    for k, (size, t_out, p_in) in lots.items():
        phase, _, coin, sd, t_in = k
        if not first <= t_in // DAY <= last:
            continue
        step = ticks.get((coin, blow_of[k] // DAY))
        live.append((phase, t_in, coin, int(sd), size, t_out, step is not None and step / p_in < 1e-4))
    for name, fine in (("fine", True), ("every", False)):
        held, phase, taken = [], None, []
        for x in sorted((x for x in live if x[6] or not fine), key=lambda x: (x[0], x[1], x[2])):
            if x[0] != phase:
                held, phase = [], x[0]
            held = [h for h in held if h[0] > x[1]]
            if sum(h[1] for h in held) + x[4] <= 500 + 1e-9:
                held.append((x[5], x[4]))
                taken.append(x)
        for side, keep in (("all", (1, -1)), ("long", (1,)), ("short", (-1,))):
            t = [x for x in taken if x[3] in keep]
            by = collections.Counter(month(min(x[5], end)) for x in t)
            for m in sorted(by):
                print("trades", clock, cell, name, side, m, by[m] / 4, sep="\t")
            print("trades", clock, cell, name, side, "total", len(t) / 4, sep="\t")
