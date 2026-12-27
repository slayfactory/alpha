# stored lots only: the late cancel, the draws at random, the mechanism, the overlap with the take
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, random, statistics as st
d = pickle.load(open(sys.argv[1] + "/d.pkl", "rb")); RNG = {"new": (20485, 20665), "seen": (20727, 20805)}
def cl(v):
    if len(v) < 8: return f"- n{len(v)/4:.0f}"
    t = collections.defaultdict(list); [t[l["t_in"] // DAY].append(l["usd"] / 5) for l in v]; k = len(v); m = sum(map(sum, t.values())) / k
    e = sum(sum(r - m for r in x) ** 2 for x in t.values()) ** .5 / k; return f"{m:+.2f}+-{e:.2f} n{k/4:.0f} {s(v):+.0f}$"
def F(n, f=True): return [l for l in d[n][0] if l["fine"] or not f]
def row(v, key="usd"): b = grant(v); return f"{s(b,key):6.0f} $ fall {fall(b,key):4.0f} minus {s([l for l in b if l[key] < 0], key):6.0f} n {len(b)/4:.0f}"
print("== cancel: turned later than 10 ms, kept if filled within w ms after the arrival (the page: w = 10, cancel sent 10 ms after the send)")
for n in ("new", "seen"):
    for f in (True, False):
        for w in (0, 1, 2, 4, 6, 8, 10, 15, 20, 30, 40, 60, 100, 300): print(n, "fine " if f else "every", f"w {w:4}", row([l for l in F(n, f) if l["delay"] <= 10 or l["wait"] <= w]))
print("slow turns by the wait after the arrival, ms")
for n in ("new", "seen"):
    for f in (True, False): print(n, "fine " if f else "every", " | ".join(f"{a}-{z}: {cl([l for l in grant(F(n, f)) if l['delay'] > 10 and a <= l['wait'] <= z])}" for a, z in ((1, 1), (2, 5), (6, 10), (11, 15), (16, 20), (21, 30), (31, 100), (101, 10**9))))
print("fast turns the same")
for n in ("new", "seen"): print(n, "fine ", " | ".join(f"{a}-{z}: {cl([l for l in grant(F(n)) if l['delay'] <= 10 and a <= l['wait'] <= z])}" for a, z in ((1, 1), (2, 5), (6, 10), (11, 30), (31, 100), (101, 10**9))))
print("cancel late at random: nothing extra in 60, +2 ms in 20, +5 in 12, +10 in 5, +30 in 3 of 100 (invented)")
r = random.Random(1)
for n in ("new", "seen"):
    x = []
    for _ in range(60):
        lt = {}
        def late(l):
            k = (l["coin"], l["sd"], l["tb"]);
            if k not in lt: lt[k] = r.choices((0, 2, 5, 10, 30), (60, 20, 12, 5, 3))[0]
            return lt[k]
        b = grant([l for l in F(n) if l["delay"] <= 10 or l["wait"] <= 10 + late(l)]); x.append((s(b), fall(b), s([l for l in b if l["usd"] < 0])))
    print(n, "middle $", round(st.median(a[0] for a in x)), "fall", round(st.median(a[1] for a in x)), "minus", round(st.median(a[2] for a in x)))
print("\n== chance: as many sticks dropped at random as Z drops: from all of live's lots / from those Z could drop by wait > 10; and the clock from the blow that drops as many")
def sticks(v):
    o = collections.defaultdict(list); [o[(l["coin"], l["sd"], l["tb"])].append(l) for l in v]; return list(o.values())
for n in ("new", "seen"):
    for f in (True, False):
        b = grant(F(n, f)); z = [l for l in b if l["delay"] <= 10 or l["wait"] <= 10]; need = len(b) - len(z); me = (s(z), fall(z), s([l for l in z if l["usd"] < 0]))
        for nm, pool in (("any lot", b), ("a lot filled later than 10 ms", [l for l in b if l["wait"] > 10])):
            sk = sticks(pool); res = []; base = {id(l) for l in b}
            for _ in range(300 if f else 120):
                r.shuffle(sk); out = set(); c = 0
                for x in sk:
                    if c >= need: break
                    out |= {id(l) for l in x}; c += len(x)
                k = [l for l in b if id(l) not in out]; res.append((s(k), fall(k), s([l for l in k if l["usd"] < 0])))
            m = [st.median(x[i] for x in res) for i in range(3)]
            print(n, "fine " if f else "every", nm, f"| Z {me[0]:.0f}/{me[1]:.0f}/{me[2]:.0f}, random middle {m[0]:.0f}/{m[1]:.0f}/{m[2]:.0f}; Z better in", *(f"{100*sum((me[i]>x[i]) if i!=1 else (me[i]<x[i]) for x in res)/len(res):.0f}" for i in range(3)), "of 100 ($, fall, minuses)")
        c = sorted(l["since"] for l in b)[len(z) - 1]; k = [l for l in b if l["since"] <= c]; print("      a clock of", c, "ms from the blow drops as many:", f"{s(k):.0f}/{fall(k):.0f}/{s([l for l in k if l['usd']<0]):.0f} ({len(k)/4:.0f} lots)", "same lots dropped", round(100 * len([l for l in b if l["since"] > c and not (l["delay"] <= 10 or l["wait"] <= 10)]) / max(1, need)), "of 100")
print("\n== mechanism: R fast | slow by price step, day volume, month; every contract")
B = [("step under 0.01 %", lambda l: l["fine"]), ("step 0.01-0.02", lambda l: 1e-4 <= l["step"] < 2e-4), ("0.02-0.05", lambda l: 2e-4 <= l["step"] < 5e-4), ("0.05 and up", lambda l: l["step"] >= 5e-4)]
B += [(f"coarse, day before {a}-{z} M$", lambda l, a=a, z=z: not l["fine"] and l["vol"] is not None and a * 1e6 <= l["vol"] < z * 1e6) for a, z in ((0, 5), (5, 20), (20, 70), (70, 1e9))]
B += [(f"fine, day before {a}-{z} M$", lambda l, a=a, z=z: l["fine"] and l["vol"] is not None and a * 1e6 <= l["vol"] < z * 1e6) for a, z in ((0, 20), (20, 70), (70, 1e9))]
for n in ("new", "seen"):
    a = [l for l in d[n][0]]
    for nm, g in B: v = [l for l in a if g(l)]; fa = [l for l in v if l["delay"] <= 10]; print(n, f"{nm:28} fast {cl(fa)} | slow {cl([l for l in v if l['delay'] > 10])} | fast share {len(fa)/max(1,len(v)):.2f}")
    co = [l for l in a if not l["fine"]]
    for m in sorted({month(l["t_in"]) for l in co}): print(n, "coarse", m, "fast", cl([l for l in co if month(l["t_in"]) == m and l["delay"] <= 10]), "| slow", cl([l for l in co if month(l["t_in"]) == m and l["delay"] > 10]))
    sl = [l for l in co if l["delay"] > 10]; dd = collections.Counter(); [dd.update({l["t_in"] // DAY: l["usd"] / 4}) for l in sl]
    print(n, "coarse slow, best days", [(str(dt(k * DAY).date()), round(x)) for k, x in dd.most_common(4)], "sum", round(sum(dd.values()))); top = {k for k, _ in dd.most_common(1)}
    for nm, w in (("without the slow lots' best day", lambda l: l["t_in"] // DAY not in top), ("without 4 December", lambda l: l["t_in"] // DAY != 20791)): print("    ", nm, "coarse fast", cl([l for l in co if l["delay"] <= 10 and w(l)]), "| slow", cl([l for l in sl if w(l)]))
print("\n== with the take: whose lots it mends")
for n in ("new", "seen"):
    b = grant(F(n)); z = lambda l: l["delay"] <= 10 or l["wait"] <= 10
    for nm, v in (("Z keeps", [l for l in b if z(l)]), ("Z drops", [l for l in b if not z(l)])): print(n, nm, len(v) / 4, "lots, takes", sum(l["take"] is not None for l in v) / 4, "| $ without / with the take", round(s(v)), round(s(v, "tusd")), "| minuses", round(s([l for l in v if l["usd"] < 0])), round(s([l for l in v if l["tusd"] < 0], "tusd")), "| best move over 2.5 % and a loss:", sum(l["mfe"] >= 250 and l["usd"] < 0 for l in v) / 4)
    for nm, g in (("live + take", lambda l: True), ("Z + take", z), ("1 s + take", lambda l: l["since"] <= 1004), ("Z + 1 s + take", lambda l: z(l) and l["since"] <= 1004), ("50 ms + take", lambda l: l["since"] <= 50), ("Z + 50 ms + take", lambda l: z(l) and l["since"] <= 50)): print("    ", nm, row([l for l in F(n) if g(l)], "tusd"))
