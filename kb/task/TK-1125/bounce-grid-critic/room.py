# October - 18 December, stored lots: what the deposit does to two limits a blow, and what one real order book of ours would do; the late order; who fills first
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle
lots, orders = pickle.load(open(sys.argv[1] + "/od.pkl", "rb")); bk = lambda l: (l["g"], l["coin"], l["sd"], l["tb"])
L, N = ([l for l in lots if l["cell"] == c and l["fine"]] for c in (1504, 1731)); lk = {bk(l): l for l in L}; nk = {bk(l): l for l in N}
two = [k for k in lk if k in nk]; print("blows both limits fill", len(two) / 4, "| near first", sum(nk[k]["t_in"] < lk[k]["t_in"] for k in two) / 4, "same ms", sum(nk[k]["t_in"] == lk[k]["t_in"] for k in two) / 4, "| size of both together over 500 $:", sum(nk[k]["size"] + lk[k]["size"] > 500 for k in two) / 4, "| ms between them, quarters", [sorted(lk[k]["t_in"] - nk[k]["t_in"] for k in two)[int(len(two) * x)] for x in (.25, .5, .75, .9)])
print("  same exit", sum(nk[k]["t_out"] == lk[k]["t_out"] for k in two) / 4, "| near stopped and live not", round(sum(nk[k]["usd"] < 0 < lk[k]["usd"] for k in two) / 4, 1))
b = grant([dict(l, leg=0) for l in L] + [dict(l, leg=1) for l in N]); t = collections.defaultdict(set); [t[bk(l)].add(l["leg"]) for l in b]
c = collections.Counter("both" if len(v) == 2 else "near only" if v == {1} else "live only" for v in t.values()); print("live + 0.1 short in 500 $, blows by what stands:", {k: v / 4 for k, v in c.items()})
for nm in ("both", "near only", "live only"):
    v = [l for l in b if ("both" if len(t[bk(l)]) == 2 else "near only" if t[bk(l)] == {1} else "live only") == nm]; print("   ", nm, round(s(v)), "$, near", round(s([l for l in v if l["leg"]])), "live", round(s([l for l in v if not l["leg"]])))
def forced(v, cap):  # an order in the book fills whether there is room or not: the blow is asked before both go out; no room for both = only the near one goes
    out, held, g = [], [], None; by = collections.defaultdict(list); [by[bk(l)].append(l) for l in v]
    for k in sorted(by, key=lambda k: (k[0], min(l["t_in"] for l in by[k]))):
        if k[0] != g: held, g = [], k[0]
        x = sorted(by[k], key=lambda l: -l["leg"]); t0 = min(l["t_in"] for l in x); held = [h for h in held if h[0] > t0]; room = cap + 1e-9 - sum(h[1] for h in held); want = 2 * x[0]["size"] if len(x) == 1 else sum(l["size"] for l in x)
        x = x if want <= room else [l for l in x if l["leg"]] if x[0]["leg"] and x[0]["size"] <= room else []
        for l in x: held.append((l["t_out"], l["size"])); out.append(l)
    return out
for cap in (500, 1000):
    a = forced([dict(l, leg=0) for l in L] + [dict(l, leg=1) for l in N], cap); z = forced([dict(l, leg=0) for l in L] + [dict(l, leg=1, tb=l["tb"]) for l in L], cap); print(f"both sent only when {cap} $ hold both, else the near one alone: near + live {s(a):.0f} / {fall(a):.0f}, live + live {s(z):.0f} / {fall(z):.0f}")
print("the plain near limit", round(s(grant(N))), round(fall(grant(N))), "| with 10 $ of risk a blow, size cut to 500 $:", *(f"{nm} {s(x):.0f} / {fall(x):.0f}" for nm, x in (("live", grant([dict(l, size=min(500, 2 * l['size']), usd=l['usd'] * min(500, 2 * l['size']) / l['size']) for l in L])), ("near", grant([dict(l, size=min(500, 2 * l['size']), usd=l['usd'] * min(500, 2 * l['size']) / l['size']) for l in N])))))
