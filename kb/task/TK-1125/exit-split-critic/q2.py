# question 2: the ms the first part's limit stands at (fill + N); the page's rows are + 8 (two flights of 4 ms)
from sp import *
q = sys.argv[2]; L = [x for x in read(q) if x["u"]["fine"]]; print("==", R[q][0])
for sd in (0, -1, 1):
    b = stat(play(L, lambda x: "none" if sd in (0, x["sd"]) else None, "usual")); print({0: "both", 1: "long", -1: "short"}[sd], "today %.0f / %.0f" % b[:2])
    for n in ("2.5% 1/2", "2.5% 2/3", "1.5R 1/2"):
        o = []
        for w in ("@4", "stays", "@9", "@12", "@16", "@24", "@50", "@100", "@250", "@1000"):
            r = play(L, lambda x: f"{n} {w}" if sd in (0, x["sd"]) else None, "usual"); z = stat(r); f = sum(any(p[1] for p in x["P"][f"{n} {w}"][1][:x["P"][f"{n} {w}"][0]]) for x, P, u in r) / len(r) * 100
            o.append(f"{'+8' if w == 'stays' else '+' + w[1:]}: {z[0]:.0f}/{z[1]:.0f} ({f:.0f}%)")
        print("  ", n, " | ".join(o))
