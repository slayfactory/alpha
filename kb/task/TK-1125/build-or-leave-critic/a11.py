# Glue: reads the page's stored stick table, a critic's check; no engine, page or later run is built on it
src = open("/data/tk1125/bol-critic/a9.py").read().split("P = lambda")[0]; src = src.replace('f("g240"), r["listed"] == "1"', 'f("g240"), f("oi_hold"), f("r4")'); exec(src)
Q = lambda k, up, br, oi, st=None: [(x[0], x[1], x[k]) for x in S_ if x[2] == up and x[k] is not None and x[7] is not None and x[3] is not None and (x[3] > 0) == br and (x[7] > 0) == oi and (st is None or x[8] is not None and (x[8] < .10) == st)]
for k, nm in ((5, "60 min"), (6, "240 min")):
    for br, n2 in ((True, "breakout"), (False, "inside")):
        for st, n3 in ((None, "all"), (True, "still coin")):
            for up, n1 in ((True, "rises"), (False, "falls")): print(q, nm, n2, n3, n1, "given back, OI fell less OI rose:", dif(Q(k, up, br, False, st), Q(k, up, br, True, st), 300))
