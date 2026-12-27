# the rows that matter on three prices of the exit; what a gain is made of (months, coins, ten best trades, last quarter); what 93 rows are worth on the usual ruler
from sp import *
q = sys.argv[2]; L = [x for x in read(q) if x["u"]["fine"]]; T = "none"; lo, hi = R[q][3:5]
print("==", R[q][0], "exits whose order came before the print's ms, %% of stops %.0f, of colour %.0f" % tuple(100 * sum(x["early"] for x in L if x["how"] == h) / sum(x["how"] == h for x in L) for h in ("4", "30")))
both = lambda a, b: (lambda x: a if x["sd"] > 0 else b); H = "2.5% 1/2 stays"; Z = "2.5% 2/3 stays"
ROWS = [("today", both(T, T)), ("third 2.5 %", both("2.5% 1/3 stays",) * 1 if 0 else both("2.5% 1/3 stays", "2.5% 1/3 stays")), ("half 2.5 %", both(H, H)), ("2/3 2.5 %", both(Z, Z)), ("mix", both("1.5R 1/2 stays", Z)), ("long today, short 2/3 2.5 %", both(T, Z)), ("long today, short all 2.5 %", both(T, "2.5% all stays")), ("long third 1.5R, short 2/3 2.5 %", both("1.5R 1/3 stays", Z)), ("2/3 third of stick", both("stick/3 2/3 stays",) * 1 if 0 else both("stick/3 2/3 stays", "stick/3 2/3 stays")), ("all at 2R", both("2R all stays", "2R all stays")), ("third at zero", both("Z1 1/3 stays", "Z1 1/3 stays"))]
rulers = ("print", "page", "mid", "usual"); B = {r: play(L, ROWS[0][1], r) for r in rulers}; HB = {r: play(L, ROWS[2][1], r) for r in rulers}
for nm, f in ROWS:
    O = {r: play(L, f, r) for r in rulers}; print(f"{nm:34}", " | ".join(f"{r} {stat(O[r])[0]:5.0f} / {stat(O[r])[1]:3.0f} / {five(O[r]):3.0f}" for r in rulers)); o = O["usual"]
    a, b = paired(o, HB["usual"], q), paired(O["mid"], B["mid"], q); d = lambda o1, o2: {k: sum(u for x, P, u in o1 if k == month(x["t"])) / 4 - sum(u for x, P, u in o2 if k == month(x["t"])) / 4 for k in sorted({month(x["t"]) for x, P, u in o1})}
    g = d(o, B["usual"]); coin = collections.Counter(); [coin.update({x["coin"]: s_ * u / 4}) for o1, s_ in ((o, 1), (B["usual"], -1)) for x, P, u in o1]; best = [c for c, _ in coin.most_common(3)]; tot = sum(coin.values()); cut = hi - (hi - lo + 1) // 4
    us = sorted((u for x, P, u in o), reverse=True); s_ = stat(o)[0]; w3 = collections.Counter(); [w3.update({x["coin"]: u / 4}) for x, P, u in o]
    print(f"     usual, less half {s_-stat(HB['usual'])[0]:+.0f} [{a[0]:.0f} .. {a[1]:.0f}] | mid, less today {stat(O['mid'])[0]-stat(B['mid'])[0]:+.0f} [{b[0]:.0f} .. {b[1]:.0f}] | less today by month", {k[2:]: round(v) for k, v in g.items()}, f"| without its 3 best coins {tot-sum(coin[c] for c in best):+.0f} {best} | the row itself: ten best trades {100*sum(us[:40])/4/s_:.0f} %, last quarter {100*sum(u for x,P,u in o if x['t']//DAY>cut)/4/s_:.0f} %, best month {100*max(sum(u for x,P,u in o if month(x['t'])==k)/4 for k in g)/s_:.0f} %, without 3 best coins {s_-sum(v for _,v in w3.most_common(3)):.0f}")
# 93 rows: each row's gain over today by stretches of 3 days; centred = nothing in it; how large the best of all looks then
names = [n for n in L[0]["P"].raw if "@" not in n and not n.startswith("Z0") and n != T]; m = -(-(hi - lo + 1) // 3); rnd = random.Random(3)
for sd in (0, 1, -1):
    def bl(n): 
        d = [0.0] * m; o = play(L, lambda x: n if sd in (0, x["sd"]) else None, "usual"); [d.__setitem__((x["t"] // DAY - lo) // 3, d[(x["t"] // DAY - lo) // 3] + u / 4) for x, P, u in o]; return d, stat(o)[1]
    b0, f0 = bl(T); G = {}; F = {}
    for n in names: v, f_ = bl(n); G[n] = [a - b for a, b in zip(v, b0)]; F[n] = f_ - f0
    sm = {n: sum(v) for n, v in G.items()}; se = {n: math.sqrt(sum((y - sm[n] / m) ** 2 for y in v) * m / (m - 1)) for n, v in G.items()}; key = [n for n in names if se[n] > 0]
    mx = []; one = []
    for _ in range(600):
        w = rnd.choices(range(m), k=m); z = {n: (sum(G[n][i] for i in w) - sm[n]) / se[n] for n in key}; mx.append(max(z.values())); one.append(z[Z])
    mx.sort(); one.sort(); top = sorted(key, key=lambda n: -sm[n] / se[n])[:5]
    print("side", sd, "rows", len(key), f"| above today in $ {sum(v>0 for v in sm.values())}, smaller fall {sum(v<0 for v in F.values())} | 95 % line: one row {one[570]:.2f} sigma, the best of all {mx[570]:.2f} | best rows", [(n, round(sm[n]), f"{sm[n]/se[n]:.2f} sigma", f"by chance {sum(v>=sm[n]/se[n] for v in mx)/6:.0f} %") for n in top], "| 2/3 at 2.5 %:", round(sm[Z]), f"{sm[Z]/se[Z]:.2f} sigma, alone {sum(v>=sm[Z]/se[Z] for v in one)/6:.0f} %, among all {sum(v>=sm[Z]/se[Z] for v in mx)/6:.0f} %")
    print("TAB", sd, "\t".join(f"{n}:{sm[n]:.1f}:{F[n]:.1f}" for n in key))
