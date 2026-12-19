#!/usr/bin/env python3
"""TK-1125: one PNG with the per-coin equity curves of the layers of the «Сделки» tab (glue: it only draws what `alpha-wick equity` wrote, nothing is computed here, В-339).
Every coin of the part is one small panel; the curve is the running net $ of the coin in % of the coin's capital (В-337), a step at every exit.
Month A (14.10 – 13.11.2026): ctrl-live (the base), the host `stk-rgk0.25-offw` (S, the base of the levers), D4, B1, stk-rwB; month B (14.09 – 13.10.2026): ctrl-live and `stk-rgk0.25-offw`.
Coins are in alphabetical order (no ranking by result); every y axis is the coin's own (a panel has no common scale with another).
  python per_coin_equity_png.py --a-size equity-A-size.json --a-coin equity-A-coin.json --b equity-B.json --part r0-ph0 --out per-coin-equity.png"""
import argparse
import datetime as dt
import json

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

HOST = "stk-rgk0.25-offw"
STYLE = {  # cell -> (label, colour, linestyle, width)
    "ctrl-live": ("ctrl-live (база)", "#111111", "-", 1.3),
    HOST: ("S = stk-rgk0.25-offw", "#8a8a8a", "--", 1.0),
    "D4": ("D4", "#1f77b4", "-", 1.0),
    "B1": ("B1", "#ff7f0e", "-", 1.0),
    "stk-rgk0.25-offw-rwB": ("stk-rwB", "#2ca02c", "-", 1.0),
}
STYLE_B = {"ctrl-live": ("ctrl-live (база)", "#111111", "-", 1.3), HOST: ("stk-rgk0.25-offw", "#d62728", "-", 1.0)}


def load(path, part):
    d = json.load(open(path, encoding="utf-8"))
    p = next(x for x in d["parts"] if x["label"] == part)
    return d, p


def merge(parts):
    """cell -> {sym: coin dict} over several equity files of the same month and part."""
    out = {}
    for p in parts:
        for cell, v in p["cells"].items():
            out.setdefault(cell, {}).update({c["sym"]: c for c in v["coins"]})
    return out


def draw_month(fig, top_in, title, cells, style, ms0, ms1, ncols, pw, ph, gx, gy, left, fw, fh):
    syms = sorted({s for c in cells.values() for s in c})
    nrows = -(-len(syms) // ncols)
    fig.text(left / fw, 1 - (top_in + 0.15) / fh, title, fontsize=15, fontweight="bold", va="center")
    y0 = top_in + 0.75
    days = (ms1 - ms0) / 86_400_000.0
    for k, sym in enumerate(syms):
        r, c = divmod(k, ncols)
        x = left + c * (pw + gx)
        y = y0 + r * (ph + gy)
        ax = fig.add_axes([x / fw, 1 - (y + ph) / fh, pw / fw, ph / fh])
        cap = None
        for cell, (lab, col, ls, lw) in style.items():
            cd = cells.get(cell, {}).get(sym)
            if cd is None:
                continue
            cap = cap or cd.get("cap")
            t = [(0.0)] + [(v - ms0) / 86_400_000.0 for v in cd.get("t", [])]
            y_ = [0.0] + list(cd.get("y", []))
            t.append(days)
            y_.append(y_[-1])
            ax.step(t, y_, where="post", color=col, ls=ls, lw=lw, label=lab)
        ax.axhline(0, color="#bbbbbb", lw=0.5)
        ax.set_xlim(0, days)
        ax.set_title(f"{sym.replace('USDT', '')}  {int(cap) if cap else '-'} $", fontsize=7.5, pad=2)
        ax.tick_params(labelsize=6, length=2, pad=1)
        ax.set_xticks([0, 10, 20, 30] if days > 29 else [0, 10, 20])
        for s in ("top", "right"):
            ax.spines[s].set_visible(False)
        ax.grid(alpha=0.25, lw=0.4)
    return y0 + nrows * (ph + gy)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--a-size", required=True)
    ap.add_argument("--a-coin", required=True)
    ap.add_argument("--b", required=True)
    ap.add_argument("--part", default="r0-ph0")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    da1, pa1 = load(a.a_size, a.part)
    _, pa2 = load(a.a_coin, a.part)
    db, pb = load(a.b, a.part)
    cells_a = merge([pa1, pa2])
    cells_b = merge([pb])
    # the host of the size run and of the coin run is the same cell of the same walk: the two copies must agree
    s1 = {c["sym"]: c for c in pa1["cells"][HOST]["coins"]}
    s2 = {c["sym"]: c for c in pa2["cells"][HOST]["coins"]}
    bad = [s for s in s1 if s in s2 and (s1[s]["n"], s1[s].get("usd")) != (s2[s]["n"], s2[s].get("usd"))]
    assert not bad, f"the host differs between the two runs: {bad[:5]}"
    ncols, pw, ph, gx, gy, left = 9, 2.35, 1.75, 0.22, 0.42, 0.35
    na = len({s for c in cells_a.values() for s in c})
    nb = len({s for c in cells_b.values() for s in c})
    rows_a, rows_b = -(-na // ncols), -(-nb // ncols)
    fw = left * 2 + ncols * pw + (ncols - 1) * gx
    fh = 1.6 + (rows_a + rows_b) * (ph + gy) + 2 * 0.7 + 0.4
    fig = plt.figure(figsize=(fw, fh), dpi=110)
    fig.text(left / fw, 1 - 0.3 / fh, "TK-1125 · эквити по каждой монете · чистый результат в % капитала монеты (макс. одновременных позиций × 500 $) · часть " + a.part + " · без усреднения",
             fontsize=13, va="center")
    ms0a, ms1a = da1["ms0"], da1["ms1"]
    t0 = dt.datetime.fromtimestamp(ms0a / 1000, dt.timezone.utc).strftime("%d.%m")
    t1 = dt.datetime.fromtimestamp((ms1a - 1) / 1000, dt.timezone.utc).strftime("%d.%m.%Y")
    end_a = draw_month(fig, 0.6, f"Месяц A · {t0}–{t1} · {na} монет", cells_a, STYLE, ms0a, ms1a, ncols, pw, ph, gx, gy, left, fw, fh)
    t0b = dt.datetime.fromtimestamp(db["ms0"] / 1000, dt.timezone.utc).strftime("%d.%m")
    t1b = dt.datetime.fromtimestamp((db["ms1"] - 1) / 1000, dt.timezone.utc).strftime("%d.%m.%Y")
    draw_month(fig, end_a + 0.2, f"Месяц B · {t0b}–{t1b} · {nb} монет (рычаг: stk-rgk0.25-offw)", cells_b, STYLE_B, db["ms0"], db["ms1"], ncols, pw, ph, gx, gy, left, fw, fh)
    handles = [plt.Line2D([0], [0], color=c, ls=ls, lw=2, label=lab) for lab, c, ls, _ in STYLE.values()]
    fig.legend(handles=handles, loc="upper right", ncol=5, fontsize=10, frameon=False, bbox_to_anchor=((fw - left) / fw, 1 - 0.58 / fh))
    fig.text((fw - left) / fw, 1 - 0.92 / fh, "где линии совпадают, видна верхняя (рисуются по порядку легенды); месяц B: ctrl-live и stk-rgk0.25-offw (красная)", fontsize=8.5, ha="right", va="center", color="#555555")
    fig.savefig(a.out, dpi=110)
    print(f"{a.out}: {na} coins month A, {nb} coins month B, part {a.part}")


if __name__ == "__main__":
    main()
