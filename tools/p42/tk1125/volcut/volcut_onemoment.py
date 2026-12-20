#!/usr/bin/env python3
"""TK-1125 volatility cut-off study, step 0 FIX X1 / X3 / X5 (turbo-critic record 20.12): positions AND windows binned at ONE moment. Glue over the dumps, no engine, no cell changes.

usage: volcut_onemoment.py <run root with l-<class>/{positions.tsv,windows-nat.tsv}> <out dir> <cell>=<name> [...]     e.g. 1000=hbest 2000=hr7 3000=ctrl1
A position's NATR3 is the 3-h one-minute ruler at the decision second of its first fill (`positions.tsv` natr3_pct). A window's NATR3 in `windows-nat.tsv` is the ruler at its first ARMED second.
A position belongs to the window of its coin with D <= t_in < wend (every position joins one armed window, the count of unjoined ones is printed). So:
  - at the FIRST FILL: a window with >= 1 position is binned by the NATR of its first position (smallest t_in); an armed window with no position has no fill moment and is counted apart ("no fill");
  - at ARMING: every armed window is binned by its arming NATR, and each position by the arming NATR of its window.
Armed window = status 0 and armed_s > 0 (as step 0). Month of a position = its `block`, of a window = its `block` (as step 0). Coin-day = coin x UTC day of the ENTRY (t_in; step 0 used the day of the close: totals printed).
Money (usd) is read here for the headline only: the shares of positions and of net $ above 1 % are a label, not a verdict. Bins: the 8 fixed edges of PS-1433, (lower, upper].
"""
import bisect
import collections
import csv
import os
import statistics as st
import sys

root, out = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/")
CELLS = dict(a.split("=", 1) for a in sys.argv[3:])
os.makedirs(out, exist_ok=True)
EDGES = [0.18, 0.25, 0.35, 0.5, 0.71, 1.0, 1.5, 2.0]
BINS = [f"(0, {EDGES[0]:g}]"] + [f"({a:g}, {b:g}]" for a, b in zip(EDGES, EDGES[1:])] + [f"> {EDGES[-1]:g}", "unknown"]
ABOVE1 = set(range(EDGES.index(1.0) + 1, len(EDGES) + 1))  # bins (1, 1.5], (1.5, 2], > 2
MONTHS = ["2026-10", "2026-11", "2026-12"]
MN = {"2026-10": "Oct", "2026-11": "Nov", "2026-12": "Dec 1-18"}
PHASES = ["0", "250", "500", "750"]
CLASSES = ["i", "open"]


def bin_of(x):
    if x != x:
        return len(EDGES) + 1
    for i, e in enumerate(EDGES):
        if x <= e:
            return i
    return len(EDGES)


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader((l for l in f if not l.startswith("#")), delimiter="\t"))


def pct(a, b):
    return 100.0 * a / b if b else float("nan")


def fm(x, fmt="{:.1f}"):
    return "" if x != x else fmt.format(x)


def top3(counter):
    """counter: key -> count; the three largest, as [(key, n)]"""
    return sorted(counter.items(), key=lambda kv: (-kv[1], kv[0]))[:3]


def build(pos, win, cell, phase):
    """join the positions of (cell, phase) to their windows; returns per-month dicts"""
    P = [r for r in pos if r["cell"] == cell and r["phase"] == phase]
    W = [r for r in win if r["cell"] == cell and r["phase"] == phase]
    bycoin = collections.defaultdict(list)
    for w in W:
        bycoin[w["coin"]].append((int(w["D"]), int(w["wend"]), w))
    starts = {}
    for c in bycoin:
        bycoin[c].sort(key=lambda x: (x[0], x[1]))
        starts[c] = [x[0] for x in bycoin[c]]
    inwin = collections.defaultdict(list)  # id(window row) -> [position rows]
    unjoined = 0
    for p in P:
        t = int(p["t_in"])
        L = bycoin.get(p["coin"], [])
        i = bisect.bisect_right(starts.get(p["coin"], []), t) - 1
        if i < 0 or not (L[i][0] <= t < L[i][1]):
            unjoined += 1
            p["_w"] = None
            continue
        p["_w"] = L[i][2]
        inwin[id(L[i][2])].append(p)
    return P, W, inwin, unjoined


