# TK-1125 site: the two books of the new exit against the stored cells, and the third book's break line against the chart's colour change and the exit.
# usage (srv): python books_check.py <pages data/runs> <stored pass dir (fills.tsv, positions-all.tsv)>
import sys, json
import numpy as np, pandas as pd
runs, stored = sys.argv[1:3]
rd = lambda p: pd.read_csv(p, sep="\t", float_precision="round_trip", keep_default_na=False, na_values=[""])
F, P = rd(f"{stored}/fills.tsv"), rd(f"{stored}/positions-all.tsv")
bad = 0
for book, cell in (("wk-macd-n", 4220), ("wk-macd-s", 4224)):
    d = f"{runs}/{book}/trades"
    j = json.load(open(f"{d}/index.json"))
    E = [dict(zip(j["episodes"]["cols"], r)) for r in j["episodes"]["rows"]]
    f, p = F[(F["cell"] == cell) & (F["phase"] == 0)], P[(P["cell"] == cell) & (P["phase"] == 0)]
    inside = set(p.loc[p["block_close"].notna(), "ep"])
    g = f[f["ep"].isin(inside)].groupby("ep")["net_usd"].sum()
    a = (len(E), sum(e["pnl"] for e in E), 100 * sum(e["pnl"] > 0 for e in E) / len(E), sum(len(e["fills"]) for e in E))
    b = (len(g), g.sum(), 100 * (g > 0).mean(), int(f["ep"].isin(inside).sum()))
    ok = a[0] == b[0] and abs(a[1] - b[1]) < 0.005 and abs(a[2] - b[2]) < 1e-9 and a[3] == b[3]
    bad += not ok
    print(f"{book} cell {cell}: trades {a[0]} / {b[0]}, net $ {a[1]:.2f} / {b[1]:.2f}, win rate % {a[2]:.3f} / {b[2]:.3f}, lots {a[3]} / {b[3]}, lots not closed inside the months {len(f) - b[3]}: {'equal' if ok else 'DIFFERS'}")
    # the break the chart draws: the first colour change after the entry, counted as the page's series() counts it
    mid = {}
    for e in E:
        h = {}
        for i in e["fills"]:
            m = json.load(open(f"{d}/{i}.json"))["macd"]
            for k in range(m["n"]):
                h.setdefault(m["t0"] + k * m["bar"], m["h"][k])
            bar = m["bar"]
        t = sorted(h)
        s = 1 if e["lg"] else -1
        mid[e["ep"]] = next((t[i] + bar for i in range(1, len(t)) if t[i] + bar > e["open_ms"] and t[i] <= e["close_ms"] and s * h[t[i]] > 0 and s * h[t[i - 1]] <= 0), None)
    if book == "wk-macd-s":
        B = json.load(open(f"{runs}/{book}/breaks.json"))
        line = np.array([B[str(e["ep"])][0] - mid[e["ep"]] for e in E if str(e["ep"]) in B and mid[e["ep"]] is not None], float)
        after = np.array([(e["close_ms"] - B[str(e["ep"])][0]) / 1000 for e in E if str(e["ep"]) in B], float)
        print(f"{book}: engine's break minus the colour-change line ms, quantiles 10/50/90 % {np.round(np.quantile(line, [.1, .5, .9]))}; "
              f"exit minus break s, quantiles 10/50/90/99 % {np.round(np.quantile(after, [.1, .5, .9, .99]), 2)}, before the break {int((after < 0).sum())}")
    print(f"{book}: positions with no break line {sum(v is None for v in mid.values())} of {len(E)}")
sys.exit(3 if bad else 0)
