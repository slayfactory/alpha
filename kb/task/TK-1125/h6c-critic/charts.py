#!/usr/bin/env python3
"""TK-1125 h6c critic: per-fill MFE / MAE (prints from +4 ms after the fill to the exit print), per-coin charts and tables. Per coin only, no pooled figure.
in: mfe-fills.csv.gz, mfe-feats.csv.gz (probe3.py, base variant = h6-fills.csv.gz setting 13); out: out/fills-mfe-mae.csv, out/per-coin-summary.csv, out/<COIN>.png"""
import os
import numpy as np, pandas as pd
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

OUT = "/data/tk1125/critic-h6c/out"
os.makedirs(OUT, exist_ok=True)
F = pd.read_csv("mfe-fills.csv.gz"); G = pd.read_csv("mfe-feats.csv.gz")
F = F[F["var"] == "b"]
d = F.merge(G[["sym", "D", "sd", "rung", "t_in", "mae", "mfe", "t_mae", "t_mfe", "n_path"]], on=["sym", "D", "sd", "rung", "t_in"], how="left", validate="1:1")
assert len(d) == 3907 and d.mfe.notna().all(), (len(d), int(d.mfe.isna().sum()))
d["coin"] = d.sym.str.replace("USDT", "")
d = d.sort_values(["coin", "t_in", "rung"]).reset_index(drop=True)
d["tin"] = pd.to_datetime(d.t_in, unit="ms"); d["tout"] = pd.to_datetime(d.t_out, unit="ms")
d["period"] = np.where(d.tin >= "2026-10-14", "month", np.where(d.tin >= "2026-09-14", "month_before", "older"))
d["episode"] = (d.groupby("coin").t_in.diff().fillna(1e12) > 1_800_000).groupby(d.coin).cumsum()
d["side"] = np.where(d.sd > 0, "buy", "sell"); d["mode"] = np.where(d.vid >= 2, "reaction", "maker")
d["mult"] = np.array([0.5, 1, 1.5, 2, 3, 4, 6, 8, 12, 16])[d.rung.astype(int)]
d["gross_pct"] = d.sd * (d.p_out - d.p_in) / d.p_in * 100
d["net_pct"] = d.net / 100
d["mfe_pct"] = d.mfe / 100; d["mae_pct"] = d.mae / 100
d["t_mfe_s"] = d.t_mfe / 1000; d["t_mae_s"] = d.t_mae / 1000; d["hold_s"] = (d.t_out - d.t_in) / 1000
d["giveback_pct"] = d.mfe_pct - d.gross_pct
cols = ["coin", "period", "episode", "side", "mode", "mult", "tin", "tout", "p_in", "p_out", "net_pct", "usd", "gross_pct", "mfe_pct", "mae_pct", "giveback_pct", "t_mfe_s", "t_mae_s", "hold_s"]
o = d[cols].rename(columns={"tin": "t_in_utc", "tout": "t_out_utc", "mult": "rung_mult", "usd": "net_usd"}).copy()
for c in ("net_pct", "gross_pct", "mfe_pct", "mae_pct", "giveback_pct"):
    o[c] = o[c].round(4)
o["net_usd"] = o.net_usd.round(3); o["t_mfe_s"] = o.t_mfe_s.round(3); o["t_mae_s"] = o.t_mae_s.round(3); o["hold_s"] = o.hold_s.round(3)
o.to_csv(f"{OUT}/fills-mfe-mae.csv", index=False)

BLUE, ORANGE, GREY = "#1f6fb4", "#d9480f", "#6b7280"


def maxconc(g):
    ev = sorted([(a, 1) for a in g.t_in] + [(b, -1) for b in g.t_out], key=lambda x: (x[0], x[1]))
    c = mx = 0
    for _, x in ev:
        c += x; mx = max(mx, c)
    return mx


def stop_whatif(g, s):
    """Same fills, a stop s % under the entry: a fill whose MAE reached it exits there as a taker (kind bound: no re-fill)."""
    fee_in = np.where(g["mode"] == "maker", 1.4, 3.5) / 100
    hit = (-g.mae_pct) >= s
    return float((np.where(hit, -s - fee_in - 0.035, g.net_pct) * 5).sum()), int(hit.sum()), int((hit & (g.net_pct > 0)).sum())


