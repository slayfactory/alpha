#!/usr/bin/env python3
"""TK-884 equity chart (owner п. 39): the candidate line K5+N+S1 vs K0, account 500 $, 100 % reinvest (solid: account × (1 + day P&L / 500), by exit day) and no reinvest (dashed); right axis = the same scale in % of the 500 $ start margin.

  python equity_chart.py equity.csv out.png
"""
import csv
import sys

import matplotlib

matplotlib.use("Agg")
matplotlib.rcParams["text.parse_math"] = False
import matplotlib.dates as mdates  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
import datetime as dt  # noqa: E402

M = 500.0
rows = list(csv.DictReader(open(sys.argv[1], encoding="utf-8")))
days = [dt.date.fromisoformat(r["day"]) for r in rows]
LINE, K0, K5 = "K5+N+S1 (line)", "K0", "K5"
ser = {c: np.array([float(r[c]) for r in rows]) for c in (LINE, K0, K5)}
comp = {c: M * np.cumprod(1 + v / M) for c, v in ser.items()}
flat = {c: M + np.cumsum(v) for c, v in ser.items()}
x = [dt.datetime.combine(d, dt.time()) for d in days]

INK, MUTED, GRID = "#191919", "#666666", "#e6e6e6"
BLUE, ORANGE = "#257de0", "#f47230"
fig, ax = plt.subplots(figsize=(11, 5.6), dpi=130)
ax.set_facecolor("white")
for c, col, lab in ((LINE, BLUE, "Candidate line K5 + N + S1"), (K0, ORANGE, "K0 base (В-254 + В-255)")):
    ax.plot(x, comp[c], color=col, lw=2, label=f"{lab} — 100 % reinvest")
    ax.plot(x, flat[c], color=col, lw=1.2, ls=(0, (4, 3)), label=f"{lab} — no reinvest")
    dy_c, dy_f = (0, 9) if c == LINE else (-9, 0)
    ax.annotate(f"{comp[c][-1]:,.0f} $  ({(comp[c][-1] / M - 1) * 100:+,.0f} %)".replace(",", " "), (x[-1], comp[c][-1]), xytext=(6, dy_c if c == K0 else 0), textcoords="offset points", color=INK, fontsize=9, va="center", fontweight="bold")
    ax.annotate(f"{flat[c][-1]:,.0f} $  ({(flat[c][-1] / M - 1) * 100:+,.0f} %)".replace(",", " "), (x[-1], flat[c][-1]), xytext=(6, dy_f if c == LINE else 0), textcoords="offset points", color=MUTED, fontsize=8, va="center")
ax.axhline(M, color=GRID, lw=1)
ax.set_ylabel("account, $ (start 500 $)", color=MUTED)
sec = ax.secondary_yaxis("right", functions=(lambda v: (v / M - 1) * 100, lambda p: M * (1 + p / 100)))
sec.set_ylabel("% of the 500 $ starting margin (same scale)", color=MUTED)
sec.spines["right"].set_visible(False)
sec.tick_params(colors=MUTED)
ax.tick_params(colors=MUTED)
ax.xaxis.set_major_formatter(mdates.DateFormatter("%d.%m"))
ax.set_xticks([dt.datetime(2026, m, 1) for m in range(1, 13)])
ax.grid(axis="y", color=GRID, lw=0.8)
for s in ("top", "right", "left", "bottom"):
    ax.spines[s].set_visible(False)
ax.set_xlim(x[0], x[-1] + dt.timedelta(days=38))
ax.set_title("P-42 shorts, lev 5, p = 3 — equity 01.01–04.12.2026 (by UTC exit day), candidate line vs K0", loc="left", color=INK, fontsize=11)
ax.legend(frameon=False, fontsize=8.5, loc="upper left", labelcolor=INK)
fig.tight_layout()
fig.savefig(sys.argv[2], facecolor="white")
