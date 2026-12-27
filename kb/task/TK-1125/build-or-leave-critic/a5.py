# Glue: reads the stored lots with their marks (a result table), a critic's check; no engine, page or later run is built on it
from bl import *
q = sys.argv[1]; A = read(q); F = [l for l in A if l["fine"]]; O_ = [l for l in A if not l["fine"]]; nh = lambda l: g(l, "newhi")
print(q, "live", show("", F), "| newhi known", sum(nh(l) is not None for l in F), "of", len(F))
for a, b in ((0, 1), (1, 4), (4, 8), (8, 12), (12, 16), (16, 20), (20, 73)):
    o = []
    for nm, S_ in (("list", F), ("outside", O_)):
        for sd in (-1, 1):
            v = [l for l in S_ if l["sd"] == sd and nh(l) is not None and a <= nh(l) < b]; m, x, y, n = band_r(v, 400); o.append(f"{nm} {'short' if sd < 0 else 'long'} {len(v):4d} {len({l['coin'] for l in v}):3d}c {n:3d}cd {total(v):+6.0f}$ R {m:+.2f} [{x:+.2f},{y:+.2f}] rr {rr(v):.2f}")
    print(f"{a:2d}-{b - 1:2d} h:", " | ".join(o))
print("grid: shorts refused at N renewed hours of 72 and more; the rest dealt; short twice nothing")
for N in (10, 12, 14, 16, 18, 20, 22, 24, 28):
    bad = lambda l: l["sd"] < 0 and nh(l) is not None and nh(l) >= N; v = [l for l in F if bad(l)]; c = collections.Counter()
    for l in v: c[l["coin"]] += l["usd"] / 4
    w = sorted(c.items(), key=lambda z: z[1]); print(f"N {N:2d}: {len(v):4d} lots {total(v):+6.1f} $ | ", show("", [l for l in F if not bad(l)]), "| worst", [(x, round(u)) for x, u in w[:3]], "best", [(x, round(u)) for x, u in w[-3:]])
bad = lambda l: l["sd"] < 0 and nh(l) is not None and nh(l) >= 16
c = collections.Counter()
for l in F: c[l["coin"]] += l["usd"]
top = {x for x, _ in c.most_common(3)}; print("without the best three:", show("live", [l for l in F if l["coin"] not in top])); print("   refused at 16:", show("", [l for l in F if l["coin"] not in top and not bad(l)]))
# the gain of the refusal by 3-day blocks
for N in (16, 20):
    x = grant(F); y = grant([l for l in F if not (l["sd"] < 0 and nh(l) is not None and nh(l) >= N)]); lo, hi = RNG[q]; b = collections.defaultdict(float)
    for l in y: b[(l["tb"] // DAY - lo) // 3] += l["usd"] / 4
    for l in x: b[(l["tb"] // DAY - lo) // 3] -= l["usd"] / 4
    k = [b[i] for i in range((hi - lo) // 3 + 1)]; rnd = random.Random(3); d = sorted(sum(rnd.choices(k, k=len(k))) for _ in range(3000)); print(f"gain at {N}: {sum(k):+.0f} [{d[75]:+.0f} .. {d[2925]:+.0f}]")
import datetime
print("SIRENUSDT")
seen = set()
for l in sorted((l for l in A if l["coin"] == "SIRENUSDT"), key=lambda l: l["tb"]):
    if (l["tb"], l["sd"]) in seen: continue
    seen.add((l["tb"], l["sd"])); v = [x for x in A if x["coin"] == "SIRENUSDT" and x["tb"] == l["tb"] and x["sd"] == l["sd"]]; m = l["m"]
    print(datetime.datetime.fromtimestamp(l["tb"] / 1000, datetime.timezone.utc).strftime("%m-%d %H:%M"), "S" if l["sd"] < 0 else "L", "fine" if l["fine"] else "out ", f"{sum(x['usd'] for x in v) / 4:+6.2f}", f"nh {m.get('newhi')} s24 {(m.get('s24') or 0):+.2f} p24 {(m.get('p24') or 0) * 100:+.0f}% p72 {(m.get('p72') or 0) * 100:+.0f}% oi24 {(m.get('oi24') or 0):+.0f}% r4 {(m.get('r4') or 0) * 100:.0f}%")
