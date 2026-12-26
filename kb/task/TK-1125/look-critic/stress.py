# analysis of the stored lots and order rows only (no tape, no book)
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, glob
new, seen = pickle.load(open(sys.argv[1] + "/lots.pkl", "rb")); RNG = {"new": (20485, 20665), "seen": (20727, 20805)}
def cell(v, c=3404, f=True): return [l for l in v if l["cell"] == c and (l["fine"] or not f)]
def line(tag, b, n, key="usd"):
    T = s(b, key); lo, hi = bands(b, *RNG[n], key=key); m = collections.Counter()
    for l in b: m[month(min(l["t_out"], (RNG[n][1] + 1) * DAY - G4 - 1))] += l[key] / 4
    print(f"{n:4} {tag:54} {len(b)/4:7.1f} lots {T:6.0f} $ [{lo:.0f}..{hi:.0f}] {T/5:.0f} % R {T/max(1,len(b)/4)/5:.2f} fall {fall(b,key):.0f} months", [round(x) for _, x in sorted(m.items())])
for n, v in (("new", new), ("seen", seen)):
    c = cell(v)
    line("as read", grant(c), n)
    line("the worst of three prices", grant(c), n, "wusd")
    for d, k in ((5, 2), (6, 3), (8, 5)): line(f"floor {d} ms, worst of three prices", grant([l for l in c if l["t_in"] - l["to"] >= k]), n, "wusd")
    line("price went 5 bps beyond us at least, worst of three", grant([l for l in c if -l["mae"] >= 5]), n, "wusd")
    line("floor 6 ms + 5 bps beyond + worst of three", grant([l for l in c if l["t_in"] - l["to"] >= 3 and -l["mae"] >= 5]), n, "wusd")
    line("floor 8 ms + 5 bps beyond + worst of three", grant([l for l in c if l["t_in"] - l["to"] >= 5 and -l["mae"] >= 5]), n, "wusd")
    for sd, nm in ((1, "long alone"), (-1, "short alone")): line(nm, [l for l in grant(c) if l["sd"] == sd], n)
print("\n== what carried: R of parts, live fine lots before the deposit, new | seen (error by days; lots a grid)")
def cl(v):
    t = collections.defaultdict(list); [t[l["t_in"] // DAY].append(l["usd"] / 5) for l in v]; k = len(v)
    if k < 8: return "-"
    m = sum(map(sum, t.values())) / k; e = sum(sum(r - m for r in x) ** 2 for x in t.values()) ** .5 / k
    return f"{m:+.2f}+-{e:.2f} ({k/4:.0f})"
cuts = [("long", lambda l: l["sd"] > 0), ("short", lambda l: l["sd"] < 0)]
cuts += [(f"blow {a}-{z} %", lambda l, a=a, z=z: a <= l["blow"] < z) for a, z in ((5, 5.5), (5.5, 6.5), (6.5, 8), (8, 99))]
cuts += [(f"coin's day before {a}-{z} M$", lambda l, a=a, z=z: l["vol"] is not None and a * 1e6 <= l["vol"] < z * 1e6) for a, z in ((0, 20), (20, 70), (70, 200), (200, 850), (850, 1e9))]
cuts += [(f"fill {a}-{z} ms after the order", lambda l, a=a, z=z: a <= l["t_in"] - l["to"] < z) for a, z in ((1, 3), (3, 10), (10, 1000), (1000, 1e12))]
cuts += [(f"bounce {a}-{z} ms after the blow", lambda l, a=a, z=z: a <= l["tbn"] - l["tb"] < z) for a, z in ((0, 2), (2, 10), (10, 100), (100, 1e12))]
cuts += [(f"hour UTC {a}-{a+5}", lambda l, a=a: a <= l["t_in"] % DAY // 3600000 < a + 6) for a in (0, 6, 12, 18)]
cuts += [(f"step {a} - {z} %", lambda l, a=a, z=z: a <= l["step"] * 100 < z) for a, z in ((0, .001), (.001, .003), (.003, .01))]
for nm, f in cuts: print(f"{nm:34}", cl([l for l in cell(new) if f(l)]), "|", cl([l for l in cell(seen) if f(l)]))
W = collections.defaultdict(lambda: [0, 0])
for n, O in (("new", NEW), ("seen", SEEN)):
    tick = {}
    for p in glob.glob(O + "/ctx-db/*/ticks.tsv"):
        for q in open(p):
            c = q.split()
            if len(c) >= 3 and c[1].isdigit(): tick[(c[0], int(c[1]))] = float(c[2])
    for r in table(f"{O}/sn/p0/blow-orders.tsv"):
        t = int(r["t_blow_ms"]); d = t // DAY
        if r["cell"] == "3404" and r["coin"] != "LYNUSDT" and RNG[n][0] <= d <= RNG[n][1] and (r["coin"], d) in tick and tick[(r["coin"], d)] / float(r["extreme"]) < 1e-4:
            k = (d - RNG[n][0]) // 6; W[(n, k)][0] += 1; W[(n, k)][1] += r["gone"] == "filled"
print("\n6-day stretches, grid 0, fine step: fewest orders", sorted(x[0] for x in W.values())[:10], "fewest fills", sorted(x[1] for x in W.values())[:10], "of", len(W))
print("leverage at which 500 $ at the closed high dies (maintenance 2.5 / 5 % of 491 $ standing):")
for name, ddm in (("the worst path of Feb - Jul", 74.9), ("with a 30 % jump on a 376 $ short on top", 74.9 + 113), ("with a doubled price against a 376 $ short on top", 74.9 + 376)): print("  ", name, *(round(500 / (ddm + k * 491), 1) for k in (.025, .05)), "x")
