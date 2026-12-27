# question 1, second half: the page's cap (the exit's own print) against the project's (the last print of our side in the exit's ms)
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
W = "../2026-10-01_2026-12-18-warm"; SL = "/data/tk1125/stop-slip/"
for n, O, a, sl in (("Feb-Jul", NEW, ("sn", "walk-news.tsv", None), "new"), ("Oct-Dec", SEEN, (W + "/sn", W + "/walk-news.tsv", "/data/tk1125/line-wait/walk.tsv"), "seen")):
    L = [l for l in load(O, a[0], a[1], {3404}, 1504, a[2]) if l["fine"]]; b = grant(L); FEE = 4.9
    T = {}
    for r in table(SL + sl + "/walk.tsv"):
        if r["cell"] == "3404" and r["how"] == "4": T[(int(r["phase"]), r["coin"], int(r["sd"]), int(r["t_in_ms"]))] = (int(r["s0_t_ms"]), int(r["t_out_ms"])) if r["s0_t_ms"] else None
    def gross(l, q): return l["size"] * 1e-4 * (l["sd"] * (q - l["p_in"]) / l["p_in"] * 1e4 - FEE)
    for l in b:
        sd, R = l["sd"], l["raw"]; l["pr"] = R["p_out"] + sd * 2 * l["step"] * l["p_in"]
        w = lambda *q: (min if sd > 0 else max)(q)
        ok = not l["unk"] and R["old_px"] is not None
        l["page"] = gross(l, w(R["old_px"], l["pr"])) if ok else l["musd"]
        l["print0"] = gross(l, l["pr"])
        l["pageown"] = gross(l, w(R["own_px"], l["pr"])) if ok else l["usd"]
        l["deep"] = sd * (l["pr"] - R["own_px"]) / l["p_in"] * 1e4 if ok else None
        l["deepc"] = sd * (l["pr"] - w(R["old_px"], l["pr"])) / l["p_in"] * 1e4 if ok else None
    print("\n==", n, "lots a grid", len(b) / 4)
    for nm, k in (("the bare print, no steps against", "print0"), ("engine: print and 2 steps", "musd"), ("old_px never better than the exit's print, no book = print (the page's method on the project's bands)", "page"), ("own_px, never better than the exit's print", "pageown"), ("usual ruler", "usd")):
        print(f"{nm:102} {s(b,k):6.0f} / {fall(b,k):4.0f} | stops {s([l for l in b if l['how']=='4'],k):6.0f} others {s([l for l in b if l['how']!='4'],k):6.0f}")
    S = [l for l in b if l["how"] == "4"]; got = [(l, T.get((l["g"], l["coin"], l["sd"], l["t_in"]))) for l in S]; got = [(l, t) for l, t in got if t]
    print("stops a grid", len(S) / 4, "with the trigger's ms", len(got) / 4)
    for nm, f in (("order arrives in the print's own ms", lambda t: t[0] + 4 == t[1]), ("arrives 1-4 ms before the print", lambda t: 0 < t[1] - t[0] - 4 <= 4), ("5-50 ms before", lambda t: 4 < t[1] - t[0] - 4 <= 50), ("more", lambda t: t[1] - t[0] - 4 > 50), ("print earlier than + 4", lambda t: t[1] - t[0] < 4)):
        v = [l for l, t in got if f(t)]
        if v: d = sorted(l["deep"] for l in v if l["deep"] is not None); print(f"  {nm:38} {len(v)/4:6.1f} lots | page's method {s(v,'page'):6.0f} usual {s(v):6.0f} gap {s(v)-s(v,'page'):6.0f} | usual below the exit's print, bps q25/50/75/90", [round(d[int(len(d) * q)], 1) for q in (.25, .5, .75, .9)])
    o = [l for l in b if l["how"] != "4"]; print("  other exits                            ", len(o) / 4, "| page's method", round(s(o, "page")), "usual", round(s(o)))
