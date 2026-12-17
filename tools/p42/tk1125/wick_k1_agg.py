#!/usr/bin/env python3
"""TK-1125 K1: the per-coin tables of `wick_k1.py` and the K1 rule. Per coin only: no pooled sum, no average.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?»

Three variants per coin, ONE result period (entries by UTC date of t_in; owner: «причем тут 9 месяцев если я говорил вообще про один?» - the results are the month only, the earlier data is the walk-forward history of the decisions):
  h6c-stored  = the stored h6c: `h6-fills.csv.gz` of the H6 run (setting 13, only the 5 713 windows the BASE ladder's money kept; the entry mode frozen per window)
  h6c-all     = h6c (the same kernel, setting 13) on EVERY armed window of the main selector (11 689), entry = maker: the fills of `wick_k1.py`
  K1          = h6c-all, but a window is TRADED only when the coin's own book allows it: the book = the coin's h6c-all fills (every armed window is paper-traded, traded or not) that had CLOSED before the window starts (t_out < D);
                the coin stands aside for the window when the book holds at least 10 such fills and their net $ sum is below zero (`k1_decisions`). Walk-forward by construction: only fills closed before the window start.
Period: month = entries 14.10 .. 13.11.2026. The windows and fills before 14.10 are run and kept (`fills.csv.gz`, `windows.csv.gz`): they are the book K1 decides from, not a result.
Risk per coin and period (`wick_h9_risk.py`): capital = the most positions open at one moment (both sides) x 500 $; net, drawdown in % of that capital (running realised $ by exit time, start 0); worst = the worst fill in % of its own 500-$ position; losses in a row.
Files: risk-<period>.csv (long: coin x variant), per-coin-<period>.csv (wide: one row per coin), tables-<period>.md (every coin), counts-<period>.md (counts of coin rows, never a sum of $), windows-by-coin.csv, reconcile*.csv, fills.csv.gz.
Layer: `python wick_k1_agg.py layer <run out dir> <layer run dir>` writes the run directory the Trades-tab exporter reads (the K1 fills of the month 14.10 .. 13.11.2026 only; the exporter's csv name `per-coin-last-2-months.csv` is its convention, the file holds the month).
Usage: python wick_k1_agg.py <k1 out dir (run.npz)> <kb out dir> <h6 kb dir (h6-fills.csv.gz)> [<critic dir (probe-fills.csv.gz, skip-fills.csv.gz)>]"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h6_agg as ha
import wick_h9_risk as rk
from wick_h67_layer import how_of

MIN_BOOK = 10                                         # fills of the coin's own book before the rule may say «stand aside»
PERIODS = {"month": ("2026-10-14", "2026-11-13")}
VARIANTS = ("h6c-stored", "h6c-all", "K1")
LAD = (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0)
KEY = ["coin", "D", "rung", "sd", "t_in"]
BRIEF = {   # the seen-data figures of the brief / the critic record A1, K1, month: (run-window maker $, every window $, own book $)
    "month": {"AGTUSDT": (119, 1179, 1179), "BULLAUSDT": (263, 747, 747), "QUSDT": (110, -257, 0), "PTBUSDT": (-299, -299, -40), "UAIUSDT": (-1454, -2554, -575), "AINUSDT": (1000, 1014, 1014), "IRYSUSDT": (45, 45, -135)},
}


def bounds(per):
    a, b = PERIODS[per]
    return (0.0 if a is None else ha.ms(a)), ha.ms(b, True)


def k1_decisions(W, F, min_book=MIN_BOOK):
    """W: windows (columns coin, D), F: fills (columns coin, t_out, usd) of the coin's h6c-all book -> bool array over W (True = the window is traded).
    A window is NOT traded when the same coin's fills that closed strictly before its start D number at least `min_book` and sum to a loss (< 0)."""
    trade = np.ones(len(W), bool)
    Wc, Dw = W["coin"].to_numpy(), W["D"].to_numpy(float)
    for c, g in F.groupby("coin"):
        ix = np.nonzero(Wc == c)[0]
        if not len(ix):
            continue
        o = np.argsort(g["t_out"].to_numpy(float), kind="stable")
        to = g["t_out"].to_numpy(float)[o]
        cum = np.cumsum(g["usd"].to_numpy(float)[o])
        k = np.searchsorted(to, Dw[ix], side="left")                  # fills with t_out < D
        s = np.where(k > 0, cum[np.maximum(k - 1, 0)], 0.0)
        trade[ix] = ~((k >= min_book) & (s < 0))
    return trade


