#!/usr/bin/env python3
"""TK-1125 H9: per-coin risk metrics of a set of fills - net, drawdown, worst trade, longest run of losses, with the capital of the coin = the maximum number of positions open at one moment x 500 $.
Owner: «Какая просадка на каждой монете … Макс убыток … Сколько лоссов подряд» · «никаких средних или общих значений» - one row per coin and period, never a pooled sum or an average.
Definitions (one coin, entries of the period; fills need columns t_in, t_out in ms, net in bps of the 500-$ position):
  usd         = sum of net x 500 / 1e4 ($)
  max_open    = the largest number of the coin's positions (both sides together) open at one moment (a position is open on [t_in, t_out); a close at t and an open at t do not overlap)
  capital     = max_open x 500 $
  net_pct     = usd / capital x 100
  dd_usd      = the largest fall of the running realised $ (the fills in the order of t_out, start 0 = a peak), in $
  dd_pct      = dd_usd / capital x 100
  worst_pct   = the worst fill in % of its own position (net bps / 100)
  worst_cap   = the worst fill in $ / capital x 100
  max_loss_run = the longest run of fills with net < 0 in the order of t_out
Usage as a module: risk_table(F, period) -> DataFrame (one row per coin)."""
import numpy as np
import pandas as pd

POS = 500.0
BPS_USD = POS / 1e4


def max_open(t_in, t_out):
    """Largest number of intervals [t_in, t_out) open at one moment."""
    if len(t_in) == 0:
        return 0
    ev = np.concatenate([np.column_stack([t_in, np.ones(len(t_in))]), np.column_stack([t_out, -np.ones(len(t_out))])])
    o = np.lexsort((ev[:, 1], ev[:, 0]))             # at equal time the close (-1) first
    return int(np.cumsum(ev[o, 1]).max())


def coin_risk(g):
    n = len(g)
    if n == 0:
        return dict(fills=0, usd=0.0, max_open=0, capital=0.0, net_pct=np.nan, dd_usd=0.0, dd_pct=np.nan, worst_pct=np.nan, worst_cap=np.nan, max_loss_run=0)
    t_in, t_out, net = g["t_in"].to_numpy(float), g["t_out"].to_numpy(float), g["net"].to_numpy(float)
    mo = max_open(t_in, t_out)
    cap = mo * POS
    usd = net * BPS_USD
    o = np.argsort(t_out, kind="stable")
    cum = np.cumsum(usd[o])
    peak = np.maximum.accumulate(np.concatenate([[0.0], cum]))[1:]
    dd = float((peak - cum).max())
    dd = max(dd, 0.0)
    run = best = 0
    for v in net[o]:
        run = run + 1 if v < 0 else 0
        best = max(best, run)
    return dict(fills=n, usd=float(usd.sum()), max_open=mo, capital=cap, net_pct=float(usd.sum() / cap * 100), dd_usd=dd, dd_pct=dd / cap * 100, worst_pct=float(net.min() / 100.0), worst_cap=float(usd.min() / cap * 100), max_loss_run=best)


def risk_table(F, lo, hi):
    """F: fills with columns sym (or coin), t_in, t_out, net; entries in [lo, hi] ms -> one row per coin."""
    key = "sym" if "sym" in F.columns else "coin"
    G = F[(F.t_in >= lo) & (F.t_in <= hi)]
    rows = []
    for c, g in G.groupby(key):
        r = coin_risk(g)
        r[key] = c
        rows.append(r)
    return pd.DataFrame(rows).set_index(key) if rows else pd.DataFrame()
