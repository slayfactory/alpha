#!/usr/bin/env python3
"""TK-1125 H5: the per-coin tables of `wick_h5.py` (rung levels on a fast centre: the kernel run, settings control / fast3 / fast10) and `wick_h5q.py` (a virtual limit that fires on a jump of the last second, quantiles 0.90 / 0.99)
- base vs v2 vs H5, fills and $, for 14.10-13.11.2026 and for 14.09-13.11.2026 (entries, UTC). Per coin only: no pooled sum, no average anywhere.
Variants (all with the SAME fillability check, >= 500 $ printed at or through the entry price within 1 s of the entry print; `v2f` = the v2 headline fills with the check, the comparator):
  v2f   the v2 headline (kernel control row, equal to the stored fills; reconcile.csv)       f3 / f10   rung levels on a ~3 s / ~10 s centre (new fills, the kernel re-run)
  q90 / q99   the v2 fills whose touch came after a last-second move above the coin's own running 0.90 / 0.99 quantile (taker entry 4 ms after the touch)
H5 = the per-coin rule (the coin's OWN earlier fills only): at a window start D the coin runs the variant with the largest $ over its earlier fills (closed by D), ties -> v2f; fewer than MINKNOWN = 5 earlier v2f fills -> v2f.
Null (coins only): 1 000 draws of a random variant (uniform over the 5) per window of the coin on the same fills; `h5_above_null_p95` = H5 $ above that 95th percentile.
Usage: python wick_h5_agg.py <attrs.npz> <events.npz> <watch.npz> <v3 kb dir> <h5 out dir (run.npz, h5q-fills.csv.gz)> <kb out dir>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv
import wick_h45_layer as wl
import wick_h5 as wh
import wick_only as wo
import wick_only_agg as wa
from coin_fit import POS, MINKNOWN

HEAD = 3
PERIODS = {"last-month": ("2026-10-14", "2026-11-13"), "last-2-months": ("2026-09-14", "2026-11-13")}
BPS_USD = POS / 1e4
VARS = ("v2f", "f3", "f10", "q90", "q99")
MK = 1.4


def ms(d, end=False):
    t = pd.Timestamp(d, tz="UTC")
    return float(t.value // 10**6 + (86_400_000 - 1 if end else 0))


def prep_F(z, df, sym_of):
    F = pd.DataFrame(z["F"], columns=list(wh.FCOLS5))
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["usd"] = F["net"] * POS / 1e4
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    n0 = len(F)
    F = wa.prep(F, EV, TX, sym_of, wo.W24_MS)
    return F, n0 - len(F)


def reconcile(F, kb):
    """The control row against the stored v2 headline fills (setting 3 of the v3 kb): the same fills, to the bps and the ms."""
    z = pd.read_csv(f"{kb}/fills.csv.gz", usecols=["coin", "sd", "rung", "t_in", "net", "t_out", "setting"])
    z = z[z.setting == HEAD]
    key = ["coin", "sd", "rung", "t_in"]
    a = F[F.setting == 0][key + ["net", "t_out"]]
    x = a.merge(z[key + ["net", "t_out"]], on=key, how="outer", suffixes=("_a", "_b"), indicator=True)
    both = x[x["_merge"] == "both"]
    return pd.DataFrame([dict(item="control row vs stored v2 headline fills", fills_a=len(a), fills_b=len(z), matched=len(both), only_a=int((x["_merge"] == "left_only").sum()), only_b=int((x["_merge"] == "right_only").sum()),
                              max_abs_net_bps=float((both.net_a - both.net_b).abs().max()), max_abs_exit_ms=float((both.t_out_a - both.t_out_b).abs().max()))])


def variant_fills(F, Q):
    """One long frame of the fills of the five variants, all with the fillability check: columns as the layer (COLS) + var (index into VARS), t_out."""
    cols = ["coin", "sym", "D", "vid", "sd", "rung", "d_sig", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "k"]
    out = []
    for v, sid in ((0, 0), (1, 1), (2, 2)):
        d = F[(F.setting == sid) & (F.fillable > 0)][cols].copy()
        d["var"] = v
        out.append(d)
    for v, qi in ((3, 0), (4, 1)):
        d = Q[Q[f"ent{qi}"]].copy()
        o = pd.DataFrame({"coin": d.coin.astype(int), "sym": d.sym, "D": d.D, "vid": d.vid, "sd": d.sd, "rung": d.rung, "d_sig": d.d_sig, "t_in": d[f"t_e{qi}"], "p_in": d[f"p_e{qi}"], "t_out": d.t_out_v2, "p_out": d.p_out_v2,
                          "how": np.where(d.fee_out_v2 == MK, 0, 3), "net": d[f"n{qi}"], "level": d[f"p_e{qi}"], "centre": d.centre, "k": d.k})
        o["var"] = v
        out.append(o)
    V = pd.concat(out, ignore_index=True)
    V["usd"] = V.net * BPS_USD
    return V


def pick_all(V):
    """Per coin and window D: the variant the coin runs (its OWN earlier fills only, closed by D). -> DataFrame (coin, D, pick, n_earlier_v2f)."""
    rows = []
    for coin, g in V.groupby("coin"):
        Ds = np.sort(g.D.unique())
        tout = [g[g["var"] == v].t_out.to_numpy() for v in range(len(VARS))]
        usd = [g[g["var"] == v].usd.to_numpy() for v in range(len(VARS))]
        for D in Ds:
            n0 = int((tout[0] <= D).sum())
            if n0 < MINKNOWN:
                rows.append((coin, D, 0, n0))
                continue
            s = np.array([usd[v][tout[v] <= D].sum() for v in range(len(VARS))])
            rows.append((coin, D, int(np.argmax(s)), n0))                                   # ties -> the first = v2f
    return pd.DataFrame(rows, columns=["coin", "D", "pick", "n_earlier"])


def table(kb, V, P, per):
    a, b = PERIODS[per]
    lo, hi = ms(a), ms(b, True)
    f = pd.read_csv(f"{kb}/fills.csv.gz", usecols=["coin", "sym", "setting", "t_in", "usd"])
    f = f[(f.t_in >= lo) & (f.t_in <= hi)]
    out = f[f.setting == 0].groupby("sym").agg(base_fills=("usd", "size"), base_usd=("usd", "sum"))
    out = out.join(f[f.setting == HEAD].groupby("sym").agg(v2_fills=("usd", "size"), v2_usd=("usd", "sum")), how="outer")
    d = V[(V.t_in >= lo) & (V.t_in <= hi)]
    for v, nm in enumerate(VARS):
        g = d[d["var"] == v].groupby("sym")
        out = out.join(pd.DataFrame({f"{nm}_fills": g.size(), f"{nm}_usd": g.usd.sum(), f"{nm}_worst_fill": g.usd.min()}), how="outer")
    dp = d.merge(P[["coin", "D", "pick"]], on=["coin", "D"], how="left")
    h = dp[dp["var"] == dp["pick"]]
    gh = h.groupby("sym")
    out = out.join(pd.DataFrame({"h5_fills": gh.size(), "h5_usd": gh.usd.sum(), "h5_worst_fill": gh.usd.min()}), how="outer")
    for v, nm in enumerate(VARS):
        out = out.join(pd.DataFrame({f"h5_on_{nm}": h[h["var"] == v].groupby("sym").size()}), how="outer")
    out = out.fillna(0).reset_index().rename(columns={"sym": "coin"})
    out["h5_vs_v2"] = out.h5_usd - out.v2_usd
    out["h5_vs_v2f"] = out.h5_usd - out.v2f_usd
    return out.sort_values("h5_vs_v2f", ascending=False)


def null_draws(V, per, nd=1000, seed=7):
    """Per coin: the $ of a RANDOM variant (uniform over the 5, one draw per window) on the same fills -> (per coin p5 / p50 / p95, the number of coins above v2f per draw)."""
    a, b = PERIODS[per]
    lo, hi = ms(a), ms(b, True)
    d = V[(V.t_in >= lo) & (V.t_in <= hi)]
    if d.empty:
        return pd.DataFrame(), np.zeros(nd)
    rng = np.random.default_rng(seed)
    rows, over = [], np.zeros(nd)
    for sym, g in d.groupby("sym"):
        W = g.groupby(["D", "var"]).usd.sum().unstack("var", fill_value=0.0).reindex(columns=range(len(VARS)), fill_value=0.0).to_numpy()      # (windows, 5)
        pk = rng.integers(0, len(VARS), size=(len(W), nd))
        s = W[np.arange(len(W))[:, None], pk].sum(0)
        rows.append(dict(coin=sym, null_p5=np.percentile(s, 5), null_p50=np.percentile(s, 50), null_p95=np.percentile(s, 95)))
        over += s > W[:, 0].sum() + 0.005
    return pd.DataFrame(rows), over


def main():
    attrs_path, events_path, watch_path, kb, h5d, outd = sys.argv[1:7]
    os.makedirs(outd, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{h5d}/run.npz", allow_pickle=True)
    assert [s["name"] for s in wh.SETTINGS] == list(z["settings"]), "the settings of the run differ from the module"
    F, dropped = prep_F(z, df, sym_of)
    print(f"kernel fills {len(F)} (without an episode, dropped: {dropped})", flush=True)
    rec = reconcile(F, kb)
    rec.to_csv(f"{outd}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    Q = pd.read_csv(f"{h5d}/h5q-fills.csv.gz")
    V = variant_fills(F, Q)
    P = pick_all(V)
    V.to_csv(f"{outd}/variant-fills.csv.gz", index=False)
    per_tables = {}
    for per in PERIODS:
        t = table(kb, V, P, per)
        q, cnt = null_draws(V, per)
        t = t.merge(q, on="coin", how="left")
        t["h5_above_null_p95"] = t.h5_usd > t.null_p95
        per_tables[per] = t.round(2)
        per_tables[per].to_csv(f"{outd}/per-coin-{per}.csv", index=False)
        up, dn = int((t.h5_vs_v2f > 0.005).sum()), int((t.h5_vs_v2f < -0.005).sum())
        line = [f"{nm} above v2f on {int((t[f'{nm}_usd'] - t.v2f_usd > 0.005).sum())} below {int((t[f'{nm}_usd'] - t.v2f_usd < -0.005).sum())}" for nm in VARS[1:]]
        print(per, "coins", len(t), "H5 above v2f", up, "below", dn, "equal", len(t) - up - dn, "| " + " | ".join(line), "| random variant above v2f on coins: p50", int(np.percentile(cnt, 50)), "p95", int(np.percentile(cnt, 95)),
              "| coins where H5 is above its own null p95", int(t.h5_above_null_p95.sum()), flush=True)
    dp = V.merge(P[["coin", "D", "pick"]], on=["coin", "D"], how="left")
    h = dp[dp["var"] == dp["pick"]].copy()
    h.to_csv(f"{outd}/h5-fills.csv.gz", index=False)
    P.to_csv(f"{outd}/picks.csv.gz", index=False)
    lay = h[["coin", "D", "vid", "sd", "rung", "d_sig", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "usd", "sym", "k"]]
    nl, nc = wl.write_layer(lay, kb, outd, "h5_usd", per_tables["last-2-months"])
    print("layer fills", nl, "coins", nc, flush=True)


if __name__ == "__main__":
    main()
