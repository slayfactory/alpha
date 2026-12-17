#!/usr/bin/env python3
"""TK-1125 K8 / K4 / switch: the per-coin tables, counts, switch usage and charts of `wick_k8.py`. Per coin only: no pooled sum, no average.
Owner: «Мпп мпу и все все если есть с графиками то отдавай» · «никаких средних или общих значений» · capital of a coin = the most positions open at one moment x 500 $.
Period (entries by UTC date): the month 14.10-13.11.2026 only (owner: «причем тут 9 месяцев если я говорил вообще про один?»); the earlier days are only the walk-forward history of the switch and of the coin's floor, never a result column.
For every coin and variant: fills, net $, capital, net % of the variant's OWN capital and of the h6c capital (the capital moves with the exit: a faster exit holds fewer positions at once), drawdown $ / % (running realised $ by exit time),
the worst fill ($ and % of its own 500-$ position), the longest run of losing fills, the median MFE / MAE (best / worst price from the arrival of the exit order to the exit print, % of the entry price, before fees; MAE as a positive number).
Files: risk-<period>.csv (coin x variant), tables-<period>.md (every coin, the h6c-drawdown order), key-coins-<period>.md, counts-<period>.md (counts of coin rows, never a sum of $), switch-usage-<period>.csv (fills per exit rule under the two switches), whatif-vs-real-<period>.csv (the critic's take what-if on the h6c fills, no re-fill, beside the real runs),
a8-<period>.csv (the critic's A8 per coin and variant), a8-uai-2026-11-08.md (the A8 case), messages-<period>.csv (the critic's A9: order messages per coin and variant), reconcile.csv (variant 0 against `h6-fills.csv.gz`, fill by fill), fills.csv.gz (all variants), charts: `python wick_k8_agg.py charts <run dir> <png dir>`, layer: `python wick_k8_agg.py layer <run dir> <setting> <v3 kb dir> <layer run dir>`.
Usage: python wick_k8_agg.py <run dir (run.npz)> <kb out dir> <h6 kb dir (h6-fills.csv.gz)>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h6_agg as ha
import wick_h9_risk as rk

PERIODS = {"month": ("2026-10-14", "2026-11-13")}
SETTINGS = {180: "h6c", 181: "take1V", 182: "take2V", 183: "stop", 184: "take1V+stop", 185: "take2V+stop", 186: "switch-all", 187: "switch-20"}
ORDER = ["h6c", "take1V", "take2V", "stop", "take1V+stop", "take2V+stop", "switch-all", "switch-20"]
RULE_NAMES = ("far", "take1V", "take2V", "stop", "take1V+stop", "take2V+stop")
KEY = ["coin", "D", "rung", "sd", "t_in"]
HOW_PAGE = {0: 0, 1: 1, 2: 2, 3: 3, 7: 7, 8: 5}            # the kernel's exit code -> the page's (wick_page_runs.HOW): 7 = maker take = «maker at the pulled target», 8 = stop = «hard stop taker»
KEYCOINS = ["UAIUSDT", "AINUSDT", "BRUSDT", "BULLAUSDT", "AGTUSDT", "QUSDT", "PTBUSDT", "IRYSUSDT", "ICNTUSDT", "ARIAUSDT", "EPICUSDT", "TRUTHUSDT"]
THESIS = ["UAIUSDT", "BRUSDT", "BULLAUSDT", "AGTUSDT", "AINUSDT"]


def load(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F["sym"] = [str(z["syms"][int(c)]) for c in F["coin"]]
    F["usd"] = F["net"] * rk.BPS_USD
    F["variant"] = F["setting"].astype(int).map(SETTINGS)
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    W["sym"] = [str(z["syms"][int(c)]) for c in W["coin"]]
    return F, W


def reconcile(F, H):
    """Variant 0 (far target, no take, no stop) of this run against the stored setting-13 fills (the h6c fills), every coin: fill by fill (coin, window D, rung, side, entry ms)."""
    v0 = F[F.setting == 180]
    m = v0[KEY + ["net", "t_out"]].merge(H[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_run", "_stored"), indicator=True)
    both = m[m["_merge"] == "both"]
    return dict(check="variant 0 (h6c far target, no take, no stop) of this run vs h6-fills.csv.gz, fill by fill", coins=int(v0.sym.nunique()), fills_run=len(v0), fills_stored=len(H), only_in_run=int((m["_merge"] == "left_only").sum()),
                only_in_stored=int((m["_merge"] == "right_only").sum()), max_abs_net_diff_bps=float((both.net_run - both.net_stored).abs().max()) if len(both) else float("nan"),
                max_abs_tout_diff_ms=float((both.t_out_run - both.t_out_stored).abs().max()) if len(both) else float("nan"))


def coin_row(g):
    r = rk.coin_risk(g)
    if len(g):
        r["worst_usd"] = float(g["usd"].min())
        r["mfe_med_pct"] = float(np.median(g["mfe"]) / 100.0)
        r["mae_med_pct"] = float(-np.median(g["mae"]) / 100.0)
    else:
        r["worst_usd"] = r["mfe_med_pct"] = r["mae_med_pct"] = np.nan
    return r


def risk_long(F, per):
    a, b = PERIODS[per]
    lo, hi = ha.ms(a), ha.ms(b, True)
    G = F[(F.t_in >= lo) & (F.t_in <= hi)]
    rows = []
    for (sym, v), g in G.groupby(["sym", "variant"]):
        r = coin_row(g)
        r.update(coin=sym, variant=v)
        rows.append(r)
    R = pd.DataFrame(rows)
    cap0 = R[R.variant == "h6c"].set_index("coin").capital
    R["cap_h6c"] = R.coin.map(cap0)
    R["net_pct_h6c_cap"] = R.usd / R.cap_h6c * 100.0
    R["dd_pct_h6c_cap"] = R.dd_usd / R.cap_h6c * 100.0
    R["variant"] = pd.Categorical(R["variant"], ORDER, ordered=True)
    return R.sort_values(["coin", "variant"]).reset_index(drop=True)


def _row_md(c, r):
    return (f"| {c} | {r['variant']} | {int(r['fills'])} | {r['usd']:+.0f} | {r['capital']:.0f} | {r['net_pct']:+.1f} | {r['net_pct_h6c_cap']:+.1f} | {r['dd_usd']:.0f} | {r['dd_pct']:.1f} | "
            f"{r['worst_usd']:.0f} ({r['worst_pct']:.1f} %) | {int(r['max_loss_run'])} | {r['mfe_med_pct']:.2f} / {r['mae_med_pct']:.2f} |")


HEAD = ["| coin | variant | fills | net $ | capital $ | net % own cap | net % h6c cap | drawdown $ | drawdown % own cap | worst fill $ (% of 500 $) | losses in a row | median MFE / MAE % |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]


def md_table(R, per, coins=None, title=None):
    a, b = PERIODS[per]
    out = [title or f"### {per} ({a} .. {b}, entries UTC) - per coin and variant; capital = the most positions open at once x 500 $; MFE / MAE = the best / worst price after the exit order arrived, % of the entry, before fees\n"] + HEAD
    for c, x in R.groupby("coin", sort=False):
        if coins is not None and c not in coins:
            continue
        for _, r in x.iterrows():
            out.append(_row_md(c, r))
    return "\n".join(out) + "\n"


def counts_md(R, per):
    """Over the coins with a fill in h6c: how many coin rows a variant is above / equal / below h6c in net $ (a $ 1 band), and its drawdown $ below / equal / above (a $ 1 band); counts of rows, not sums."""
    base = R[R.variant == "h6c"].set_index("coin")
    out = [f"### {per}: coins with a fill in h6c = {len(base)}; counts of coin rows (not a sum of $)\n", "| variant | net $ higher | equal | lower | drawdown $ lower | equal | higher | coins with no fill left |", "|---|---|---|---|---|---|---|---|"]
    for v in ORDER[1:]:
        x = R[R.variant == v].set_index("coin").reindex(base.index)
        nofill = int(x.fills.isna().sum())
        dn = x.usd.fillna(0.0) - base.usd
        dd = x.dd_usd.fillna(0.0) - base.dd_usd
        out.append(f"| {v} | {int((dn > 1).sum())} | {int((dn.abs() <= 1).sum())} | {int((dn < -1).sum())} | {int((dd < -1).sum())} | {int((dd.abs() <= 1).sum())} | {int((dd > 1).sum())} | {nofill} |")
    return "\n".join(out) + "\n"


def switch_usage(F, per):
    a, b = PERIODS[per]
    lo, hi = ha.ms(a), ha.ms(b, True)
    G = F[(F.t_in >= lo) & (F.t_in <= hi) & F.variant.isin(["switch-all", "switch-20"])]
    rows = []
    for (sym, v), g in G.groupby(["sym", "variant"]):
        r = dict(coin=sym, variant=v, fills=len(g))
        for i, nm in enumerate(RULE_NAMES):
            r[nm] = int((g.rule == i).sum())
        rows.append(r)
    return pd.DataFrame(rows)


def a8_table(F, per):
    """The critic's A8 (the ladder collapses under the price after a pause, nothing stops the stack), per coin and variant: the most fills entered in ONE millisecond, the most same-side positions open at once, the fills whose entry was >= 10 leg speeds
    (V10 of the fill second) from the live centre with their $, and the worst sum of $ of the fills entered in one clock minute."""
    a, b = PERIODS[per]
    lo, hi = ha.ms(a), ha.ms(b, True)
    G = F[(F.t_in >= lo) & (F.t_in <= hi)].copy()
    G["exc"] = G.sd * (G.centre - G.p_in) / G.unit
    rows = []
    for (sym, v), g in G.groupby(["sym", "variant"]):
        ex = g[g.exc >= 10.0]
        mo = max(rk.max_open(x.t_in.to_numpy(float), x.t_out.to_numpy(float)) for _, x in g.groupby("sd"))
        rows.append(dict(coin=sym, variant=v, fills=len(g), max_fills_in_one_ms=int(g.groupby("t_in").size().max()), max_same_side_open=mo, fills_exc_ge10V=len(ex), usd_exc_ge10V=float(ex.usd.sum()),
                         worst_minute_usd=float(g.groupby((g.t_in // 60000).astype(np.int64)).usd.sum().min()), worst_fill_usd=float(g.usd.min())))
    R = pd.DataFrame(rows)
    R["variant"] = pd.Categorical(R["variant"], ORDER, ordered=True)
    return R.sort_values(["coin", "variant"]).reset_index(drop=True)


def a8_case(F, sym="UAIUSDT", t0="2026-11-08 01:15:00", t1="2026-11-08 01:40:00"):
    """The critic's A8 case (UAI 08.11 01:20:35, ten fills under the price after a pause, all closed at 0.0814 after 650-808 s): the fills entered in the window, per variant."""
    lo, hi = pd.Timestamp(t0, tz="UTC").value // 10**6, pd.Timestamp(t1, tz="UTC").value // 10**6
    G = F[(F.sym == sym) & (F.t_in >= lo) & (F.t_in < hi)]
    out = [f"### {sym} {t0} .. {t1} UTC (the A8 case): fills entered in the window, per variant\n", "| variant | fills | in the first ms of the cluster | $ | worst fill $ | exits: centre / take / stop / taker at arrival / other | exit messages | median hold s |", "|---|---|---|---|---|---|---|---|"]
    for v in ORDER:
        g = G[G.variant == v]
        if g.empty:
            out.append(f"| {v} | 0 | 0 | 0 | 0 | - | 0 | - |")
            continue
        first = int(g.groupby("t_in").size().iloc[0])
        h = g.how.astype(int)
        oth = int((~h.isin([0, 7, 8, 1])).sum())
        out.append(f"| {v} | {len(g)} | {first} | {g.usd.sum():+.0f} | {g.usd.min():.0f} | {int((h == 0).sum())} / {int((h == 7).sum())} / {int((h == 8).sum())} / {int((h == 1).sum())} / {oth} | {int(g.nmsg.sum())} | {np.median((g.t_out - g.t_in) / 1000.0):.1f} |")
    return "\n".join(out) + "\n"


