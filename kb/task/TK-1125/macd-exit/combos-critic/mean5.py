# Critic check 3 (analysis only): a risk measure that is not one extreme - return / mean of the 5 largest in-day drawdowns - and its paired day-block band.
import sys, random, math, statistics as st
from collections import defaultdict
root, host = sys.argv[1], sys.argv[2]
PH = [0, 250, 500, 750]
N = {0: "OFF", 13: "C1b", 26: "C2b", 39: "C3b", 52: "C4b", 65: "C1d", 78: "C2d", 91: "C3d", 104: "C4d"}
D = {}
for p in PH:
    d = defaultdict(list)
    with open(f"{root}/combos-grid/{host}-p{p}/out/risk-days.tsv") as f:
        next(f)
        for ln in f:
            x = ln.split("\t")
            if int(x[0]) in N:
                d[int(x[0])].append((float(x[3]), float(x[6])))
    D[p] = d
n = 79
def stat(days):
    r = sum(e for e, _ in days)
    top = sorted((q for _, q in days), reverse=True)[:5]
    return r, sum(top) / 5
random.seed(7)
idxs = []
for _ in range(2000):
    ix = []
    while len(ix) < n:
        s = random.randrange(n); ix.extend((s + j) % n for j in range(5))
    idxs.append(ix[:n])
def q(v, a):
    v = sorted(v); return v[min(len(v) - 1, int(len(v) * a))]
o = [stat(D[p][0]) for p in PH]
print(host, "OFF ret / mean of 5 worst in-day dd:", round(st.median(a / b for a, b in o), 2), "mean5", round(st.median(b for _, b in o)))
for c in list(N)[1:]:
    v = [stat(D[p][c]) for p in PH]
    pt = st.median((a / b) / (x / y) for (a, b), (x, y) in zip(v, o))
    lr = []
    for ix in idxs:
        w = []
        for p in PH:
            a, b = stat([D[p][c][i] for i in ix]); x, y = stat([D[p][0][i] for i in ix])
            w.append(math.log((a / b) / (x / y)) if a > 0 and x > 0 else -9)
        lr.append(st.median(w))
    print(f"  {N[c]}: ratio {st.median(a/b for a,b in v):5.2f} mean5 {st.median(b for _,b in v):5.0f}  x OFF {pt:4.2f}  band {math.exp(q(lr,.05)):4.2f}x..{math.exp(q(lr,.95)):4.2f}x  P(>1) {sum(x>0 for x in lr)/len(lr):4.2f}")
