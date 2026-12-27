# stored lots and order rows only: live (cell 3404), the engine's own 1 s life (3405) and the take of half (stored rows of H-601), joined
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, csv
R = "../../risk-row/"; out = {}
for n, O, rr, pool, tk in (("new", NEW, R + "2026-02-01_2026-07-31", None, "/data/tk1125/risk-set-critic/fj/s4/lots-LST-fine.tsv"), ("seen", SEEN, R + "2026-10-01_2026-12-18-warm", "/data/tk1125/line-wait/walk.tsv", "/data/tk1125/risk-set/out/lots-T-fine.tsv")):
    live = [l for l in load(O, "sn", "walk-news.tsv", {3404}, 1504, pool) if not (l["coin"] == "BABYUSDT" and l["usd"] < -100)]
    life = [l for l in load(O, rr + "/sn", rr + "/walk-life.tsv", {3405}, 0, None, False, O + "/walk-news.tsv")if not (l["coin"] == "BABYUSDT" and l["usd"] < -100)]
    T = {(int(r["grid"]), r["coin"], int(r["sd"]), int(r["t_in_ms"])): r for r in csv.DictReader(open(tk), delimiter="\t")}
    hit = 0
    for l in live:
        l["delay"], l["wait"], l["since"] = l["tbn"] - l["tb"], l["t_in"] - l["to"], l["t_in"] - l["tb"]
        r = T.get((l["g"], l["coin"], l["sd"], l["t_in"])); l["take"] = None
        if r and int(r["take_t_ms"]) > 0 and float(r["take_usd"]) > 0:
            k = l["size"] / float(r["size_usd"]); c = float(r["take_usd"]) / float(r["p_in"]) * k; lim, pin, sd = float(r["take_px"]), float(r["p_in"]), l["sd"]
            got = c * sd * (lim - pin) - c * (lim + pin) * 1.4e-4; l["take"] = (int(r["take_t_ms"]), got, float(r["take_usd"]) * k); l["tusd"] = float(r["usd"]) * k; hit += 1
        else: l["tusd"] = l["usd"]
    for l in life: l["delay"], l["wait"], l["since"], l["take"], l["tusd"] = l["tbn"] - l["tb"], l["t_in"] - l["to"], l["t_in"] - l["tb"], None, l["usd"]
    out[n] = (live, life)
    for nm, v in (("live", live), ("life 1 s", life)):
        for f in (1, 0): b = grant([l for l in v if l["fine"] or not f]); print(n, nm, "fine" if f else "every", round(s(b), 1), len(b) / 4, "fall", round(fall(b), 1), "minus", round(s([l for l in b if l["usd"] < 0])))
    b = grant([l for l in live if l["fine"]]); print(n, "take", round(s(b, "tusd"), 1), "takes a grid", sum(l["take"] is not None for l in b) / 4)
pickle.dump(out, open(sys.argv[1] + "/d.pkl", "wb"))
