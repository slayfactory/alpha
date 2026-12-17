#!/usr/bin/env python3
"""TK-1125 H8: the per-coin tables of `wick_h8.py` - v2 vs H1 vs H2 (vs H6) vs every stacked sub-variant, fills and $, for the last month (entries 14.10.2026 .. 13.11.2026 UTC) and the last two months (from 14.09.2026).
Per coin only: no pooled sum, no average anywhere; counts of coins only. A 'stack' = one side of one coin, entries within 600 s of each other; its $ is the worst the coin had.
Rows: v2 (this run, reconciled to the stored v2), H1 = the stored H1 run (variant a + b, setting 103 of `h1-burst-life`), H2 = the stored H2 run (`h2-sell-first`, setting 3), H6 = the stored H6 run (own floor + rung rule, rows `on`),
and of this run: H1a (block only), S4 FG (the first-buy guard alone), S1 = H1a + FG, S2 = H1a + H4 stall, S3 = H1a + FG + H4, S5 = H6 + H1a, S6 = H6 + H1a + FG (+ the control columns S2f / S3f = the same fills with the fillability check and the touch entry).
Usage: python wick_h8.py agg <run dir (run.npz)> <kb out dir> [<h1 kb dir> <h2 kb dir> <h6 kb dir>]"""
import datetime as dt
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h2_agg as ha

POS = 500.0
TOL = 0.005
PERIODS = (("last-month", "2026-10-14"), ("last-2-months", "2026-09-14"))
END = "2026-11-13"
# key: (label, source, id)   source "run" = a setting of this run, "h1" / "h2" / "h6" = a stored run
ROWS = (("v2", "v2", "run", 200), ("h1", "H1", "h1", 103), ("h2", "H2", "h2", 3), ("h6", "H6", "h6", 13),
        ("h1a", "H1a", "run", 201), ("s4", "S4 FG", "run", 202), ("s1", "S1 H1+FG", "run", 203), ("s2", "S2 H1+H4", "run", 220), ("s3", "S3 H1+FG+H4", "run", 221),
        ("s5", "S5 H6+H1", "run", 207), ("s6", "S6 H6+H1+FG", "run", 209))
SUBS = ("s1", "s2", "s3", "s4", "s5", "s6")
SUBNAME = {"s1": "S1 = H1 block + first-buy guard", "s2": "S2 = H1 block + H4 stall entry", "s3": "S3 = H1 block + first-buy guard + H4 stall entry", "s4": "S4 = first-buy guard alone (control, not a stack)",
           "s5": "S5 = H6 depth + H1 block", "s6": "S6 = H6 depth + H1 block + first-buy guard"}
CONTROL = (("s2f", "S2f (H1a fills, touch, fillable)", 220), ("s3f", "S3f (S1 fills, touch, fillable)", 221))
SIDE = {1.0: "buy", -1.0: "sell"}


