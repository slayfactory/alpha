#!/usr/bin/env python3
"""TK-869: two example charts - the holiest and the smoothest trade by h5_any_24 (24 h of 1m bars + the last 60 min on 5-second bars, price grid = exchange steps).
  python tk869_chart.py <tr.pkl> <outdir>      (srv venv; needs tape.py next to it)
"""
import os
import sys

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
import pandas as pd  # noqa: E402

sys.path.insert(0, os.environ.get("TK869_TAPE", os.path.dirname(os.path.abspath(__file__))))
import tape as TP  # noqa: E402

MIN = 60_000
tr = pd.read_pickle(sys.argv[1])
OUT = sys.argv[2]
INK, GRID, BAR = "#2b2b2b", "#d9d9d9", "#2a6fbb"
d = tr[(tr.src == "tick") & tr.h5_any_24.notna()]
hole = d.sort_values(["h5_any_24", "nc24"], ascending=[False, False]).iloc[0]
smooth = d.sort_values(["h5_any_24", "nc24"], ascending=[True, False]).iloc[0]


def draw(r, name, tag):
    sym, sig, tick = r["sym"], int(r["sig_ms"]), float(r["tick_eff"])
    tp = TP.Tape(sym, keep=3)
    t, p, q, _ = tp.span(sig - 1440 * MIN, sig - 1)
    px = p / 1e8
    fig, ax = plt.subplots(2, 1, figsize=(11, 7.4), gridspec_kw={"height_ratios": [1, 1.25]})
    # panel 1: 1m bars, 24 h
    m = (t // MIN)
    m0 = m.min()
    st = np.flatnonzero(np.r_[True, m[1:] != m[:-1]])
    mm = m[st] - m0
    hi = np.maximum.reduceat(px, st)
    lo = np.minimum.reduceat(px, st)
    ax[0].vlines(mm / 60, lo, hi, color=BAR, lw=0.8)
    ax[0].set_title("last 24 h before the signal · 1-minute bars (high–low)", loc="left", fontsize=10, color=INK)
    ax[0].set_xlabel("hours before the signal", color=INK, fontsize=9)
    ax[0].set_xticks(np.arange(0, 25, 4))
    ax[0].set_xticklabels([str(24 - x) for x in np.arange(0, 25, 4)])
    # panel 2: 5 s bars, 60 min
    a = sig - 60 * MIN
    k = t >= a
    t5, p5 = t[k], px[k]
    b = (t5 - a) // 5000
    s5 = np.flatnonzero(np.r_[True, b[1:] != b[:-1]])
    bb = b[s5]
    h5 = np.maximum.reduceat(p5, s5)
    l5 = np.minimum.reduceat(p5, s5)
    ax[1].vlines(bb * 5 / 60, l5, h5, color=BAR, lw=1.0)
    ax[1].plot(bb * 5 / 60, np.where(h5 == l5, h5, np.nan), "s", color=BAR, ms=2.2)
    rng = (p5.max() - p5.min()) / (tick / 1e8)
    stepk = max(1, int(np.ceil(rng / 25)))
    y0 = np.floor(p5.min() / (tick / 1e8 * stepk)) * tick / 1e8 * stepk
    ys = np.arange(y0, p5.max() + tick / 1e8 * stepk, tick / 1e8 * stepk)
    for y in ys:
        ax[1].axhline(y, color=GRID, lw=0.5, zorder=0)
    ax[1].set_title(f"last 60 min · 5-second bars; grid line = {stepk} price step{'s' if stepk > 1 else ''}", loc="left", fontsize=10, color=INK)
    ax[1].set_xlabel("minutes before the signal", color=INK, fontsize=9)
    ax[1].set_xticks(np.arange(0, 61, 10))
    ax[1].set_xticklabels([str(60 - x) for x in np.arange(0, 61, 10)])
    for x in ax:
        x.spines[["top", "right"]].set_visible(False)
        x.tick_params(colors=INK, labelsize=8)
        x.set_ylabel("price", color=INK, fontsize=9)
    ax[0].grid(axis="y", color=GRID, lw=0.4)
    fig.suptitle(f"{tag}: {sym} {r['time']} GMT+4 · {r['kind3']} {r['usd']:+.1f} $ · step {r['step_bps']:.2f} bps · prints in 24 h {int(r['nc24']):,}\n"
                 f"holes = 5 s bars empty or range ≤ 1 step: {r['h5_any_24']*100:.0f} % of 24 h, {r['h5_any_60']*100:.0f} % of last 60 min · mean gap between prints {r['h_gapp_24']:.2f} steps",
                 x=0.01, ha="left", fontsize=10, color=INK)
    fig.tight_layout(rect=(0, 0, 1, 0.93))
    fig.savefig(f"{OUT}/{name}", dpi=130)
    plt.close(fig)
    print(name, sym, r["time"], r["h5_any_24"], r["nc24"], r["step_bps"])


hole60 = d.sort_values(["h5_any_60", "nc24"], ascending=[False, False]).iloc[0]
draw(hole, "example-holiest.png", "HOLIEST (24 h)")
draw(hole60, "example-holiest-60m.png", "HOLIEST (last 60 min)")
draw(smooth, "example-smooth.png", "SMOOTH")
