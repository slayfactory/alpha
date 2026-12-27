# is it the sign or a further limit: the post-only sale at the best price so far, set by a sign / at a plain age / at the touch of the arm / as a fixed limit from the fill
from es import *
q = sys.argv[2]; L = signs(q); print("==", R[q][0])
AG = (0, 8, 32, 125, 250, 500, 1000, 2000, 4000, 8000, 16000)
def post(x, z, sh=1.0):
    p = z[7][1]
    return None if not p or p[1] < 0 else (int(p[1]), min(sh, p[2] / x["size"]), p[0] - MAKE)
def late(x, P, h):
    """what stands of the pieces P when the sale h = (t, share, bps) fills"""
    if h is None: return P
    t, sh, b = h; a = [y for y in P[:-1] if y[0] <= t]; c = [y for y in P[:-1] if y[0] > t]; left = 1 - sum(y[1] for y in a); sh = min(sh, left); o = a + [(t, sh, b)]; left -= sh
    for y in c: w = min(y[1], left); left -= w; o.append((y[0], w, y[2]))
    return o + [(P[-1][0], left, P[-1][2])]
def sign(n, arm):
    return lambda x: post(x, x["s"][(n, arm)]) if (n, arm) in x["s"] else None
def age(n, arm):
    def f(x):
        z = x["s"].get((f"age {n}", 0)); return post(x, z) if z and z[5] >= arm * 100 else None
    return f
def fixed(r):   # the first print of the limit's fill alone; all its fills: g8.py
    def f(x):
        n, P = x["P"][r]; return (P[0][0], P[0][1] / x["size"], P[0][2] / P[0][1] * 1e4) if n else None
    return f
ROW = {}
for n in ("turn 100ms sec", "turn 50ms sec", "turn 25ms sec", "turn 100ms bars", "zero 25ms bars", "turn 80 prints"):
    for a in (0, 3, 4): ROW[f"sign {n}, +{ARM[a]} %"] = sign(n, a)
for a in (1.5, 2):
    for n in AG: ROW[f"age {n}, best >= {a} %"] = age(n, a)
for a in (1, 2, 3, 4): ROW[f"touch +{ARM[a]} %"] = sign("touch", a)
for r in ("2.5% all stays", "3% all stays", "1.5R all stays", "2R all stays", "3R all stays", "stick/2 all stays", "stick/1 all stays"): ROW["fixed " + r] = fixed(r)
if __name__ == "__main__":
    for bn, base in (("no part", whole), ("limit part", limit)):
        B = {sd: deal([x for x in L if sd in (0, x["sd"])], base) for sd in (0, 1, -1)}; S0 = {sd: (sum(z[2] for z in b) / 4, own(b)) for sd, b in B.items()}
        print(f"-- on {bn}: " + " | ".join(f"{ {0:'both',1:'long',-1:'short'}[sd]} {a:.0f}/{b:.0f}" for sd, (a, b) in S0.items()) + "   (gain $, fall; share of dying / colour lots it fills)")
        for nm, f in ROW.items():
            H = {id(x): f(x) for x in L}; d = [x for x in L if x["dying"]]; c = [x for x in L if not x["dying"]]; row = ""
            for sd in (0, 1, -1):
                o = deal([x for x in L if sd in (0, x["sd"])], lambda x: late(x, base(x), H[id(x)])); s_, w = sum(z[2] for z in o) / 4, own(o); row += f" | {s_ - S0[sd][0]:+5.0f} {w - S0[sd][1]:+4.0f}"
            lv = sorted(H[id(x)][2] for x in L if H[id(x)]); print(f"{nm:30}{row} | {sum(H[id(x)] is not None for x in d)/len(d):4.0%} {sum(H[id(x)] is not None for x in c)/len(c):4.0%} | level median {lv[len(lv)//2]/100 if lv else 0:.1f} %")
