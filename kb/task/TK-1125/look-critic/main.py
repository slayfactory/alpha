import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, statistics as st
new, seen = pickle.load(open(sys.argv[1] + "/lots.pkl", "rb"))
RNG = {"new": (20485, 20665), "seen": (20727, 20805)}
def cell(v, c=3404, f=True): return [l for l in v if l["cell"] == c and (l["fine"] or not f)]
def eps(b):  # episodes: same coin, side, fills within 60 s, whatever the grid
    d = collections.defaultdict(list); out = []
    for l in b: d[(l["coin"], l["sd"])].append(l)
    for v in d.values():
        v.sort(key=lambda a: a["t_in"]); cur = [v[0]]
        for l in v[1:]:
            if l["t_in"] - cur[-1]["t_in"] <= 60000: cur.append(l)
            else: out.append(cur); cur = [l]
        out.append(cur)
    return out
def day(l): return (l["t_out"] + G4) // DAY
for name, v in (("new", new), ("seen", seen)):
    lo, hi = RNG[name]; b = grant(cell(v)); E = eps(b); T = s(b)
    print(f"\n== {name}: {T:.0f} $ lots/grid {len(b)/4:.1f} episodes {len(E)} grids each", [round(sum(l['usd'] for l in b if l['g']==g)) for g in GRIDS], "falls", [round(fall([l for l in b if l['g']==g])*4,1) for g in GRIDS])
    ee = sorted((sum(l["usd"] for l in e) / 4 for e in E), reverse=True); n1 = max(1, round(len(E) * .01))
    lots = sorted((l["usd"] / 4 for l in b), reverse=True); k1 = round(len(b) * .01)
    print(f"without best 1% lots ({k1/4:.1f}/grid): {T-sum(lots[:k1]):.0f}; best 1% episodes ({n1}): {T-sum(ee[:n1]):.0f}; 5%: {T-sum(ee[:round(len(E)*.05)]):.0f}; 10%: {T-sum(ee[:round(len(E)*.1)]):.0f}; top10 ep {sum(ee[:10]):.0f} ({100*sum(ee[:10])/T:.0f}%)")
    for nm, f in (("day", day), ("coin", lambda l: l["coin"]), ("month", lambda l: month(l["t_out"]))):
        c = collections.Counter()
        for l in b: c[f(l)] += l["usd"] / 4
        top = c.most_common(5); print(nm, len(c), "top", [(k if nm != "day" else str(dt(k * DAY - G4).date()), round(x)) for k, x in top], "without 1/3/5:", *(round(T - sum(x for _, x in c.most_common(k))) for k in (1, 3, 5)), "neg", sum(x < 0 for x in c.values()))
    b5 = collections.Counter()
    for l in b: b5[day(l)] += l["usd"] / 4
    best5 = {d for d, _ in b5.most_common(5)}; bc = collections.Counter()
    for l in b: bc[l["coin"]] += l["usd"] / 4
    best3 = {d for d, _ in bc.most_common(3)}
    left = [l for l in b if day(l) not in best5 and l["coin"] not in best3 and l["usd"] < lots[k1] * 4]
    print("without all three at once:", round(s(left)), "of", round(T), "lots", len(left) / 4)
    w = collections.defaultdict(lambda: [0, 0.0])
    for l in b: k = (day(l) + 3) // 7; w[k][0] += 1; w[k][1] += l["usd"] / 4
    ks = range((lo + 3) // 7, (hi + 3) // 7 + 1)
    print("weeks", " ".join(f"{dt(((k*7)-3)*DAY).strftime('%d.%m')}:{w[k][1]:.0f}/{w[k][0]/4:.0f}" for k in ks))
    print("weeks<0", sum(w[k][1] < 0 for k in ks), "of", len(ks), "weeks with <=2 trades", sum(w[k][0] / 4 <= 2 for k in ks), "days without a trade", hi - lo + 1 - len({l['t_in']//DAY for l in b}))
    # longest stretch without a new high, days, by grid
    out = []
    for g in GRIDS:
        c = top = 0.0; since = lo * DAY; mx = (0, 0)
        for l in sorted((l for l in b if l["g"] == g), key=lambda a: a["t_out"]):
            c += l["usd"]; mx = max(mx, (l["t_out"] - since, since))
            if c >= top: top = c; since = l["t_out"]
        mx = max(mx, ((hi + 1) * DAY - since, since)); out.append((round(mx[0] / DAY, 1), str(dt(mx[1]).date())))
    print("no new high, days", out)
    rows = collections.Counter(); 
    for l in b: rows[l["t_in"] // DAY] += l["usd"] / 4
    d = [rows[x] for x in range(lo, hi + 1)]
    r30 = [sum(d[i:i + 30]) for i in range(len(d) - 29)]; print("rolling 30 d: <0", sum(x < 0 for x in r30), "of", len(r30), "min", round(min(r30)), "max", round(max(r30)), "days +/0/-", sum(x > 0 for x in d), sum(x == 0 for x in d), sum(x < 0 for x in d))
    print("lot size $ median", st.median(l["size"] for l in b), "p90", sorted(l["size"] for l in b)[int(.9 * len(b))], "hold s median", st.median((l["t_out"] - l["t_in"]) / 1e3 for l in b))
    u = [l for l in b if l["unk"]]; print("no book: lots", len(u) / 4, "$", round(s(u)), "model $", round(s(u, "musd")), "| rest $", round(T - s(u)))
print("\n== months: $, trades, episodes, R, won, mean win R, mean loss R, blow% median, MFE med %, size med, coins, long$, short$")
for name, v in (("new", new), ("seen", seen)):
    b = grant(cell(v)); m = collections.defaultdict(list); end = (RNG[name][1] + 1) * DAY - G4 - 1
    for l in b: m[month(min(l["t_out"], end))].append(l)
    for k in sorted(m):
        x = m[k]; r = [l["usd"] / 5 for l in x]; wi = [a for a in r if a > 0]; lo_ = [a for a in r if a <= 0]; e = eps(x); er = [sum(l["usd"] for l in q) / len(q) / 5 for q in e]
        se = st.stdev(er) / len(er) ** .5
        print(k, round(s(x)), len(x) / 4, len(e), f"R {st.mean(r):.2f} ep {st.mean(er):.2f}+-{se:.2f} won {len(wi)/len(r):.2f} win {st.mean(wi):.2f} loss {st.mean(lo_):.2f} blow {st.median(l['blow'] for l in x):.1f} mfe {st.median(l['mfe'] for l in x)/100:.2f} size {st.median(l['size'] for l in x):.0f} coins {len({l['coin'] for l in x})} fall {fall(x):.0f} L {s([l for l in x if l['sd']>0]):.0f} S {s([l for l in x if l['sd']<0]):.0f}")