def month_tables(P, W, inwin, m):
    """the numbers of one month, as a dict of per-bin lists"""
    nb = len(BINS)
    pm = [p for p in P if p["block"] == m]
    armed = [w for w in W if w["block"] == m and w["status"] == "0" and int(w["armed_s"]) > 0]
    # at the first fill
    pos_fill = [0] * nb
    usd_fill = [0.0] * nb
    cd = [collections.Counter() for _ in range(nb)]
    for p in pm:
        b = bin_of(float(p["natr3_pct"]))
        pos_fill[b] += 1
        usd_fill[b] += float(p["usd"])
        cd[b][(p["coin"], int(p["t_in"]) // 86400000)] += 1
    win_fill = [0] * nb
    nofill = 0
    win_arm = [0] * nb
    sec_arm = [0] * nb
    win_gave = [0] * nb  # by arming bin: windows with >= 1 position
    pos_arm = [0] * nb  # by arming bin of the position's window
    usd_arm = [0.0] * nb
    for w in armed:
        ps = inwin.get(id(w), [])
        ab = bin_of(float(w["natr3_pct"]))
        win_arm[ab] += 1
        sec_arm[ab] += int(w["armed_s"])
        if ps:
            first = min(ps, key=lambda p: int(p["t_in"]))
            win_fill[bin_of(float(first["natr3_pct"]))] += 1
            win_gave[ab] += 1
        else:
            nofill += 1
    for p in pm:
        w = p["_w"]
        if w is not None:
            ab = bin_of(float(w["natr3_pct"]))
            pos_arm[ab] += 1
            usd_arm[ab] += float(p["usd"])
    cd_close = len({(p["coin"], int(p["t_close"]) // 86400000) for p in pm})
    cd_entry = len({(p["coin"], int(p["t_in"]) // 86400000) for p in pm})  # distinct over all bins (a coin-day can sit in more than one bin)
    return dict(pm=pm, armed=armed, pos_fill=pos_fill, usd_fill=usd_fill, cd=cd, win_fill=win_fill, nofill=nofill, win_arm=win_arm, sec_arm=sec_arm,
                win_gave=win_gave, pos_arm=pos_arm, usd_arm=usd_arm, cd_close=cd_close, cd_entry=cd_entry)


def render(cls, name, cell, P, W, inwin, unjoined, tsv_rows):
    L = [f"\n## class {cls}, centre {name} (cell {cell}), phase 0: positions and windows at ONE moment (positions unjoined to a window: {unjoined})"]
    T = {m: month_tables(P, W, inwin, m) for m in MONTHS}
    for m in MONTHS:
        t = T[m]
        n, nw = len(t["pm"]), len(t["armed"])
        wf = sum(t["win_fill"])
        cd_all = t["cd_entry"]
        L.append(f"\n### {name}, class {cls}, {MN[m]}: {n} positions, {nw} armed windows, {wf} windows with >= 1 position, {t['nofill']} armed windows with no position; distinct coin-days {cd_all} by the day of the entry, {t['cd_close']} by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)")
        L.append("\n**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)\n")
        L.append("| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |")
        L.append("|---|---|---|---|---|---|---|---|")
        for b in range(len(BINS)):
            k = t["pos_fill"][b]
            c = t["cd"][b]
            tp = top3(c)
            tt = sum(v for _, v in tp)
            tops = (" + ".join(str(v) for _, v in tp) + " = " + str(tt) + " (" + fm(pct(tt, k), "{:.0f}") + " %)") if tp else ""
            mean_cd = fm(k / len(c) if c else float("nan"), "{:.2f}")
            L.append(f"| {BINS[b]} | {k} | {fm(pct(k, n))} | {t['win_fill'][b]} | {fm(pct(t['win_fill'][b], wf))} | {len(c)} | {mean_cd} / {max(c.values()) if c else 0} | {tops} |")
            for rank, (key, v) in enumerate(tp, 1):
                tsv_rows.append([name, cls, m, BINS[b], rank, key[0], key[1], v, k])
        L.append(f"| all | {n} | 100.0 | {wf} | 100.0 | {cd_all} | {fm(n / cd_all if cd_all else float('nan'), '{:.2f}')} | |")
        L.append(f"| armed windows with no position (no fill moment) | 0 | | {t['nofill']} | | | | |")
        L.append("\n**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)\n")
        L.append("| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |")
        L.append("|---|---|---|---|---|---|---|---|")
        sa = sum(t["sec_arm"])
        for b in range(len(BINS)):
            L.append(f"| {BINS[b]} | {t['win_arm'][b]} | {fm(pct(t['win_arm'][b], nw))} | {fm(pct(t['sec_arm'][b], sa))} | {t['win_gave'][b]} | {fm(pct(t['win_gave'][b], t['win_arm'][b]))} | {t['pos_arm'][b]} | {fm(pct(t['pos_arm'][b], n))} |")
    return L


def headline(cls, name, cell, pos, win):
    """per month: shares above 1 % at the first fill and at arming, median [min - max] over the 4 phases"""
    res = {m: collections.defaultdict(list) for m in MONTHS}
    for ph in PHASES:
        P, W, inwin, _ = build(pos, win, cell, ph)
        for m in MONTHS:
            t = month_tables(P, W, inwin, m)
            n = len(t["pm"])
            net = sum(t["usd_fill"])
            nw = len(t["armed"])
            wf = sum(t["win_fill"])
            res[m]["positions"].append(n)
            res[m]["net"].append(net)
            res[m]["pos_above_fill"].append(pct(sum(t["pos_fill"][b] for b in ABOVE1), n))
            res[m]["net_above_fill"].append(pct(sum(t["usd_fill"][b] for b in ABOVE1), net) if net > 0 else float("nan"))
            res[m]["win_above_fill"].append(pct(sum(t["win_fill"][b] for b in ABOVE1), wf))
            res[m]["win_above_arm"].append(pct(sum(t["win_arm"][b] for b in ABOVE1), nw))
            res[m]["sec_above_arm"].append(pct(sum(t["sec_arm"][b] for b in ABOVE1), sum(t["sec_arm"])))
            res[m]["pos_above_arm"].append(pct(sum(t["pos_arm"][b] for b in ABOVE1), n))
            res[m]["rate_above"].append(pct(sum(t["win_gave"][b] for b in ABOVE1), sum(t["win_arm"][b] for b in ABOVE1)))
            res[m]["rate_below"].append(pct(sum(t["win_gave"][b] for b in range(len(BINS)) if b not in ABOVE1), sum(t["win_arm"][b] for b in range(len(BINS)) if b not in ABOVE1)))
    return res


def cell_txt(v, fmt="{:.0f}"):
    v = [x for x in v if x == x]
    return "n/a" if not v else f"{fmt.format(st.median(v))} [{fmt.format(min(v))} - {fmt.format(max(v))}]"


ROWS = [
    ("positions (count)", "positions", "{:.0f}"),
    ("net $ of all positions", "net", "{:.0f}"),
    ("positions above 1 %, % of positions (at the first fill)", "pos_above_fill", "{:.0f}"),
    ("net $ above 1 %, % of net $ (at the first fill; n/a when the net <= 0)", "net_above_fill", "{:.0f}"),
    ("windows with a position above 1 %, % of windows with a position (at the first fill)", "win_above_fill", "{:.0f}"),
    ("armed windows above 1 %, % of armed windows (at arming)", "win_above_arm", "{:.0f}"),
    ("armed seconds above 1 %, % of armed seconds (at arming)", "sec_above_arm", "{:.0f}"),
    ("positions whose window armed above 1 %, % of positions (at arming)", "pos_above_arm", "{:.0f}"),
    ("windows that give a position: armed above 1 % / armed at or below 1 % (% of the bin's windows)", None, None),
]

tsv_rows = []
md = ["# TK-1125 vol-cut step 0 FIX: positions and windows at ONE moment (tables from the dumps, no engine; `volcut_onemoment.py`)\n",
      "Phase 0 tables below; the headline table per class and centre gives the median [min - max] over the 4 phases. A label, no verdict."]
hl = ["# TK-1125 vol-cut step 0 FIX: the headline per month, median [min - max] over the 4 phases\n",
      "Above 1 % = NATR3 > 1.0 (bins (1, 1.5], (1.5, 2], > 2). Month = the `block` of the position / window."]
for cls in CLASSES:
    d = f"{root}/l-{cls}"
    pos, win = rd(f"{d}/positions.tsv"), rd(f"{d}/windows-nat.tsv")
    for cell, name in CELLS.items():
        P, W, inwin, unjoined = build(pos, win, cell, "0")
        md += render(cls, name, cell, P, W, inwin, unjoined, tsv_rows)
        res = headline(cls, name, cell, pos, win)
        hl.append(f"\n## class {cls}, centre {name} (cell {cell})\n")
        hl.append("| row | " + " | ".join(MN[m] for m in MONTHS) + " |")
        hl.append("|---|" + "---|" * len(MONTHS))
        for label, key, fmt in ROWS:
            if key is None:
                hl.append(f"| {label} | " + " | ".join(f"{cell_txt(res[m]['rate_above'])} / {cell_txt(res[m]['rate_below'])}" for m in MONTHS) + " |")
            else:
                hl.append(f"| {label} | " + " | ".join(cell_txt(res[m][key], fmt) for m in MONTHS) + " |")
with open(f"{out}/onemoment-tables.md", "w", encoding="utf-8", newline="") as f:
    f.write("\n".join(md) + "\n")
with open(f"{out}/onemoment-headline.md", "w", encoding="utf-8", newline="") as f:
    f.write("\n".join(hl) + "\n")
with open(f"{out}/onemoment-topcoindays.tsv", "w", encoding="utf-8", newline="") as f:
    f.write("centre\tclass\tmonth\tbin\trank\tcoin\tutc_day\tpositions\tbin_positions\n")
    for r in tsv_rows:
        f.write("\t".join(str(x) for x in r) + "\n")
print(f"files in {out}: onemoment-tables.md onemoment-headline.md onemoment-topcoindays.tsv")