rows = []
for coin, a in d.groupby("coin"):
    m = a[a.period == "month"]; lab = "14.10-13.11.2026"
    if len(m) < 15:
        m = a[a.period != "older"]; lab = "14.09-13.11.2026"
    if len(m) < 15:
        continue
    prior = a[a.t_out < m.t_in.min()]
    w, l = m[m.net_pct > 0], m[m.net_pct <= 0]
    cap = maxconc(m) * 500
    e = m.sort_values("t_out"); eq = e.usd.cumsum().to_numpy(); peak = np.maximum.accumulate(np.maximum(eq, 0)); dd = peak - eq
    ep = m.groupby("episode").usd.sum(); streak = mx = 0
    for v in ep:
        streak = streak + 1 if v <= 0 else 0; mx = max(mx, streak)
    wm = -w.mae_pct
    s90 = float(np.percentile(wm, 90)) if len(w) >= 5 else np.nan
    pw = prior[prior.net_pct > 0]
    sp = float(np.percentile(-pw.mae_pct, 90)) if len(pw) >= 10 else np.nan
    r = dict(coin=coin, period=lab, fills=len(m), winners=len(w), losers=len(l), episodes=m.episode.nunique(), capital_usd=cap, net_usd=m.usd.sum(), mfe_usd=(m.mfe_pct * 5).sum(), giveback_usd=(m.giveback_pct * 5).sum(),
             giveback_winners_usd=(w.giveback_pct * 5).sum(), giveback_losers_usd=(l.giveback_pct * 5).sum(), losers_mfe_ge_half_pct=int((l.mfe_pct >= 0.5).sum()), losers_mfe_ge_half_pct_net_usd=l[l.mfe_pct >= 0.5].usd.sum(),
             win_mae_p50=wm.median() if len(w) else np.nan, win_mae_p90=s90, win_mae_max=wm.max() if len(w) else np.nan, lose_mae_p50=(-l.mae_pct).median() if len(l) else np.nan, lose_mae_max=(-l.mae_pct).max() if len(l) else np.nan,
             win_t_mfe_p50_s=w.t_mfe_s.median() if len(w) else np.nan, win_hold_p50_s=w.hold_s.median() if len(w) else np.nan, lose_t_mae_p50_s=l.t_mae_s.median() if len(l) else np.nan, lose_hold_p50_s=l.hold_s.median() if len(l) else np.nan,
             max_dd_usd=dd.max(), max_dd_pct_of_capital=dd.max() / cap * 100, losing_episodes_in_a_row=mx)
    if s90 == s90:
        r["stop_at_win_mae_p90_usd"], r["stop_hits"], r["stop_hits_winners"] = stop_whatif(m, s90)
    if sp == sp:
        r["prior_win_mae_p90"] = sp; r["stop_at_prior_p90_usd"], r["prior_stop_hits"], r["prior_stop_hits_winners"] = stop_whatif(m, sp)
    for x in (0.5, 1.0, 2.0, 4.0):
        r[f"stop_{x:g}pct_usd"] = stop_whatif(m, x)[0]
    rows.append(r)

    fig, ax = plt.subplots(2, 2, figsize=(13, 9.5), dpi=110)
    fig.suptitle(f"{coin} - h6c fills {lab}: {len(m)} fills, net {m.usd.sum():+.0f} \\$ on {cap:.0f} \\$ ({m.usd.sum() / cap * 100:+.1f} %)", fontsize=13, x=0.01, ha="left")
    p = ax[0, 0]
    for sdn, col, mk in (("sell", ORANGE, "o"), ("buy", BLUE, "s")):
        q = m[m.side == sdn]
        p.scatter(q.mfe_pct, q.gross_pct, s=22, c=col, marker=mk, alpha=0.75, linewidths=0, label=f"{sdn} ({len(q)})")
    hi = max(float(m.mfe_pct.max()), 0.5); lo = min(float(m.gross_pct.min()), -0.5)
    p.plot([0, hi], [0, hi], color=GREY, lw=1, ls="--", label="exit at the best price"); p.axhline(0, color=GREY, lw=0.8)
    p.set_xlim(-0.02 * hi, hi * 1.05); p.set_ylim(lo * 1.05, hi * 1.05)
    p.set_xlabel("MFE: best price reached before the exit, % of entry"); p.set_ylabel("final result, % of entry (before fees)")
    p.set_title(f"Money given back: best-price sum {r['mfe_usd']:+.0f} \\$, kept {m.gross_pct.sum() * 5:+.0f} \\$, given back {r['giveback_usd']:.0f} \\$", fontsize=10, loc="left")
    p.legend(frameon=False, fontsize=9, loc="lower right"); p.grid(alpha=0.25)
    p = ax[0, 1]
    for q, col, ls, nm in ((w, BLUE, "-", "winners"), (l, ORANGE, "--", "losers")):
        if len(q):
            x = np.sort(-q.mae_pct.to_numpy()); p.step(np.concatenate([[0], x]), np.arange(len(x) + 1) / len(x) * 100, where="post", color=col, ls=ls, lw=2, label=f"{nm} ({len(q)})")
    if s90 == s90:
        p.axvline(s90, color=GREY, lw=1.2, ls=":", label=f"90 % of winners never went past {s90:.2f} %")
    p.set_xscale("symlog", linthresh=0.5); p.set_xlim(0, max(float((-m.mae_pct).max()) * 1.1, 1))
    p.set_xlabel("MAE: worst price against the position before the exit, % of entry"); p.set_ylabel("share of fills with MAE not deeper, %")
    p.set_title("Where a stop would sit: MAE of winners against losers", fontsize=10, loc="left"); p.legend(frameon=True, framealpha=0.85, edgecolor="none", fontsize=9, loc="upper left"); p.grid(alpha=0.25)
    p = ax[1, 0]
    x = np.arange(1, len(e) + 1)
    p.step(x, eq, where="post", color=BLUE, lw=1.8); p.axhline(0, color=GREY, lw=0.8)
    first = e.reset_index(drop=True).groupby("episode").head(1).index.to_numpy()
    for k in first:
        p.axvline(k + 0.5, color=GREY, lw=0.4, alpha=0.5)
    p.set_xlabel(f"fills in order of exit (thin lines: start of each of the {m.episode.nunique()} episodes)"); p.set_ylabel("cumulative net, \\$")
    p.set_title("Equity, fill by fill", fontsize=10, loc="left"); p.grid(alpha=0.25)
    p = ax[1, 1]
    p.fill_between(x, -dd, 0, step="post", color=ORANGE, alpha=0.6); p.set_ylabel("drawdown from the peak, \\$")
    p.set_xlabel("fills in order of exit")
    p.set_title(f"Drawdown: max {dd.max():.0f} \\$ = {dd.max() / cap * 100:.1f} % of capital; losing episodes in a row {mx}", fontsize=10, loc="left"); p.grid(alpha=0.25)
    fig.text(0.01, 0.005, "h6c = leg-speed rung depth, the coin's own floor, no rung rule; 500 \\$ a position; MFE / MAE from tape prints +4 ms after the fill to the exit print; seen data, a description.", fontsize=8, color=GREY)
    fig.tight_layout(rect=(0, 0.02, 1, 0.96)); fig.savefig(f"{OUT}/{coin}.png"); plt.close(fig)
