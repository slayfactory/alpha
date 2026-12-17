#!/usr/bin/env python3
"""TK-1125 H6: the per-coin tables of `wick_h6.py` - base vs v2 vs H6, fills and $, for 14.10-13.11.2026 and for 14.09-13.11.2026 (entries, UTC, as the runs' `per-coin-last-2-months.csv`). Per coin only: no pooled sum, no average.
Columns (per period; `fills` = positions entered in the period, `usd` = their net at 500 $ a position):
  base   the base layer (setting 0 of the v3 kb: 5 known rungs, 600-s exit)             v2    the v2 headline (setting 3 of the v3 kb: ladder A 40 / 55 / 80 sigma, exit at the live centre)
  v10    the v3 burst row V, W 10 s, g1, POOLED floor 15 sigma, all 10 rungs on (setting 9 here; equals the stored v3 row)   h6all the same rungs with the COIN'S OWN floor (setting 13), all 10 rungs on
  h6     H6 = h6all with the per-coin rung rule: at the window start D a rung j is OFF when the coin's own earlier fills of that j (closed by D, >= 3) lost in sum; the coin's own, walk-forward, on the paper fills of all its rungs
  h6_off fills of h6all the rung rule dropped; *_worst = the worst fill ($).
Usage: python wick_h6_agg.py <h6 out dir (run.npz)> <kb out dir> <v3 kb dir (fills.csv.gz base + v2 headline)> <stored burst kb dir (fills.csv.gz, setting 0 / 9)>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_burst as wb

HEAD, BASE = 3, 0
MINRUNG = 3
PERIODS = {"last-month": ("2026-10-14", "2026-11-13"), "last-2-months": ("2026-09-14", "2026-11-13")}
BPS_USD = 500.0 / 1e4


def ms(d, end=False):
    t = pd.Timestamp(d, tz="UTC")
    return float(t.value // 10**6 + (86_400_000 - 1 if end else 0))


def rung_rule(F, minrung=MINRUNG):
    """F = the fills of ONE row of the run (all coins), columns coin, D, rung, t_out, net. -> bool array `on`: the fill's rung is on at its window start D (the coin's earlier fills of that rung, t_out < D, >= minrung and a negative sum -> off)."""
    on = np.ones(len(F), bool)
    for _, ix in F.groupby("coin").indices.items():
        g = F.iloc[ix]
        rg, D, tout, net = g["rung"].to_numpy(), g["D"].to_numpy(), g["t_out"].to_numpy(), g["net"].to_numpy()
        for r in np.unique(rg):
            m = rg == r
            o = np.argsort(tout[m])
            ts, cs = tout[m][o], np.concatenate([[0.0], np.cumsum(net[m][o])])
            n_before = np.searchsorted(ts, D[m], side="left")                       # earlier fills closed strictly before D
            lose = (n_before >= minrung) & (cs[n_before] < 0)
            tmp = on[ix]
            tmp[m] = ~lose
            on[ix] = tmp
    return on


def load_run(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    syms = z["syms"]
    if os.path.exists(f"{outd}/run-pooled.npz"):                           # the first run: settings 0 / 9 (no coin floor); run.npz then holds setting 13 only
        z0 = np.load(f"{outd}/run-pooled.npz", allow_pickle=False)
        F0 = pd.DataFrame(z0["F"], columns=[str(c) for c in z0["fcols"]])
        F = pd.concat([F0[F0["setting"] != 13], F[F["setting"] == 13]], ignore_index=True)
    F["sym"] = [str(syms[int(c)]) for c in F["coin"]]
    for c in ("coin", "setting", "vid", "sd", "rung"):
        F[c] = F[c].astype(int) if c != "sd" else F[c]
    F["usd"] = F["net"] * BPS_USD
    return F


def per_coin(rows, per):
    """rows: dict name -> DataFrame (sym, t_in, usd[, on]) -> one table per coin."""
    a, b = PERIODS[per]
    lo, hi = ms(a), ms(b, True)
    parts = []
    for name, d in rows.items():
        d = d[(d.t_in >= lo) & (d.t_in <= hi)]
        g = d.groupby("sym")["usd"]
        parts.append(pd.DataFrame({f"{name}_fills": g.size(), f"{name}_usd": g.sum(), f"{name}_worst": g.min()}))
    out = pd.concat(parts, axis=1).fillna(0)
    return out


def coin_floors(outd):
    """Per coin: the min / median / max over its windows of the coin's own floor (p15 of the depth of its earlier known wicks, sigma) - the number that replaced the pooled 15 sigma. Needs the run context on srv (env H6_ATTRS / H6_EVENTS / H6_WATCH)."""
    import coin_fit as cf
    import levers as lv
    A0 = os.environ.get("H6_ATTRS", "/data/tk1125/coin-fit/s1/attrs.npz")
    EV = os.environ.get("H6_EVENTS", "/data/tk1125/setups/tape/events.npz")
    WA = os.environ.get("H6_WATCH", "/data/tk1125/levers/watch/watch.npz")
    M, asyms, _df, _rank, _widx = lv.build_ctx(A0, EV, WA)
    Wf = np.load(f"{outd}/frozen.npz")["Wf"]
    rows = []
    for c in np.unique(Wf[:, 1]).astype(int):
        A = M[M[:, cf.AI["coin"]] == c]
        fl = []
        for D in Wf[Wf[:, 1] == c][:, 2]:
            kn = cf.known_mask(A[:, cf.AI["t_last"]], float(D))
            dk = A[:, cf.AI["depth_sig"]][kn]
            if int(kn.sum()) >= cf.MINKNOWN and int((np.isfinite(dk) & (dk > 0)).sum()) >= 2:
                fl.append(wb.coin_floor(dk))
        if fl:
            rows.append(dict(coin=str(asyms[c]), floor_min=min(fl), floor_med=float(np.median(fl)), floor_max=max(fl), windows=len(fl)))
    return pd.DataFrame(rows)


