# question 1: the same live lots (cell 3404, fine step, one 500 $ deposit), the exit priced by every column the stored walk keeps
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
W = "../2026-10-01_2026-12-18-warm"
for n, O, a in (("Feb-Jul", NEW, ("sn", "walk-news.tsv", None)), ("Oct-Dec", SEEN, (W + "/sn", W + "/walk-news.tsv", "/data/tk1125/line-wait/walk.tsv"))):
    L = [l for l in load(O, a[0], a[1], {3404}, 1504, a[2]) if l["fine"]]; bad = [l for l in L if l["coin"] == "BABYUSDT" and l["usd"] < -100]; print("\n==", n, "lots", len(L), "| the lot out of every page's row:", [(l["g"], round(l["usd"]), round(l["musd"], 1)) for l in bad][:4]); L = [l for l in L if l not in bad]
    fee = 2.0 + 5.0
    def px(c, nobook):
        for l in L:
            q = l["raw"][c]; l["x"] = l["size"] * 1e-4 * ((l["sd"] * (q - l["p_in"]) / l["p_in"] * 1e4 - FEE) if q is not None and not l["unk"] else l["model"] - (l["charge"] if nobook == "charged" else 0))
    # the fee out of the model: net_bps = gross(p_out) - fee, p_out holds the 2 ticks already or not
    k = next(l for l in L if l["raw"]["p_out"]); g = [l["sd"] * (l["raw"]["p_out"] - l["p_in"]) / l["p_in"] * 1e4 - l["model"] for l in L[:200]]; r = [l["sd"] * (l["raw"]["real_px"] - l["p_in"]) / l["p_in"] * 1e4 - l["last"] for l in L[:200] if l["raw"]["real_px"] and not l["unk"]]; print("fee bps in the model", round(min(g), 2), round(max(g), 2), "in the walk", round(min(r), 2), round(max(r), 2)); FEE = sorted(r)[len(r) // 2]
    def out(nm, key):
        b = grant([l for l in L]); print(f"{nm:66} {s(b,key):6.0f} $ fall {fall(b,key):4.0f} | stops {s([l for l in b if l['how']=='4'],key):6.0f} colour {s([l for l in b if l['how']!='4'],key):6.0f} | no book {sum(l['unk'] for l in b)/4:.1f} lots {s([l for l in b if l['unk']],key):.0f}")
    out("the engine's print and 2 steps (the page's «print»)", "musd"); out("the usual ruler (own side's print and the book)", "usd"); out("the worst of the three", "wusd")
    for c in ("p_out", "tape_px", "old_px", "real_px", "own_px", "after_px"):
        for nb in ("print", "charged"): px(c, nb); out(f"{c}, an exit without a book: {nb}", "x")
    b = grant(L); print("beyond the last band", sum(l["beyond"] == "1" for l in b) / 4, "lots, model -> usual", round(s([l for l in b if l["beyond"] == "1"], "musd")), round(s([l for l in b if l["beyond"] == "1"])))
    d = sorted(((l["usd"] - l["musd"]) / 4, l["coin"], l["how"], str(dt(l["t_in"]).date()), round(l["size"]), l["age"]) for l in b); print("lots that lose most by the book, a grid $", [(round(x[0], 1),) + x[1:] for x in d[:6]], "| half of the gap sits in", next(i for i in range(len(d)) if sum(x[0] for x in d[:i]) < .5 * sum(x[0] for x in d)) / 4, "lots a grid")
    for nm, f in (("age 0-20 ms", lambda l: (l["age"] or 0) <= 20), ("age 21-100", lambda l: 20 < (l["age"] or 0) <= 100), ("older", lambda l: (l["age"] or 0) > 100)): v = [l for l in b if f(l)]; print("   ", nm, len(v) / 4, "model", round(s(v, "musd")), "usual", round(s(v)))
