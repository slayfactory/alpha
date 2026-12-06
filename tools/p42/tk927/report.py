#!/usr/bin/env python3
"""TK-927: counts (wall / normal / thin near the level, by outcome) + pictures of the book around single events.

  python3 report.py <book.jsonl> <outdir> [<keep dir with L1 json of keep_book.py>]

Definitions (fixed before any outcome was read):
  pre  = the last bookDepth snapshot with ts <= t (the event); post = the last snapshot with 0 < ts − t <= 60 s.
  Break side for a short = bids below the mid. B = bids within 1 % below the mid (bands 0…0,2 + 0,2…1 %), R = B_pre / the coin's own
  24 h median of B (norm_tot). wall: R >= 2 · thin: R <= 0,5 · normal: between · no data: no pre snapshot or < 60 snapshots of norm.
  Near band: b02 = bids 0…0,2 % below, Rn = b02_pre / its 24 h median, same cuts. After: B_post / B_pre − 1 <= −0,3 eaten, >= +0,3 built, else flat.
  Outcome: win (pnl > 0) · loss (pnl <= 0, not a stop) · stop (engine kind stop) · non-break (touch pivot of a traded level).
Examples (fixed rule, seed 927): wins — 2 largest $ + 2 random; stops — 3 largest losses + 1 random; losses — 2 random; non-breaks — 4 random;
the bot's forward trades — all with a picture-able window. Times on the pictures GMT+4.
"""
import collections
import datetime as dt
import glob
import json
import math
import os
import random
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.colors as mcolors  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402
from matplotlib.patches import Rectangle  # noqa: E402

OUTS = ["win", "loss", "stop", "touch"]
NAMES = {"win": "win", "loss": "small loss", "stop": "stop", "touch": "non-break (touch held)"}
CLS = ["wall", "normal", "thin", "no data"]
CMAP = mcolors.LinearSegmentedColormap.from_list("thinwall", ["#2f6fd0", "#9db8e6", "#e9e9e9", "#f0a868", "#c8501a"])
NORM = mcolors.LogNorm(vmin=0.25, vmax=4)


def cls(r):
    if r is None or not math.isfinite(r):
        return "no data"
    return "wall" if r >= 2 else "thin" if r <= 0.5 else "normal"


def feats(e):
    s = e["snaps"]
    pre = [x for x in s if x[0] <= 0]
    post = [x for x in s if 0 < x[0] <= 60]
    ok = e["norm_tot"] is not None and e["n_norm"] >= 60
    f = dict(R=None, Rn=None, after="no data", Ra=None)
    if pre and ok:
        p = pre[-1]
        B = (p[3] or 0) + p[4]
        f["R"] = B / e["norm_tot"][1] if e["norm_tot"][1] > 0 else None
        f["Rn"] = p[3] / e["norm"][2] if p[3] is not None and e["norm"] and e["norm"][2] > 0 else None
        f["Ra"] = ((p[1] or 0) + p[2]) / e["norm_tot"][0] if e["norm_tot"][0] > 0 else None
        if post and B > 0:
            q = post[-1]
            ch = ((q[3] or 0) + q[4]) / B - 1
            f["after"] = "eaten" if ch <= -0.3 else "built" if ch >= 0.3 else "flat"
            f["ch"] = ch
    return f


def table(evs, key, cols):
    cnt = collections.Counter((e["out"], e[key]) for e in evs)
    n_row = collections.Counter(e["out"] for e in evs)
    defined = [e for e in evs if e[key] != "no data"]
    n_col = collections.Counter(e[key] for e in defined)
    nd = collections.Counter(e["out"] for e in defined)
    lines = ["| outcome | n | " + " | ".join(cols) + " |", "|---|---|" + "---|" * len(cols)]
    for o in OUTS:
        cells = []
        for c in cols:
            if c == "no data":
                cells.append(str(cnt[(o, c)]))
            else:
                exp = nd[o] * n_col[c] / len(defined) if defined else 0
                cells.append(f"{cnt[(o, c)]} (exp {exp:.1f})")
        lines.append(f"| {NAMES[o]} | {n_row[o]} | " + " | ".join(cells) + " |")
    lines.append(f"| all | {len(evs)} | " + " | ".join(str(n_col[c]) if c != "no data" else str(len(evs) - len(defined)) for c in cols) + " |")
    return "\n".join(lines)


def g4(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc) + dt.timedelta(hours=4)


