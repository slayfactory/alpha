import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, statistics as st
new, seen = pickle.load(open(sys.argv[1] + "/lots.pkl", "rb"))
RNG = {"new": (20485, 20665), "seen": (20727, 20805)}
def cell(v, c=3404, f=True): return [l for l in v if l["cell"] == c and (l["fine"] or not f)]
B = {n: grant(cell(v)) for n, v in (("new", new), ("seen", seen))}
print("== touch: lots whose price never went X beyond our price while held are dropped (X=0 is the reader's own rule, one step beyond)")
for n, b in B.items():
    for X in (0, 2, 5, 10, 20, 30, 50, 100):
        k = [l for l in b if -l["mae"] >= X]; print(n, X, "bps kept", len(k) / 4, "$", round(s(k)), "dropped R", round(st.mean([l["usd"] / 5 for l in b if -l["mae"] < X] or [0]), 2), "months", [round(x) for _, x in sorted(collections.Counter({m: s([l for l in k if month(l['t_out']) == m]) for m in {month(l['t_out']) for l in k}}).items())])
print("\n== late order: lots filled less than k ms after the order stood are lost; the rest unchanged")
for n, v in (("new", new), ("seen", seen)):
    for k in (0, 1, 2, 4, 8, 16):
        q = grant([l for l in cell(v) if l["t_in"] - l["to"] >= k]); print(n, "+%d ms" % k, len(q) / 4, round(s(q)), f"{100*s(q)/s(B[n]):.0f}% of 4 ms", "fall", round(fall(q)))
    b = B[n]
    for a, z in ((0, 1), (1, 2), (2, 3), (3, 5), (5, 10), (10, 100), (100, 1000), (1000, 10**9)):
        q = [l for l in b if a <= l["t_in"] - l["to"] < z]; print("  fill", a, "-", z, "ms after the order stood:", len(q) / 4, "lots", round(s(q)), "$ R", round(st.mean([l["usd"] / 5 for l in q] or [0]), 2))
print("\n== open mark: closed sum before each fill, less the worst open mark of every lot open then (each at its own worst: a bound)")
for n, v in (("new", new), ("seen", seen)):
    for f in (True, False):
        b = grant(cell(v, 3404, f)); out = []
        for g in GRIDS:
            x = sorted((l for l in b if l["g"] == g), key=lambda a: a["t_in"]); ex = sorted((l["t_out"], l["usd"]) for l in x)
            c = top = 0.0; i = 0; ddm = 0.0; wm = 0.0; mxn = (0, 0, 0); mxs = 0.0; run = []; 
            for l in x:
                while i < len(ex) and ex[i][0] <= l["t_in"]: c += ex[i][1]; top = max(top, c); i += 1
                op = [h for h in x if h["t_in"] <= l["t_in"] < h["t_out"]] if len(x) < 5000 else [l]
                mark = sum(min(h["mae"], 0) * h["size"] * 1e-4 - h["size"] * 4.9e-4 for h in op)
                mark = min(mark, sum(h["usd"] for h in op if h["usd"] < 0))
                ddm = max(ddm, top - c - mark); wm = min(wm, mark); mxn = max(mxn, (len(op), sum(h["sd"] > 0 for h in op), sum(h["sd"] < 0 for h in op))); mxs = max(mxs, sum(h["size"] for h in op))
            out.append((round(ddm, 1), round(wm, 1), mxn, round(mxs)))
        print(n, "fine" if f else "every", "fall by marks / worst open mark / most lots open (n, long, short) / most $ standing", out)
print("\n== worst lots, R of 5 $, and price past the stop")
for n, v in (("new", new), ("seen", seen)):
    for f in (True, False):
        b = [l for l in cell(v, 3404, f) if f or not l["fine"]]; r = sorted((l["usd"] / 5, l["coin"], str(dt(l["t_in"]))[:16], l["sd"], round(l["size"]), round(l["mae"] / 100, 1), round(l["blow"], 1), l["unk"], round(l["step"] * 100, 4), round(l["model"] * l["size"] * 1e-4, 1)) for l in b)
        eps = {}; 
        for q in r: eps.setdefault((q[1], q[2]), q)
        print(n, "fine" if f else "off the fine step", len(b) / 4, "lots; worse than -1.5/-2/-3/-5/-10 R, episodes:", [len({(q[1], q[2]) for q in r if q[0] < -k}) for k in (1.5, 2, 3, 5, 10)]); [print("   ", [q[0].__round__(1)] + list(q[1:])) for q in list(eps.values())[:6]]
        print("    MAE worst %", sorted(round(l["mae"] / 100, 1) for l in b)[:8], "largest blow %", sorted((round(l["blow"], 1) for l in b), reverse=True)[:8])
