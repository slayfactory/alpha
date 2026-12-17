#!/usr/bin/env python3
"""TK-1125 H9: the per-coin risk tables of `wick_h9.py`. Per coin only: no pooled sum, no average.
Owner: «Какая просадка на каждой монете … Макс убыток … Сколько лоссов подряд» · «никаких средних или общих значений».
For every coin, every variant, for 14.10-13.11.2026 (last-month) and 14.09-13.11.2026 (last-2-months), entries by UTC date (`wick_h9_risk.py`): fills, net $, capital = the maximum open positions x 500 $, net % of the capital, drawdown % of the capital
(running realised $ by exit time), the worst fill in % of its own 500-$ position, the longest run of losing fills.
Files: risk-<period>.csv (long: coin x variant), tables-<period>.md, vs-h6c-<period>.csv (per coin and variant: the fills of h6c the variant did not take and the ones it added, their $), stack-h6c-<period>.csv (h6c fills by the same-side stack at the
decision: 0, 1, 2-4, 5+ already open), counts-<period>.md (a count of coin rows, never a sum of $), reconcile.csv (variant 0 against `h6-fills.csv.gz` of the H6 run, fill by fill).
Layer: `python wick_h9_agg.py layer <run out dir> <variant> <v3 kb dir> <layer run dir>` writes the run directory the Trades-tab exporter reads (the fills of ONE variant).
Usage: python wick_h9_agg.py <h9 out dir (run.npz)> <kb out dir> <h6 kb dir (h6-fills.csv.gz)>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h6_agg as ha
import wick_h9_risk as rk
from wick_h67_layer import how_of

PERIODS = ha.PERIODS
SETTINGS = {130: "h6c", 131: "h6c+H1", 132: "cap2", 133: "cap3", 134: "cap5"}
ORDER = ["h6c", "h6c+H1", "cap2", "cap3", "cap5"]
KEY = ["coin", "D", "rung", "sd", "t_in"]


def load(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F["sym"] = [str(z["syms"][int(c)]) for c in F["coin"]]
    F["usd"] = F["net"] * rk.BPS_USD
    F["variant"] = F["setting"].astype(int).map(SETTINGS)
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    W["variant"] = W["variant"].astype(int)
    return F, W


def reconcile(F, H):
    """Variant 0 of the run against the stored setting-13 fills (the h6c fills), every coin: fill by fill (coin, window D, rung, side, entry ms)."""
    v0 = F[F.setting == 130]
    m = v0[KEY + ["net", "t_out"]].merge(H[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_run", "_stored"), indicator=True)
    both = m[m["_merge"] == "both"]
    return dict(check="variant 0 (h6c, no block, no cap) of this run vs h6-fills.csv.gz, fill by fill", coins=int(v0.sym.nunique()), fills_run=len(v0), fills_stored=len(H), only_in_run=int((m["_merge"] == "left_only").sum()),
                only_in_stored=int((m["_merge"] == "right_only").sum()), max_abs_net_diff_bps=float((both.net_run - both.net_stored).abs().max()) if len(both) else float("nan"),
                max_abs_tout_diff_ms=float((both.t_out_run - both.t_out_stored).abs().max()) if len(both) else float("nan"))


def risk_long(F, per):
    a, b = PERIODS[per]
    rows = []
    for v in ORDER:
        T = rk.risk_table(F[F.variant == v], ha.ms(a), ha.ms(b, True))
        if len(T):
            T = T.reset_index().rename(columns={"sym": "coin"})
            T.insert(1, "variant", v)
            rows.append(T)
    R = pd.concat(rows, ignore_index=True)
    R["variant"] = pd.Categorical(R["variant"], ORDER, ordered=True)
    return R.sort_values(["coin", "variant"]).reset_index(drop=True)


def vs_h6c(F, per):
    """Per coin and variant: the fills of h6c (variant 0) that the variant did not take (key match), the fills it has that h6c has not (a rung re-armed after a block), their $ (each in its own run)."""
    a, b = PERIODS[per]
    lo, hi = ha.ms(a), ha.ms(b, True)
    G = F[(F.t_in >= lo) & (F.t_in <= hi)]
    v0 = G[G.variant == "h6c"]
    rows = []
    for v in ORDER[1:]:
        g = G[G.variant == v]
        m = v0[KEY + ["sym", "usd"]].merge(g[KEY + ["sym", "usd"]], on=KEY, how="outer", suffixes=("_h6c", "_var"), indicator=True)
        m["sym"] = m["sym_h6c"].fillna(m["sym_var"])
        for sym, x in m.groupby("sym"):
            d, ad = x[x["_merge"] == "left_only"], x[x["_merge"] == "right_only"]
            rows.append(dict(coin=sym, variant=v, dropped_n=len(d), dropped_h6c_usd=float(d.usd_h6c.sum()), added_n=len(ad), added_usd=float(ad.usd_var.sum())))
    return pd.DataFrame(rows)


def stack_h6c(F, per):
    """h6c fills by the number of the same-side positions already open at the decision (n_open): 0, 1, 2-4, 5+. n and $ per coin."""
    a, b = PERIODS[per]
    g = F[(F.variant == "h6c") & (F.t_in >= ha.ms(a)) & (F.t_in <= ha.ms(b, True))].copy()
    g["bin"] = pd.cut(g.n_open, [-1, 0, 1, 4, 10**6], labels=["0", "1", "2-4", "5+"])
    rows = []
    for sym, x in g.groupby("sym"):
        r = dict(coin=sym, fills=len(x), max_same_side_open=int(x.n_open.max()) + 1)
        for k in ("0", "1", "2-4", "5+"):
            y = x[x.bin == k]
            r[f"n_{k}"] = len(y)
            r[f"usd_{k}"] = float(y.usd.sum())
        rows.append(r)
    return pd.DataFrame(rows)


def md_table(R, per, V):
    a, b = PERIODS[per]
    out = [f"### {per} ({a} .. {b}, entries UTC) - per coin and variant; capital = the most positions open at once x 500 $; net, drawdown in % of that capital; worst = the worst fill in % of its own 500-$ position\n",
           "| coin | variant | fills | net $ | capital $ | net % | drawdown $ | drawdown % | worst fill % | losses in a row |", "|---|---|---|---|---|---|---|---|---|---|"]
    for c, x in R.groupby("coin", sort=False):
        for _, r in x.iterrows():
            out.append(f"| {c} | {r['variant']} | {int(r['fills'])} | {r['usd']:+.0f} | {r['capital']:.0f} | {r['net_pct']:+.1f} | {r['dd_usd']:.0f} | {r['dd_pct']:.1f} | {r['worst_pct']:.1f} | {int(r['max_loss_run'])} |")
    return "\n".join(out) + "\n"


def counts_md(R, per):
    """Over the coins with a fill in h6c: how many coin rows a variant is below / equal / above h6c in drawdown %, and below / equal / above in net % (counts of rows, not sums)."""
    base = R[R.variant == "h6c"].set_index("coin")
    out = [f"### {per}: coins with a fill in h6c = {len(base)}; counts of coin rows (not a sum of $)\n", "| variant | drawdown % lower | equal | higher | net % higher | equal | lower | coins with no fill left |", "|---|---|---|---|---|---|---|---|"]
    for v in ORDER[1:]:
        x = R[R.variant == v].set_index("coin").reindex(base.index)
        nofill = int(x.fills.isna().sum())
        ddv = x.dd_pct.fillna(0.0) - base.dd_pct
        npv = x.net_pct.fillna(0.0) - base.net_pct
        out.append(f"| {v} | {int((ddv < -0.05).sum())} | {int((ddv.abs() <= 0.05).sum())} | {int((ddv > 0.05).sum())} | {int((npv > 0.05).sum())} | {int((npv.abs() <= 0.05).sum())} | {int((npv < -0.05).sum())} | {nofill} |")
    return "\n".join(out) + "\n"


def layer(outd, variant, v3kb, rund):
    """The run directory of the Trades-tab exporter (`wick_page_runs.run_fills`) for ONE variant: fills.csv.gz (setting 4 as the headline of the other runs, `pos` = 500), windows.csv.gz, per-coin-last-2-months.csv (column `h9_usd` = the per-coin $ the exporter reconciles to the cent)."""
    F, _ = load(outd)
    H = F[F.variant == variant]
    a, b = PERIODS["last-2-months"]
    H = H[(H.t_in >= ha.ms(a)) & (H.t_in <= ha.ms(b, True))].sort_values(["coin", "t_in"])
    f = pd.DataFrame({"coin": H.coin.astype(int), "D": H.D, "setting": 4, "vid": H.vid, "sd": H.sd, "rung": H.rung, "d_sig": H.mult, "mult": H.mult, "t_in": H.t_in, "p_in": H.p_in, "t_out": H.t_out, "p_out": H.p_out,
                      "how": how_of(H.sd.to_numpy(), H.p_in.to_numpy(), H.p_out.to_numpy(), H.net.to_numpy()), "net": H.net, "level": H.level, "centre": H.centre, "usd": H.net * rk.POS / 1e4, "sym": H.sym, "k": 0, "pos": rk.POS})
    os.makedirs(rund, exist_ok=True)
    f.to_csv(f"{rund}/fills.csv.gz", index=False)
    pd.read_csv(f"{v3kb}/windows.csv.gz").to_csv(f"{rund}/windows.csv.gz", index=False)
    t = f.groupby("sym").usd.sum().rename("h9_usd").reset_index().rename(columns={"sym": "coin"})
    t.to_csv(f"{rund}/per-coin-last-2-months.csv", index=False)
    print(variant, "layer fills", len(f), "coins", f.sym.nunique(), "usd", round(float(f.usd.sum()), 2))


def main(argv):
    outd, kbout, h6kb = argv[:3]
    os.makedirs(kbout, exist_ok=True)
    F, W = load(outd)
    H = pd.read_csv(f"{h6kb}/h6-fills.csv.gz", float_precision="round_trip")
    rec = reconcile(F, H)
    pd.DataFrame([rec]).to_csv(f"{kbout}/reconcile.csv", index=False)
    print(rec, flush=True)
    F.sort_values(["variant", "coin", "t_in"]).drop(columns=["variant"]).to_csv(f"{kbout}/fills.csv.gz", index=False)
    Wv = W[W.variant >= 0].groupby(["coin", "variant"])[["fills", "blocked_fade", "blocked_cap"]].sum().reset_index()
    Wv["coin"] = [str(np.load(f"{outd}/run.npz")["syms"][int(c)]) for c in Wv.coin]
    Wv["variant"] = Wv["variant"].map(dict(enumerate(ORDER)))
    Wv.to_csv(f"{kbout}/blocked-candidates-by-coin.csv", index=False)
    for per in PERIODS:
        R = risk_long(F, per)
        R.to_csv(f"{kbout}/risk-{per}.csv", index=False)
        vs_h6c(F, per).to_csv(f"{kbout}/vs-h6c-{per}.csv", index=False)
        stack_h6c(F, per).to_csv(f"{kbout}/stack-h6c-{per}.csv", index=False)
        # coins in the order of h6c drawdown (the worst first)
        order = R[R.variant == "h6c"].sort_values("dd_pct", ascending=False).coin.tolist() + [c for c in R.coin.unique() if c not in set(R[R.variant == "h6c"].coin)]
        Rs = R.set_index("coin").loc[order].reset_index()
        with open(f"{kbout}/tables-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(md_table(Rs, per, ORDER))
        with open(f"{kbout}/counts-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(counts_md(R, per))
    print("agg done: variants", sorted(F.variant.unique()), "fills", len(F), "coins", F.sym.nunique(), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "layer":
        layer(*sys.argv[2:6])
    else:
        main(sys.argv[1:])
