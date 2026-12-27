# Glue: TK-1125 leverage 2 and reinvestment, the four countings of one book side by side (the reader's `lots.tsv`, nothing decided here).
#   pairs.py union <read dir> <site dir>          the lots of grid 0 taken by any counting -> <site>/lots.tsv (the exporter's input)
#   pairs.py index <index.json> <read dir>        each counting's $ of each lot of the exported index -> index["pairs"]
#   pairs.py check <index.json> <read dir>        each counting of the index against its reader's grid-0 row
#   pairs.py loss <read dir>                      where the doubled $ of f1 go in f2 (all grids, a grid's mean)
import json
import os
import sys

import pandas as pd

KEYS = os.environ.get("PAIRS", "f1,f2,r1,r2").split(",")   # a stretch without a 2x run or fills-cap has f1 alone (PAIRS=f1)
ID = ["phase", "job", "coin", "pos", "lot", "sd", "t_in_ms"]


def lots(d, k):
    sub = k if k[0] == "f" else k + "/last"
    return pd.read_csv(f"{d}/{sub}/lots.tsv", sep="\t", float_precision="round_trip", dtype={"job": str}, na_values=["-"])


def union(d, site):
    U = pd.concat([lots(d, k).assign(of=k) for k in KEYS])
    U = U[U["phase"] == 0].drop_duplicates(ID, keep="first")
    assert not U.duplicated(["coin", "t_in_ms", "sd"]).any(), "two lots of a coin, side and ms"
    U.drop(columns="of").to_csv(f"{site}/lots.tsv", sep="\t", index=False, na_rep="-")
    print(f"union: {len(U)} lots; first taken by " + ", ".join(f"{k} {int((U['of'] == k).sum())}" for k in KEYS))


def index(path, d):
    j = json.load(open(path, encoding="utf-8"))
    T = [dict(zip(j["cols"], r)) for r in j["trades"]]
    cols = ["i", "size", "pnl", "exit_px", "mfe", "mae", "dep", "model_usd"]
    rows = {}
    E = [dict(zip(j["episodes"]["cols"], r)) for r in j["episodes"]["rows"]]
    stake = {i: e["maxsz"] for e in E for i in e["fills"]}  # the $ the exported row is counted on
    for k in KEYS:
        L = lots(d, k)
        L = L[L["phase"] == 0]
        of = {(r.coin, int(r.t_in_ms), 1 if r.sd > 0 else 0): r for r in L.itertuples()}
        out = []
        for t in T:
            r = of.pop((t["sym"], int(t["entry_ms"]), t["lg"]), None)
            if r is None:
                continue
            sd, pin = (1 if t["lg"] else -1), t["entry_px"]
            # the exported row carries the best / worst price as $ of its own size after its fees: read the prices' share back
            pos = stake[t["i"]]
            fees = (1.0 - t["be_px"] / pin) * pos
            gross = sd * (r.p_out - pin) / pin * r.size_usd
            own = gross - r.usd_real
            mfe = None if t["mfe"] is None else round((t["mfe"] + fees) / pos * r.size_usd - own, 6)
            mae = None if t["mae"] is None else round((t["mae"] + fees) / pos * r.size_usd - own, 6)
            out.append([t["i"], round(r.size_usd, 4), r.usd_real, r.p_out, mfe, mae, round(r.dep_usd, 4), r.usd_model])
        assert not of, f"{k}: {len(of)} lots of the reader are not in the index"
        rows[k] = out
    j["pairs"] = dict(cols=cols, rows=rows)
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(j, fh, ensure_ascii=False, separators=(",", ":"))
    print("pairs: " + ", ".join(f"{k} {len(v)} lots, {sum(x[2] for x in v):.4f} $" for k, v in rows.items()))


def check(path, d):
    j = json.load(open(path, encoding="utf-8"))
    T = {r[0]: dict(zip(j["cols"], r)) for r in j["trades"]}
    bad = 0
    for k in KEYS:
        sub = k if k[0] == "f" else k + "/last"
        G = pd.read_csv(f"{d}/{sub}/grid0.tsv", sep="\t")
        P = [dict(zip(j["pairs"]["cols"], r)) for r in j["pairs"]["rows"][k]]
        for side, keep in (("all", lambda lg: True), ("long", lambda lg: lg == 1), ("short", lambda lg: lg == 0)):
            g = G[(G["price"] == "cut_own") & (G["side"] == side)].iloc[0]
            v = sorted((x for x in P if keep(T[x["i"]]["lg"])), key=lambda x: (T[x["i"]]["exit_ms"], T[x["i"]]["entry_ms"]))
            cum = top = dd = 0.0
            for x in v:
                cum += x["pnl"]
                top = max(top, cum)
                dd = max(dd, top - cum)
            a = (len(v), cum, sum(x["pnl"] > 0 for x in v), dd, min(x["pnl"] for x in v))
            b = (round(g["trades"]), g["usd"], round(g["wins"]), g["dd_mean"], g["worst_usd"])
            ok = a[0] == b[0] and a[2] == b[2] and all(abs(a[i] - b[i]) < 2e-4 for i in (1, 3, 4))
            bad += not ok
            print(f"{k} {side}: trades {a[0]} / {b[0]}, net $ {a[1]:.4f} / {b[1]:.4f}, wins {a[2]} / {b[2]}, drawdown $ {a[3]:.4f} / {b[3]:.4f}, worst $ {a[4]:.4f} / {b[4]:.4f}: {'equal' if ok else 'DIFFERS'}")
    sys.exit(3 if bad else 0)


def loss(d):
    a, b = lots(d, "f1").set_index(ID), lots(d, "f2").set_index(ID)
    both, only1, only2 = a.index.intersection(b.index), a.index.difference(b.index), b.index.difference(a.index)
    x, y = a.loc[both], b.loc[both]
    n = a.reset_index()["phase"].nunique()
    fill = (x["net_real"] * (2 * x["size_usd"] - y["size_usd"])).sum()
    exit_ = (y["size_usd"] * (x["net_real"] - y["net_real"])).sum()
    one, two = 2 * a.loc[only1]["usd_real"].sum(), b.loc[only2]["usd_real"].sum()
    print(f"grids {n}; 2 x f1 = {2 * a['usd_real'].sum() / n:.2f} $, f2 = {b['usd_real'].sum() / n:.2f} $, lost {(2 * a['usd_real'].sum() - b['usd_real'].sum()) / n:.2f} $")
    print(f"order not filled whole: {fill / n:.2f} $; exit deeper in the book: {exit_ / n:.2f} $; lots only at 1x: {one / n:.2f} $ ({len(only1) / n:.2f} a grid); only at 2x: {-two / n:.2f} $ ({len(only2) / n:.2f})")
    for k in ("f1", "f2", "r1", "r2"):
        L = lots(d, k)
        under = L["size_usd"] < L["planned_usd"] * (1 - 1e-6)
        print(f"{k}: lots filled under their planned $: {under.sum() / n:.2f} of {len(L) / n:.2f} a grid; their $ {L.loc[under, 'usd_real'].sum() / n:.2f}")


if __name__ == "__main__":
    {"union": union, "index": index, "check": check, "loss": loss}[sys.argv[1]](*sys.argv[2:])
