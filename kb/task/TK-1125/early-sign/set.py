# TK-1125 H-617, the SET column: the exit-split critic's composition (`exit-split-critic/q6.py`: 1 s life, size by the book, limit at
# the stop, the still line beside) over the pieces of the Rust reader (`early-pieces.tsv`, every price final). Reading stored tables only.
# usage: set.py <critic dir: lib.py sp.py> <work dir: {fj,od}.tsv pieces, {new,seen}/dump.tsv> <fj|od>
import sys, pickle, collections
sys.path.insert(0, sys.argv[1])
import sp
from lib import DAY
sp.S = sys.argv[2] + "/"
q = sys.argv[3]
A = sp.read(q)
L = [x for x in A if x["u"]["fine"]]
Q = "/data/tk1125/long-critic/"
F = {(x["g"], x["coin"], x["sd"], x["t"]): x for x in pickle.load(open(Q + f"full_{q}.pkl", "rb")) if not x["baby"]}
RO, _ = pickle.load(open(Q + f"roll_{q}.pkl", "rb"))
def line(x):
    z = F.get(x["k"])
    return bool(z and not z["live"] and x["sd"] > 0 and RO.get((x["coin"], x["u"]["tb"]), {}).get(240, (9,))[0] < .10)
N = [x for x in A if not x["u"]["fine"] and line(x)]
ids = {id(x) for x in N}
M = sorted(L + N, key=lambda x: (x["g"], x["t"], x["coin"]))
names = [n for n in L[0]["P"].raw]
def rule(long, short):
    def r(x):
        if id(x) in ids:
            return ("none", 1.0)
        if x["wait"] is None or x["wait"] > 1000:
            return None
        return (long if x["sd"] > 0 else short, x["scale"])
    return r
def out(o, base, mix):
    s = sp.stat(o)
    u = [z[2] for z in o]
    w = [v for v in u if v > 0]
    l = [v for v in u if v < 0]
    c = collections.Counter()
    for o1, way in ((o, 1), (base, -1)):
        for x, P, v in o1:
            c[x["coin"]] += way * v / 4
    own = collections.Counter()
    for x, P, v in o:
        own[x["coin"]] += v / 4
    a, b = sp.paired(o, base, q), sp.paired(o, mix, q)
    mo = collections.Counter()
    for x, P, v in o:
        mo[sp.month(x["t"])] += v / 4
    return (f"{s[0]:.0f}\t{s[1]:.1f}\t{s[3]:.1f}\t{(sum(w) / len(w)) / (-sum(l) / len(l)):.2f}\t{s[4]:.1f}\t{s[0] - sp.stat(base)[0]:+.0f}\t{a[0]:.0f}\t{a[1]:.0f}"
            f"\t{s[0] - sp.stat(mix)[0]:+.0f}\t{b[0]:.0f}\t{b[1]:.0f}\t{s[0] - sum(v for _, v in own.most_common(3)):.0f}\t{sum(c.values()) - sum(v for _, v in c.most_common(3)):+.0f}\t"
            + ",".join(f"{k}:{v:.1f}" for k, v in sorted(mo.items())))
base = sp.play(M, rule("none", "none"), "usual", True)
mix = sp.play(M, rule("mix limit", "mix limit"), "usual", True)
print("row\tpart_on\tusd\tfall\twon\twin_loss\tworst\tvs_none\tnone_lo\tnone_hi\tvs_mix\tmix_lo\tmix_hi\two3_row\two3_vs_none\tmonths")
for n in names:
    for on, (a, b) in (("both", (n, n)), ("long", (n, "none")), ("short", ("none", n))):
        if n == "none" and on != "both":
            continue
        o = sp.play(M, rule(a, b), "usual", True)
        print(f"{n}\t{on}\t{out(o, base, mix)}")