def picture(e, path, l1=None):
    ref = float(e["L"]) if e["ev"] == "touch" else e["ref"]  # a touch: 0 = the touch price (= L, the lowest trade of the pivot minute)
    px = e["px"] or []
    fig, ax = plt.subplots(figsize=(9, 5.2), dpi=110)
    s = e["snaps"]

    def px_at(dt_s):
        best = None
        for t, p in px:
            if t <= dt_s * 1000:
                best = p
        return best if best is not None else (px[0][1] if px else ref)

    norm, nt = e["norm"] or [0, 0, 0, 0], e["norm_tot"] or [0, 0]
    ylo, yhi = -1.15, 1.15
    for i, x in enumerate(s):
        t0 = max(x[0], -60)
        t1 = min(s[i + 1][0] if i + 1 < len(s) else 60, 60)
        if t1 <= -60 or t0 >= 60 or t1 <= t0:
            continue
        mid = (px_at(x[0]) / ref - 1) * 100 if ref else 0
        ylo, yhi = min(ylo, mid - 1.1), max(yhi, mid + 1.1)
        if x[1] is None:  # before mid-January 2026: one band 0…1 % per side
            parts = (((0, 1), x[2], nt[0]), ((-1, 0), x[4], nt[1]))
        else:
            parts = (((0.2, 1), x[2], norm[1]), ((0, 0.2), x[1], norm[0]), ((-0.2, 0), x[3], norm[2]), ((-1, -0.2), x[4], norm[3]))
        for (lo, hi), v, nv in parts:
            r = v / nv if nv else float("nan")
            col = CMAP(NORM(min(max(r, 0.25), 4))) if math.isfinite(r) else "#ffffff"
            ax.add_patch(Rectangle((t0, mid + lo), t1 - t0, hi - lo, facecolor=col, edgecolor="white", linewidth=2))
            if t1 - t0 >= 12:
                ax.text((t0 + t1) / 2, mid + (lo + hi) / 2, f"${v / 1e3:.0f}k\n×{r:.1f}", ha="center", va="center", fontsize=7, color="#222", clip_on=True)
    if px:
        ax.plot([t / 1000 for t, _ in px], [(p / ref - 1) * 100 for _, p in px], color="#111", lw=1.2, label="trade price (ticks)")
    if l1:
        rows = l1["rows"]
        tt = [(r[0] - e["t_ms"]) / 1000 for r in rows]
        ax.step(tt, [(float(r[1]) / ref - 1) * 100 for r in rows], where="post", color="#1b7f3b", lw=1, label="best bid (collector)")
        ax.step(tt, [(float(r[3]) / ref - 1) * 100 for r in rows], where="post", color="#a3238e", lw=1, label="best ask (collector)")
    if e.get("L"):
        yl = (float(e["L"]) / ref - 1) * 100
        ax.axhline(yl, color="#111", ls="--", lw=1)
        ax.text(61, yl, " level L", va="center", fontsize=8)
    ax.axvline(0, color="#555", lw=0.8)
    ax.set_xlim(-60, 60)
    ax.set_ylim(ylo, yhi)
    ax.set_xlabel("seconds from the " + ("touch (lowest trade of the pivot minute)" if e["ev"] == "touch" else "signal (entry 4 ms later)"))
    ax.set_ylabel("% from the level L" if e["ev"] == "touch" else "% from the price at the signal")
    f = e["f"]
    money = f" · {float(e['pnl']):+.2f} $" if e["pnl"] not in ("", None) else ""
    ax.set_title(f"{e['sym']} · {g4(e['t_ms']):%d.%m.%Y %H:%M:%S} GMT+4 · {NAMES[e['out']]}{money}\n"
                 f"bids ≤ 1 % below: {cls(f['R'])} (×{f['R'] or float('nan'):.2f} of own 24 h normal) · asks ≤ 1 % above ×{f['Ra'] or float('nan'):.2f} · after 60 s: {f['after']}",
                 fontsize=9)
    sm = plt.cm.ScalarMappable(cmap=CMAP, norm=NORM)
    cb = fig.colorbar(sm, ax=ax, pad=0.08, ticks=[0.25, 0.5, 1, 2, 4])
    cb.ax.set_yticklabels(["×0,25", "×0,5", "×1", "×2", "×4"])
    cb.ax.minorticks_off()
    cb.set_label("band depth ÷ coin's own 24 h normal (blue thin · red wall)", fontsize=8)
    for sp in ("top", "right"):
        ax.spines[sp].set_visible(False)
    ax.legend(loc="lower left", fontsize=7, frameon=False)
    fig.tight_layout()
    fig.savefig(path)
    plt.close(fig)


