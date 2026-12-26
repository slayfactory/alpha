# analysis of the stored lots and order rows only (no tape, no book)
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, glob
new, seen = pickle.load(open(sys.argv[1] + "/lots.pkl", "rb"))
for n, v, O, lo, hi in (("new", new, NEW, 20485, 20665), ("seen", seen, SEEN, 20727, 20805)):
    b = [l for l in grant([l for l in v if l["cell"] == 3404 and l["fine"]]) if l["g"] == 0]; t = collections.Counter(l["t_in"] // DAY for l in b); u = collections.Counter()
    for l in b: u[l["t_in"] // DAY] += l["usd"]
    tick = {}
    for p in glob.glob(O + "/ctx-db/*/ticks.tsv"):
        for q in open(p):
            c = q.split()
            if len(c) >= 3 and c[1].isdigit(): tick[(c[0], int(c[1]))] = float(c[2])
    B, F, rej, gone = collections.Counter(), collections.Counter(), collections.Counter(), collections.Counter()
    for r in table(f"{O}/sn/p0/blow-orders.tsv"):
        d = int(r["t_blow_ms"]) // DAY
        if r["cell"] == "3404" and r["coin"] != "LYNUSDT" and lo <= d <= hi and (r["coin"], d) in tick and tick[(r["coin"], d)] / float(r["extreme"]) < 1e-4:
            B[d] += 1; F[d] += r["gone"] == "filled"; gone[r["gone"]] += 1; rej[r["rejected"]] += 1
    w = lambda c, k: [sum(c[d + i] for i in range(k)) for d in range(lo, hi - k + 2)]
    print(n, "7-day windows", len(w(B, 7)), "blows min/5%/median", min(w(B, 7)), sorted(w(B, 7))[len(w(B, 7)) // 20], sorted(w(B, 7))[len(w(B, 7)) // 2], "| trades min/5%/median", min(w(t, 7)), sorted(w(t, 7))[len(w(t, 7)) // 20], sorted(w(t, 7))[len(w(t, 7)) // 2], "| $ below 0:", sum(x < 0 for x in w(u, 7)), "min", round(min(w(u, 7))))
    print("   longest run of days without a trade", max(map(len, "".join("0" if t[d] == 0 else "1" for d in range(lo, hi + 1)).split("1"))), "| orders by end", dict(gone), "| refused at arrival", dict(rej.most_common(5)))
    for m0, k in ((30, "30 days"), (60, "60 days")): x = w(u, m0); print("   ", k, "windows below 0:", sum(q < 0 for q in x), "min", round(min(x)))
    c = top = 0; dd = (0, 0, 0); since = None
    for l in sorted(b, key=lambda a: a["t_out"]):
        c += l["usd"]
        if c >= top: top, since = c, l["t_out"]
        dd = max(dd, (top - c, l["t_out"], since))
    print("   largest fall", round(dd[0], 1), "from", dt(dd[2]).date(), "to", dt(dd[1]).date(), "| lots risked: stop share", round(sum(l["usd"] < -4 for l in b) / len(b), 2))
