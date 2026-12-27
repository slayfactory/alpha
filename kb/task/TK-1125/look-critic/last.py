# analysis of the stored lots only (no tape, no book)
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, random, statistics as st
new, seen = pickle.load(open(sys.argv[1] + "/lots.pkl", "rb")); RNG = {"new": (20485, 20665), "seen": (20727, 20805)}
bad = lambda l: l["coin"] == "BABYUSDT" and l["usd"] < -100
def cell(v, c=3404): return [l for l in v if l["cell"] == c and not bad(l)]
def diff(a, b, lo, hi, draws=2000):
    n = -(-(hi - lo + 1) // 3); A = [[0, 0.0, 0, 0.0] for _ in range(n)]
    for i, v in ((0, a), (2, b)):
        for l in v: x = A[(l["t_in"] // DAY - lo) // 3]; x[i] += 1; x[i + 1] += l["usd"] / 5
    f = lambda R: (sum(x[1] for x in R) / max(1, sum(x[0] for x in R)) - sum(x[3] for x in R) / max(1, sum(x[2] for x in R)))
    r = random.Random(1); q = sorted(f(r.choices(A, k=n)) for _ in range(draws)); return f"{f(A):+.2f} [{q[int(.025*draws)]:+.2f}..{q[int(.975*draws)]:+.2f}] {len(a)/4:.0f}/{len(b)/4:.0f}"
for n, v in (("new", new), ("seen", seen)):
    c = cell(v); lo, hi = RNG[n]; F = [l for l in c if l["fine"]]; O = [l for l in c if not l["fine"]]
    R = lambda q: round(st.mean(l["usd"] / 5 for l in q), 2)
    print(n, "R fine", R(F), "off", R(O), "| fine less off", diff(F, O, lo, hi), "(BABYUSDT's lot out)")
    print("  long less short", diff([l for l in F if l["sd"] > 0], [l for l in F if l["sd"] < 0], lo, hi), "| bounce within 10 ms less later", diff([l for l in F if l["tbn"] - l["tb"] < 10], [l for l in F if l["tbn"] - l["tb"] >= 10], lo, hi))
    print("  filled in the first ms less the rest", diff([l for l in F if l["t_in"] - l["to"] == 1], [l for l in F if l["t_in"] - l["to"] > 1], lo, hi), "| within 10 ms less later", diff([l for l in F if l["t_in"] - l["to"] < 10], [l for l in F if l["t_in"] - l["to"] >= 10], lo, hi))
    b = grant([l for l in c if l["fine"]]); T = s(b)
    for a, z in ((1, 5), (1, 9)): q = [l for l in b if a <= l["t_in"] - l["to"] < z]; print(f"  filled {a} - {z-1} ms after the order: {100*len(q)/len(b):.0f} of 100 lots, {100*s(q)/T:.0f} of 100 $")
    for nm, f in (("under 1.5 R loss", lambda r: r < -1.5),): q = [l for l in b if f(l["usd"] / 5)]; print("  losses past 1.5 R:", len(q) / 4, "lots", round(s(q)), "$; past 1.1 R:", sum(l["usd"] < -5.5 for l in b) / 4)
    g = [l for l in b if l["g"] == 0]; print("  grid 0: longest row of losers", max(len(x) for x in "".join("L" if l["usd"] <= 0 else "W" for l in sorted(g, key=lambda a: a["t_out"])).split("W")), "R sd", round(st.pstdev(l["usd"] / 5 for l in g), 2))
# a live test: the sum of n trades drawn by days, real edge as read / 0.55 / none -> how often the sum is below 0
b = [l for l in grant([l for l in cell(new) + cell(seen) if l["fine"]]) if l["g"] == 0]; D = collections.defaultdict(list); [D[l["t_in"] // DAY].append(l["usd"] / 5) for l in b]; D = list(D.values()); m = st.mean(x for d in D for x in d); r = random.Random(2)
for N in (50, 80, 110, 150, 200):
    out = []
    for keep in (1, .55, 0):
        neg = 0; low = []
        for _ in range(3000):
            t = []; 
            while len(t) < N: t += r.choice(D)
            cum = 0; mn = 0; 
            for x in t[:N]: cum += x - m * (1 - keep); mn = min(mn, cum)
            neg += cum < 0; low.append(mn)
        low.sort(); out.append(f"keep {keep}: below 0 in {100*neg/3000:.0f} of 100, lowest point at the middle / 95: {low[1500]:.0f} / {low[150]:.0f} R")
    print("test of", N, "trades |", " | ".join(out))