HOW_NAME = {0: "0 maker limit at the live-centre target", 1: "1 taker: target already through at arrival", 2: "2 time-out taker", 3: "3 end of tape taker", 7: "7 maker take (entry + k V)", 8: "8 stop taker"}


def episode_md(F, sym="UAIUSDT", t0="2026-11-08 01:15:00", t1="2026-11-08 01:40:00"):
    """Every fill entered in the window, per variant: rung, entry time and price, exit time and price, how, hold, $ (the owner's «че в сделке делаем?» on UAI 08.11 01:20 UTC)."""
    lo, hi = pd.Timestamp(t0, tz="UTC").value // 10**6, pd.Timestamp(t1, tz="UTC").value // 10**6
    G = F[(F.sym == sym) & (F.t_in >= lo) & (F.t_in < hi)].sort_values(["t_in", "rung"])
    out = [f"# {sym} {t0} .. {t1} UTC: every fill entered in the window, per variant (buys: every fill here is a buy)\n",
           "how 0 = a maker limit at the target: the exit order rests at the live Kalman centre (re-pegged every second) and fills when a print goes through it; the centre lags the price, so in a fall the exit is the centre sliding down to the price, not a bounce — "
           "the fill is a maker fill at the centre of that second and the result is the loss. how 7 = the maker take at entry + k x V10, how 8 = the stop (a taker 4 ms after the first print at the stop level), how 1 = the take / target was already through when the exit order arrived (taker).\n"]
    out.append("## Summary: what happens to the fills of the window under each variant ($ = net after fees, 500 $ a fill)\n")
    out.append("| variant | fills | maker take (how 7): n, $ | stop (how 8): n, $ | taker at arrival (how 1): n, $ | centre exit (how 0): n, $ | total $ | worst fill $ | first / last exit UTC |")
    out.append("|---|---|---|---|---|---|---|---|---|")
    for v in ORDER:
        g = G[G.variant == v]
        if g.empty:
            continue
        cells = []
        for hw in (7, 8, 1, 0):
            x = g[g.how.astype(int) == hw]
            cells.append(f"{len(x)}, {x.usd.sum():+.0f}")
        out.append(f"| {v} | {len(g)} | " + " | ".join(cells) + f" | {g.usd.sum():+.0f} | {g.usd.min():.0f} | {pd.to_datetime(g.t_out.min(), unit='ms').strftime('%H:%M:%S')} / {pd.to_datetime(g.t_out.max(), unit='ms').strftime('%H:%M:%S')} |")
    out.append("")
    for v in ORDER:
        g = G[G.variant == v]
        if g.empty:
            continue
        out.append(f"## {v}: {len(g)} fills, {g.usd.sum():+.0f} $ (worst {g.usd.min():.0f} $), the last exit {pd.to_datetime(g.t_out.max(), unit='ms').strftime('%H:%M:%S')}\n")
        out.append("| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |")
        out.append("|---|---|---|---|---|---|---|---|---|")
        for i, (_, r) in enumerate(g.iterrows(), 1):
            out.append(f"| {i} | {r.mult:g} | {pd.to_datetime(r.t_in, unit='ms').strftime('%H:%M:%S.%f')[:-3]} | {r.p_in:.4f} | {pd.to_datetime(r.t_out, unit='ms').strftime('%H:%M:%S.%f')[:-3]} | {r.p_out:.4f} | {HOW_NAME[int(r.how)]} | {(r.t_out - r.t_in) / 1000.0:.1f} | {r.usd:+.0f} |")
        out.append("")
    return "\n".join(out) + "\n"


