# TK-950 sensitivity (post-hoc, amendment 2 context): random-entry null restricted to the approach phase (frames before touch + 2 s)
import sys, pickle, numpy as np
sys.path.insert(0, "/data/tk950/code")
import model3 as M3
M3.load("/data/tk950/out/f3", "/data/tk943/out/join.csv")
G = M3.G; S = G["S"]; dec = G["dec"]; tau = G["tau"]; li = M3.LATS.index(4)
fires = pickle.load(open(sys.argv[1], "rb"))
rng = np.random.default_rng(9507)
for (var, lab), out in fires:
    if var == "c": continue
    _, use = M3.label(var, lab)
    fq = out["W"].get(2, {}); months = set(out["W"]["months"])
    for pr in ("A", "B"):
        cells = []
        for yr in ("2025", "2026"):
            fy = {si: r for si, r in fq.items() if S[si]["yr"] == yr and S[si]["mo"] in months}
            Sm = sum(G["pnl"][pr][r, li] for r in fy.values())
            pool = {}
            for r in np.where((dec >= 0) & use & G["hasP"])[0]:
                s = S[dec[r]]
                if s["yr"] != yr or s["mo"] not in months: continue
                if s["tf"] and tau[r] >= s["p_entry"] + 2000: continue
                pool.setdefault(int(dec[r]), []).append(r)
            keys = list(pool); n = len(fy)
            v = np.array([sum(G["pnl"][pr][pool[keys[i]][rng.integers(len(pool[keys[i]]))], li] for i in rng.choice(len(keys), n, replace=False)) for _ in range(2000)])
            pre = np.mean([tau[r] < S[si]["p_entry"] + 2000 or not S[si]["tf"] for si, r in fy.items()])
            cells.append(f"{yr}: model {Sm:+.0f} null-approach mean {v.mean():+.0f} p95 {np.percentile(v, 95):+.0f} pct {100 * (v < Sm).mean():.0f} (model fires in approach {pre:.0%})")
        print(var, lab, pr, " | ".join(cells))
