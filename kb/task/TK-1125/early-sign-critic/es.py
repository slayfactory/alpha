# the signs of every fine lot (critic-dump.patch: SIGN_DUMP) beside the exit split's pieces; a sale = the order's print, 2 steps, the mean walk past them (model), the fee
import sys
from sp import *
D = "/dev/shm/tk1125-esign/"; FEE = 4.9; MAKE = 2.8; ARM = (0, .5, 1, 1.5, 2)
# the walk past the print and 2 steps, bps: the page's gates per sign at two thirds (feb | seen); a stop's = the stored stops' mean
COST = {"turn 100ms sec": 14, "turn 100ms bars": 14.5, "turn 50ms sec": 14, "turn 50ms bars": 15, "turn 25ms sec": 14, "turn 25ms bars": 15, "zero 50ms bars": 17, "zero 25ms bars": 17.5, "zero 100ms bars": 17, "turn 250ms": 14, "zero 250ms": 8, "touch": 31, "turn 5 prints": 31, "zero 5 prints": 35, "turn 20 prints": 32, "zero 20 prints": 39, "turn 80 prints": 30, "zero 80 prints": 32}
def x_net(x): return x["u"]["own"]
def signs(q):
    """the lots of sp.read with x["s"][(sign, arm)] = the sign's record and x["age"][ms] = a plain sale at that age"""
    L = {x["k"]: x for x in read(q) if x["u"]["fine"]}; cur = None; miss = 0
    for line in open(D + "sign-" + q + ".tsv"):
        c = line.rstrip("\n").split("\t")
        if c[0] == "L":
            cur = L.get((int(c[1]), c[2], int(c[3]), int(c[4])))
            if cur is None: miss += 1; continue
            cur.update(s={}, stored=float(c[12]), dying=c[9] == "1", open=int(c[10]), out=int(c[11]), net=x_net(cur), r=abs(float(c[7]) / float(c[6]) - 1) * 1e4, st2=2 * float(c[8]) / float(c[6]) * 1e4)
        elif cur is not None:
            f = lambda z: None if z == "-" else [float(v) for v in z.split(":")]
            cur["s"][(c[1], int(c[2]))] = (int(c[3]), int(c[4]), float(c[5]), float(c[6]), float(c[7]), float(c[8]), [f(z) for z in c[9:13]], [f(z) for z in c[13:15]])
    L = sorted((x for x in L.values() if "s" in x), key=lambda x: (x["g"], x["t"], x["coin"])); assert miss == 0, miss
    return L
def sale(x, px, cost): return px - x["st2"] - cost - FEE
def own(o):
    f = []
    for g in GRIDS:
        c = top = dd = 0.0
        for t, v in sorted((p[0], p[2]) for x, P, u in o if x["g"] == g for p in P):
            c += v
            if c > top: top = c
            elif top - c > dd: dd = top - c
        f.append(dd)
    return sum(f) / 4
def deal(L, f, cap=500.0):
    """f(lot) -> [(ms after the fill, share, net bps)]; one deposit a grid"""
    o, held, g = [], [], None
    for x in L:
        if x["g"] != g: held, g = [], x["g"]
        held = [h for h in held if h[0] > x["t"]]
        if sum(h[1] for h in held) + x["size"] > cap + 1e-9: continue
        P = [(x["t"] + t, s_ * x["size"], s_ * x["size"] * b * 1e-4) for t, s_, b in f(x) if s_ > 1e-9]; held += [(t, u) for t, u, v in P]; o.append((x, P, sum(v for t, u, v in P)))
    return o
def whole(x): return [(x["out"], 1.0, x["net"])]
def limit(x, row=None):
    """the limit part's pieces: [(ms, share, bps)], the rest last"""
    n, P = x["P"][row or ("1.5R 1/2 stays" if x["sd"] > 0 else "2.5% 2/3 stays")]; o = [(t, u / x["size"], v / u * 1e4) for t, u, v, a in P[:n]]; return o + [(x["out"], 1 - sum(z[1] for z in o), x["net"])]
def cut(P, t, b):
    """the pieces P with all that still stands at t sold there at b"""
    if t is None: return P
    k = [z for z in P[:-1] if z[0] < t]; return k + [(t, 1 - sum(z[1] for z in k), b)]
