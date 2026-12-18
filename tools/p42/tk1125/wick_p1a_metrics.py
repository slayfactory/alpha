#!/usr/bin/env python3
"""TK-1125 P1a: the per-coin metric set of the owner's rule of 18.12 (`.claude/agents/executor.md`, «Result tables»), in % except the counts, from the fills of ONE coin and ONE variant.
Capital = the coin's max concurrent positions (both sides, across windows) x 500 $. Every % is of that capital except the per-trade ones (best / worst trade, MFE / MAE: % of the position, = bps / 100).
Equity = the cumulative net $ in the order of the exits; the daily returns = the net $ of the exits of one UTC day / capital, every day from the month start to the last exit, days without a trade count as 0.
Sharpe (daily) = mean / std (ddof 1) of the daily returns x sqrt(365); NaN when the std is 0 or there are fewer than 2 days. Max drawdown = the largest peak-to-trough fall of the equity curve (start 0) / capital.
Fill columns used: t_in, t_out (ms), net (bps after fees), mfe, mae (bps of the entry price before fees)."""
import numpy as np

POS = 500.0
DAY_MS = 86_400_000
COLS = ("trades", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe_daily", "best_trade_pct", "worst_trade_pct", "max_losses_in_row", "win_rate_pct",
        "mfe_med_pct", "mfe_worst_pct", "mae_med_pct", "mae_worst_pct", "capital_usd", "net_usd")


def max_concurrent(t_in, t_out):
    """The most positions open at one instant; a position closed at t is not open at t (the kernel's `exit time > entry time` rule)."""
    if len(t_in) == 0:
        return 0
    ev = np.concatenate([np.column_stack([t_in, np.ones(len(t_in))]), np.column_stack([t_out, -np.ones(len(t_out))])])
    ev = ev[np.lexsort((ev[:, 1], ev[:, 0]))]                    # at one instant the closes (-1) come before the opens (+1)
    return int(np.cumsum(ev[:, 1]).max())


def longest_run(neg):
    best = cur = 0
    for v in neg:
        cur = cur + 1 if v else 0
        best = max(best, cur)
    return best


def coin_metrics(t_in, t_out, net_bps, mfe_bps, mae_bps, ms0):
    """-> dict of COLS for one coin and one variant (arrays of the same length; empty -> trades 0 and NaN)."""
    n = len(t_in)
    out = {k: np.nan for k in COLS}
    out["trades"] = n
    if n == 0:
        out["net_usd"] = 0.0
        return out
    usd = net_bps / 1e4 * POS
    cap = max_concurrent(t_in, t_out) * POS
    order = np.argsort(t_out, kind="stable")
    u = usd[order]
    eq = np.concatenate([[0.0], np.cumsum(u)])
    dd = float((np.maximum.accumulate(eq) - eq).max())
    day = np.floor((t_out - ms0) / DAY_MS).astype(np.int64)
    nd = max(int(day.max()) + 1, 1)
    daily = np.zeros(nd)
    np.add.at(daily, np.maximum(day, 0), usd)
    r = daily / cap
    sh = float(r.mean() / r.std(ddof=1) * np.sqrt(365.0)) if nd >= 2 and r.std(ddof=1) > 0 else np.nan
    out.update(net_pct=100 * float(usd.sum()) / cap, gross_profit_pct=100 * float(usd[usd > 0].sum()) / cap, gross_loss_pct=100 * float(usd[usd < 0].sum()) / cap,
               max_dd_pct=100 * dd / cap, sharpe_daily=sh, best_trade_pct=float(net_bps.max()) / 100, worst_trade_pct=float(net_bps.min()) / 100,
               max_losses_in_row=longest_run(u < 0), win_rate_pct=100 * float((usd > 0).mean()),
               mfe_med_pct=float(np.median(mfe_bps)) / 100, mfe_worst_pct=float(mfe_bps.min()) / 100, mae_med_pct=float(np.median(mae_bps)) / 100, mae_worst_pct=float(mae_bps.min()) / 100,
               capital_usd=cap, net_usd=float(usd.sum()))
    return out
