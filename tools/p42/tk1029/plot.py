#!/usr/bin/env python3
"""TK-1029 plot: one png per picked trade (picks.csv from pick.py): minute candles from 30 min before the entry fill to 6 h after, the level + the retest band, the entry, the retest, our fills and exit; a lower panel shows the raw ticks around entry -> retest.

  srv: PYTHONPATH=/data/tk1029/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python plot.py <picks.csv> <out dir>   (one process; matplotlib Agg)
Clock = GMT+4. Prices are the tick-store prices (e8 / 1e8).
"""
import csv
import datetime as dt
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.dates as md
import matplotlib.pyplot as plt
import numpy as np

import lib as L
import collect as C

MIN, H = 60_000, 3_600_000
TZ = dt.timezone(dt.timedelta(hours=4))
INK, GRID, UP, DN = "#2b2b2b", "#e3e3e3", "#9aa5b1", "#4a5568"
C_ENTRY, C_RET, C_EXIT, C_FILL, C_BAND = "#1f6feb", "#d97706", "#c0392b", "#6b7280", "#f3e3c3"


def dtm(ms):
    return md.date2num(dt.datetime.fromtimestamp(ms / 1000.0, TZ).replace(tzinfo=None))


def candles(t, p, t0, n):
    """1-min OHLC of ticks (t ms sorted, p e8) over n minutes from t0 -> (minute index, o, h, l, c) of the non-empty minutes."""
    b = (t - t0) // MIN
    ids, first = np.unique(b, return_index=True)
    last = np.append(first[1:], len(p)) - 1
    hi = np.maximum.reduceat(p, first)
    lo = np.minimum.reduceat(p, first)
    keep = (ids >= 0) & (ids < n)
    return ids[keep], p[first][keep], hi[keep], lo[keep], p[last][keep]


def fmtp(x):
    return f"{x:.8g}"


