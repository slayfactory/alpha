# Glue: reads the page's stored stick table, a critic's check; no engine, page or later run is built on it
import sys, random, collections; sys.path.insert(0, "/data/tk1125/early-sign-critic")
from lib import table
q = sys.argv[1]; LO, last = {"fj": (0, 20665), "od": (1, 20805)}[q]; S_ = []
for r in table("/data/tk1125/build-or-leave/out/sticks.tsv"):
    if int(r["range"]) != LO or int(r["t_ms"]) // 86400000 > last: continue
    f = lambda k: float(r[k]) if r[k] not in ("", "-", "NaN", "nan") else None
    S_.append((r["sym"], int(r["t_ms"]) // 86400000, r["sd"] == "-1", f("beyond4"), f("beyond24"), f("g60"), f("g240"), r["listed"] == "1"))
import numpy as np
def med(v): return float(np.median(v))
def dif(a, b, n=400):
    c = collections.defaultdict(lambda: ([], []))
    for k, v in ((0, a), (1, b)):
        for x in v: c[x[:2]][k].append(x[2])
    p = list(c.values()); rnd = random.Random(2); o = []
    for _ in range(n):
        d = rnd.choices(p, k=len(p)); o.append(med([y for x in d for y in x[0]]) - med([y for x in d for y in x[1]]))
    o.sort(); return f"{med([x[2] for x in a]):.3f} ({len(a)}) less {med([x[2] for x in b]):.3f} ({len(b)}) = {med([x[2] for x in a]) - med([x[2] for x in b]):+.3f} [{o[int(n * .025)]:+.3f}, {o[int(n * .975)]:+.3f}]"
P = lambda k, up, br, e=3: [(x[0], x[1], x[k]) for x in S_ if x[2] == up and x[k] is not None and x[e] is not None and (br is None or (x[e] > 0) == br)]
for k, nm in ((5, "60 min"), (6, "240 min")):
    for br, n2 in ((True, "breakout"), (False, "inside")): print(q, nm, n2, "given back, falls less rises:", dif(P(k, False, br), P(k, True, br)))
    for up, n2 in ((True, "rises"), (False, "falls")): print(q, nm, n2, "breakout less inside:", dif(P(k, up, True), P(k, up, False)))
    print(q, nm, "breakout of 24 h, falls less rises:", dif(P(k, False, True, 4), P(k, True, True, 4)))
