# why short: what the book takes past the engine's price at the stops, and how far the dying lot came our way first, by side; the third at 2.5 % step by step
from sp import *
q = sys.argv[2]; L = [x for x in read(q) if x["u"]["fine"]]; med = lambda v, a=.5: sorted(v)[int(len(v) * a)]; print("==", R[q][0])
for sd, nm in ((1, "long"), (-1, "short")):
    d = [x for x in L if x["how"] == "4" and x["sd"] == sd]; c = [x for x in L if x["how"] == "30" and x["sd"] == sd]; v = [x for x in L if x["sd"] == sd]; e = lambda k, y: sum((x["u"]["model"] - x["u"][k]) * x["size"] for x in y) / sum(x["size"] for x in y)
    f = lambda y: 100 * sum(x["P"]["2.5% 1/2 stays"][0] > 0 for x in y) / len(y); w = [x["u"]["usd"] for x in c]
    print(f"{nm:6} stopped {100*len(d)/len(v):.0f} % of the lots, {med([x['u']['usd'] for x in d]):.1f} $ at the median, book past the engine's price {e('own', d):.0f} bps (by arrival {e('mid', d):.0f}) | the 2.5 % part filled: stopped {f(d):.0f} %, colour {f(c):.0f} % | colour's lots mean {sum(w)/len(w):.1f} $, over 10 $ {100*sum(z>10 for z in w)/len(w):.0f} %, their $ in the best tenth {100*sum(sorted(w)[-len(w)//10:])/sum(w):.0f} % | best way of the stopped {med([x['u']['mfe'] for x in d])/100:.1f} %")
