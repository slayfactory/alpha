# Glue: reads the stored lots with their marks (a result table), a critic's check; no engine, page or later run is built on it
from bl import *
q = sys.argv[1]; A = read(q); lo, hi = RNG[q]
def gap(a, b, draws=600):
    """mean R of a less that of b, coin-days drawn"""
    c = collections.defaultdict(lambda: [0, 0.0, 0, 0.0])
    for k, v in ((0, a), (2, b)):
        for l in v: x = c[(l["coin"], l["tb"] // DAY)]; x[k] += 1; x[k + 1] += l["usd"] / 5
    p = list(c.values()); rnd = random.Random(5); o = []
    if not a or not b: return f"{len(a)} against {len(b)} lots"
    for _ in range(draws):
        s_ = [sum(z) for z in zip(*rnd.choices(p, k=len(p)))]
        if s_[0] and s_[2]: o.append(s_[1] / s_[0] - s_[3] / s_[2])
    o.sort(); return f"{R(a):+.2f} ({len(a)}) less {R(b):+.2f} ({len(b)}) = {R(a) - R(b):+.2f} [{o[int(len(o) * .025)]:+.2f}, {o[int(len(o) * .975)]:+.2f}]"
def bey(l):
    h = g(l, "hi4h") if l["sd"] < 0 else g(l, "lo4h")
    return None if h is None else bool(l["p_in"] > h if l["sd"] < 0 else l["p_in"] < h)
still = lambda x: (lambda l: g(l, "r4") is not None and g(l, "r4") < x)
print(q, "long less short, R a lot")
for nm, S_ in (("list", [l for l in A if l["fine"]]), ("outside", [l for l in A if not l["fine"]]), ("all", A)):
    for w, k in (("beyond the 4 h extreme at the order's price", lambda l: bey(l) is True), ("inside", lambda l: bey(l) is False), ("still 10 %", still(.10)), ("still 5 %", still(.05)), ("still 10 % and beyond", lambda l: still(.10)(l) and bey(l)), ("still 10 % and inside", lambda l: still(.10)(l) and bey(l) is False), ("moving and beyond", lambda l: not still(.10)(l) and bey(l))):
        v = [l for l in S_ if k(l)]; print("  ", nm, w, gap([l for l in v if l["sd"] > 0], [l for l in v if l["sd"] < 0]))
F = [l for l in A if l["fine"]]; nh = lambda l: g(l, "newhi") is not None and g(l, "newhi")
print("shorts of the list: renewed under 16 h less 16 and more:", gap([l for l in F if l["sd"] < 0 and g(l, "newhi") is not None and nh(l) < 16], [l for l in F if l["sd"] < 0 and g(l, "newhi") is not None and nh(l) >= 16]))
print("  every contract:", gap([l for l in A if l["sd"] < 0 and g(l, "newhi") is not None and nh(l) < 16], [l for l in A if l["sd"] < 0 and g(l, "newhi") is not None and nh(l) >= 16]))
print("shorts of the list: OI 4 h down less up:", gap([l for l in F if l["sd"] < 0 and g(l, "oi4") is not None and g(l, "oi4") <= 0], [l for l in F if l["sd"] < 0 and (g(l, "oi4") or 0) > 0]))
print("longs of the list: OI 4 h down less up:", gap([l for l in F if l["sd"] > 0 and g(l, "oi4") is not None and g(l, "oi4") <= 0], [l for l in F if l["sd"] > 0 and (g(l, "oi4") or 0) > 0]))
fell = lambda l: g(l, "s24_1") is not None and g(l, "s24") - g(l, "s24_1") <= -.2
print("sum fell and OI 24 h up, list, both sides; the rest less it:", gap([l for l in F if g(l, "oi24") is not None and not (fell(l) and g(l, "oi24") > 0)], [l for l in F if fell(l) and (g(l, "oi24") or 0) > 0]))
print("rows of the live book ($ / largest fall):"); print(show("live", F))
up = lambda l: (g(l, "oi4") or 0) > 0
for nm, bad in (("no lot at all where the sum fell and OI 24 h up", lambda l: fell(l) and (g(l, "oi24") or 0) > 0), ("half size where OI 4 h up (both sides)", None), ("half size of shorts where the coin renewed its high in 16 h and more", 0), ("no short at 16 h", lambda l: l["sd"] < 0 and nh(l) and nh(l) >= 16)):
    if callable(bad): print(show(nm, [l for l in F if not bad(l)]))
    else:
        k = up if bad is None else (lambda l: l["sd"] < 0 and nh(l) and nh(l) >= 16); print(show(nm, [dict(l, size=l["size"] / 2, usd=l["usd"] / 2) if k(l) else l for l in F]))
# month by month: shorts at 16 h and more, $ in lots
m = collections.defaultdict(float)
for l in F:
    if l["sd"] < 0 and nh(l) and nh(l) >= 16: m[(l["tb"] // DAY - lo) // 30] += l["usd"] / 4
print("shorts at 16 h and more, $ by 30 days from the first day:", [round(m[i]) for i in range((hi - lo) // 30 + 1)])
x = sorted((l["usd"] / 4 for l in F), reverse=True); y = sum(x); gg = sorted(grant(F), key=lambda l: l["t_in"]); w = collections.Counter()
for l in gg: w[(l["tb"] // DAY - lo) // 30] += l["usd"] / 4
last = lo + (hi - lo + 1) * 3 // 4; print("live: ten best trades %.0f %% of $, best 30 days %.0f %%, last quarter of the days %.0f %%" % (100 * sum(x[:40]) / y, 100 * max(w.values()) / sum(w.values()), 100 * sum(l["usd"] / 4 for l in gg if l["tb"] // DAY >= last) / sum(w.values())))
z = [l for l in A if l["coin"] == "SIRENUSDT"]
print("SIRENUSDT $ a grid:", {(n, k): (len([l for l in z if l["fine"] == f and l["sd"] == s_]), round(total([l for l in z if l["fine"] == f and l["sd"] == s_]))) for n, f in (("list", True), ("outside", False)) for k, s_ in (("short", -1), ("long", 1))})
