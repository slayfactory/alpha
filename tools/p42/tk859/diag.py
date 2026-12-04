import json, sys
sys.path.insert(0, "/data/p42-tk858/code"); sys.path.insert(0, "/data/p42-tk859/code")
import numpy as np, lib858 as LB, var859 as V, lev
T = LB.load(); TT = {tr.i: tr for tr in T}
D = json.load(open("/data/p42-tk859/lev-all.json"))
ex = {"f5": {}, "f8": {}, "skip6": set(), "skip7": set()}
for v, i, L in [("flat3", 48, 9), ("t15_c5x2", 50, 10), ("flat2", 6, 11), ("base4", 291, 8), ("flat3", 411, 14), ("flat2", 379, 17), ("base4", 411, 14)]:
    tr = TT[i]
    fl = V.build(v, [tr], ex)[i]
    x = lev.Path(tr, fl)
    k = [r for r in D["runs"] if r["line"] == v and r["mm"] == "br" and r["mode"] == "cross" and r["L"] == L and r["per"] in ("ALL", "B") and r["dead"] and r["dead"]["i"] == i][0]
    d = k["dead"]
    e1 = tr.e1
    j = np.searchsorted(x.t, d["ms"], "left")
    mx = x.p[:j + 1].max()
    ov = [(t2.i, t2.sym, round((t2.entry_ms - x.e1ms)/1000), round((t2.last_ms - x.e1ms)/1000)) for t2 in T if t2.i != i and t2.entry_ms < d["ms"] and t2.last_ms > d["ms"]]
    print(v, L, tr.sym, i, "per", k["per"], "lots", len(tr.ent), "entries", [(f[0] - x.e1ms, round((f[2] / e1 - 1) * 100, 2)) for f in fl if f[5]],
          "kill dt s", (d["ms"] - x.e1ms) / 1000, "kill px %", round((x.p[j] / e1 - 1) * 100, 2), "max to kill %", round((mx / e1 - 1) * 100, 2),
          "stop fills", [(round((f[0] - x.e1ms) / 1000, 1), round((f[2] / e1 - 1) * 100, 2), round(f[3])) for f in fl if f[4] == "stop"],
          "eq", round(d["eq"], 1), "mm", round(d["mm"], 1), "overlap", ov)
    # prints around kill
    print("   prints around kill (s, %):", [(round((x.t[q] - d["ms"]) / 1000, 2), round((x.p[q] / e1 - 1) * 100, 2)) for q in range(max(j - 4, 0), min(j + 4, len(x.t)))])
