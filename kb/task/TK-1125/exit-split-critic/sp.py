# the split's pieces of every lot (critic-dump.patch on the page's own reader) priced at the engine's print and on the usual ruler
import sys, os, pickle; sys.path.insert(0, sys.argv[1])
from lib import *
S = "/dev/shm/tk1125-escrit/"; W = "../2026-10-01_2026-12-18-warm"
R = {"fj": ("Feb-Jul", NEW, ("sn", "walk-news.tsv", None), 20485, 20665, "new"), "od": ("Oct-Dec", SEEN, (W + "/sn", W + "/walk-news.tsv", "/data/tk1125/line-wait/walk.tsv"), 20727, 20805, "seen")}
class Pieces(dict):
    """a row's pieces, read when asked: (how many are the parts', [(ms after the fill, $ freed, $ result, the market order's arrival or -1)])"""
    def __init__(self): self.raw = {}
    def __missing__(self, n):
        k, t = self.raw[n]; self[n] = v = (k, [(int(z[0]), float(z[1]), float(z[2]), int(z[3])) for z in (y.split(":") for y in t.split(";") if y)]); return v
def read(q):
    n, O, a, lo, hi, saw = R[q]
    U = {}
    for l in load(O, a[0], a[1], {3404}, 1504, a[2]):
        k = (l["g"], l["coin"], l["sd"], l["t_in"]); assert k not in U, k; U[k] = l
    names, lots = [], {}
    for line in open(S + q + ".tsv"):
        c = line.rstrip("\n").split("\t")
        if c[0] == "N": names.append(c[2])
        elif c[0] == "L":
            f = lambda v: None if v == "-" else int(v)
            k = (int(c[2]), c[3], int(c[4]), int(c[5])); u = U[k]
            lots[c[1]] = dict(k=k, g=k[0], coin=k[1], sd=k[2], t=k[3], size=float(c[6]), p=float(c[7]), stop=float(c[8]), step=float(c[9]), stick=float(c[10]), h0=float(c[11]), h1=float(c[12]), z0=f(c[13]), z1=f(c[14]), z1px=float(c[15]), w=f(c[16]), z2=f(c[17]), st=f(c[18]), u=u, P=Pieces())
        else:
            lots[c[1]]["P"].raw[names[int(c[2])]] = (int(c[3]), c[4])
    L = sorted(lots.values(), key=lambda x: (x["g"], x["t"], x["coin"]))
    # what a taker's exit loses to the book beyond the engine's print and 2 steps, bps of its $: the stops' and the bars' mean
    for x in L: x["how"] = x["u"]["how"]
    for h, nm in (("4", "xs"), ("30", "xb")):
        v = [x["u"] for x in L if x["how"] == h]; e = sum((l["model"] - l["own"]) * l["size"] for l in v) / sum(l["size"] for l in v)
        for x in L: x[nm] = e
    # two more prices of the same exit: "page" = the book never better than the exit's own print (the page's walk on the project's bands); "mid" = that where our order
    # was at the exchange before the print's ms, the usual ruler where it came in the print's own ms
    for x in L:
        u, R_, sd = x["u"], x["u"]["raw"], x["sd"]; pr = R_["p_out"] + sd * 2 * x["step"]; t, _, _, arr = x["P"]["none"][1][-1]
        u["page"] = u["model"] if u["unk"] or R_["old_px"] is None else sd * ((min if sd > 0 else max)(R_["old_px"], pr) - u["p_in"]) / u["p_in"] * 1e4 - 4.9
        u["mid"] = u["page"] if 0 <= arr < t and not u["unk"] else u["own"]; x["early"] = 0 <= arr < t
    for r_, key in (("page", "page"), ("mid", "mid"), ("usual", "own")):
        for h, nm in (("4", "xs"), ("30", "xb")):
            v = [x["u"] for x in L if x["how"] == h]; e = sum((l["model"] - l[key]) * l["size"] for l in v) / sum(l["size"] for l in v)
            for x in L: x[nm + r_] = e
    if os.path.exists(S + saw + "/dump.tsv"):
        D = {}
        for r in table(S + saw + "/dump.tsv"): D[(int(r["grid"]), r["coin"], int(r["sd"]), int(r["t_in"]))] = r
        for x in L:
            r = D.get(x["k"]); x["late"] = (int(r["late_t"]) - x["t"], float(r["late_net"])) if r and r["late_t"] else None; x["wait"] = int(r["wait"]) if r else None; x["scale"] = float(r["scale"]) if r else None; x["d"] = r is not None; x["snet"] = float(r["net"]) if r else None
    return L
