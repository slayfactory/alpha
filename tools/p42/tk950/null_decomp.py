# TK-950: random decision-frame P&L vs the base by setup class (why the random-entry null is high)
import sys, numpy as np
sys.path.insert(0, "/data/tk950/code")
import model3 as M3
M3.load("/data/tk950/out/f3", "/data/tk943/out/join.csv")
G = M3.G; S = G["S"]; dec = G["dec"]; li = M3.LATS.index(4)
for pr in ("A", "B"):
    for yr in ("2025", "2026"):
        acc = {}
        for si, s in enumerate(S):
            if s["yr"] != yr: continue
            r = np.where(dec == si)[0]
            if not len(r): continue
            v = np.nanmean(G["pnl"][pr][r, li])
            k = ("base-stop" if s["b_stop"] else "base-nonstop") + ("/touched" if s["tf"] else "/no-touch")
            a = acc.setdefault(k, [0, 0.0, 0.0]); a[0] += 1; a[1] += v; a[2] += s["b_net"]
        print(pr, yr, " | ".join(f"{k}: n {a[0]} random-frame {a[1]:+.0f} vs base {a[2]:+.0f}" for k, a in sorted(acc.items())))