def main(src, outdir, keep=None):
    os.makedirs(outdir, exist_ok=True)
    evs = [json.loads(ln) for ln in open(src)]
    for e in evs:
        e["f"] = f = feats(e)
        e["wall"], e["near"], e["aft"] = cls(f["R"]), cls(f["Rn"]), f["after"]
    tr = [e for e in evs if e["ev"] == "trade"]
    md = ["# TK-927 — order book around trades and non-breaks: counts", "",
          f"Events: {len(tr)} trades (K5N engine 2025 + 2026 + paper-bot forward), {len(evs) - len(tr)} non-breaks (touch pivots of the traded levels).",
          "Cell = count (exp = expected from the row total × the column share, i.e. no difference between outcomes). Cuts fixed before the outcome join.", ""]
    for key, title, cols in (("wall", "Bids within 1 % below the mid at the event, vs the coin's own 24 h normal", CLS),
                             ("near", "Bids within 0,2 % below the mid (the band the level sits in or just above)", CLS),
                             ("aft", "Bids within 1 %: last snapshot before → last snapshot within +60 s", ["eaten", "flat", "built", "no data"])):
        md += [f"## {title}", "", table(evs, key, cols), ""]
        for yr in ("2025", "2026"):
            sub = [e for e in evs if e["day"][:4] == yr]
            md += [f"{yr}:", "", table(sub, key, cols), ""]
    snaps_in = collections.Counter(sum(1 for x in e["snaps"] if -60 <= x[0] <= 60) for e in evs)
    md += ["## Resolution actually seen", "", "bookDepth snapshots inside [−60 s, +60 s]: " + ", ".join(f"{k}: {v}" for k, v in sorted(snaps_in.items())), ""]
    # examples
    rnd = random.Random(927)
    good = [e for e in evs if e["px"] and e["norm_tot"] and sum(1 for x in e["snaps"] if -60 <= x[0] <= 60) >= 3 and e["src"] == "engine"]
    pick = []
    w = sorted([e for e in good if e["out"] == "win"], key=lambda e: -float(e["pnl"]))
    pick += [("win", e) for e in w[:2]] + [("win", e) for e in rnd.sample(w[2:], 2)]
    st = sorted([e for e in good if e["out"] == "stop"], key=lambda e: float(e["pnl"]))
    pick += [("stop", e) for e in st[:3]] + [("stop", e) for e in rnd.sample(st[3:], 1)]
    pick += [("loss", e) for e in rnd.sample([e for e in good if e["out"] == "loss"], 2)]
    pick += [("touch", e) for e in rnd.sample([e for e in good if e["out"] == "touch"], 4)]
    l1 = {}
    if keep:
        for p in glob.glob(os.path.join(keep, "*", "*-sig-*.json")):
            x = json.load(open(p))
            l1[(x["sym"], x["t"])] = x
    bot = [e for e in evs if e["src"] == "bot" and e["ev"] == "trade"]
    pick += [("bot", e) for e in bot if e["px"] or (e["sym"], int(e["t_ms"])) in l1]
    md += ["## Pictures (fixed example rule; png next to this file)", "", "| # | file | coin | time GMT+4 | outcome | $ | bids ≤ 1 % | ≤ 0,2 % | after 60 s |", "|---|---|---|---|---|---|---|---|---|"]
    for i, (grp, e) in enumerate(pick, 1):
        name = f"{i:02d}-{grp}-{e['sym']}-{g4(e['t_ms']):%Y%m%d-%H%M%S}.png"
        if e["px"] or (e["sym"], int(e["t_ms"])) in l1:
            if e["ref"] is None:  # bot trade without ticks yet: price from the collector L1
                x = l1[(e["sym"], int(e["t_ms"]))]
                pre = [r for r in x["rows"] if r[0] <= int(e["t_ms"])]
                e["ref"] = float((pre or x["rows"])[-1][1])
            picture(e, os.path.join(outdir, name), l1.get((e["sym"], int(e["t_ms"]))))
        f = e["f"]
        md.append(f"| {i} | [{name}]({name}) | {e['sym']} | {g4(e['t_ms']):%d.%m.%Y %H:%M:%S} | {NAMES[e['out']]} | {e['pnl']} | {e['wall']} ×{f['R'] or float('nan'):.2f} | {e['near']} ×{f['Rn'] or float('nan'):.2f} | {e['aft']} |")
    # all events, one row each (microscope)
    with open(os.path.join(outdir, "events-book.csv"), "w") as fo:
        fo.write("ev,src,sym,t_ms,day,out,pnl,kind,R_bid1,R_bid02,R_ask1,class_bid1,class_bid02,after,snaps_pm60\n")
        for e in sorted(evs, key=lambda e: int(e["t_ms"])):
            f = e["f"]
            fo.write(",".join(str(v) for v in (e["ev"], e["src"], e["sym"], e["t_ms"], e["day"], e["out"], e["pnl"], e["kind"],
                                                 "" if f["R"] is None else round(f["R"], 3), "" if f["Rn"] is None else round(f["Rn"], 3),
                                                 "" if f["Ra"] is None else round(f["Ra"], 3), e["wall"], e["near"], e["aft"],
                                                 sum(1 for x in e["snaps"] if -60 <= x[0] <= 60))) + "\n")
    open(os.path.join(outdir, "counts.md"), "w").write("\n".join(md) + "\n")
    print("\n".join(md))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