def msgs(F, W, per):
    """The critic's A9 (order messages), per coin and variant, over the run windows STARTING in the period: the ladder = the entry-side orders that exist in a gate-active second and changed level (place / amend), the upper bound = 20 rungs x every
    gate-active second (the critic's count); the exit side = the resting exit order placed once and amended each second its level changes, a stop adds 2, a taker at arrival is 1 (measured per fill in the kernel). A rung inside a position sends no
    entry order (ignored here: the ladder count is an upper bound and the same for every variant)."""
    a, b = PERIODS[per]
    lo, hi = ha.ms(a), ha.ms(b, True)
    Wm = W[(W.variant == -1) & (W.D >= lo) & (W.D <= hi)]
    lad = Wm.groupby("sym")[["n_act", "n_amend"]].sum()
    G = F[(F.D >= lo) & (F.D <= hi)]
    rows = []
    for (sym, v), g in G.groupby(["sym", "variant"]):
        la = lad.loc[sym] if sym in lad.index else pd.Series(dict(n_act=0, n_amend=0))
        rows.append(dict(coin=sym, variant=v, fills=len(g), active_s=int(la.n_act), ladder_upper_bound=int(20 * la.n_act), ladder_amends=int(la.n_amend), exit_msgs=int(g.nmsg.sum())))
    R = pd.DataFrame(rows)
    R["total_msgs"] = R.ladder_amends + R.exit_msgs
    base = R[R.variant == "h6c"].set_index("coin").total_msgs
    R["ratio_to_h6c"] = R.total_msgs / R.coin.map(base)
    R["variant"] = pd.Categorical(R["variant"], ORDER, ordered=True)
    return R.sort_values(["coin", "variant"]).reset_index(drop=True)


