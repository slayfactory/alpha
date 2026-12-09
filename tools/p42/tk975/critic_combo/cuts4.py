import json, sys
import numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import cuts as C
D = 1440
a = np.load("out/all.npy"); J = json.load(open("out/all.json"))
S, Y = np.array(J["sym"]), np.array(J["year"]); v0 = a[:, C.CI["var"]] == 0; a, S, Y = a[v0], S[v0], Y[v0]
col = lambda n: a[:, C.CI[n]]
d, m, kind, rk = col("d").astype(int), col("m"), col("kind").astype(int), col("rk")
nt = C.net(kind, col("g")); hot = col("pre15") >= 118.3
T = {2024: json.load(open("/data/tk-975/pool/traits24.json"))["month"], 0: json.load(open("/data/tk-975/pool/traits.json"))["month"]}
k0 = list(T[0].keys())[0]; print("month key sample", k0, str(T[0][k0])[:200])
vol, dep = np.full(len(a), -1), np.full(len(a), -1)
for i in range(len(a)):
    t = T[2024 if Y[i] == 2024 else 0]
    mo = C.CB.ym(m[i])
    r = t.get(mo, {}).get(S[i]) if mo in t else t.get(S[i], {}).get(mo)
    if r:
        vol[i] = r.get("vol", -1) if r.get("vol") is not None else -1
        dep[i] = r.get("depth", r.get("ami", -1)) if r.get("depth", r.get("ami")) is not None else -1
print("labelled vol", int((vol >= 0).sum()), "depth", int((dep >= 0).sum()), "of", len(a), "| depth codes", np.unique(dep, return_counts=True), "| vol codes", np.unique(vol, return_counts=True))
def row(lab, q):
    if q.sum() < 8:
        return f"| {lab} | {int(q.sum())} | — | | | |"
    lo, hi = C.boot(m[q] // D, nt[q])
    return f"| {lab} | {int(q.sum())} | {nt[q].mean():+.1f} [{lo:+.1f}; {hi:+.1f}] | {int((kind[q]==1).sum())} | {int((kind[q]==2).sum())} · {nt[q&(kind==2)].sum()*.05:+.0f} | {int((q&(kind==3)&(nt<=0)).sum())} · {nt[q&(kind==3)&(nt<=0)].sum()*.05:+.0f} |"
print("| set | n | net bps [95 %] | takes | stops n · $ | small losses n · $ |")
for y in (2024, 2025, 2026, 0):
    qy = (Y == y) if y else np.ones(len(Y), bool); yl = y or "pooled"
    for lab, q in (("ranks 1-30 hot", (rk <= 30) & hot), ("ranks 1-30 rest", (rk <= 30) & ~hot), ("ranks 31-100 hot", (rk > 30) & hot), ("ranks 31-100 rest", (rk > 30) & ~hot),
                   ("pool vol high, hot", (vol == 2) & hot), ("pool vol high, rest", (vol == 2) & ~hot), ("pool vol low/mid, hot", (vol >= 0) & (vol < 2) & hot), ("pool vol low/mid, rest", (vol >= 0) & (vol < 2) & ~hot),
                   ("pool deep, hot", (dep == 0) & hot), ("pool deep, rest", (dep == 0) & ~hot), ("pool mid/thin, hot", (dep > 0) & hot), ("pool mid/thin, rest", (dep > 0) & ~hot),
                   ("pool vol high & deep, hot", (vol == 2) & (dep == 0) & hot), ("pool vol high & deep, rest", (vol == 2) & (dep == 0) & ~hot),
                   ("pool vol high & deep, all", (vol == 2) & (dep == 0)), ("pool not (high & deep), hot", ~((vol == 2) & (dep == 0)) & hot)):
        print(row(f"{yl} {lab}", qy & q))