def ms(d, end=False):
    t = pd.Timestamp(d, tz="UTC")
    return float(t.value // 10**6 + (86_400_000 - 1 if end else 0))


def load(outd, h1kb, h2kb, h6kb):
    z = np.load(f"{outd}/run.npz", allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    syms = z["asyms"]
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["sym"] = [str(syms[c]) for c in F["coin"]]
    F["usd"] = F["net"] * POS / 1e4
    OV = pd.DataFrame(z["OV"], columns=[str(c) for c in z["ovcols"]])
    OV["coin"] = OV["coin"].astype(int)
    OV["ov"] = OV["ov"].astype(int)
    OV["sym"] = [str(syms[c]) for c in OV["coin"]]
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    S = {}
    if h1kb:
        a = pd.read_csv(f"{h1kb}/fills.csv.gz", float_precision="round_trip")
        S["h1"] = a[a["setting"] == 103].copy()
        S["h1_v2"] = a[a["setting"] == 4].copy()
        S["h1_h1a"] = a[a["setting"] == 101].copy()
    if h2kb:
        a = pd.read_csv(f"{h2kb}/fills.csv.gz", float_precision="round_trip")
        S["h2"] = a[a["setting"] == 3].copy()
    if h6kb:
        a = pd.read_csv(f"{h6kb}/h6-fills.csv.gz", float_precision="round_trip")
        S["h6"] = a[(a["setting"] == 13) & (a["on"])].copy()
        S["h6_all"] = a[a["setting"] == 13].copy()
    for k, d in S.items():
        d["usd"] = d["net"] * POS / 1e4
    return F, OV, W, S


def rows_of(key, src, sid, F, S):
    if src == "run":
        return F[F["setting"] == sid]
    return S.get(key, pd.DataFrame(columns=F.columns))


def per_coin_row(f, lo, hi):
    """coin -> n, usd, buy / sell usd, worst fill, worst stack for the fills entered in [lo, hi]."""
    f = f[(f["t_in"] >= lo) & (f["t_in"] <= hi)]
    out = {}
    for sym, g in f.groupby("sym"):
        ws, _ = ha.worst_stack(g)
        out[sym] = dict(n=len(g), usd=float(g["usd"].sum()), buy_usd=float(g.loc[g["sd"] == 1, "usd"].sum()), sell_usd=float(g.loc[g["sd"] == -1, "usd"].sum()),
                        buy_n=int((g["sd"] == 1).sum()), sell_n=int((g["sd"] == -1).sum()), worst_fill=float(g["usd"].min()), worst_stack=ws)
    return out


def wide(F, OV, S, lo, hi):
    pcs = {}
    for key, _, src, sid in ROWS:
        pcs[key] = per_coin_row(rows_of(key, src, sid, F, S), lo, hi)
    for key, _, ovid in CONTROL:                                                       # the control: the touch entry with the fillability check, on the fills of the overlay's source row
        o = OV[(OV["ov"] == ovid) & (OV["t_in"] >= lo) & (OV["t_in"] <= hi) & (OV["ent0"] == 1)].copy()
        o["usd"] = o["n0"] * POS / 1e4
        o["t_in"] = o["t_in"]
        pcs[key] = per_coin_row(o.rename(columns={"usd": "usd"})[["sym", "sd", "t_in", "usd"]], lo, hi)
    coins = sorted({c for d in pcs.values() for c in d})
    keys = [k for k, *_ in ROWS] + [k for k, *_ in CONTROL]
    cols = {"coin": coins}
    for k in keys:
        d = pcs[k]
        for col in ("n", "usd", "buy_usd", "sell_usd", "buy_n", "sell_n", "worst_fill", "worst_stack"):
            cols[f"{k}_{col}"] = [d.get(c, {}).get(col, 0) for c in coins]
    return pd.DataFrame(cols)


def counts(T, a, b):
    d = T[f"{a}_usd"] - T[f"{b}_usd"]
    has = (T[f"{a}_n"] > 0) | (T[f"{b}_n"] > 0)
    d = d[has]
    return int((d > TOL).sum()), int((d < -TOL).sum()), int((d.abs() <= TOL).sum()), int(has.sum())


def cell(T, k):
    return [f"{int(n)} / {u:+.0f}" if n else "-" for n, u in zip(T[f"{k}_n"], T[f"{k}_usd"])]


def md_table(df):
    cols = list(df.columns)
    out = ["| " + " | ".join(cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        out.append("| " + " | ".join(str(r[c]) for c in cols) + " |")
    return "\n".join(out)


def compare(name, a, b, tol=0.0):
    """Reconcile two fill tables on (coin, sd, rung, t_in) (as-of match within `tol` ms: the stored csv of H1 keeps 12 significant digits of the ms)."""
    key = ["coin", "sd", "rung"]
    a = a[key + ["t_in", "net", "t_out"]].copy().sort_values("t_in")
    b = b[key + ["t_in", "net", "t_out"]].copy().sort_values("t_in")
    for d in (a, b):
        d["coin"], d["sd"], d["rung"] = d["coin"].astype(int), d["sd"].astype(float), d["rung"].astype(int)
    m = pd.merge_asof(a, b, on="t_in", by=key, tolerance=tol, direction="nearest", suffixes=("_a", "_b"))
    ok = m["net_b"].notna()
    return dict(item=name, fills_a=len(a), fills_b=len(b), matched=int(ok.sum()), only_a=int((~ok).sum()), only_b=int(len(b) - ok.sum()),
                max_abs_net_bps=float((m["net_a"] - m["net_b"])[ok].abs().max()) if ok.any() else np.nan, max_abs_exit_ms=float((m["t_out_a"] - m["t_out_b"])[ok].abs().max()) if ok.any() else np.nan)


def reconcile(F, S):
    R = []
    s = lambda i: F[F["setting"] == i]
    if "h1_v2" in S:
        R.append(compare("v2 (this run) vs stored v2 of the H1 run", s(200), S["h1_v2"], 20.0))
        R.append(compare("H1a (this run) vs stored H1a of the H1 run (setting 101)", s(201), S["h1_h1a"], 20.0))
    if len(s(204)) and "h6_all" in S:
        R.append(compare("H6all (this run, no block) vs stored H6 all rungs (setting 13)", s(204), S["h6_all"], 1.0))
        R.append(compare("H6 (this run, no block, rung rule) vs stored H6 rows on", s(205), S["h6"], 1.0))
    R.append(compare("FG sells vs v2 sells (the guard touches buys only)", s(202)[s(202)["sd"] == -1], s(200)[s(200)["sd"] == -1]))
    R.append(compare("S1 sells vs H1a sells", s(203)[s(203)["sd"] == -1], s(201)[s(201)["sd"] == -1]))
    R.append(compare("H6+H1a+FG paper sells vs H6+H1a paper sells", s(208)[s(208)["sd"] == -1], s(206)[s(206)["sd"] == -1]))
    return pd.DataFrame(R)


def layer_files(F, W, kb, setting):
    """The chosen row as a RUN DIRECTORY for `wick_page_runs.run_fills` (fills.csv.gz with the setting, windows.csv.gz, the per-coin csv holds the $ the exporter reconciles to the cent)."""
    L = F[F["setting"] == setting].copy()
    L["d_sig"] = L["mult"]
    L["k"] = 0
    L["pos"] = POS
    L.drop(columns=["fade_ms", "unit"], errors="ignore").to_csv(f"{kb}/fills.csv.gz", index=False)
    W.to_csv(f"{kb}/windows.csv.gz", index=False)
    return L


def main(argv):
    outd, kb = argv[:2]
    h1kb = argv[2] if len(argv) > 2 else "/data/tk1125/wick-h1f/kb"
    h2kb = argv[3] if len(argv) > 3 else "/data/tk1125/wick-h2/kb"
    h6kb = argv[4] if len(argv) > 4 else "/data/tk1125/wick-h6/kb"
    os.makedirs(kb, exist_ok=True)
    F, OV, W, S = load(outd, h1kb, h2kb, h6kb)
    print(f"fills {len(F)} of settings {sorted(F['setting'].unique())}; overlay rows {len(OV)}", flush=True)
    rec = reconcile(F, S)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    hi = ms(END, end=True)
    md = ["# TK-1125 H8: per-coin tables (generated by `wick_h8_agg.py`; entries by UTC day; no pooled sums, no averages)", ""]
    best = {}
    for tag, d0 in PERIODS:
        lo = ms(d0)
        T = wide(F, OV, S, lo, hi)
        T.to_csv(f"{kb}/per-coin-{tag}.csv", index=False)
        cnt = []
        for k in SUBS + ("h1a",):
            for ref in ("v2", "h1", "h2", "h6"):
                up, dn, tie, n = counts(T, k, ref)
                cnt.append(dict(row=k, vs=ref, above=up, below=dn, equal=tie, coins=n, period=tag))
        for ref in ("h1", "h2", "h6"):
            up, dn, tie, n = counts(T, ref, "v2")
            cnt.append(dict(row=ref, vs="v2", above=up, below=dn, equal=tie, coins=n, period=tag))
        for k, _, ovid in CONTROL:
            src = "s2" if k == "s2f" else "s3"
            up, dn, tie, n = counts(T, src, k)
            cnt.append(dict(row=src, vs=k, above=up, below=dn, equal=tie, coins=n, period=tag))
        C = pd.DataFrame(cnt)
        C.to_csv(f"{kb}/counts-of-coins-{tag}.csv", index=False)
        best[tag] = {k: int(C[(C["row"] == k) & (C["vs"] == "v2")]["above"].iloc[0]) for k in SUBS if k != "s4"}
        disp = pd.DataFrame({"coin": T["coin"].str.replace("USDT", "", regex=False)})
        for key, label, *_ in ROWS:
            disp[label] = cell(T, key)
        md += [f"## {tag} (entries from {d0} to {END}, UTC): {len(T)} coins with a fill in any row; cell = fills / $ (500 $ a position)", "", md_table(disp), "",
               f"### Counts of coins, {tag}: row above / below / equal to the reference, on the coins with a fill in either", "", md_table(C), ""]
    ch = pd.DataFrame([dict(period=t, **b) for t, b in best.items()])
    ch.to_csv(f"{kb}/best-subvariant-counts.csv", index=False)
    pick = max((k for k in SUBS if k != "s4"), key=lambda k: (best["last-2-months"][k], best["last-month"][k]))      # the layer = the stack with the most coins above v2 in the layer's period (two months), the month breaks a tie
    sid = next(i for key, _, _, i in ROWS if key == pick)
    layer_files(F, W, kb, sid)
    pd.DataFrame([dict(layer="wk-h8", row=pick, name=SUBNAME[pick], setting=sid, coins_above_v2_2months=best["last-2-months"][pick], coins_above_v2_month=best["last-month"][pick])]).to_csv(f"{kb}/layer-choice.csv", index=False)
    print(f"layer wk-h8 = {pick} (setting {sid})", flush=True)
    md += ["### Coins above v2, per sub-variant (S4 = control, not a stack)", "", md_table(ch), ""]
    open(f"{kb}/tables.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    F.to_csv(f"{kb}/h8-fills.csv.gz", index=False)
    OV.to_csv(f"{kb}/h4-overlay-fills.csv.gz", index=False)
    print("agg done", flush=True)
    print(ch.to_string(), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
