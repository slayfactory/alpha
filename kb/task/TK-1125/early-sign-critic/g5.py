# the best new use against its controls: what it takes on dying and colour lots, paired 3-day bands, months, without its best coins, the parts of the gain
from g4 import *
import collections
T = [f"sign turn {n} sec, +2 %" for n in ("100ms", "50ms", "25ms")] + ["sign turn 100ms bars, +2 %"]; C = ["fixed stick/2 all stays", "fixed 2R all stays", "fixed 3% all stays", "age 500, best >= 2 %", "age 2000, best >= 2 %"]
def run(f, base, M=L): return deal(M, lambda x: late(x, base(x), f(x) if f else None))
def usd(o): return sum(z[2] for z in o) / 4
for bn, base in (("no part", whole), ("limit part", limit)):
    b0 = run(None, base); K = {c: run(ROW[c], base) for c in C}; print(f"-- on {bn} {usd(b0):.0f}/{own(b0):.0f}")
    for n in T:
        f = ROW[n]; o = run(f, base); v = [(x, sum(s_ * b for t, s_, b in late(x, base(x), f(x))) - sum(s_ * b for t, s_, b in base(x))) for x in L]; h = [(x, f(x)) for x in L if f(x)]; w = sorted(z[0] - x["s"][(n[5:].split(",")[0], 4)][0] for x, z in h)
        print(f"{n}: {usd(o):.0f}/{own(o):.0f}; every lot, $ a grid: dying {sum(d*x['size'] for x, d in v if x['dying'])/4e4:+.0f}, colour {sum(d*x['size'] for x, d in v if not x['dying'])/4e4:+.0f}; filled {len(h)/4:.0f} lots a grid, whole {sum(z[1] > .999 for x, z in h)/max(1,len(h)):.0%}, waits median {w[len(w)//2]/1000:.1f} s")
        a = paired(o, b0, q); print(f"   less the base {usd(o)-usd(b0):+.0f} [{a[0]:+.0f} .. {a[1]:+.0f}] | " + " | ".join(f"less {c} {usd(o)-usd(k):+.0f} [{(p:=paired(o, k, q))[0]:+.0f} .. {p[1]:+.0f}]" for c, k in K.items()))
        c = collections.Counter(); m = collections.Counter(); tr = collections.Counter()
        for y, s_ in ((o, 1), (b0, -1)):
            for x, P, u in y: c[x["coin"]] += s_ * u / 4; m[month(x["t"])] += s_ * u / 4; tr[x["k"]] += s_ * u / 4
        top = c.most_common(3); g = usd(o) - usd(b0); t10 = sum(v for k, v in tr.most_common(10)); print(f"   gain by month " + " ".join(f"{k[5:]} {v:+.0f}" for k, v in sorted(m.items())) + f" | without the best three coins {g - sum(v for k, v in top):+.0f} ({', '.join(k for k, v in top)}) | ten best lots {t10:+.0f} of {g:+.0f}")
        for sd in (1, -1):
            M = [x for x in L if x["sd"] == sd]; oo, bb = run(f, base, M), run(None, base, M); p = paired(oo, bb, q); print(f"   {'long' if sd > 0 else 'short'} {usd(oo):.0f}/{own(oo):.0f} less the base {usd(oo)-usd(bb):+.0f} [{p[0]:+.0f} .. {p[1]:+.0f}]")
