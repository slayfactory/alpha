import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, statistics as st
new, seen = pickle.load(open(sys.argv[1] + "/lots.pkl", "rb"))
def cell(v, c=3404, f=True): return [l for l in v if l["cell"] == c and (l["fine"] or not f)]
print("== fills by month: share of lots / $ whose fill print stands w ms after the order's own ms (w=1: the first ms that can fill)")
for v in (new, seen):
    b = grant(cell(v)); m = collections.defaultdict(list)
    for l in b: m[month(l["t_out"])].append(l)
    for k in sorted(m):
        x = m[k]; w = [l["t_in"] - l["to"] for l in x]
        print(k, len(x) / 4, "share w=1/2/3-4/5-9/10-99/100+:", *(round(sum(a <= q <= z for q in w) / len(w), 2) for a, z in ((1, 1), (2, 2), (3, 4), (5, 9), (10, 99), (100, 10**9))), "| $", *(round(s([l for l, q in zip(x, w) if a <= q <= z])) for a, z in ((1, 1), (2, 2), (3, 4), (5, 9), (10, 99), (100, 10**9))), "| bounce-blow ms median", st.median(l["tbn"] - l["tb"] for l in x))
print("== an order d ms later (5/6/8/12 ms = the first 1/2/4/8 ms of fills gone, nothing refilled): floor")
for n, v in (("new", new), ("seen", seen)):
    B = s(grant(cell(v)))
    for d, k in ((4, 1), (5, 2), (6, 3), (8, 5), (12, 9), (20, 17)):
        q = grant([l for l in cell(v) if l["t_in"] - l["to"] >= k]); lo, hi = ((20485, 20665) if n == "new" else (20727, 20805)); print(n, d, "ms", len(q) / 4, round(s(q)), f"{100*s(q)/B:.0f}%", [round(x) for x in bands(q, lo, hi)], "fall", round(fall(q)), "months", [round(s([l for l in q if month(l["t_out"]) == m])) for m in sorted({month(l["t_out"]) for l in q})])
print("== model price less walked price, fine step, $ a lot (plus = the book is worse)")
for n, v in (("new", new), ("seen", seen)):
    for f in (True, False):
        b = [l for l in grant(cell(v, 3404, f)) if not l["unk"] and (f or not l["fine"])]; g = sorted(((l["musd"] - l["usd"]) / 4, l["coin"], str(dt(l["t_in"]))[:16], l["sd"], round(l["model"] - l["own"]), round(l["musd"], 1), round(l["usd"], 1)) for l in b)
        neg = [x[0] for x in g if x[0] < 0]; pos = [x[0] for x in g if x[0] > 0]
        print(n, "fine" if f else "off", "book better on", len(neg) / 4, "lots", round(sum(neg)), "$; worse on", len(pos) / 4, round(sum(pos)), "$; book better by over 50 bps:", sum(x[4] < -50 for x in g) / 4, "lots", round(sum(x[0] for x in g if x[4] < -50)), "$; worse by over 100 bps:", sum(x[4] > 100 for x in g) / 4, "lots", round(sum(x[0] for x in g if x[4] > 100)), "$")
        print("   best for us", [x[1:] for x in g[:12:4]], "worst", [x[1:] for x in g[-12::4]])
print("== no change of clock: lots whose stop waited for the news (3404 differs from 1504)")
for n, v in (("new", new), ("seen", seen)):
    a = {(l["g"], l["coin"], l["sd"], l["t_in"]): l for l in grant(cell(v, 1504))}; b = {(l["g"], l["coin"], l["sd"], l["t_in"]): l for l in grant(cell(v))}
    d = [(b[k]["usd"] - a[k]["usd"]) / 4 for k in a.keys() & b.keys()]; print(n, "moved lots", sum(x != 0 for x in d) / 4, "$", round(sum(d)), "worse", round(sum(x for x in d if x < 0)), "better", round(sum(x for x in d if x > 0)))