def whatif(F, per):
    """The critic's what-if (`h6c-critic/take.py`): the h6c fills, a take at k x V10 is hit when the fill's MFE reached it + 5 bps (a maker exit, 1.4 bps), else the stored result - NO re-fill after the early exit - next to the REAL runs (variants 1 / 2: a freed rung fills again)."""
    a, b = PERIODS[per]
    lo, hi = ha.ms(a), ha.ms(b, True)
    G = F[(F.t_in >= lo) & (F.t_in <= hi)]
    h = G[G.variant == "h6c"].copy()
    v = h.unit / h.p_in * 1e4
    fi = np.where(h.vid >= 2, 3.5, 1.4)
    for k, nm in ((1, "whatif_take1V"), (2, "whatif_take2V")):
        x = k * v
        h[nm] = np.where(h.mfe >= x + 5.0, x - fi - 1.4, h.net) * rk.BPS_USD
    out = h.groupby("sym")[["usd", "whatif_take1V", "whatif_take2V"]].sum().rename(columns={"usd": "h6c_usd"})
    for nm, vv in (("real_take1V", "take1V"), ("real_take2V", "take2V")):
        out[nm] = G[G.variant == vv].groupby("sym").usd.sum()
    return out.reset_index().rename(columns={"sym": "coin"})