def main(argv):
    outd, kbout, v3kb, burstkb = argv[:4]
    os.makedirs(kbout, exist_ok=True)
    F = load_run(outd)
    st = pd.read_csv(f"{v3kb}/fills.csv.gz", usecols=["coin", "sym", "setting", "t_in", "usd", "net", "rung", "p_in", "level"])
    base, v2 = st[st.setting == BASE], st[st.setting == HEAD]
    b0 = pd.read_csv(f"{burstkb}/fills.csv.gz", usecols=["coin", "setting", "t_in", "rung", "sd", "net"])
    # reconcile: the settings 0 / 9 of this run against the stored ones (fills and $ per coin), setting 0 against the v2 headline of the v3 kb
    rec = []
    for s, ref, name in ((0, b0[b0.setting == 0], "v2 repro vs stored burst row 0"), (9, b0[b0.setting == 9], "V10 pooled floor vs stored burst row 9")):
        a = F[F.setting == s].groupby("coin")["net"].agg(["size", "sum"])
        r = ref.groupby("coin")["net"].agg(["size", "sum"])
        j = a.join(r, how="outer", lsuffix="_run", rsuffix="_stored").fillna(0)
        rec.append(dict(check=name, coins=len(j), fills_run=int(j.size_run.sum()), fills_stored=int(j.size_stored.sum()), coins_with_fill_diff=int((j.size_run != j.size_stored).sum()), max_abs_net_diff_bps=float((j.sum_run - j.sum_stored).abs().max())))
    a = F[F.setting == 0].groupby("coin")["net"].agg(["size", "sum"])
    r = v2.groupby("coin")["net"].agg(["size", "sum"])
    j = a.join(r, how="outer", lsuffix="_run", rsuffix="_stored").fillna(0)
    rec.append(dict(check="v2 repro vs v2 headline of the v3 kb", coins=len(j), fills_run=int(j.size_run.sum()), fills_stored=int(j.size_stored.sum()), coins_with_fill_diff=int((j.size_run != j.size_stored).sum()), max_abs_net_diff_bps=float((j.sum_run - j.sum_stored).abs().max())))
    pd.DataFrame(rec).to_csv(f"{kbout}/reconcile.csv", index=False)
    print(pd.DataFrame(rec).to_string(), flush=True)
    H = F[F.setting == 13].sort_values(["coin", "t_in"]).reset_index(drop=True)
    H["on"] = rung_rule(H)
    H.to_csv(f"{kbout}/h6-fills.csv.gz", index=False)
    rows = {"base": base, "v2": v2, "v10": F[F.setting == 9], "h6all": H, "h6": H[H.on]}
    fl = coin_floors(outd) if os.environ.get("H6_FLOORS", "1") == "1" else pd.DataFrame(columns=["coin"])
    if len(fl):
        fl.to_csv(f"{kbout}/coin-floors-sigma.csv", index=False)
    tabs = {}
    for per in PERIODS:
        t = per_coin(rows, per)
        t["h6_off"] = t.h6all_fills - t.h6_fills
        t["h6_vs_v2"] = t.h6_usd - t.v2_usd
        t["h6_vs_h6all"] = t.h6_usd - t.h6all_usd
        t = t.reset_index().rename(columns={"sym": "coin"}).sort_values("h6_vs_v2", ascending=False)
        if len(fl):
            t = t.merge(fl.rename(columns={"floor_min": "floor_sigma_min", "floor_med": "floor_sigma_med", "floor_max": "floor_sigma_max", "windows": "floor_windows"}), on="coin", how="left")
        t.to_csv(f"{kbout}/per-coin-{per}.csv", index=False)
        tabs[per] = t
    with open(f"{kbout}/tables.md", "w", encoding="utf-8") as fh:
        for per, t in tabs.items():
            a, b = PERIODS[per]
            fh.write(f"### {per} ({a} .. {b}, entries UTC) - per coin, no pooled sum\n\n")
            cols = ["coin", "base_fills", "base_usd", "v2_fills", "v2_usd", "v10_fills", "v10_usd", "h6all_fills", "h6all_usd", "h6_fills", "h6_usd", "h6_worst", "h6_vs_v2"]
            fh.write("| " + " | ".join(cols) + " |\n|" + "---|" * len(cols) + "\n")
            for _, r in t.iterrows():
                fh.write("| " + " | ".join([str(r["coin"])] + [(f"{r[c]:.0f}" if c.endswith("fills") else f"{r[c]:+.0f}") for c in cols[1:]]) + " |\n")
            fh.write("\n")
    print("agg done: h6 fills", len(H), "on", int(H.on.sum()), "coins", H.sym.nunique(), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
