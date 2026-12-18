#!/usr/bin/env python3
"""TK-1125 E1: the per-coin metric set of every variant, in PERCENT of the coin's capital (owner: «какой ёбаный абсурд что ты результаты даёшь в пнл и ни в каких метриках больше ни шарп, ни просадка, ни макс доход макс убыток, ниче такого. и я уже говорил что все нужно в ПРОЦЕНТАХ!»).
One function, `coin_metrics`, is the only place a row of any table is made; every variant (base, exit rule, gate, cap, reading of the re-entry, latency) goes through it.
Definitions (all per coin, never pooled; the month by UTC entry date; days = GMT+4 days of the month):
  capital      = the most positions open at one instant of the coin (both sides, ACROSS windows: a sweep over every entry and exit of the coin) x 500 $
  net %        = sum of the net $ of the fills / capital x 100                           gross profit % / gross loss % = the sum of the winners / of the losers, same capital
  max dd %     = the largest fall of the running realised $ (fills in the order of exit, start 0) / capital x 100
  Sharpe       = mean / std of the daily returns of the coin's equity (the net $ realised on a day / capital, every one of the 31 days of the month, a day without a fill = 0), NOT annualised; `sharpe_ann` = x sqrt(365)
  best / worst = the best / worst fill in % of its 500 $ position (net bps / 100)           max losses in a row = the longest run of fills with net < 0 in the order of exit      win % = share of fills with net > 0
  MFE / MAE %  = median and worst (MFE: the smallest, MAE: the most negative) of the best / worst price of the position in % of the entry price, before fees        $ = net $ (last column)"""
import numpy as np

POS = 500.0
MS0 = 1_791_936_000_000                                          # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                          # 2026-11-14 00:00 UTC
GMT4 = 4 * 3_600_000
DAY = 86_400_000
NDAYS = int((MS1 - MS0) // DAY)
COLS = ("trades", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "sharpe_ann", "best_pct", "worst_pct", "max_losses_row", "win_pct",
        "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct", "capital", "net_usd")


def max_concurrent(t_in, t_out):
    """The most positions open at one instant (an exit at the instant of an entry is closed first)."""
    if len(t_in) == 0:
        return 0
    ev = np.concatenate([np.column_stack([t_in, np.ones(len(t_in))]), np.column_stack([t_out, -np.ones(len(t_out))])])
    o = np.lexsort((ev[:, 1], ev[:, 0]))                           # at one instant: exits (-1) before entries (+1)
    return int(np.cumsum(ev[o, 1]).max())


def longest_run(neg):
    best = cur = 0
    for v in neg:
        cur = cur + 1 if v else 0
        if cur > best:
            best = cur
    return best


def coin_metrics(t_in, t_out, net_bps, mfe_bps=None, mae_bps=None):
    """The row of one coin of one variant -> dict of COLS (nan / 0 where a coin has no fill). Inputs are arrays over the coin's fills (any order, every window)."""
    n = len(t_in)
    if n == 0:
        return dict(zip(COLS, [0] + [np.nan] * (len(COLS) - 1)))
    t_in, t_out, nb = np.asarray(t_in, float), np.asarray(t_out, float), np.asarray(net_bps, float)
    usd = POS * nb / 1e4
    cap = max_concurrent(t_in, t_out) * POS
    o = np.argsort(t_out, kind="stable")
    cum = np.concatenate([[0.0], np.cumsum(usd[o])])
    dd = float((np.maximum.accumulate(cum) - cum).max())
    day = np.clip(((t_out[o] + GMT4) // DAY - (MS0 + GMT4) // DAY).astype(np.int64), 0, NDAYS - 1)      # a fill that exits after the month still counts on the last day (exit tail of 10 min)
    daily = np.bincount(day, weights=usd[o], minlength=NDAYS)[:NDAYS] / cap
    sd = float(daily.std(ddof=1)) if NDAYS > 1 else np.nan
    sh = float(daily.mean() / sd) if sd and sd > 0 else np.nan
    r = dict(trades=n, net_pct=usd.sum() / cap * 100, gross_profit_pct=usd[usd > 0].sum() / cap * 100, gross_loss_pct=usd[usd < 0].sum() / cap * 100, max_dd_pct=dd / cap * 100,
             sharpe=sh, sharpe_ann=sh * np.sqrt(365.0) if sh == sh else np.nan, best_pct=nb.max() / 100, worst_pct=nb.min() / 100, max_losses_row=longest_run(usd[o] < 0), win_pct=float((usd > 0).mean() * 100),
             mfe_med_pct=np.nan, mfe_min_pct=np.nan, mae_med_pct=np.nan, mae_worst_pct=np.nan, capital=cap, net_usd=float(usd.sum()))
    if mfe_bps is not None:
        a, b = np.asarray(mfe_bps, float) / 100, np.asarray(mae_bps, float) / 100
        r.update(mfe_med_pct=float(np.median(a)), mfe_min_pct=float(a.min()), mae_med_pct=float(np.median(b)), mae_worst_pct=float(b.min()))
    return r


def table(rows_by_coin, coin_names):
    """rows_by_coin: {coin id: (t_in, t_out, net, mfe, mae)} -> list of (coin name, metrics dict) sorted by the name."""
    out = []
    for c, v in rows_by_coin.items():
        out.append((coin_names[int(c)], coin_metrics(*v)))
    out.sort(key=lambda x: x[0])
    return out
