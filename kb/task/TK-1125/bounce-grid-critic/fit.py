# February - July: what a new blow of the 0.05 % limit is worth when the price only touched the extreme and when it turned between; by month and side (12 points), the page's table and the corrected touches
import csv, random, sys
rd = lambda p: {(r["set"], r["month"], r["side"]): r for r in csv.DictReader(open(p, encoding="utf-8"), delimiter="\t")}
B = sys.argv[1]; T = rd(B + "/bounce-grid-critic/near-new-late.tsv"); P = rd(B + "/bounce-grid/fj2/near.tsv")
for st in ("fine", "every"):
    K = [k for k in P if k[0] == st and k[1] not in ("all", "202608") and k[2] != "both"]
    pts = [(min(float(T[k]["within0.05"]), float(P[k]["lots0.05"])), float(P[k]["lots0.05"]), float(P[k]["usd0.05"])) for k in K]
    def fit(p):
        x = [a for a, _, _ in p]; y = [b - a for a, b, _ in p]; u = [c for _, _, c in p]; a = sum(i * i for i in x); b = sum(i * j for i, j in zip(x, y)); c = sum(j * j for j in y); m = sum(i * k for i, k in zip(x, u)); q = sum(j * k for j, k in zip(y, u)); d = a * c - b * b
        return ((m * c - q * b) / d, (a * q - b * m) / d) if d > 1e-6 else None
    A, C = fit(pts); t = sum(a for a, _, _ in pts); n = sum(b for _, b, _ in pts); u = sum(c for _, _, c in pts); r = random.Random(1); s = sorted(f[0] * t for f in (fit(r.choices(pts, k=len(pts))) for _ in range(2000)) if f)
    print(st, "touches", t, "of", n, "new lots; $ a touch %.1f, a turn between %.1f; touches hold %.0f [%.0f .. %.0f] of %.0f $; at the mean of a new lot %.0f $" % (A, C, A * t, s[50], s[-50], u, u / n * t))
