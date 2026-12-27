# February - July, stored live lots only (the near limit's lots are deleted): how often 500 $ hold two of them, the worst blow and the longest run with two at the extreme
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
L = [l for l in load(NEW, "sn", "walk-news.tsv", {3404}, 1504) if l["fine"] and not (l["coin"] == "BABYUSDT" and l["usd"] < -100)]; bk = lambda l: (l["g"], l["coin"], l["sd"], l["tb"])
print("lots of 250 $ and less", round(100 * sum(l["size"] <= 250 for l in L) / len(L)), "of 100; middle size", round(sorted(l["size"] for l in L)[len(L) // 2]))
for nm, v, cap in (("live", L, 500), ("live twice", L + L, 500), ("live twice, 1 000 $", L + L, 1000)):
    b = grant([dict(l) for l in v], cap); pos = collections.defaultdict(lambda: [0, 0.0, 0]); 
    for l in b: p = pos[bk(l)]; p[0] += 1; p[1] += l["usd"]; p[2] = max(p[2], l["t_out"])
    run = 0; worst = 0.0
    for g in GRIDS:
        r = 0; m = 0.0
        for k, p in sorted(((k, p) for k, p in pos.items() if k[0] == g), key=lambda x: x[1][2]): r, m = (r + 1, m + p[1]) if p[1] < 0 else (0, 0.0); run = max(run, r); worst = min(worst, m)
    print(nm, round(s(b)), "/", round(fall(b)), "blows", len(pos) / 4, "with both", sum(p[0] == 2 for p in pos.values()) / 4, "worst blow", round(min(p[1] for p in pos.values()), 1), "under -10 $", sum(p[1] < -10 for p in pos.values()) / 4, "longest run", run, round(worst))
