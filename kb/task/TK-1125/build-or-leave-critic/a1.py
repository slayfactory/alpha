from bl import *
# the main table: lots, R, $, the book of the live list; the page: 12 283 / 5 231 lots, 2 105.8 / 954.8 $ in lots, dealt 2 102.0 / 68.1 and 894.6 / 52.4
for q in ("fj", "od"):
    A = read(q); F = [l for l in A if l["fine"]]
    print(q, "lots", len(A), "list", len(F), "$", round(total(A)), round(total(F), 1)); print(show("live", F)); print(show("  long alone", [l for l in F if l["sd"] > 0])); print(show("  short alone", [l for l in F if l["sd"] < 0]))
    print(show("live, first day in", [l for l in read(q, False) if l["fine"]]))
    for nm, S_ in (("list", F), ("outside", [l for l in A if not l["fine"]])):
        for sd in (1, -1):
            v = [l for l in S_ if l["sd"] == sd]; print("  ", nm, "long" if sd > 0 else "short", len(v), "R %.3f [%.3f, %.3f] coin-days %d" % band_r(v))
    fal = lambda l: g(l, "s24") is not None and g(l, "s24_1") is not None and g(l, "s24") - g(l, "s24_1") <= -.2
    r = lambda l: l["sd"] < 0 and fal(l)
    print(show("no short, sum fell 0.2 pp in a day (page row)", [l for l in F if not r(l)]))
    F3 = F
    c = collections.Counter()
    for l in F: c[l["coin"]] += l["usd"]
    top = {x for x, _ in c.most_common(3)}; print("top3", [(x, round(c[x] / 4)) for x in top]); print(show("without the best three", [l for l in F if l["coin"] not in top]))
