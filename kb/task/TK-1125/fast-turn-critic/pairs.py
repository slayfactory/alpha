# stored lots only: the pairs with the take of half, one draw of 3-day blocks for all; the helpers are those of rules.py
import sys; exec(open(sys.argv[1] + "/rules.py").read().split('for n in ("new", "seen"):')[0])
z = Z()
P = {"live": (lambda x: True, "usd"), "Z": (z, "usd"), "T": (lambda x: True, "tusd"), "Z+T": (z, "tusd"), "L+T": (lambda x: x["since"] <= 1004, "tusd"), "Z+L+T": (lambda x: z(x) and x["since"] <= 1004, "tusd"), "50+T": (lambda x: x["since"] <= 50, "tusd")}
for n in ("new", "seen"):
    lo, hi = RNG[n]; B = -(-(hi - lo + 1) // 3); idx = np.random.default_rng(3).integers(0, B, (4000, B)); S = {}; N = {}
    for k, (f, key) in P.items():
        b = grant([l for l in d[n][0] if l["fine"] and f(l)]); S[k] = draw(mono(b, n, key), idx); g = np.zeros(B)
        for l in b: g[min(B - 1, (l["t_in"] // DAY - lo) // 3)] += min(0, l[key]) / 4
        N[k] = g[idx].sum(1); print(n, k, round(s(b, key)), round(fall(b, key)), round(g.sum()))
    for a, c in (("T", "live"), ("Z+T", "live"), ("Z+T", "T"), ("Z+T", "Z"), ("Z+T", "L+T"), ("Z+L+T", "L+T"), ("50+T", "Z+T")): print("   ", a, "less", c, "$", q(S[a][0] - S[c][0]), "fall x", q(S[a][1] / S[c][1]), "minuses", q(N[a] - N[c]))