def pieces(x, row, ruler, late=False):
    n, P = x["P"][row]; t0 = x["P"]["none"][1][-1][0]; out = []
    for j, (t, usd, pnl, arr) in enumerate(P):
        if ruler != "print" and arr >= 0:
            if j >= n and t == t0: pnl = usd * x["u"][{"usual": "own"}.get(ruler, ruler)] * 1e-4
            else: pnl -= usd * 1e-4 * (x["xs" + ruler] if j >= n and "be" in row and t != (x["z2"] or -1) and not (x["w"] and t >= x["w"]) else x["xb" + ruler])
        if late and j >= n and t == t0 and x.get("late"): t, pnl = x["late"][0], usd * x["late"][1]
        out.append((x["t"] + t, usd, pnl))
    return out
def play(L, rule, ruler="usual", late=False, cap=500.0):
    """rule(lot) -> the row's name or None, or (name, size share); one deposit a grid, a part gives its $ back when it leaves"""
    o, held, g = [], [], None
    for x in L:
        r = rule(x)
        if r is None: continue
        r, k = r if isinstance(r, tuple) else (r, 1.0)
        if x["g"] != g: held, g = [], x["g"]
        held = [h for h in held if h[0] > x["t"]]
        if sum(h[1] for h in held) + x["size"] * k > cap + 1e-9: continue
        P = [(t, u * k, v * k) for t, u, v in pieces(x, r, ruler, late)]; held += [(t, u) for t, u, v in P]; o.append((x, P, sum(v for t, u, v in P)))
    return o
def stat(o):
    f = []
    for g in GRIDS:
        c = top = dd = 0.0
        for t, v in sorted((max(p[0] for p in P), u) for x, P, u in o if x["g"] == g): c += v; top = max(top, c); dd = max(dd, top - c)
        f.append(dd)
    u = [z[2] for z in o]; return sum(u) / 4, sum(f) / 4, sum(v for v in u if v < 0) / 4, 100 * sum(v > 0 for v in u) / max(1, len(u)), min(u, default=0)
def five(o):
    f = []
    for g in GRIDS:
        e = [v for t, v in sorted((max(p[0] for p in P), u) for x, P, u in o if x["g"] == g)]; dd, c, top, cur = [], 0.0, 0.0, 0.0
        for v in e:
            c += v
            if c >= top:
                if cur: dd.append(cur)
                top, cur = c, 0.0
            else: cur = max(cur, top - c)
        if cur: dd.append(cur)
        f.append(sum(sorted(dd)[-5:]) / 5)
    return sum(f) / 4
def paired(a, b, q, n=3, draws=4000):
    lo, hi = R[q][3:5]; d = [0.0] * (-(-(hi - lo + 1) // n))
    for o, s_ in ((a, 1), (b, -1)):
        for x, P, u in o: d[(x["t"] // DAY - lo) // n] += s_ * u / 4
    rnd = random.Random(1); v = sorted(sum(rnd.choices(d, k=len(d))) for _ in range(draws)); return v[int(draws * .025)], v[int(draws * .975)]
def paired_fall(a, b, q, n=3, draws=1000):
    """the fall of a less b's on the same drawn stretches of 3 days, per grid in the drawn order"""
    lo, hi = R[q][3:5]; m = -(-(hi - lo + 1) // n); B = []
    for o in (a, b):
        d = {}
        for x, P, u in o: d.setdefault((x["g"], (x["t"] // DAY - lo) // n), []).append((x["t"], u))
        B.append({k: [u for t, u in sorted(v)] for k, v in d.items()})
    rnd = random.Random(2); r = []
    for _ in range(draws):
        w = rnd.choices(range(m), k=m); f = []
        for d in B:
            z = 0.0
            for g in GRIDS:
                c = top = dd = 0.0
                for i in w:
                    for u in d.get((g, i), ()):
                        c += u
                        if c > top: top = c
                        elif top - c > dd: dd = top - c
                z += dd / 4
            f.append(z)
        r.append(f[0] - f[1])
    r.sort(); return r[int(draws * .025)], r[draws // 2], r[int(draws * .975)]
