# the uses nobody priced, with one 500 $ deposit: whole exit by the price's place, a tighter stop, armed signs, a post-only sale; alone and on top of the limit part
from es import *
q = sys.argv[2]; L = signs(q); XS = {"fj": 37, "od": 47}[q]; print("==", R[q][0])
SG = ("turn 100ms sec", "turn 50ms sec", "turn 25ms sec", "turn 100ms bars", "turn 50ms bars", "turn 25ms bars", "zero 100ms bars", "zero 50ms bars", "zero 25ms bars", "turn 80 prints", "zero 80 prints", "touch")
LEV = ("fees", "entry", "-1/4 stop", "-1/2 stop")
def use(x, n, arm, how, k):
    """-> (ms, net) of a new exit of all that stands, or None"""
    z = x["s"].get((n, arm))
    if not z: return None
    if how == "sell": return (z[1], sale(x, z[2], COST[n])) if k[0] < z[4] <= k[1] else None
    if how == "stop":
        s_ = z[6][k]
        return (int(s_[0]), sale(x, s_[1], XS)) if s_ else None
ROWS = {}
for n in SG:
    for arm in range(5):
        if n == "touch" and arm == 0: continue
        for lo_, hi_, t in ((-1e9, 0, "behind"), (-100, 0, "behind by < 1 %"), (-50, 0, "behind by < 0.5 %"), (-1e9, -100, "behind by > 1 %"), (-1e9, 100, "below +1 %"), (-1e9, 1e9, "any place"), (100, 1e9, "above +1 %"), (150, 1e9, "above +1.5 %")): ROWS[(n, arm, "all sold", t)] = (n, arm, "sell", (lo_, hi_))
        for k in range(4): ROWS[(n, arm, "stop to", LEV[k])] = (n, arm, "stop", k)
        for sh in (1 / 3, .5): ROWS[(n, arm, "part %.2f" % sh, "market")] = (n, arm, "part", sh)
        for sh in (.5, 1): 
            for j, w in enumerate(("the quote", "the best so far")): ROWS[(n, arm, "post-only %.1f" % sh, w)] = (n, arm, "post", (sh, j))
def pieces2(x, r, base):
    n, arm, how, k = r; P = base(x); z = x["s"].get((n, arm))
    if not z: return P
    if how in ("sell", "stop"):
        u = use(x, n, arm, how, k); return cut(P, *u) if u else P
    t, b, sh = (z[1], sale(x, z[2], COST[n]), k) if how == "part" else (None, None, None)
    if how == "post":
        p = z[7][k[1]]
        if not p or p[1] < 0: return P
        t, b, sh = int(p[1]), p[0] - MAKE, min(k[0], p[2] / x["size"])
    a = [y for y in P[:-1] if y[0] <= t]; c = [y for y in P[:-1] if y[0] > t]; left = 1 - sum(y[1] for y in a); sh = min(sh, left); o = a + [(t, sh, b)]; left -= sh
    for y in c:
        w = min(y[1], left); left -= w; o.append((y[0], w, y[2]))
    return o + [(P[-1][0], left, P[-1][2])]
import json
out = {}
for bn, base in (("no part", whole), ("limit part", limit)):
    for sd in (0, 1, -1):
        M = [x for x in L if sd in (0, x["sd"])]; b = deal(M, base); s0 = sum(z[2] for z in b) / 4; f0 = own(b); print(bn, {0: "both", 1: "long", -1: "short"}[sd], f"{s0:.0f} / {f0:.0f}")
        for nm, r in ROWS.items():
            o = deal(M, lambda x: pieces2(x, r, base)); s_ = sum(z[2] for z in o) / 4; out["|".join(map(str, (bn, sd) + nm))] = (round(s_ - s0, 1), round(own(o) - f0, 1), round(s_, 1))
print("JSON " + json.dumps(out))