def layer(outd, setting, v3kb, rund):
    """The run directory of the Trades-tab exporter (`wick_page_runs.run_fills`) for ONE setting: fills.csv.gz (setting 4 as the headline of the other runs, `pos` = 500), windows.csv.gz, per-coin-last-2-months.csv (column `k8_usd`; the layer holds the month's fills only, the file name is the exporter's)."""
    F, _ = load(outd)
    H = F[F.setting == int(setting)]
    a, b = PERIODS["month"]
    H = H[(H.t_in >= ha.ms(a)) & (H.t_in <= ha.ms(b, True))].sort_values(["coin", "t_in"])
    f = pd.DataFrame({"coin": H.coin.astype(int), "D": H.D, "setting": 4, "vid": H.vid, "sd": H.sd, "rung": H.rung, "d_sig": H.mult, "mult": H.mult, "t_in": H.t_in, "p_in": H.p_in, "t_out": H.t_out, "p_out": H.p_out,
                      "how": H.how.astype(int).map(HOW_PAGE).to_numpy(), "net": H.net, "level": H.level, "centre": H.centre, "usd": H.net * rk.POS / 1e4, "sym": H.sym, "k": 0, "pos": rk.POS})
    os.makedirs(rund, exist_ok=True)
    f.to_csv(f"{rund}/fills.csv.gz", index=False)
    pd.read_csv(f"{v3kb}/windows.csv.gz").to_csv(f"{rund}/windows.csv.gz", index=False)
    t = f.groupby("sym").usd.sum().rename("k8_usd").reset_index().rename(columns={"sym": "coin"})
    t.to_csv(f"{rund}/per-coin-last-2-months.csv", index=False)
    print(setting, "layer fills", len(f), "coins", f.sym.nunique(), "usd", round(float(f.usd.sum()), 2))


COL = {"h6c": "#7f7f7f", "take1V": "#1f77b4", "take2V": "#17becf", "stop": "#d62728", "take1V+stop": "#9467bd", "take2V+stop": "#8c564b", "switch-all": "#2ca02c", "switch-20": "#ff7f0e"}


