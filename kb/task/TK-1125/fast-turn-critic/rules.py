# stored lots only: the rules beside each other; bands and draws by 3-day blocks, one draw for all rules
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, numpy as np
d = pickle.load(open(sys.argv[1] + "/d.pkl", "rb")); RNG = {"new": (20485, 20665), "seen": (20727, 20805)}
Z = lambda b=10, l=10: (lambda x: x["delay"] <= b or x["wait"] <= l)
RULES = {"live": lambda x: True, "Z": Z(), "X10": lambda x: x["delay"] <= 10, "L (engine)": None, "L on live's lots": lambda x: x["since"] <= 1004, "since blow <= 50": lambda x: x["since"] <= 50, "since blow <= 24": lambda x: x["since"] <= 24,
         "Z + L (engine)": "Z", "Z + since<=50": lambda x: Z()(x) and x["since"] <= 50}
def rows(n, fine):
    live, life = d[n]; out = {}
    for k, f in RULES.items():
        v = life if f is None or f == "Z" else live; g = (lambda x: True) if f is None else Z() if f == "Z" else f
        out[k] = grant([l for l in v if (l["fine"] or not fine) and g(l)])
    return out
def mono(b, n, key="usd"):  # per grid and block: sum, top, low, fall inside
    lo, hi = RNG[n]; B = -(-(hi - lo + 1) // 3); M = np.zeros((4, B, 4)); ev = collections.defaultdict(list)
    for l in b: ev[(GRIDS.index(l["g"]), min(B - 1, (l["t_in"] // DAY - lo) // 3))].append((l["t_out"], l[key]))
    for (g, k), v in ev.items():
        c = top = low = dd = 0.0
        for _, u in sorted(v): c += u; top = max(top, c); low = min(low, c); dd = max(dd, top - c)
        M[g, k] = c, top, low, dd
    return M
def draw(M, idx):  # $ and fall of every draw
    D = len(idx); usd = np.zeros(D); fl = np.zeros(D)
    for g in range(4):
        c = np.zeros(D); top = np.zeros(D); dd = np.zeros(D)
        for j in range(idx.shape[1]):
            m = M[g][idx[:, j]]; dd = np.maximum(np.maximum(dd, m[:, 3]), top - (c + m[:, 2])); top = np.maximum(top, c + m[:, 1]); c = c + m[:, 0]
        usd += c / 4; fl += dd / 4
    return usd, fl
q = lambda a: "[%.4g .. %.4g .. %.4g]" % tuple(np.percentile(a, [2.5, 50, 97.5]))
for n in ("new", "seen"):
    for fine in (True, False):
        R = rows(n, fine); lo, hi = RNG[n]; B = -(-(hi - lo + 1) // 3); idx = np.random.default_rng(1).integers(0, B, (4000, B)); base = R["live"]; T0, F0 = s(base), fall(base)
        dl = draw(mono(base, n), idx); neg0 = s([l for l in base if l["usd"] < 0]); pos0 = T0 - neg0
        print(f"\n== {n} {'fine step' if fine else 'every contract'}")
        S = {k: draw(mono(b, n), idx) for k, b in R.items()}
        for k, b in R.items():
            T, F = s(b), fall(b); neg = s([l for l in b if l["usd"] < 0]); u, f = S[k]; eq = u - dl[0] * f / dl[1]
            m = collections.Counter(); end = (hi + 1) * DAY - G4 - 1
            for l in b: m[month(min(l["t_out"], end))] += l["usd"] / 4
            print(f"{k:20} {T:6.0f} $ fall {F:5.1f} minus {neg:6.0f} plus/minus {(T-neg)/-neg:.2f} trades {len(b)/4:7.1f} R {T/len(b)*4/5:.2f} L {s([l for l in b if l['sd']>0]):.0f} S {s([l for l in b if l['sd']<0]):.0f} | over live at its fall {T-T0*F/F0:+.0f} {q(eq)} above 0 in {100*(eq>0).mean():.0f} | at its minuses {T-T0*neg/neg0:+.0f} | less live {T-T0:+.0f} {q(u-dl[0])} fall x {q(f/dl[1])}", [round(x) for _, x in sorted(m.items())])
        a, b_ = S["Z"], S["L (engine)"]; print("Z less L: $", q(a[0] - b_[0]), "fall ratio", q(a[1] / b_[1]), "| Z+L less L: $", q(S["Z + L (engine)"][0] - b_[0]), "fall ratio", q(S["Z + L (engine)"][1] / b_[1]), "| Z+L less Z: $", q(S["Z + L (engine)"][0] - a[0]))
def cl(v):
    if len(v) < 8: return "      -      "
    t = collections.defaultdict(list); [t[l["t_in"] // DAY].append(l["usd"] / 5) for l in v]; k = len(v); m = sum(map(sum, t.values())) / k
    e = sum(sum(r - m for r in x) ** 2 for x in t.values()) ** .5 / k; return f"{m:+.2f}+-{e:.2f} n{k/4:.0f} {s(v):+.0f}$ minus {s([l for l in v if l['usd']<0]):.0f}"
print("\n== who carries whom (live's lots after the deposit): kept / dropped by Z x by the 1 s life x by 50 ms from the blow")
for n in ("new", "seen"):
    for fine in (True, False):
        b = [l for l in grant([l for l in d[n][0] if l["fine"] or not fine])]; print(n, "fine" if fine else "every")
        for nm, c in (("1 s", 1004), ("50 ms", 50)):
            for a, za in (("Z keeps", True), ("Z drops", False)): print(f"   {a}, filled within {nm}: {cl([l for l in b if Z()(l) == za and l['since'] <= c])} | later: {cl([l for l in b if Z()(l) == za and l['since'] > c])}")
print("\n== the turn inside the same time from the blow's first print to the fill: turned within 10 ms | later")
for n in ("new", "seen"):
    for fine in (True, False):
        b = [l for l in grant([l for l in d[n][0] if l["fine"] or not fine])]; print(n, "fine" if fine else "every")
        for a, z in ((0, 24), (25, 50), (51, 100), (101, 1000), (1001, 5000), (5001, 10**9)):
            v = [l for l in b if a <= l["since"] <= z]; print(f"   {a:5}-{z:<10} {cl([l for l in v if l['delay'] <= 10])} | {cl([l for l in v if l['delay'] > 10])}")
