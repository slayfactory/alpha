import sys, numpy as np
sys.path.insert(0, "/data/p42-tk858/code"); sys.path.insert(0, "/data/p42-tk816/code")
import lib858 as L, s_model as S
MIN = 60000
T = L.load()
for tr in T:
    f5 = S.s5_force(tr)
    if f5:
        b, bi = S.sim(tr)
        print("S5", tr.i, tr.sym, "f5 +min", (f5 - tr.ent[0][0]) // MIN, "last base fill +min", (tr.exits[-1][0] - tr.ent[0][0]) // MIN, "flat3 stop", bi["stop"], "lots", bi["lots"], [ (k, (v[0]-tr.ent[0][0])//MIN) for k, v in tr.ent.items()])
    for c, kw in (("S1a", dict(mult=1.01)), ("S1b", dict(mult=1.0))):
        v, inf = S.sim(tr, reentry={"mult": kw["mult"], "win": 60 * MIN, "max_age": 10 ** 15})
        if inf["re"]:
            b, _ = S.sim(tr)
            print(c, tr.i, tr.sym, tr.kind, "base4 $3", round(tr.net * 3, 2) if hasattr(tr, "net") else "", "flat3 $3", round(b * 3, 2), "var $3", round(v * 3, 2), "lots", inf["lots"])
