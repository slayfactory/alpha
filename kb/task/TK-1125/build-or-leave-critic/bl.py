# TK-1125 critic, H-618: the lots with marks (prep.py), the deposit, the fall, risk / reward, bands
import sys, pickle, collections, random
sys.path.insert(0, "/data/tk1125/early-sign-critic")
from lib import grant, fall, s as total, DAY
RNG = {"fj": (20485, 20665), "od": (20727, 20805)}
def read(q, first=True):
    L = pickle.load(open(f"/data/tk1125/bol-critic/{q}.pkl", "rb")); lo = RNG[q][0]
    # the page leaves out the first day and the one broken lot
    return [l for l in L if not (l["coin"] == "BABYUSDT" and abs(l["tb"] - 1780651800842) < 5000 or l["coin"] == "BABYUSDT" and l["usd"] < -100) and (not first or l["tb"] // DAY > lo)]
def rr(v):
    w = [l["usd"] / l["size"] for l in v if l["usd"] > 0]; x = [-l["usd"] / l["size"] for l in v if l["usd"] <= 0]
    w2 = [l["usd"] for l in v if l["usd"] > 0]; x2 = [-l["usd"] for l in v if l["usd"] <= 0]
    return (sum(w2) / len(w2)) / (sum(x2) / len(x2)) if w and x else float("nan")
def row(v, cap=500.0):
    """one deposit a grid: $, fall $, risk / reward (mean winner over mean loser), won %, lots a grid, worst lot"""
    g = grant(v, cap); f = fall(g); u = total(g)
    return dict(usd=u, fall=f, rr=rr(g), won=100 * sum(l["usd"] > 0 for l in g) / max(1, len(g)), n=len(g) / 4, per=u / f if f else float("nan"), g=g)
def show(name, v):
    r = row(v); return f"{name:46s} {r['usd']:7.0f} / {r['fall']:5.1f}  $/fall {r['per']:5.1f}  rr {r['rr']:.2f}  won {r['won']:4.1f}  lots {r['n']:6.0f}"
def R(v): return sum(l["usd"] for l in v) / 5 / len(v) if v else float("nan")
def band_r(v, draws=1000, seed=1):
    """mean R a lot with a 95 % band, coin-days drawn"""
    c = collections.defaultdict(lambda: [0, 0.0])
    for l in v: x = c[(l["coin"], l["tb"] // DAY)]; x[0] += 1; x[1] += l["usd"] / 5
    k = list(c.values()); rnd = random.Random(seed); o = sorted((lambda p: sum(a[1] for a in p) / sum(a[0] for a in p))(rnd.choices(k, k=len(k))) for _ in range(draws)) if k else [float("nan")]
    return R(v), o[int(len(o) * .025)], o[int(len(o) * .975)], len(k)
def rem(v, bad, draws=200, seed=1):
    """the refused lots against as many coin-days' lots of the same side refused at random: ($, fall) of each draw"""
    import collections as C
    rnd = random.Random(seed); days = C.defaultdict(list)
    for l in v:
        if l["sd"] < 0: days[(l["coin"], l["tb"] // DAY)].append(id(l))
    keys = list(days); need = sum(1 for l in v if bad(l)); out = []
    for _ in range(draws):
        rnd.shuffle(keys); drop, n = set(), 0
        for k in keys:
            if n >= need: break
            drop.update(days[k]); n += len(days[k])
        g = grant([l for l in v if id(l) not in drop]); out.append((total(g), fall(g)))
    return out
SI = ("SIRENUSDT",)
g = lambda l, k: l["m"].get(k)
