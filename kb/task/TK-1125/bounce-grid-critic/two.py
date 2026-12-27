# the second limit, the bands, the coins (October - 18 December, usual clock) and what the stored live rows of February - July say of steps, first ms and refusals
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle
lots, orders = pickle.load(open(sys.argv[1] + "/od.pkl", "rb")); bk = lambda l: (l["g"], l["coin"], l["sd"], l["tb"])
C = {c: [l for l in lots if l["cell"] == c and l["fine"]] for c in (1504, 1731, 1732)}; q = lambda v: "[%.0f .. %.0f]" % (sorted(v)[int(len(v) * .025)], sorted(v)[int(len(v) * .975)])
def band(a, b, unit, all_=None):
    t = collections.Counter({k: 0.0 for k in (all_ or [])})
    for l in a: t[unit(l)] += l["usd"] / 4
    for l in b: t[unit(l)] -= l["usd"] / 4
    v = list(t.values()); r = random.Random(1); return q([sum(r.choices(v, k=len(v))) for _ in range(4000)]), t
near, live = grant(C[1731]), grant(C[1504])
for nm, f in (("both", lambda l: True), ("long", lambda l: l["sd"] > 0), ("short", lambda l: l["sd"] < 0)):
    a, b = grant([l for l in C[1731] if f(l)]), grant([l for l in C[1504] if f(l)]); m = collections.Counter(); [m.update({month(l["t_out"]): l["usd"] / 4}) for l in a]; [m.update({month(l["t_out"]): -l["usd"] / 4}) for l in b]
    bc, tc = band(a, b, lambda l: l["coin"]); print(f"0.1 short less live, {nm}: {s(a)-s(b):+.0f} | 3-day blocks {band(a, b, lambda l: (l['t_in']//DAY-20727)//3, range(27))[0]} | coin-days {band(a, b, lambda l: (l['coin'], l['t_in']//DAY))[0]} | coins {bc} | months", {k: round(v) for k, v in sorted(m.items())}, "| three best coins of the gain", [(k, round(v)) for k, v in tc.most_common(3)], "without them", round(s(a) - s(b) - sum(v for _, v in tc.most_common(3))), "coins up / down", sum(v > .01 for v in tc.values()), sum(v < -.01 for v in tc.values()))
def beside(a, b):  # two orders a blow, first come in one 500 $ deposit
    x = [dict(l, leg=0) for l in a] + [dict(l, leg=1) for l in b]; return grant(x)
def say(nm, b, n=1):
    pos = collections.defaultdict(lambda: [0, 0.0, 0.0, 0]);
    for l in b: p = pos[bk(l)]; p[0] += 1; p[1] += l["usd"]; p[2] += l["size"]; p[3] = max(p[3], l["t_out"])
    run = 0; money = 0.0
    for g in GRIDS:
        r = c = 0; mm = 0.0
        for k, p in sorted(((k, p) for k, p in pos.items() if k[0] == g), key=lambda x: x[1][3]):
            if p[1] < 0: r += 1; mm += p[1]
            else: r = 0; mm = 0.0
            run = max(run, r); money = min(money, mm)
    two = [p for p in pos.values() if p[0] == 2]; w = min(pos.items(), key=lambda x: x[1][1])
    print(f"{nm:34} {s(b):6.0f} $ fall {fall(b):4.0f} | $ a $ of fall {s(b)/fall(b):.1f} | blows {len(pos)/4:.0f}, with both {len(two)/4:.0f} | worst blow {w[1][1]:.1f} $ {w[0][1]} | worst with both {min((p[1] for p in two), default=0):.1f}, blows under -10 $: {sum(p[1] < -10 for p in pos.values())/4:.1f} | longest run of minuses {run} blows, {money:.0f} $ | mean size a blow {sum(p[2] for p in pos.values())/len(pos):.0f} $")
    return b
