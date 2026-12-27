# does a sign know anything: against a plain sale at the same age and the same place of the price (every lot still open at that age)
from es import *
q = sys.argv[2]; L = signs(q); print("==", R[q][0]); AG = [0, 8, 16, 32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000, 32000]; W = (-1e9, -200, -100, -50, -25, 0, 25, 50, 100, 150, 200, 300, 400, 1e9)
import bisect
wb = lambda w: bisect.bisect(W, w); ab = lambda t: max(0, bisect.bisect(AG, t * 1.42) - 1)
C = collections.defaultdict(list)
for x in L:
    for i, a in enumerate(AG):
        z = x["s"].get((f"age {a}", 0))
        if z: C[(x["sd"], i, wb(z[4]))].append((x["dying"], sale(x, z[2], 20) - x["net"])); C[(x["sd"], i, None)].append((x["dying"], sale(x, z[2], 20) - x["net"]))
m = lambda v, k: sum(z[k] for z in v) / len(v)
for n in ("turn 250ms", "turn 100ms sec", "turn 50ms sec", "turn 25ms sec", "turn 100ms bars", "turn 50ms bars", "turn 25ms bars", "zero 100ms bars", "zero 50ms bars", "zero 25ms bars", "turn 5 prints", "turn 20 prints", "zero 20 prints", "turn 80 prints", "zero 80 prints", "give back a half after +1 %", "give back a half after +1.5 %"):
    for arm in (0, 2, 3):
        v = [(x, x["s"][(n, arm)]) for x in L if (n, arm) in x["s"]]
        if len(v) < 40: continue
        A = []; 
        for x, z in v:
            c1 = C.get((x["sd"], ab(z[0]), None)); c2 = C.get((x["sd"], ab(z[0]), wb(z[4])))
            if c1 and c2 and len(c2) >= 8: A.append((x["dying"], sale(x, z[2], 20) - x["net"], m(c1, 0), m(c1, 1), m(c2, 0), m(c2, 1), (x["t"] // DAY - R[q][3]) // 3))
        if not A: continue
        d = collections.defaultdict(lambda: [0.0, 0]); [d[a[6]].__setitem__(slice(None), [d[a[6]][0] + a[1] - a[5], d[a[6]][1] + 1]) for a in A]; ks = list(d); rnd = random.Random(1); bt = []
        for _ in range(1000): w = rnd.choices(ks, k=len(ks)); bt.append(sum(d[k][0] for k in w) / sum(d[k][1] for k in w))
        bt.sort(); print(f"{n:28} after +{ARM[arm]} % lots {len(A)/4:5.0f} | die later: at the sign {100*m(A,0):.0f} %, same age {100*m(A,2):.0f}, same age and price {100*m(A,4):.0f} | a sale less holding, bps: the sign {m(A,1):+.0f}, same age {m(A,3):+.0f}, same age and price {m(A,5):+.0f} | the sign's own {m(A,1)-m(A,5):+.0f} [{bt[25]:.0f} .. {bt[975]:.0f}]")
