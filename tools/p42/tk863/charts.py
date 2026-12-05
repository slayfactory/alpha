#!/usr/bin/env python3
"""TK-863: one PNG per trade — 30m + 4h + 1d candles (UTC grid) with the level pivots marked (srv; matplotlib).

  python3 charts.py features.csv pivots.json <out_dir> <trade index i> [<i> ...]

Candles left of the dashed signal line are what the rule may use; candles right of it (light) are shown only to see the outcome.
Axis times are GMT+4 (the owner's clock); the 4h grid is the same in UTC and GMT+4, the 1d candle opens at 04:00 GMT+4 (00:00 UTC).
"""
import csv
import json
import sys

import numpy as np
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import matplotlib.dates as mdates  # noqa: E402
import datetime as dt  # noqa: E402

sys.path.insert(0, "/data/tk863/code")
from dissect import Bars, NMIN  # noqa: E402

INK, MUTED, GRID = "#1f2933", "#7b8794", "#e4e7eb"
UP, DN = "#9aa5b1", "#52606d"       # candle bodies (neutral: the chart is about pivots, not direction)
LV, P1, PN, SIG = "#2563eb", "#d1342f", "#d97706", "#1f2933"
TZ = dt.timezone(dt.timedelta(hours=4))


def cache_of(src):
    return "/data/tk855/bot/cache" if src == "live" else None


def draw(ax, bars, tf, j0, j1, T0, sig_ms, piv, L, ent_ms, ext_ms, title, swing_k=2, show_swings=True):
    o, h, l, c = bars.candles(tf, j0, j1)
    n = len(h)
    x0 = T0 + j0 * tf * 60000
    xs = [dt.datetime.fromtimestamp((x0 + i * tf * 60000) / 1000, TZ) for i in range(n)]
    w = dt.timedelta(minutes=tf * 0.7)
    cutj = (sig_ms - T0) // (tf * 60000)
    for i in range(n):
        if not np.isfinite(h[i]):
            continue
        late = (j0 + i) >= cutj
        col = (UP if c[i] >= o[i] else DN)
        a = 0.35 if late else 1.0
        ax.vlines(xs[i], l[i], h[i], color=col, lw=0.8, alpha=a)
        lo_b, hi_b = min(o[i], c[i]), max(o[i], c[i])
        ax.bar(xs[i], max(hi_b - lo_b, (h[i] - l[i]) * 0.02), bottom=lo_b, width=w, color=col, alpha=a, lw=0)
    ax.axhline(L, color=LV, lw=1.0, ls="-", alpha=0.9)
    sx = dt.datetime.fromtimestamp(sig_ms / 1000, TZ)
    ax.axvline(sx, color=SIG, lw=1.0, ls="--")
    ax.text(sx, 1.0, " signal", transform=ax.get_xaxis_transform(), color=INK, fontsize=8, va="bottom", ha="left")
    for k, (t, p) in enumerate(piv):
        px = dt.datetime.fromtimestamp(t / 1000, TZ)
        if xs[0] <= px <= xs[-1] + dt.timedelta(minutes=tf):
            ax.plot(px, p, marker="v", ms=9, color=(P1 if k == 0 else PN), mec="white", mew=1.0, zorder=5, ls="none")
            ax.annotate(f"P{k + 1}", (px, p), textcoords="offset points", xytext=(0, -14), ha="center", fontsize=8, color=(P1 if k == 0 else PN))
    if show_swings and tf > 30:
        lo_sw = -l
        for j in range(swing_k, n - swing_k):
            w2 = np.r_[lo_sw[j - swing_k:j], lo_sw[j + 1:j + swing_k + 1]]
            if np.isfinite(lo_sw[j]) and np.all(np.isfinite(w2)) and lo_sw[j] > w2.max() and (j0 + j + swing_k) < cutj:
                ax.plot(xs[j], l[j], marker="o", ms=5, mfc="none", mec=INK, mew=1.0, zorder=4, ls="none")
    ax.set_title(title, loc="left", fontsize=9, color=INK)
    ax.grid(True, color=GRID, lw=0.6)
    ax.tick_params(labelsize=8, colors=MUTED)
    for s in ("top", "right"):
        ax.spines[s].set_visible(False)
    for s in ("left", "bottom"):
        ax.spines[s].set_color(GRID)
    ax.set_xlim(xs[0] - dt.timedelta(minutes=tf), xs[-1] + dt.timedelta(minutes=tf * 2))
    return ax


def main(feat_csv, piv_json, out, *ids):
    rows = {int(r["i"]): r for r in csv.DictReader(open(feat_csv))}
    piv = json.load(open(piv_json))
    for i in map(int, ids):
        r = rows[i]
        pv = piv[str(i)]
        T0, sig, ent, ext, L = pv["T0"], pv["sig"], pv["ent"], pv["ext"], pv["L"]
        src = r["src"]
        cache = cache_of(src) or next(c for w, _, _, _, c in __import__("dissect").WIN if w == src)
        b = Bars.get(f"{cache}/{pv['sym']}.b42")
        sig_min = (sig - T0) // 60000
        t1 = (pv["piv"][0][0] - T0) // 60000
        fig, axs = plt.subplots(3, 1, figsize=(12, 11), gridspec_kw={"height_ratios": [1.15, 1, 1]})
        end_min = (ext - T0) // 60000 + 120
        # 30m: from 1 day before the first pivot to 2 h after the exit
        j0 = (t1 - 1440) // 30
        j1 = end_min // 30 + 1
        pnl = float(r["pnl5"])
        age_d = float(r["age_first_min"]) / 1440
        ent_gmt4 = dt.datetime.fromtimestamp(ent / 1000, TZ).strftime("%d.%m %H:%M")
        head = f"{pv['sym']} · {ent_gmt4} GMT+4 · {pv['kind']} {pnl:+.1f} $ (lev 5) · first pivot {age_d:.2f} d before the signal · pivots {int(r['n_mem'])} · gap P1→P2 {float(r['gap1_min'])/1440:.2f} d"
        draw(axs[0], b, 30, j0, j1, T0, sig, pv["piv"], L, ent, ext, "30m candles — pivots P1 (first), P2…; blue = level L", show_swings=False)
        draw(axs[1], b, 240, max(0, sig_min // 240 - 14 * 6), end_min // 240 + 2, T0, sig, pv["piv"], L, ent, ext, "4h candles (UTC grid) — circles: confirmed swing lows k=2 known at the signal")
        draw(axs[2], b, 1440, max(0, sig_min // 1440 - 29), end_min // 1440 + 2, T0, sig, pv["piv"], L, ent, ext, "1d candles (UTC) — circles: confirmed swing lows k=2")
        for a in axs[:2]:
            a.xaxis.set_major_formatter(mdates.DateFormatter("%d.%m %H:%M", tz=TZ))
        axs[2].xaxis.set_major_formatter(mdates.DateFormatter("%d.%m", tz=TZ))
        fig.suptitle(head, x=0.01, ha="left", fontsize=10, color=INK)
        fig.text(0.01, 0.005, "Binance 1m → UTC candles; light candles are after the signal. Features: span4h={}, vis4h(k=1)={}, vis1d(k=1)={}, below14d={:.1f} %".format(
            r["span_4h"], r["vis1_4h_k1"], r["vis1_1d_k1"], float(r["below_14d_pct"])), fontsize=7.5, color=MUTED)
        fig.tight_layout(rect=(0, 0.015, 1, 0.97))
        fig.savefig(f"{out}/{i:03d}-{pv['sym']}.png", dpi=110)
        plt.close(fig)


if __name__ == "__main__":
    main(*sys.argv[1:])
