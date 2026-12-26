# joins two stored result tables: the Rust reader's $ at our price or beyond (fr/*/lots.tsv) and the lots of grid 0
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, glob
new, _ = pickle.load(open(sys.argv[1] + "/lots.pkl", "rb"))
b = {(l["coin"], l["sd"], l["t_in"]): l for l in grant([l for l in new if l["cell"] == 3404 and l["fine"]]) if l["g"] == 0}
M = {}
for p in glob.glob(sys.argv[1] + "/fr/*/lots.tsv"):
    for r in table(p): M[(r["coin"], int(r["sd"]), int(r["t_in_ms"]))] = (float(r["mkt_in_ms"]), float(r["mkt_in_fill"]))
got = [(l, M[k]) for k, l in b.items() if k in M]; T = sum(l["usd"] for l, _ in got)
print("lots", len(b), "read", len(got), "$", round(T))
for i, nm in ((0, "the ms of the fill"), (1, "the second of the fill")):
    q = sorted(m[i] / l["size"] for l, m in got); print(nm, "median market $ / ours", round(q[len(q) // 2], 1), "under 1:", sum(x < 1 for x in q), "under 2:", sum(x < 2 for x in q), "| $ with each lot cut to all of it", round(sum(l["usd"] * min(1, m[i] / l["size"]) for l, m in got)), "to half", round(sum(l["usd"] * min(1, .5 * m[i] / l["size"]) for l, m in got)), "to a quarter", round(sum(l["usd"] * min(1, .25 * m[i] / l["size"]) for l, m in got)), "to a tenth", round(sum(l["usd"] * min(1, .1 * m[i] / l["size"]) for l, m in got)))
for O, n in ((NEW, "new"), (SEEN, "seen")):
    v = [l for l in load(O, "sn", "walk-news.tsv", {1504, 3404}, 1504, None, True) if l["cell"] == 3404]
    print("LYNUSDT (out by his word):", n, "fine", len([l for l in v if l["fine"]]) / 4, "lots", round(s([l for l in v if l["fine"]])), "$; other", len([l for l in v if not l["fine"]]) / 4, round(s([l for l in v if not l["fine"]])), "$")