S = pd.DataFrame(rows).sort_values("fills", ascending=False)
S.round(3).to_csv(f"{OUT}/per-coin-summary.csv", index=False)
pd.set_option("display.width", 250); pd.set_option("display.max_columns", 60)
print(S[["coin", "period", "fills", "winners", "losers", "net_usd", "mfe_usd", "giveback_usd", "giveback_winners_usd", "giveback_losers_usd", "losers_mfe_ge_half_pct", "losers_mfe_ge_half_pct_net_usd"]].round(0).to_string(index=False))
print(S[["coin", "win_mae_p50", "win_mae_p90", "win_mae_max", "lose_mae_p50", "lose_mae_max", "win_t_mfe_p50_s", "win_hold_p50_s", "lose_t_mae_p50_s", "lose_hold_p50_s"]].round(2).to_string(index=False))
print(S[["coin", "net_usd", "stop_at_win_mae_p90_usd", "stop_hits", "stop_hits_winners", "prior_win_mae_p90", "stop_at_prior_p90_usd", "prior_stop_hits", "prior_stop_hits_winners", "stop_0.5pct_usd", "stop_1pct_usd", "stop_2pct_usd", "stop_4pct_usd", "max_dd_usd", "max_dd_pct_of_capital", "losing_episodes_in_a_row", "episodes"]].round(1).to_string(index=False))
