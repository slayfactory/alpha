#!/usr/bin/env python3
"""TK-1125 K2 + K3: the walk-forward switches and the per-coin tables of `wick_k23.py`. Per coin only: no pooled sum, no average.
Owner: «реакцию на возврат» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?»
The cells (floor scale x entry mode, settings 150..158) are virtual fills of the SAME windows: a switch picks, at the start D of a window, the cell whose fills had earned most on this coin before D (fills with t_out < D, the sum of $),
and the window is traded with that cell's fills. Rule, fixed before the run (one rule, no tuning): fewer than MINF = 10 earlier fills of h6c on the coin -> the h6c cell (the general approach first); else the argmax of the earlier $ among the candidates; an exact tie of the candidates -> h6c.
  K2  = the floor scale: candidates h6c (x 1), f0.5, f2 (the window's frozen entry mode)
  K3  = the entry mode: candidates maker, react (floor x 1)
  K23 = both: candidates maker, react at floor x 0.5 / x 1 / x 2 (six cells)
Null of every switch, per coin and period: the same windows, the h6c cell where the switch had too little evidence, a uniformly random candidate elsewhere, NDRAW draws (p5 / median / p95 of the period $).
Result period (entries by UTC date): the month 14.10 .. 13.11.2026 only (owner: «причем тут 9 месяцев если я говорил вообще про один?»); the fills before 14.10.2026 (from 12.2025) are the walk-forward history of the picks, never a result column.
Risk columns per coin, variant and period as in `wick_h9_risk.py`: capital = the most positions open at once x 500 $ (the variant's own); `*_h6c_cap` columns = the same $ over the capital of h6c on that coin and period.
Usage: python wick_k23_agg.py <run dir (run.npz)> <kb out dir> <h6 kb dir (h6-fills.csv.gz)> | python wick_k23_agg.py layer <run dir> <layer name K2|K3|K23> <v3 kb dir> <layer run dir>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h6_agg as ha
import wick_h9_risk as rk
from wick_h67_layer import how_of

MINF = 10
NDRAW = 1000
SEED = 1125
NAMES = ("h6c", "f0.5", "f2", "maker", "react", "f0.5-maker", "f0.5-react", "f2-maker", "f2-react")
SWITCH = {"K2": (0, 1, 2), "K3": (3, 4), "K23": (3, 4, 5, 6, 7, 8)}
ORDER = ["h6c", "f0.5", "f2", "maker", "react", "K2", "K3", "K23"]
ALL = list(NAMES) + list(SWITCH)
PER = {"month": ("2026-10-14", "2026-11-13")}                       # the result is the month only (owner: «причем тут 9 месяцев если я говорил вообще про один?»); the earlier fills are the walk-forward history only
KEY = ["coin", "D", "rung", "sd", "t_in"]
KEYCOINS = ["AIN", "BR", "PTB", "BULLA", "AGT", "Q", "UAI", "EPIC", "TRUTH", "IRYS", "ARIA", "ICNT"]


def short(x):
    return x[:-4] if x.endswith("USDT") else x


def load(outd, tag=None):
    tag = tag or os.environ.get("RUN_TAG", "run")
    z = np.load(f"{outd}/{tag}.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F["sym"] = [str(z["syms"][int(c)]) for c in F["coin"]]
    F["usd"] = F["net"] * rk.BPS_USD
    F["cell"] = F["setting"].astype(int) - 150
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    W["sym"] = [str(z["syms"][int(c)]) for c in W["coin"]]
    return F, W


def reconcile(F, H):
    v0 = F[F.cell == 0]
    m = v0[KEY + ["net", "t_out"]].merge(H[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_run", "_stored"), indicator=True)
    both = m[m["_merge"] == "both"]
    return dict(check="cell h6c (floor x 1, the frozen mode) of this run vs h6-fills.csv.gz, fill by fill", coins=int(v0.sym.nunique()), fills_run=len(v0), fills_stored=len(H), only_in_run=int((m["_merge"] == "left_only").sum()),
                only_in_stored=int((m["_merge"] == "right_only").sum()), max_abs_net_diff_bps=float((both.net_run - both.net_stored).abs().max()) if len(both) else float("nan"),
                max_abs_tout_diff_ms=float((both.t_out_run - both.t_out_stored).abs().max()) if len(both) else float("nan"))


def coin_picks(g, wins):
    """g = the fills of ONE coin (all cells), wins = the sorted window starts D of the coin -> (picks {switch: array of cell index}, thin mask, score matrix cells x windows)."""
    nc = len(NAMES)
    cnt = np.zeros((nc, len(wins)), np.int64)
    sc = np.zeros((nc, len(wins)))
    for v in range(nc):
        x = g[g.cell == v].sort_values("t_out", kind="stable")
        to = x["t_out"].to_numpy(float)
        cs = np.concatenate([[0.0], np.cumsum(x["usd"].to_numpy(float))])
        k = np.searchsorted(to, wins, side="left")           # fills closed strictly before D
        cnt[v], sc[v] = k, cs[k]
    thin = cnt[0] < MINF
    picks = {}
    for sw, cand in SWITCH.items():
        s = sc[list(cand)]
        pick = np.array(cand)[np.argmax(s, axis=0)]            # the first maximum: h6c (cell 0) comes first in K2
        pick = np.where(thin | (s.max(axis=0) == s.min(axis=0)), 0, pick)     # too little evidence, or every candidate equal -> h6c
        picks[sw] = pick
    return picks, thin


def switch_fills(F, W):
    """-> (the fills of the three switches as one frame with column `variant`, the picks per window, the per-coin pick counts, windows table for the null)."""
    rows, pk, nulls = [], [], {}
    Wv = W[(W.status == 0) & (W.n_act > 0)]
    for coin, g in F.groupby("coin"):
        wins = np.sort(Wv[Wv.coin == coin]["D"].unique())
        if len(wins) == 0:
            wins = np.sort(g["D"].unique())
        wins = np.union1d(wins, g["D"].unique())
        picks, thin = coin_picks(g, wins)
        P = pd.DataFrame({"coin": coin, "D": wins, "thin": thin, **{sw: picks[sw] for sw in SWITCH}})
        pk.append(P)
        for sw in SWITCH:
            m = g.merge(P[["D", sw]], on="D", how="inner")
            x = m[m.cell == m[sw]].drop(columns=[sw]).copy()
            x["variant"] = sw
            rows.append(x)
        nulls[coin] = (g, wins, thin)
    S = pd.concat(rows, ignore_index=True)
    P = pd.concat(pk, ignore_index=True)
    return S, P, nulls


def null_table(nulls, syms):
    """Per coin, switch and period: the observed $ of the switch and p5 / median / p95 of NDRAW random picks (the same windows, h6c where thin)."""
    rng = np.random.default_rng(SEED)
    out = []
    for coin, (g, wins, thin) in nulls.items():
        sym = short(str(syms[int(coin)]))
        widx = np.searchsorted(wins, g["D"].to_numpy(float))
        for per, (a, b) in PER.items():
            lo, hi = ha.ms(a), ha.ms(b, True)
            m = ((g["t_in"] >= lo) & (g["t_in"] <= hi)).to_numpy()
            U = np.zeros((len(NAMES), len(wins)))
            np.add.at(U, (g["cell"].to_numpy()[m].astype(int), widx[m]), g["usd"].to_numpy()[m])
            for sw, cand in SWITCH.items():
                cand = np.array(cand)
                idx = rng.integers(0, len(cand), size=(NDRAW, len(wins)))
                cells = np.where(thin[None, :], 0, cand[idx])
                sums = U[cells, np.arange(len(wins))[None, :]].sum(axis=1)
                out.append(dict(coin=sym, period=per, variant=sw, null_p5=float(np.percentile(sums, 5)), null_median=float(np.median(sums)), null_p95=float(np.percentile(sums, 95)), null_draws=NDRAW))
    return pd.DataFrame(out)


def risk_long(F, per):
    a, b = PER[per]
    rows = []
    for v in ALL:
        T = rk.risk_table(F[F.variant == v], ha.ms(a), ha.ms(b, True))
        if len(T):
            T = T.reset_index().rename(columns={"sym": "coin"})
            T["coin"] = T["coin"].map(short)
            T.insert(1, "variant", v)
            rows.append(T)
    R = pd.concat(rows, ignore_index=True)
    base = R[R.variant == "h6c"].set_index("coin")
    cap0 = R["coin"].map(base["capital"])
    R["net_pct_h6c_cap"] = R["usd"] / cap0 * 100
    R["dd_pct_h6c_cap"] = R["dd_usd"] / cap0 * 100
    R["variant"] = pd.Categorical(R["variant"], ALL, ordered=True)
    return R.sort_values(["coin", "variant"]).reset_index(drop=True)


def md_table(R, per, variants, coins=None):
    a, b = PER[per]
    out = [f"### {per} (entries {a} .. {b} UTC) - per coin and variant; capital = the most positions open at once x 500 $ (the variant's own); net and drawdown in % of that capital, `% of h6c cap` = over the capital of h6c; worst = the worst fill in % of its own 500-$ position\n",
           "| coin | variant | fills | net $ | capital $ | net % | net % of h6c cap | drawdown $ | drawdown % | worst fill % | losses in a row |", "|---|---|---|---|---|---|---|---|---|---|---|"]
    for c, x in R.groupby("coin", sort=False):
        if coins is not None and c not in coins:
            continue
        for _, r in x[x.variant.isin(variants)].iterrows():
            out.append(f"| {c} | {r['variant']} | {int(r['fills'])} | {r['usd']:+.0f} | {r['capital']:.0f} | {r['net_pct']:+.1f} | {r['net_pct_h6c_cap']:+.1f} | {r['dd_usd']:.0f} | {r['dd_pct']:.1f} | {r['worst_pct']:.1f} | {int(r['max_loss_run'])} |")
    return "\n".join(out) + "\n"


def counts_md(R, N, per):
    """Over the coins with a fill in h6c in the period: counts of coin rows (never a sum of $) where a variant is above / equal / below h6c in $, and, for the switches, above the null p95 / below the null p5 of the same coin."""
    base = R[R.variant == "h6c"].set_index("coin")
    out = [f"### {per}: coins with a fill in h6c = {len(base)}; counts of coin rows (not a sum of $); equal = within 0.5 $\n", "| variant | $ above h6c | equal | below | coins with no fill | above its null p95 | below its null p5 |", "|---|---|---|---|---|---|---|"]
    n = N[N.period == per]
    for v in ORDER[1:]:
        x = R[R.variant == v].set_index("coin").reindex(base.index)
        d = x.usd.fillna(0.0) - base.usd
        r = f"| {v} | {int((d > 0.5).sum())} | {int((d.abs() <= 0.5).sum())} | {int((d < -0.5).sum())} | {int(x.fills.isna().sum())} |"
        if v in SWITCH:
            y = n[n.variant == v].set_index("coin").reindex(base.index)
            u = x.usd.fillna(0.0)
            r += f" {int((u > y.null_p95 + 1e-9).sum())} | {int((u < y.null_p5 - 1e-9).sum())} |"
        else:
            r += " - | - |"
        out.append(r)
    return "\n".join(out) + "\n"


def layer(outd, name, v3kb, rund):
    """The run directory of the Trades-tab exporter for ONE switch: fills.csv.gz (setting 4 as the headline of the other runs, `pos` = 500), windows.csv.gz, per-coin-last-2-months.csv (the file name the exporter reads; its content = the month 14.10-13.11, column `k23_usd`)."""
    F, W = load(outd)
    S, _, _ = switch_fills(F, W)
    H = S[S.variant == name]
    a, b = PER["month"]
    H = H[(H.t_in >= ha.ms(a)) & (H.t_in <= ha.ms(b, True))].sort_values(["coin", "t_in"])
    f = pd.DataFrame({"coin": H.coin.astype(int), "D": H.D, "setting": 4, "vid": H.vid, "sd": H.sd, "rung": H.rung, "d_sig": H.mult, "mult": H.mult, "t_in": H.t_in, "p_in": H.p_in, "t_out": H.t_out, "p_out": H.p_out,
                      "how": how_of(H.sd.to_numpy(), H.p_in.to_numpy(), H.p_out.to_numpy(), H.net.to_numpy()), "net": H.net, "level": H.level, "centre": H.centre, "usd": H.net * rk.POS / 1e4, "sym": H.sym, "k": 0, "pos": rk.POS})
    os.makedirs(rund, exist_ok=True)
    f.to_csv(f"{rund}/fills.csv.gz", index=False)
    pd.read_csv(f"{v3kb}/windows.csv.gz").to_csv(f"{rund}/windows.csv.gz", index=False)
    t = f.groupby("sym").usd.sum().rename("k23_usd").reset_index().rename(columns={"sym": "coin"})
    t.to_csv(f"{rund}/per-coin-last-2-months.csv", index=False)
    print(name, "layer fills", len(f), "coins", f.sym.nunique(), "usd", round(float(f.usd.sum()), 2))


def main(argv):
    outd, kbout, h6kb = argv[:3]
    os.makedirs(kbout, exist_ok=True)
    F, W = load(outd)
    syms = np.load(f"{outd}/{os.environ.get('RUN_TAG', 'run')}.npz")["syms"]
    H = pd.read_csv(f"{h6kb}/h6-fills.csv.gz", float_precision="round_trip")
    rec = reconcile(F, H)
    pd.DataFrame([rec]).to_csv(f"{kbout}/reconcile.csv", index=False)
    print(rec, flush=True)
    F["variant"] = F["cell"].map(dict(enumerate(NAMES)))
    S, P, nulls = switch_fills(F, W)
    N = null_table(nulls, syms)
    N.to_csv(f"{kbout}/null-by-coin.csv", index=False)
    A = pd.concat([F, S], ignore_index=True)
    A.sort_values(["variant", "coin", "t_in"]).drop(columns=["cell"]).to_csv(f"{kbout}/fills.csv.gz", index=False)
    P["sym"] = [short(str(syms[int(c)])) for c in P.coin]
    P.to_csv(f"{kbout}/picks-by-window.csv.gz", index=False)
    cnt = []
    a, b = PER["month"]
    Pm = P[(P.D >= ha.ms(a)) & (P.D <= ha.ms(b, True))]
    for sw, cand in SWITCH.items():
        x = Pm.groupby("sym")[sw].agg(lambda s: s.map(dict(enumerate(NAMES))).value_counts().to_dict()).rename("picked_windows").reset_index()
        x["variant"], x["windows"], x["thin_windows"] = sw, Pm.groupby("sym").size().reindex(x.sym).to_numpy(), Pm.groupby("sym").thin.sum().reindex(x.sym).to_numpy()
        cnt.append(x)
    pd.concat(cnt).to_csv(f"{kbout}/picks-month-by-coin.csv", index=False)
    pp = os.environ.get("CRITIC_PROBE")
    if pp:                                                           # the fixed cells against the turbo-critic's probe (same kernel, same windows), fill by fill
        Pr = pd.read_csv(pp, float_precision="round_trip")
        rows = []
        for cell, pv in (("f0.5", "f50"), ("f2", "f200"), ("maker", "mk"), ("react", "rx")):
            m = F[F.variant == cell][KEY + ["net", "t_out"]].merge(Pr[Pr["var"] == pv][KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_run", "_probe"), indicator=True)
            bo = m[m["_merge"] == "both"]
            rows.append(dict(cell=cell, critic_probe_variant=pv, fills_run=int((m["_merge"] != "right_only").sum()), fills_probe=int((m["_merge"] != "left_only").sum()), only_in_run=int((m["_merge"] == "left_only").sum()),
                             only_in_probe=int((m["_merge"] == "right_only").sum()), max_abs_net_diff_bps=float((bo.net_run - bo.net_probe).abs().max()), max_abs_tout_diff_ms=float((bo.t_out_run - bo.t_out_probe).abs().max())))
        pd.DataFrame(rows).to_csv(f"{kbout}/reconcile-vs-critic-probe.csv", index=False)
        print(pd.DataFrame(rows).to_string(), flush=True)
    for per in PER:
        R = risk_long(A, per)
        R.to_csv(f"{kbout}/risk-{per}.csv", index=False)
        n = N[N.period == per].rename(columns={"coin": "coin"})
        R.merge(n, on=["coin", "variant"], how="left").to_csv(f"{kbout}/risk-with-null-{per}.csv", index=False)
        order = R[R.variant == "h6c"].sort_values("dd_pct", ascending=False).coin.tolist() + [c for c in R.coin.unique() if c not in set(R[R.variant == "h6c"].coin)]
        Rs = R.set_index("coin").loc[order].reset_index()
        with open(f"{kbout}/tables-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(md_table(Rs, per, ORDER))
        with open(f"{kbout}/key-coins-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(md_table(Rs, per, ORDER, set(KEYCOINS)))
        with open(f"{kbout}/counts-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(counts_md(R, N, per))
    print("agg done: cells", sorted(F.variant.unique()), "fills", len(F), "switch fills", len(S), "coins", F.sym.nunique(), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "layer":
        layer(*sys.argv[2:6])
    else:
        main(sys.argv[1:])
