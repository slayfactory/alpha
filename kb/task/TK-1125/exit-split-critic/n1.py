# question 4: what 93 rows are worth - does a row's gain over today on February - July say anything of October - December (the page's own tables, print price)
import csv, os, random
D = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "exit-split")
T = {n: list(csv.DictReader(open(os.path.join(D, n + "-4ms.tsv")), delimiter="\t")) for n in ("feb-jul", "oct-dec")}
def rk(v): o = sorted(range(len(v)), key=lambda i: v[i]); r = [0] * len(v); [r.__setitem__(i, k) for k, i in enumerate(o)]; return r
def rho(a, b): a, b = rk(a), rk(b); n = len(a); return 1 - 6 * sum((x - y) ** 2 for x, y in zip(a, b)) / (n * (n * n - 1))
print("sides and books:", sorted({(r["book"], r["side"]) for r in T["feb-jul"]}))
for bk in ("live", "LS"):
    for sd in sorted({r["side"] for r in T["feb-jul"]}):
        A, B = ({r["row"]: r for r in T[n] if r["book"] == bk and r["side"] == sd} for n in T); ks = [k for k in A if k in B and k != "none"]
        if len(ks) < 20: continue
        g = lambda X, k, c: float(X[k][c]) - (float(X["none"][c]) if c in ("fall", "fall5") else 0)
        a, b = [g(A, k, "vs_none") for k in ks], [g(B, k, "vs_none") for k in ks]; fa, fb = [g(A, k, "fall") for k in ks], [g(B, k, "fall") for k in ks]; f5a, f5b = [g(A, k, "fall5") for k in ks], [g(B, k, "fall5") for k in ks]
        both = [k for k in ks if g(A, k, "fall") < 0 and g(B, k, "fall") < 0]; free = [k for k in both if g(A, k, "vs_none") > -.05 * float(A["none"]["usd"]) and g(B, k, "vs_none") > -.05 * float(B["none"]["usd"])]
        sure = [k for k in ks if float(A[k]["none5"]) > 0 and float(B[k]["none5"]) > 0]
        top = sorted(ks, key=lambda k: g(A, k, "fall"))[:10]
        print(f"{bk:5}{sd:6} rows {len(ks)} | $ less today: above 0 in {sum(x>0 for x in a)} and {sum(x>0 for x in b)}, both {sum(x>0 and y>0 for x,y in zip(a,b))}, band above 0 on both {len(sure)} | rank across ranges $ {rho(a,b):+.2f} fall {rho(fa,fb):+.2f} five deepest {rho(f5a,f5b):+.2f} | fall smaller in {sum(x<0 for x in fa)} and {sum(x<0 for x in fb)}, both {len(both)}, of them within 5 % of today's $ on both {len(free)}: {free[:9]}")
        print("        ten least falls of Feb-Jul, their fall less today's on Oct-Dec:", [(k, round(g(A, k, "fall")), round(g(B, k, "fall"))) for k in top])