def charts(outd, pngd, coins=None):
    """One PNG per coin: the running realised $ by exit time of every variant over the month 14.10-13.11.2026, the drawdown of h6c / the two switches below."""
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    F, _ = load(outd)
    os.makedirs(pngd, exist_ok=True)
    lo, hi = ha.ms(PERIODS["month"][0]), ha.ms(PERIODS["month"][1], True)
    G = F[(F.t_in >= lo) & (F.t_in <= hi)]
    for sym in (coins or KEYCOINS):
        g = G[G.sym == sym]
        if g.empty:
            continue
        fig, ax = plt.subplots(2, 1, figsize=(11, 7.5), sharex=True, gridspec_kw={"height_ratios": [3, 1.6]})
        for v in ORDER:
            x = g[g.variant == v].sort_values("t_out")
            if x.empty:
                continue
            tt = pd.to_datetime(x.t_out, unit="ms")
            cum = x.usd.cumsum().to_numpy()
            ax[0].step(tt, cum, where="post", color=COL[v], lw=1.6 if v in ("h6c", "switch-all", "switch-20") else 1.0, label=f"{v}  {cum[-1]:+.0f} \\$", alpha=1.0 if v in ("h6c", "switch-all", "switch-20") else 0.8)
            if v in ("h6c", "switch-all", "switch-20"):
                peak = np.maximum.accumulate(np.concatenate([[0.0], cum]))[1:]
                ax[1].step(tt, cum - peak, where="post", color=COL[v], lw=1.2, label=v)
        ax[0].set_title(f"{sym}: realised \\$ by exit time, entries 14.10 - 13.11.2026; 500 \\$ a fill", fontsize=11)
        ax[0].set_ylabel("running \\$")
        ax[1].set_ylabel("drawdown \\$ (h6c, switches)")
        ax[0].legend(loc="upper left", fontsize=8, ncol=2)
        ax[0].grid(alpha=0.25)
        ax[1].grid(alpha=0.25)
        fig.tight_layout()
        fig.savefig(f"{pngd}/{sym.replace('USDT', '')}.png", dpi=110)
        plt.close(fig)
    print("charts written", pngd)


