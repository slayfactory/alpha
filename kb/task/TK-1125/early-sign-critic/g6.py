# (a) the lot cut whole when a sign finds it more than 1 % behind, against the same cut at a plain age; (b) the post-only sale at the best price so far in the set (exit-split-critic/q6.py's composition)
from g4 import *
def cutb(n, arm, lim=-100):
    def f(x):
        z = x["s"].get((n, arm)); return (z[1], sale(x, z[2], COST.get(n, 30))) if z and z[4] <= lim else None
    return f
def usd(o): return sum(z[2] for z in o) / 4
def band_(a, b): p = paired(a, b, q); return f"{usd(a)-usd(b):+.0f} [{p[0]:+.0f} .. {p[1]:+.0f}]"
print("(a) the whole lot cut at the sign when the last print is more than 1 % behind")
for bn, base in (("no part", whole), ("limit part", limit)):
    b0 = deal(L, base)
    for nm, f in [("turn 80 prints", cutb("turn 80 prints", 0)), ("turn 80 prints, 0.5 %", cutb("turn 80 prints", 0, -50)), ("turn 80 prints, 1.5 %", cutb("turn 80 prints", 0, -150))] + [(f"age {n}", cutb(f"age {n}", 0)) for n in (16, 32, 64, 125, 250, 500, 1000, 2000)]:
        u = {id(x): f(x) for x in L}; o = deal(L, lambda x: cut(base(x), *u[id(x)]) if u[id(x)] else base(x)); h = [x for x in L if u[id(x)]]
        print(f"  {bn:10} {nm:22} {usd(o):5.0f}/{own(o):.0f}  {band_(o, b0)} | {len(h)/4:.0f} lots a grid, dying {sum(x['dying'] for x in h)/max(1,len(h)):.0%}")
print("(b) the set: 1 s life, size by the book, limit at the stop, the still line beside")
A = read(q); by = {x["k"]: x for x in L}
import pickle
Q = "/data/tk1125/long-critic/"; F = {(x["g"], x["coin"], x["sd"], x["t"]): x for x in pickle.load(open(Q + f"full_{q}.pkl", "rb")) if not x["baby"]}; RO, _ = pickle.load(open(Q + f"roll_{q}.pkl", "rb"))
def line(x): z = F.get(x["k"]); return bool(z and not z["live"] and x["sd"] > 0 and RO.get((x["coin"], x["u"]["tb"]), {}).get(240, (9,))[0] < .10)
M = sorted([x for x in A if x["u"]["fine"]] + [x for x in A if not x["u"]["fine"] and line(x)], key=lambda x: (x["g"], x["t"], x["coin"]))
def play2(side, h=None, cap=500.0, both=0):
    o, held, g = [], [], None
    for x in M:
        fine = x["u"]["fine"]
        if both and x["sd"] != both: continue
        if fine and (x["wait"] is None or x["wait"] > 1000): continue
        row, k = (side(x), x["scale"]) if fine else ("none", 1.0)
        if x["g"] != g: held, g = [], x["g"]
        held = [y for y in held if y[0] > x["t"]]
        if sum(y[1] for y in held) + x["size"] * k > cap + 1e-9: continue
        P = [(t - x["t"], u / x["size"], v / u * 1e4) for t, u, v in pieces(x, row, "usual", True) if u > 1e-9]
        if h and fine and x["k"] in by: P = late(x, P, h(by[x["k"]]))
        P = [(x["t"] + t, s_ * k * x["size"], s_ * k * x["size"] * b * 1e-4) for t, s_, b in P if s_ > 1e-9]; held += [(t, u) for t, u, v in P]; o.append((x, P, sum(v for t, u, v in P)))
    return o
sh = lambda x: "none" if x["sd"] > 0 else "2.5% 2/3 stays"
mix = lambda x: "1.5R 1/2 stays" if x["sd"] > 0 else "2.5% 2/3 stays"; none = lambda x: "none"
for sd in (0, 1, -1):
    B = {"no part": play2(none, both=sd), "limit part": play2(mix, both=sd)}; print(" ", {0: "both", 1: "long", -1: "short"}[sd], " | ".join(f"{n} {usd(o):.0f}/{own(o):.0f}" for n, o in B.items()))
    for nm in ("sign turn 100ms sec, +2 %", "sign turn 50ms sec, +2 %", "sign turn 25ms sec, +2 %", "sign turn 100ms bars, +2 %", "sign turn 80 prints, +2 %", "age 500, best >= 2 %", "age 2000, best >= 2 %", "fixed stick/2 all stays", "fixed 2R all stays"):
        r = f"    {nm:28}"
        for n, sf in (("no part", none), ("limit part", mix)): o = play2(sf, ROW[nm], both=sd); r += f" | on {n} {usd(o):.0f}/{own(o):.0f} {band_(o, B[n])}"
        print(r)
print("  one deposit, the post-only sale on shorts only"); b0, b1, b2 = play2(none), play2(mix), play2(sh); print(f"    short part only {usd(b2):.0f}/{own(b2):.0f} less no part {band_(b2, b0)} less limit part {band_(b2, b1)}")
for nm in ("sign turn 100ms sec, +2 %", "sign turn 100ms bars, +2 %", "age 500, best >= 2 %", "fixed stick/2 all stays"):
    f = lambda x: ROW[nm](x) if x["sd"] < 0 else None
    for n, sf in (("short part, long whole", sh), ("limit part (mix)", mix)): o = play2(sf, f); print(f"    {nm:28} on {n:24} {usd(o):.0f}/{own(o):.0f} less no part {band_(o, b0)} less its base {band_(o, play2(sf))}")