def load(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    syms = [str(s) for s in z["syms"]]
    F["sym"] = [syms[int(c)] for c in F["coin"]]
    F["usd"] = F["net"] * rk.BPS_USD
    F["mult"] = np.asarray(LAD)[F["rung"].astype(int)]
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    W["sym"] = [syms[int(c)] for c in W["coin"]]
    return F, W, syms


def reconcile_stored(F, H):
    """The run's fills on the stored windows (src 0) against `h6-fills.csv.gz`, fill by fill. The stored entry mode is frozen per window (maker or reaction), this run's is the maker: fills of the windows that froze the maker must be equal."""
    a = F[F.src == 0]
    m = a[KEY + ["net", "t_out"]].merge(H[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_run", "_stored"), indicator=True)
    both = m[m["_merge"] == "both"]
    eq = both[(both.net_run - both.net_stored).abs() < 1e-9]
    return dict(check="run (src 0, maker) vs h6-fills.csv.gz (frozen mode), fill by fill", fills_run=len(a), fills_stored=len(H), in_both=len(both), equal_net=len(eq),
                only_in_run=int((m["_merge"] == "left_only").sum()), only_in_stored=int((m["_merge"] == "right_only").sum()),
                max_abs_net_diff_bps_where_both=float((both.net_run - both.net_stored).abs().max()) if len(both) else float("nan"))


def reconcile_critic(F, critic):
    """The run against the turbo-critic's probe over the same windows: `probe-fills.csv.gz` var mk (the 5 713 stored windows) and `skip-fills.csv.gz` var mk (the 5 976 the base rule did not keep), fill by fill."""
    rows = []
    for fn, srcs, name in (("probe-fills.csv.gz", (0,), "stored windows (src 0)"), ("skip-fills.csv.gz", (1, 2), "windows the base rule did not keep (src 1, 2)")):
        P = pd.read_csv(f"{critic}/{fn}", float_precision="round_trip")
        P = P[P["var"] == "mk"]
        a = F[F.src.isin(srcs)]
        m = a[KEY + ["net", "t_out"]].merge(P[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_run", "_critic"), indicator=True)
        both = m[m["_merge"] == "both"]
        rows.append(dict(check=f"run vs critic {fn} (mk), {name}", fills_run=len(a), fills_critic=len(P), in_both=len(both), only_in_run=int((m["_merge"] == "left_only").sum()), only_in_critic=int((m["_merge"] == "right_only").sum()),
                         max_abs_net_diff_bps=float((both.net_run - both.net_critic).abs().max()) if len(both) else float("nan"),
                         max_abs_tout_diff_ms=float((both.t_out_run - both.t_out_critic).abs().max()) if len(both) else float("nan")))
    return pd.DataFrame(rows)


def risk_long(V, per):
    """V: {variant: fills}. -> long table coin x variant for the period (entries by t_in)."""
    lo, hi = bounds(per)
    rows = []
    for v in VARIANTS:
        T = rk.risk_table(V[v], lo, hi)
        if len(T):
            T = T.reset_index().rename(columns={"sym": "coin"})
            T.insert(1, "variant", v)
            rows.append(T)
    R = pd.concat(rows, ignore_index=True)
    full = pd.MultiIndex.from_product([sorted(set(R.coin)), list(VARIANTS)], names=["coin", "variant"])      # a coin with no fill in a variant keeps its row (0 fills, 0 $): K1 standing aside the whole month is a result
    R = R.set_index(["coin", "variant"]).reindex(full)
    for c in ("fills", "max_open", "max_loss_run"):
        R[c] = R[c].fillna(0).astype(int)
    for c in ("usd", "capital", "dd_usd"):
        R[c] = R[c].fillna(0.0)
    R = R.reset_index()
    R["variant"] = pd.Categorical(R["variant"], list(VARIANTS), ordered=True)
    return R.sort_values(["coin", "variant"]).reset_index(drop=True)


def wide(R):
    """One row per coin: the metrics of the three variants side by side (a coin with no fill in a variant = 0 fills, 0 $)."""
    cols = ["fills", "usd", "capital", "net_pct", "dd_usd", "dd_pct", "worst_pct", "max_loss_run"]
    out = None
    for v in VARIANTS:
        x = R[R.variant == v].set_index("coin")[cols].add_prefix(v + ".")
        out = x if out is None else out.join(x, how="outer")
    for v in VARIANTS:
        out[f"{v}.fills"] = out[f"{v}.fills"].fillna(0).astype(int)
        out[f"{v}.usd"] = out[f"{v}.usd"].fillna(0.0)
    return out.reset_index()


def md_table(R, per):
    a, b = PERIODS[per]
    out = [f"### {per} (entries UTC {a or 'start of the sample'} .. {b}) - per coin and variant; capital = the most positions open at once x 500 $; net, drawdown in % of that capital; worst = the worst fill in % of its own 500-$ position\n",
           "| coin | variant | fills | net $ | capital $ | net % | drawdown $ | drawdown % | worst fill % | losses in a row |", "|---|---|---|---|---|---|---|---|---|---|"]
    for c, x in R.groupby("coin", sort=True):
        for _, r in x.iterrows():
            if int(r["fills"]) == 0:
                out.append(f"| {c} | {r['variant']} | 0 | 0 | - | - | - | - | - | - |")
                continue
            out.append(f"| {c} | {r['variant']} | {int(r['fills'])} | {r['usd']:+.0f} | {r['capital']:.0f} | {r['net_pct']:+.1f} | {r['dd_usd']:.0f} | {r['dd_pct']:.1f} | {r['worst_pct']:.1f} | {int(r['max_loss_run'])} |")
    return "\n".join(out) + "\n"


KEY_COINS = ("AGTUSDT", "BULLAUSDT", "QUSDT", "UAIUSDT", "AINUSDT", "PTBUSDT", "IRYSUSDT", "ICNTUSDT", "ARIAUSDT", "BRUSDT", "EPICUSDT")      # the coins the turbo-critic record names; every other coin is in tables-<period>.md


def key_md(R, per):
    return md_table(R[R.coin.isin(KEY_COINS)], per)


def counts_md(Wd, per):
    """Over the coins with a fill in any of the three variants: counts of coin rows (never a sum of $): K1 against the stored h6c and against h6c-all in net $ (|diff| < 0.5 $ = equal), in drawdown $ and in the worst fill."""
    n = len(Wd)
    out = [f"### {per}: coins with a fill in at least one variant = {n}; counts of coin rows (not a sum of $)\n", "| K1 against | net $ higher | equal | lower | drawdown $ lower | equal | higher | worst fill better | equal | worse |", "|---|---|---|---|---|---|---|---|---|---|"]
    for other in ("h6c-stored", "h6c-all"):
        d = Wd["K1.usd"] - Wd[f"{other}.usd"]
        dd = Wd["K1.dd_usd"].fillna(0.0) - Wd[f"{other}.dd_usd"].fillna(0.0)
        w = Wd["K1.worst_pct"].fillna(0.0) - Wd[f"{other}.worst_pct"].fillna(0.0)             # worst_pct is negative or positive; a larger (less negative) number is better
        out.append(f"| {other} | {int((d > 0.5).sum())} | {int((d.abs() <= 0.5).sum())} | {int((d < -0.5).sum())} | {int((dd < -0.5).sum())} | {int((dd.abs() <= 0.5).sum())} | {int((dd > 0.5).sum())} | {int((w > 0.05).sum())} | {int((w.abs() <= 0.05).sum())} | {int((w < -0.05).sum())} |")
    return "\n".join(out) + "\n"


def windows_by_coin(W, per_list):
    rows = []
    for per in per_list:
        lo, hi = bounds(per)
        g = W[(W.D >= lo) & (W.D <= hi)]
        for c, x in g.groupby("sym"):
            rows.append(dict(coin=c, period=per, armed_windows=len(x), stored_windows=int((x.src == 0).sum()), base_rule_stood_aside=int((x.src == 1).sum()), base_rule_not_decided=int((x.src == 2).sum()),
                             k1_traded=int(x.k1.sum()), k1_stood_aside=int((~x.k1).sum()), first_k1_aside_ms=float(x[~x.k1].D.min()) if (~x.k1).any() else np.nan))
    return pd.DataFrame(rows)


def layer(outd, rund):
    """The run directory of the Trades-tab exporter (`wick_page_runs.run_fills`): the K1 fills of the month 14.10 .. 13.11.2026 (setting 4 as the headline of the other runs, `pos` = 500), per-coin-last-2-months.csv (the exporter's file name; column `k1_usd` = the month)."""
    F, W, _ = load(outd)
    F, W = attach(F, W)
    H = F[F.k1]
    a, b = bounds("month")
    H = H[(H.t_in >= a) & (H.t_in <= b)].sort_values(["coin", "t_in"])
    f = pd.DataFrame({"coin": H.coin.astype(int), "D": H.D, "setting": 4, "vid": H.vid, "sd": H.sd, "rung": H.rung, "d_sig": H.mult, "mult": H.mult, "t_in": H.t_in, "p_in": H.p_in, "t_out": H.t_out, "p_out": H.p_out,
                      "how": how_of(H.sd.to_numpy(), H.p_in.to_numpy(), H.p_out.to_numpy(), H.net.to_numpy()), "net": H.net, "level": H.level, "centre": H.centre, "usd": H.net * rk.POS / 1e4, "sym": H.sym, "k": 0, "pos": rk.POS})
    os.makedirs(rund, exist_ok=True)
    f.to_csv(f"{rund}/fills.csv.gz", index=False)
    t = f.groupby("sym").usd.sum().rename("k1_usd").reset_index().rename(columns={"sym": "coin"})
    t.to_csv(f"{rund}/per-coin-last-2-months.csv", index=False)
    print("k1 layer fills", len(f), "coins", f.sym.nunique(), "usd", round(float(f.usd.sum()), 2))


def attach(F, W):
    """Adds the K1 decision to the windows (W.k1) and to the fills (F.k1 = the fill's window is traded)."""
    W = W.sort_values(["coin", "D"]).reset_index(drop=True)
    W["k1"] = k1_decisions(W, F)
    F = F.merge(W[["coin", "D", "k1"]], on=["coin", "D"], how="left")
    assert F["k1"].notna().all()
    F["k1"] = F["k1"].astype(bool)
    return F, W


def main(argv):
    outd, kbout, h6kb = argv[:3]
    critic = argv[3] if len(argv) > 3 else None
    os.makedirs(kbout, exist_ok=True)
    F, W, _ = load(outd)
    F, W = attach(F, W)
    H = pd.read_csv(f"{h6kb}/h6-fills.csv.gz", float_precision="round_trip")
    H["usd"] = H["net"] * rk.BPS_USD
    recs = [reconcile_stored(F, H)]
    pd.DataFrame(recs).to_csv(f"{kbout}/reconcile-stored.csv", index=False)
    print(recs[0], flush=True)
    if critic:
        rc = reconcile_critic(F, critic)
        rc.to_csv(f"{kbout}/reconcile-critic.csv", index=False)
        print(rc.to_string(), flush=True)
    F.sort_values(["coin", "t_in"]).drop(columns=["coin"]).rename(columns={"sym": "coin"}).to_csv(f"{kbout}/fills.csv.gz", index=False)
    W.sort_values(["coin", "D"]).drop(columns=["coin"]).rename(columns={"sym": "coin"}).to_csv(f"{kbout}/windows.csv.gz", index=False)
    V = {"h6c-stored": H, "h6c-all": F, "K1": F[F.k1]}
    chk = []
    for per in PERIODS:
        R = risk_long(V, per)
        R.to_csv(f"{kbout}/risk-{per}.csv", index=False)
        Wd = wide(R)
        Wd.to_csv(f"{kbout}/per-coin-{per}.csv", index=False)
        with open(f"{kbout}/tables-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(md_table(R, per))
        with open(f"{kbout}/key-coins-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(key_md(R, per))
        with open(f"{kbout}/counts-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(counts_md(Wd, per))
        lo, hi = bounds(per)
        s0 = F[(F.src == 0) & (F.t_in >= lo) & (F.t_in <= hi)].groupby("sym").usd.sum()       # the maker run on the stored windows = the critic's «$ run (maker)»
        for sym, (e_run, e_all, e_k1) in BRIEF.get(per, {}).items():
            g = Wd.set_index("coin")
            chk.append(dict(period=per, coin=sym, brief_run_maker=e_run, got_run_maker=round(float(s0.get(sym, 0.0)), 1), brief_all=e_all, got_all=round(float(g.at[sym, "h6c-all.usd"]), 1) if sym in g.index else 0.0,
                            brief_own_book=e_k1, got_k1=round(float(g.at[sym, "K1.usd"]), 1) if sym in g.index else 0.0))
    pd.DataFrame(chk).to_csv(f"{kbout}/reconcile-brief-figures.csv", index=False)
    print(pd.DataFrame(chk).to_string(), flush=True)
    windows_by_coin(W, list(PERIODS)).to_csv(f"{kbout}/windows-by-coin.csv", index=False)
    print("agg done: fills", len(F), "windows", len(W), "coins", F.sym.nunique(), "K1 traded windows", int(W.k1.sum()), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "layer":
        layer(*sys.argv[2:4])
    else:
        main(sys.argv[1:])