def dup_groups(F, per, variant="h6c"):
    """Groups of fills of ONE coin and side at one price in one calendar second from DIFFERENT rungs (the owner's «задвоены / затроены»): groups and fills in them, per coin."""
    a, b = PERIODS[per]
    lo, hi = ha.ms(a), ha.ms(b, True)
    G = F[(F.variant == variant) & (F.t_in >= lo) & (F.t_in <= hi)].copy()
    G["sec"] = (G.t_in // 1000).astype(np.int64)
    G["px"] = G.p_in.round(12)
    g = G.groupby(["sym", "sd", "px", "sec"]).agg(n=("rung", "size"), nr=("rung", "nunique")).reset_index()
    g = g[g.nr > 1]
    return g.groupby("sym").agg(groups=("n", "size"), fills_in_groups=("n", "sum")).reset_index()


def refill_groups(F, per):
    """The OTHER owner problem: ONE rung filled again at the SAME price in the same calendar second after its own exit (per coin and variant: groups and the fills after the first, month)."""
    a, b = PERIODS[per]
    lo, hi = ha.ms(a), ha.ms(b, True)
    G = F[(F.t_in >= lo) & (F.t_in <= hi)].copy()
    G["sec"] = (G.t_in // 1000).astype(np.int64)
    G["px"] = G.p_in.round(12)
    g = G.groupby(["sym", "variant", "sd", "rung", "px", "sec"]).size().reset_index(name="n")
    g = g[g.n > 1]
    r = g.groupby(["sym", "variant"]).agg(groups=("n", "size"), extra_fills=("n", lambda x: int((x - 1).sum()))).reset_index()
    return r


def guard_cmp(Fg, Fn, per):
    """Per coin and variant: fills, $ and drawdown with the guard (one order per price) and without it (the run of h6c as it was), the month only."""
    Rg, Rn = risk_long(Fg, per), risk_long(Fn, per)
    cols = ["coin", "variant", "fills", "usd", "dd_usd", "worst_usd", "max_loss_run"]
    m = Rn[cols].astype({"variant": str}).merge(Rg[cols].astype({"variant": str}), on=["coin", "variant"], how="outer", suffixes=("_noguard", "_guard"))
    num = [c for c in m.columns if c not in ("coin", "variant")]
    m[num] = m[num].fillna(0)
    m["removed"] = (m.fills_noguard - m.fills_guard).astype(int)
    m["usd_diff"] = m.usd_guard - m.usd_noguard
    return m


def guard_md(M, Gn, Gg, per):
    out = [f"### {per}: one order per price (guard) against h6c as it was - fills removed and $ with / without it, per coin (no sums)", ""]
    for v in ("h6c", "take1V+stop", "switch-20"):
        x = M[M.variant == v].sort_values("removed", ascending=False)
        x = x[(x.fills_noguard > 0) | (x.fills_guard > 0)]
        out += [f"#### {v}", "", "| coin | fills without | fills with | removed | $ without | $ with | difference $ | drawdown $ without / with | worst fill $ without / with | losses in a row without / with |", "|---|---|---|---|---|---|---|---|---|---|"]
        for _, r in x.iterrows():
            out.append(f"| {r.coin.replace('USDT', '')} | {int(r.fills_noguard)} | {int(r.fills_guard)} | {int(r.removed)} | {r.usd_noguard:+.0f} | {r.usd_guard:+.0f} | {r.usd_diff:+.0f} | {r.dd_usd_noguard:.0f} / {r.dd_usd_guard:.0f} | {r.worst_usd_noguard:.0f} / {r.worst_usd_guard:.0f} | {int(r.max_loss_run_noguard)} / {int(r.max_loss_run_guard)} |")
        out.append("")
    gn = Gn.set_index("sym")
    gg = Gg.set_index("sym") if len(Gg) else Gg
    out += ["#### groups of fills of different rungs at one price in one calendar second (h6c)", "", "| coin | groups without | fills in them | groups with | fills in them |", "|---|---|---|---|---|"]
    for c in gn.sort_values("fills_in_groups", ascending=False).index:
        a = gg.loc[c] if len(Gg) and c in gg.index else None
        out.append(f"| {c.replace('USDT', '')} | {int(gn.loc[c, 'groups'])} | {int(gn.loc[c, 'fills_in_groups'])} | {int(a['groups']) if a is not None else 0} | {int(a['fills_in_groups']) if a is not None else 0} |")
    return "\n".join(out) + "\n"


def main(argv):
    outd, kbout, h6kb = argv[:3]
    noguard = argv[3] if len(argv) > 3 else None                 # the run dir of h6c as it was (guard off): the with / without table
    os.makedirs(kbout, exist_ok=True)
    F, W = load(outd)
    H = pd.read_csv(f"{h6kb}/h6-fills.csv.gz", float_precision="round_trip")
    rec = reconcile(F, H)
    pd.DataFrame([rec]).to_csv(f"{kbout}/reconcile.csv", index=False)
    print(rec, flush=True)
    F.sort_values(["variant", "coin", "t_in"]).drop(columns=["variant"]).to_csv(f"{kbout}/fills.csv.gz", index=False)
    for per in PERIODS:
        R = risk_long(F, per)
        R.to_csv(f"{kbout}/risk-{per}.csv", index=False)
        order = R[R.variant == "h6c"].sort_values("dd_pct", ascending=False).coin.tolist() + [c for c in R.coin.unique() if c not in set(R[R.variant == "h6c"].coin)]
        Rs = R.set_index("coin").loc[order].reset_index()
        with open(f"{kbout}/tables-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(md_table(Rs, per))
        with open(f"{kbout}/key-coins-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(md_table(Rs, per, coins=set(KEYCOINS)))
        with open(f"{kbout}/counts-{per}.md", "w", encoding="utf-8") as fh:
            fh.write(counts_md(R, per))
        switch_usage(F, per).to_csv(f"{kbout}/switch-usage-{per}.csv", index=False)
        whatif(F, per).to_csv(f"{kbout}/whatif-vs-real-{per}.csv", index=False)
        a8_table(F, per).to_csv(f"{kbout}/a8-{per}.csv", index=False)
        msgs(F, W, per).to_csv(f"{kbout}/messages-{per}.csv", index=False)
    if noguard:
        Fn, _ = load(noguard)
        recn = reconcile(Fn, H)
        pd.DataFrame([recn]).to_csv(f"{kbout}/reconcile-noguard.csv", index=False)
        print("noguard", recn, flush=True)
        for per in PERIODS:
            M = guard_cmp(F, Fn, per)
            M.to_csv(f"{kbout}/guard-{per}.csv", index=False)
            refill_groups(F, per).to_csv(f"{kbout}/refill-{per}.csv", index=False)
            refill_groups(Fn, per).to_csv(f"{kbout}/refill-noguard-{per}.csv", index=False)
            Gn, Gg = dup_groups(Fn, per), dup_groups(F, per)
            with open(f"{kbout}/guard-{per}.md", "w", encoding="utf-8") as fh:
                fh.write(guard_md(M, Gn, Gg, per))
    with open(f"{kbout}/a8-uai-2026-11-08.md", "w", encoding="utf-8") as fh:
        fh.write(a8_case(F))
    with open(f"{kbout}/uai-2026-11-08-episode.md", "w", encoding="utf-8") as fh:
        fh.write(episode_md(F))
    print("agg done: variants", sorted(F.variant.unique()), "fills", len(F), "coins", F.sym.nunique(), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "layer":
        layer(*sys.argv[2:6])
    elif sys.argv[1] == "charts":
        charts(sys.argv[2], sys.argv[3])
    else:
        main(sys.argv[1:])
