# Glue: reads the stored lots with their marks (a result table), a critic's check; no engine, page or later run is built on it
from bl import *
# marks of a coin that climbs, all known at the send; the live list, one 500 $ deposit: the shorts refused | cut to a half | the same number of short coin-days refused at random
f = lambda k, op, v: (lambda l: g(l, k) is not None and (g(l, k) >= v if op == ">" else g(l, k) <= v))
both = lambda *a: (lambda l: all(x(l) for x in a))
near = lambda n, w: (lambda l: g(l, "hi" + w) is not None and g(l, "ref") >= g(l, "hi" + w) * (1 - n))
fell = lambda l: g(l, "s24_1") is not None and g(l, "s24") - g(l, "s24_1") <= -.2
MK = {
 "sum24 <= -0.3 %": f("s24", "<", -.3), "sum24 <= -1 %": f("s24", "<", -1), "sum24 <= -3 %": f("s24", "<", -3), "rate <= -0.1 %": f("rate", "<", -.1), "rate <= -0.5 %": f("rate", "<", -.5),
 "sum fell 0.2 pp in a day": fell, "sum fell and OI up 24 h": lambda l: fell(l) and (g(l, "oi24") or 0) > 0,
 "price 24 h > +20 %": f("p24", ">", .2), "price 24 h > +50 %": f("p24", ">", .5), "price 72 h > +50 %": f("p72", ">", .5), "price 72 h > +100 %": f("p72", ">", 1), "price 7 d > +100 %": f("p168", ">", 1), "price 7 d > +200 %": f("p168", ">", 2),
 "within 5 % of the 24 h high": near(.05, "24h"), "within 5 % of the 72 h high": near(.05, "72h"), "within 5 % of the 7 d high": near(.05, "168h"), "at a 7 d high, 7 d > +50 %": both(near(.05, "168h"), f("p168", ">", .5)),
 "renewed the 24 h high in >= 12 of 72 h": f("newhi", ">", 12), ">= 16 of 72 h": f("newhi", ">", 16), ">= 20 of 72 h": f("newhi", ">", 20), "new highs >= 12, 24 h high within 5 %": both(f("newhi", ">", 12), near(.05, "24h")),
 "OI 24 h > +20 %, price 24 h > +20 %": both(f("oi24", ">", 20), f("p24", ">", .2)), "OI 72 h > +50 %, price 72 h > +50 %": both(f("oi72", ">", 50), f("p72", ">", .5)),
 "sum24 <= -0.3 and price 72 h > +50 %": both(f("s24", "<", -.3), f("p72", ">", .5)), "4 h range > 20 %": f("r4", ">", .2), "4 h range > 40 %": f("r4", ">", .4)}
if __name__ == "__main__":
    q = sys.argv[1]; F = [l for l in read(q) if l["fine"]]; print("live", show(q, F), flush=True)
    for n in MK:
        bad = lambda l: l["sd"] < 0 and MK[n](l); v = [l for l in F if bad(l)]; r = row([l for l in F if not bad(l)])
        h = row([dict(l, size=l["size"] / 2, usd=l["usd"] / 2) if bad(l) else l for l in F]); d = rem(F, bad, 60)
        fm = sorted(x[1] for x in d); um = sorted(x[0] for x in d)
        print(f"{n}\t{q}\t{len(v):4d} lots {len({l['coin'] for l in v}):2d} coins {len({(l['coin'], l['tb'] // DAY) for l in v}):3d} cd {total(v):+6.0f} $ (SIREN {total([l for l in v if l['coin'] == 'SIRENUSDT']):+.0f}) R {R(v):+.2f} rr {rr(v):.2f} | refused {r['usd']:5.0f}/{r['fall']:5.1f} {r['per']:4.1f} rr {r['rr']:.2f} | random {um[30]:5.0f}/{fm[30]:5.1f}, its fall above ours {100 * sum(x > r['fall'] for x in fm) // len(fm)} %, its $ above ours {100 * sum(x > r['usd'] for x in um) // len(um)} % | half {h['usd']:5.0f}/{h['fall']:5.1f} {h['per']:4.1f}", flush=True)
