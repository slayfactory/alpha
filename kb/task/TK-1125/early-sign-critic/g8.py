# the second fixed limit at half the stick with ALL its fills (g4.py's `fixed` takes the first print alone): the live list and the set; the order = what the first part leaves
from g4 import *
src = open(sys.argv[1] + "/g6.py").read(); a = src.index('A = read(q); by ='); b = src.index('sh = lambda x:'); exec(src[a:b])
def usd(o): return sum(z[2] for z in o) / 4
def room(x, part): return 1.0 if not part else 0.5 if x["sd"] > 0 else 1 / 3
def second(x, P, r, first_only):
    """the pieces P (the first part's fills, then the rest) with the second limit's own fills beside them, in time order (a tie: the first part)"""
    n, Q = x["P"]["stick/2 all stays"]; S = [(t, u / x["size"], v / u * 1e4) for t, u, v, a in Q[:n]]
    if first_only: S = S[:1]
    left, out = 1.0, []
    for t, k, s_, bps in sorted([(t, 0, s_, b) for t, s_, b in P[:-1]] + [(t, 1, s_, b) for t, s_, b in S]):
        take = min(s_, left, r) if k else min(s_, left)
        if k: r -= take
        if take > 1e-12: out.append((t, take, bps)); left -= take
    return out + [(P[-1][0], left, P[-1][2])]
def row(base, f, M=L): return deal(M, lambda x: f(x, base(x)))
def band_(a, b): p = paired(a, b, q); return f"{usd(a) - usd(b):+.0f} [{p[0]:+.0f} .. {p[1]:+.0f}]"
def show(o): return f"{usd(o):.2f}/{own(o):.2f}"
print("live list")
for sd in (0, 1, -1):
    M_ = [x for x in L if sd in (0, x["sd"])]; b0, bl = deal(M_, whole), deal(M_, limit); sg = deal(M_, lambda x: late(x, limit(x), ROW["sign turn 100ms sec, +2 %"](x)))
    print(" ", {0: "both", 1: "long", -1: "short"}[sd], f"no part {show(b0)} | limit part {show(bl)} | with the sign {show(sg)}")
    for bn, base, part, ref in (("no part", whole, False, b0), ("limit part", limit, True, bl)):
        for nm, one in (("first print", True), ("all fills", False)):
            o = row(base, lambda x, P: second(x, P, room(x, part), one), M_)
            print(f"    on {bn:10} {nm:11} {show(o)} less base {band_(o, ref)}" + (f" less the sign's row {band_(o, sg)}" if part else ""))
# the set: the same lever inside g6.py's composition (play2)
print("the set")
for sd in (0, 1, -1):
    for bn, sf, part in (("no part", none := (lambda x: "none"), False), ("limit part", mix := (lambda x: "1.5R 1/2 stays" if x["sd"] > 0 else "2.5% 2/3 stays"), True)):
        base = play2(sf, both=sd); line_ = f"  { {0: 'both', 1: 'long', -1: 'short'}[sd]:5} on {bn:10} base {show(base)}"
        for nm, one in (("first print", True), ("all fills", False)):
            late_ = late
            late = lambda x, P, h: second(x, P, room(x, part), one)
            o = play2(sf, lambda x: None, both=sd); late = late_
            line_ += f" | {nm} {show(o)} {band_(o, base)}"
        print(line_)