def draw(r, rows, out):
    a, ext = int(r["ent"]), int(r["ext"])
    e8, lv, xp = int(r["e8"]), int(r["level_e8"]), int(r["exit_px"])
    per = "2025" if r["period"] == "2025" else "2026"
    t0 = a - 30 * MIN
    t, p, okd = C.path(per, r["sym"], t0, a + 6 * H)
    ids, o, h, l, c = candles(t, p, t0, 390)
    fills = next(x for x in rows if x["sym"] == r["sym"] and x["ent"] == a)["orders"]
    sc = 1e8
    fig, (ax, az) = plt.subplots(2, 1, figsize=(12.5, 8.6), gridspec_kw=dict(height_ratios=[3, 1.6]), facecolor="white")
    x = np.array([dtm(t0 + int(i) * MIN + MIN // 2) for i in ids])
    w = (1.0 / 1440.0) * 0.7
    for xi, oi, hi, li, ci in zip(x, o, h, l, c):
        col = UP if ci >= oi else DN
        ax.vlines(xi, li / sc, hi / sc, color=col, lw=0.8)
        ax.add_patch(plt.Rectangle((xi - w / 2, min(oi, ci) / sc), w, max(abs(ci - oi), 1) / sc, color=col, lw=0))
    lo_b, hi_b = lv * 0.997 / sc, lv * 1.005 / sc
    for a_ in (ax, az):
        a_.axhspan(lo_b, hi_b, color=C_BAND, alpha=0.55, lw=0, zorder=0)
        a_.axhline(lv / sc, color=INK, ls="--", lw=1.0, zorder=1)
        a_.grid(color=GRID, lw=0.5)
        a_.set_axisbelow(True)
        for s in ("top", "right"):
            a_.spines[s].set_visible(False)
    ax.annotate("level " + fmtp(lv / sc) + "  (band -0,3 % ... +0,5 %)", (dtm(a + 6 * H), lv / sc), xytext=(-4, 4), textcoords="offset points", fontsize=8.5, color=INK, ha="right")
    for k, lab in ((1, "+1 h"), (4, "+4 h")):
        ax.axvline(dtm(a + k * H), color="#bbbbbb", ls=":", lw=1.0)
        ax.annotate(lab, (dtm(a + k * H), ax.get_ylim()[0]), xytext=(3, 4), textcoords="offset points", fontsize=8.5, color="#777777")
    tp, pp = (int(r["t_peak"]), int(r["p_peak"])) if r["t_peak"] != "" else (None, None)
    ti = int(r["t_in"]) if r["t_in"] != "" else None
    ex_kind = r["kind"]
    for a_ in (ax, az):
        a_.plot(dtm(a), e8 / sc, "v", ms=11, mfc=C_ENTRY, mec="white", mew=1.5, ls="none", zorder=5, label="short entry (lot 0 fill)")
        for o_ in fills:
            if o_[2] == "fill" and o_[1] in ("take", "e2"):
                a_.plot(dtm(o_[3]), o_[4] / sc, "^" if o_[1] == "take" else "v", ms=6.5, mfc=C_FILL if o_[1] == "take" else "white", mec=C_FILL, mew=1.0, ls="none", zorder=4, label="take fill" if o_[1] == "take" else "lot 1 fill")
        if tp:
            a_.plot(dtm(tp), pp / sc, "o", ms=10, mfc=C_RET, mec="white", mew=1.5, ls="none", zorder=6, label=f"retest peak (running max, {r['cls']})")
        if ti:
            a_.plot(dtm(ti), int(r["p_in"]) / sc, "o", ms=6, mfc="white", mec=C_RET, mew=1.4, ls="none", zorder=6, label="back in the band (retest start)")
        if xp:
            a_.plot(dtm(ext), xp / sc, "s", ms=9, mfc=C_EXIT, mec="white", mew=1.5, ls="none", zorder=6, label=f"our exit ({ex_kind}, engine fill)")
    z0, z1 = a - 2 * MIN, max(ext, tp or 0, int(r["t_leave"]) if r["t_leave"] != "" else 0) + 3 * MIN
    z1 = min(z1, a + 6 * H)
    tz, pz, _ = C.path(per, r["sym"], z0, z1)
    az.plot([dtm(int(v)) for v in tz], pz / sc, color=DN, lw=0.9, drawstyle="steps-post", zorder=2)
    handles, labels = ax.get_legend_handles_labels()
    uniq = dict(zip(labels, handles))
    ax.legend(uniq.values(), uniq.keys(), loc="upper right", fontsize=8.5, frameon=False, ncol=2)
    ax.set_xlim(dtm(t0), dtm(a + 6 * H))
    az.set_xlim(dtm(z0), dtm(z1))
    ax.xaxis.set_major_formatter(md.DateFormatter("%H:%M"))
    span = (z1 - z0) / MIN
    if span <= 8:
        az.xaxis.set_major_locator(md.SecondLocator(bysecond=[0, 30]))
        az.xaxis.set_major_formatter(md.DateFormatter("%H:%M:%S"))
    else:
        az.xaxis.set_major_locator(md.MinuteLocator(interval=5 if span <= 45 else 10))
        az.xaxis.set_major_formatter(md.DateFormatter("%H:%M"))
    for a_ in (ax, az):
        a_.tick_params(labelsize=9, colors=INK)
    ax.xaxis.set_major_locator(md.HourLocator(interval=1))
    ax.set_ylabel("price (minute candles)", fontsize=9, color=INK)
    az.set_ylabel("price (ticks)", fontsize=9, color=INK)
    az.set_xlabel("clock GMT+4", fontsize=9, color=INK)
    d0 = dt.datetime.fromtimestamp(a / 1000.0, TZ)
    ttl = (f"{r['sym']}  short entry {d0:%Y-%m-%d %H:%M:%S} GMT+4  |  exit {ex_kind}, P&L {float(r['pnl_pct']):+.2f} % of the deposit  |  "
           f"retest {r['cls']} ({r['pick']})")
    ax.set_title(ttl, fontsize=10.5, color=INK, loc="left")
    az.set_title("zoom: ticks from 2 min before the entry to 3 min after the later of exit / retest peak / band exit", fontsize=8.5, color="#666666", loc="left")
    fig.tight_layout()
    fig.savefig(out, dpi=110)
    plt.close(fig)


def main(picks, outdir):
    rows = L.rows(C.NEW, C.BASE)
    for r in csv.DictReader(open(picks, encoding="utf-8")):
        d = dt.datetime.fromtimestamp(int(r["ent"]) / 1000.0, dt.timezone.utc).strftime("%Y%m%d")
        out = f"{outdir}/{r['pick']}_{r['sym']}_{d}.png"
        draw(r, rows, out)
        print(out, flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
