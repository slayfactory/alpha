# question 5: the limit part's fall on October - December, 38 and 40 - the part's $ counted when the lot closes, or at the part's own ms
import sys
from sp import *
q = sys.argv[2]; L = [x for x in read(q) if x["u"]["fine"]]
def own(o):
    f = []
    for g in GRIDS:
        c = top = dd = 0.0
        for t, v in sorted((p[0], p[2]) for x, P, u in o if x["g"] == g for p in P): c += v; top = max(top, c); dd = max(dd, top - c)
        f.append(dd)
    return sum(f) / 4
for nm, a, b in (("no part", "none", "none"), ("third 2.5 %", "2.5% 1/3 stays", "2.5% 1/3 stays"), ("half 2.5 %", "2.5% 1/2 stays", "2.5% 1/2 stays"), ("two thirds", "2.5% 2/3 stays", "2.5% 2/3 stays"), ("mix", "1.5R 1/2 stays", "2.5% 2/3 stays")):
    o = play(L, lambda x: a if x["sd"] > 0 else b, "usual"); print(R[q][0], f"{nm:12} $ {stat(o)[0]:.1f} fall when the lot closes {stat(o)[1]:.2f}, at the part's own ms {own(o):.2f}")
