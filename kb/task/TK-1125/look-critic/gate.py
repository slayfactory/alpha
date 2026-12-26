import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle
new = load(NEW, "sn", "walk-news.tsv", {1504, 3404}, 1504)
seen = load(SEEN, "sn", "walk-news.tsv", {1504, 3404}, 1504, "/data/tk1125/line-wait/walk.tsv")
pickle.dump((new, seen), open(sys.argv[1] + "/lots.pkl", "wb"))
for name, v in (("new", new), ("seen", seen)):
    for c in (1504, 3404):
        for f in (True, False):
            b = grant([l for l in v if l["cell"] == c and (l["fine"] or not f)])
            m = collections.Counter()
            for l in b: m[month(l["t_out"])] += l["usd"] / 4
            print(name, c, "fine" if f else "every", f"{s(b):.2f}", len(b) / 4, f"fall {fall(b):.2f}", "worst3", f"{s(b,'wusd'):.0f}", "model", f"{s(b,'musd'):.0f}", "unk", sum(l["unk"] for l in b) / 4, {k: round(x, 1) for k, x in sorted(m.items())})
