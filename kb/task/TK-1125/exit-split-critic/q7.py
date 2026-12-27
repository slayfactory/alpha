# the page's lot of -30.8 $ (walked, February - July): the worst lots of today's exit on each price
from sp import *
q = sys.argv[2]; L = [x for x in read(q) if x["u"]["fine"]]
for r in ("usual", "mid", "page", "print"):
    o = sorted(play(L, lambda x: "none", r), key=lambda z: z[2])[:3]; print(R[q][0], r, [(x["coin"], x["sd"], x["g"], str(dt(x["t"]))[:19], round(x["size"]), round(u, 1), x["u"]["age"], x["u"]["beyond"]) for x, P, u in o])
o = sorted(L, key=lambda x: (x["u"]["raw"]["old_px"] is not None and x["sd"] * (x["u"]["raw"]["old_px"] - x["p"]) / x["p"] * x["size"]) or 0)[:5]; print("  by the book alone", [(x["coin"], x["sd"], x["g"], str(dt(x["t"]))[:19], round(x["size"]), round(x["sd"] * (x["u"]["raw"]["old_px"] - x["p"]) / x["p"] * x["size"], 1), "usual", round(x["u"]["usd"], 1)) for x in o])
v = [x for x in L if x["u"]["raw"]["own_px"] is not None and x["u"]["raw"]["old_px"] is not None]; print("  the usual price is deeper than the book's own (the tape decides) in", round(100 * sum(x["sd"] * (x["u"]["raw"]["old_px"] - x["u"]["raw"]["own_px"]) > 1e-9 * x["p"] for x in v if x["how"] == "4") / sum(x["how"] == "4" for x in v)), "% of the stops")
