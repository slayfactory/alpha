# stored lots only: the turn beyond the time of the fill, the step x turn split, where the fall sits, how concentrated the $ is
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, numpy as np
d = pickle.load(open(sys.argv[1] + "/d.pkl", "rb")); RNG = {"new": (20485, 20665), "seen": (20727, 20805)}
Z = lambda l: l["delay"] <= 10 or l["wait"] <= 10
def boot(n, lots, cells, stat, D=4000):  # cells(l) -> index; stat(sum, count) on arrays [draw, cell]
    lo, hi = RNG[n]; B = -(-(hi - lo + 1) // 3); K = 1 + max(cells(l) for l in lots); S = np.zeros((B, K)); C = np.zeros((B, K))
    for l in lots: k = cells(l); b = min(B - 1, (l["t_in"] // DAY - lo) // 3); S[b, k] += l["usd"] / 5; C[b, k] += 1
    i = np.random.default_rng(2).integers(0, B, (D, B)); x = stat(S[i].sum(1), C[i].sum(1)); m = stat(S.sum(0)[None], C.sum(0)[None])[0]
    return f"{m:+.2f} [{np.percentile(x, 2.5):+.2f} .. {np.percentile(x, 97.5):+.2f}]"
m = lambda S, C, k: S[:, k] / np.maximum(1, C[:, k])
edges = (24, 50, 100, 1000, 5000, 10**12); bin_ = lambda l: next(i for i, e in enumerate(edges) if l["since"] <= e)
def strat(ks):  # slow less fast inside the same time bin, weighed by the thinner side
    def f(S, C):
        w = np.stack([np.minimum(C[:, 2 * k], C[:, 2 * k + 1]) for k in ks], 1); v = np.stack([m(S, C, 2 * k + 1) - m(S, C, 2 * k) for k in ks], 1); return (w * v).sum(1) / np.maximum(1, w.sum(1))
    return f
for n in ("new", "seen"):
    a = d[n][0]
    for f in (True, False):
        b = grant([l for l in a if l["fine"] or not f]); slow = lambda l: int(l["delay"] > 10)
        c = lambda l: 2 * bin_(l) + slow(l)
        print(n, "fine " if f else "every", "slow less fast, raw", boot(n, b, slow, lambda S, C: m(S, C, 1) - m(S, C, 0)), "| same time bin, all", boot(n, b, c, strat(range(6))), "| filled after 50 ms", boot(n, b, c, strat(range(2, 6))), "| after 1 s", boot(n, b, c, strat((4, 5))),
              "| later than 1 s less within, fast only", boot(n, b, c, lambda S, C: S[:, [8, 10]].sum(1) / np.maximum(1, C[:, [8, 10]].sum(1)) - S[:, [0, 2, 4, 6]].sum(1) / np.maximum(1, C[:, [0, 2, 4, 6]].sum(1))))
    q = lambda l: 2 * int(l["fine"]) + int(l["delay"] > 10)
    print(n, "slow less fast: fine", boot(n, a, q, lambda S, C: m(S, C, 3) - m(S, C, 2)), "coarse", boot(n, a, q, lambda S, C: m(S, C, 1) - m(S, C, 0)), "| fine's less coarse's", boot(n, a, q, lambda S, C: m(S, C, 3) - m(S, C, 2) - m(S, C, 1) + m(S, C, 0)))
    for f in (True, False):
        b = [l for l in a if l["fine"] == f]; print("   ", "fine" if f else "coarse", *(f"{nm}: past the stop's side first {100*np.mean([l['usd']<0 for l in v]):.0f} of 100 lose, best move {np.median([l['mfe'] for l in v]):.0f} bps, worst {np.median([l['mae'] for l in v]):.0f} |" for nm, v in (("fast", [l for l in b if l["delay"] <= 10]), ("slow", [l for l in b if l["delay"] > 10]))))
    coins = collections.defaultdict(lambda: [0, 0, 0.0, 0.0]);
    for l in a:
        if not l["fine"]: k = int(l["delay"] > 10); coins[l["coin"]][k] += .25; coins[l["coin"]][2 + k] += l["usd"] / 4
    print("    coarse coins", len(coins), "slow lots' $ from the three best coins", [(c, round(v[3])) for c, v in sorted(coins.items(), key=lambda x: -x[1][3])[:3]], "fast lots' three worst", [(c, round(v[2])) for c, v in sorted(coins.items(), key=lambda x: x[1][2])[:3]])
    fine = [l for l in a if l["fine"]]
    for nm, b in (("live", grant(fine)), ("Z", grant([l for l in fine if Z(l)])), ("live+T", grant(fine)), ("Z+T", grant([l for l in fine if Z(l)]))):
        key = "tusd" if "T" in nm else "usd"; out = []
        for g in GRIDS:
            c = top = 0.0; pk = None; best = (0, None, None)
            for l in sorted((l for l in b if l["g"] == g), key=lambda l: l["t_out"]):
                c += l[key]
                if c > top or pk is None: top, pk = max(top, c), l["t_out"]
                if top - c > best[0]: best = (top - c, pk, l["t_out"])
            out.append(f"{best[0]:.0f} {dt(best[1]).date()}..{dt(best[2]).date()}")
        T = s(b, key); hi = RNG[n][1]; lo = RNG[n][0]; lastq = s([l for l in b if l["t_in"] // DAY > hi - (hi - lo + 1) // 4], key); mo = collections.Counter(); [mo.update({month(l["t_out"]): l[key] / 4}) for l in b]
        st = collections.Counter(); [st.update({(l["coin"], l["t_in"] // 60000): l[key] / 4}) for l in b]; ten = sum(x for _, x in st.most_common(10))
        print("   ", nm, round(T), "| falls by grid", out, "| last quarter of days", round(100 * lastq / T), "best month", round(100 * max(mo.values()) / T), "ten best trades", round(100 * ten / T), "of 100")