print("\nthe second limit, 5 $ each"); L, N, W = C[1504], C[1731], C[1732]
say("live alone", live); say("0.1 short alone", near)
c = say("live + the same at the extreme", beside(L, L)); a = say("live + 0.1 short", beside(L, N)); e = say("0.1 short twice", beside(N, N)); say("live + 0.3 short", beside(L, W))
half = lambda v: [dict(l, size=l["size"] / 2, usd=l["usd"] / 2) for l in v]; say("half live + half 0.1 short (5 $)", beside(half(L), half(N))); say("live, deposit 1 000 $", grant(L, 1000)); say("live + 0.1 short, 1 000 $", grant([dict(l) for l in L + N], 1000)); say("live + live, 1 000 $", grant([dict(l) for l in L + L], 1000)); say("0.1 short twice, 1 000 $", grant([dict(l) for l in N + N], 1000))
lk, nk = {bk(l) for l in L}, {bk(l) for l in N}
for nm, b in (("control", c), ("live + 0.1", a)): print(nm, "asked", (len(L) + len(L if nm == "control" else N)) / 4, "taken", len(b) / 4, "| $ on blows live fills", round(s([l for l in b if bk(l) in lk])), "| on blows it never fills", round(s([l for l in b if bk(l) not in lk])))
print("    live + 0.1 short less control", round(s(a) - s(c)), "3-day blocks", band(a, c, lambda l: (l["t_in"] // DAY - 20727) // 3, range(27))[0], "| less 0.1 short twice", round(s(a) - s(e)), band(a, e, lambda l: (l["t_in"] // DAY - 20727) // 3, range(27))[0])
# February - July: stored live rows
FL = [l for l in load(NEW, "sn", "walk-news.tsv", {3404}, 1504) if not (l["coin"] == "BABYUSDT" and l["usd"] < -100)]; f = grant([l for l in FL if l["fine"]]); print("\nFebruary - July live, fine", round(s(f), 1), fall(f)); print("  $ of fills within 0/1/4/8/50 ms of the arrival", [round(s([l for l in f if l["t_in"] - l["to"] <= x])) for x in (0, 1, 4, 8, 50)], "of", round(s(f)), "| after a refusal", sum(l["rej"] > 0 for l in f) / 4, "lots", round(s([l for l in f if l["rej"] > 0])), "$")
x = grant([l for l in FL if l["fine"] and l["rej"] == 0]); print("  no second send after a refusal:", round(s(x)), "fall", round(fall(x)))
SL = [l for l in load(SEEN, "../2026-10-01_2026-12-18-warm/sn", "../2026-10-01_2026-12-18-warm/walk-news.tsv", {3404}, 1504, "/data/tk1125/line-wait/walk.tsv") if l["fine"]]; g_ = grant(SL); print("  October - December live", round(s(g_), 1), "within 1 ms", round(s([l for l in g_ if l["t_in"] - l["to"] <= 1])))
import glob, math
for O, n in ((NEW, "new"), (SEEN, "seen")):
    tick = {}
    for p in glob.glob(O + "/ctx-db/*/ticks.tsv"):
        for r in open(p):
            c_ = r.split()
            if len(c_) >= 3 and c_[1].isdigit(): tick[(c_[0], int(c_[1]))] = float(c_[2])
    st = {o: {1: collections.Counter(), 0: collections.Counter()} for o in (.0005, .001, .0015)}; miss = 0
    for g in GRIDS:
        for r in table(f"{O}/sn/p{g}/blow-orders.tsv"):
            if r["cell"] != "3404" or r["gone"] == "not sent" or r["coin"] == "LYNUSDT": continue
            k = tick.get((r["coin"], int(r["t_blow_ms"]) // DAY))
            if not k: miss += 1; continue
            ext = float(r["extreme"]); sd = int(r["sd"])
            for o in st:
                y = ext * (1 + sd * o) / k; m = math.floor(y + 1e-9) if sd > 0 else math.ceil(y - 1e-9); st[o][int(k / ext < 1e-4)][min(6, abs(round(m - ext / k)))] += 1
    for o in st: print(n, f"{o*100:.2f} % short: price steps between the limit and the extreme (6 = six and more), orders a grid: fine", {k: v / 4 for k, v in sorted(st[o][1].items())}, "| coarser", {k: v / 4 for k, v in sorted(st[o][0].items())}, "no step", miss / 4)
