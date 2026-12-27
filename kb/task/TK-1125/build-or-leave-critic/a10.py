# Glue: reads the stored lots with their marks (a result table), a critic's check; no engine, page or later run is built on it
from bl import *
import datetime
q = sys.argv[1]; F = [l for l in read(q) if l["fine"]]; bad = lambda N: (lambda l: l["sd"] < 0 and g(l, "newhi") is not None and g(l, "newhi") >= N)
d_ = lambda t: datetime.datetime.fromtimestamp(t / 1000, datetime.timezone.utc).strftime("%m-%d")
for N in (16, 20):
    y = [l for l in F if not bad(N)(l)]; print(q, N, show("refused", y)); c = collections.Counter(); 
    for l in F:
        if bad(N)(l): c[l["coin"]] += l["usd"] / 4
    for x, _ in sorted(c.items(), key=lambda z: z[1])[:3]: print("   without", x, show("live", [l for l in F if l["coin"] != x]), "|", show("refused", [l for l in y if l["coin"] != x]))
# where the largest fall stands, a grid
for nm, v in (("live", F), ("refused at 16", [l for l in F if not bad(16)(l)])):
    for g0 in (0, 250, 500, 750):
        c = top = dd = 0; at = tt = None; w = None
        for l in sorted((l for l in grant(v) if l["g"] == g0), key=lambda l: l["t_out"]):
            c += l["usd"]
            if c > top: top, tt = c, l["t_out"]
            if top - c > dd: dd, w = top - c, (d_(tt) if tt else "-", d_(l["t_out"]))
        print("  ", nm, "grid", g0, round(dd, 1), w)
# assembly = the list + longs outside on still coins: the same lever
A = read(q); S2 = [l for l in A if l["fine"] or (l["sd"] > 0 and (g(l, "r4") or 9) < .10)]
print(show("list + longs outside on still coins (r4 < 10 %)", S2)); print(show("  no short at 16 h", [l for l in S2 if not bad(16)(l)])); print(show("  shorts half at 16 h", [dict(l, size=l["size"] / 2, usd=l["usd"] / 2) if bad(16)(l) else l for l in S2]))
print(show("list + every contract's shorts beyond on still coins out", [l for l in A if l["fine"] or l["sd"] > 0]))
