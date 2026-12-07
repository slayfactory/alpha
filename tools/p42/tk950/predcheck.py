# TK-950: proxy-free check — does a fire precede the eat at the labelled lead? fire precision vs random decision frames
import pickle, json, sys, numpy as np
sys.path.insert(0, "/data/tk950/code")
fires = pickle.load(open(sys.argv[1], "rb"))
info = [json.loads(l) for l in open("/data/tk950/out/f3-events.jsonl")]
z = np.load("/data/tk950/out/f3.npz"); ev, tau, el = z["ev"], z["tau"], z["elig"]
import model3 as M3
M3.load("/data/tk950/out/f3", "/data/tk943/out/join.csv")
G = M3.G; dec = G["dec"]; S = G["S"]
def lead(j, t, key):
    T = info[j].get(key)
    return None if T is None else (T - t) / 1000
for (var, lab), out in fires:
    key = "t_eat01" if var == "b" else "t_eat10"
    lo, hi = (1.5, 2.5) if lab == "pt2" else (0, int(lab[1:]))
    for mode in ("W",):
        fq = out[mode].get(2, {})
        months = set(out[mode]["months"])
        for yr in ("2025", "2026"):
            rows = [r for si, r in fq.items() if S[si]["yr"] == yr]
            L = [lead(int(ev[r]), int(tau[r]), key) for r in rows]
            hit = np.mean([l is not None and lo < l <= hi for l in L]) if L else float("nan")
            any5 = np.mean([l is not None and 0 < l <= 10 for l in L]) if L else float("nan")
            pool = np.where((dec >= 0) & np.array([S[d]["yr"] == yr and S[d]["mo"] in months if d >= 0 else False for d in dec]))[0]
            use = np.ones(len(pool), bool)
            if var == "c":
                use = el[pool]
            pool = pool[use]
            Lp = np.array([(info[int(ev[r])].get(key) or -10**15) - int(tau[r]) for r in pool]) / 1000
            okp = Lp > 0
            base = np.mean((Lp > lo) & (Lp <= hi))
            print(f"{var} {lab} {yr} fires {len(rows)} | fire hit lead ({lo},{hi}] s {hit:.3f} vs random frame {base:.4f} (lift {hit / base if base else float('nan'):.1f}) | "
                  f"eat ≤ 10 s after fire {any5:.2f} | median lead of eaten fires {np.median([l for l in L if l is not None and l > 0]) if any(l is not None and l > 0 for l in L) else float('nan'):.1f} s")
