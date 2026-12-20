#!/usr/bin/env python3
"""TK-1125 volatility cut-off study, part 2: the label tables (glue over the positions the engine dumped; no engine arithmetic except the realised drawdown of a BIN, controlled below).

usage: volcut_labels.py <run root with l-<class>/{positions.tsv,windows-nat.tsv,book.tsv}> <out dir> <cell>=<name> [...]     e.g. 1000=hbest 2000=hr7 3000=ctrl1
Bins = the 8 FIXED ABSOLUTE edges in % of the price (no deciles, no percentiles; PS-1433): 0.18 0.25 0.35 0.5 0.71 1.0 1.5 2.0 (env DROP = edges dropped by the ruler guard); a bin is (lower edge, upper edge], the first (0, 0.18], the last (2.0, inf);
an unknown NATR (the coin had fewer than the look-back candles) is the extra row `unknown`. Every bin prints, an empty one prints 0 (nothing is merged here: the merge rule belongs to the NATR cells).
Per (centre, class, NATR source 3 h / 24 h, calendar month = the block of the position's EXIT, phase 0 / 250 / 500 / 750, bin): positions, net $, win rate (% of positions with net > 0), REALISED drawdown of the
bin's own positions in exit order, the month's start = 0, exits of one second together (the book's rule) - a reset to 0 at every month start, never one continuous series.
Control: the same drawdown over ALL positions of a (cell, phase, month) must equal the engine book's `dd`; mismatches are printed and counted.
Second table: the armed windows (a window with at least one armed second) by the absolute NATR bin at the window's first armed second, by month (share of the month's armed windows).
"""
import csv
import math
import os
import statistics as st
import sys

root, out = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/")
CELLS = dict(a.split("=", 1) for a in sys.argv[3:])
os.makedirs(out, exist_ok=True)
DROP = {float(x) for x in os.environ.get("DROP", "").split(",") if x}  # edges dropped by the ruler guard (step 0 iii), none unless the guard says so
EDGES = [e for e in [0.18, 0.25, 0.35, 0.5, 0.71, 1.0, 1.5, 2.0] if e not in DROP]
BINS = [f"(0, {EDGES[0]:g}]"] + [f"({a:g}, {b:g}]" for a, b in zip(EDGES, EDGES[1:])] + [f"> {EDGES[-1]:g}", "unknown"]
MONTHS = ["2026-10", "2026-11", "2026-12"]
MN = {"2026-10": "Oct", "2026-11": "Nov", "2026-12": "Dec 1-18"}
PHASES = ["0", "250", "500", "750"]
D0 = 10000.0
CLASSES = ["i", "ii", "iii", "iii-nk2", "iii-nk3", "iii-nk4", "iii-nk5", "iv", "open"]
# the money columns of the full per-bin table (coin-days, coins, worst position) are in the reducer's `bins-<class>.tsv` (`alpha-wickentry retune natr-scan`); this script formats the markdown and the armed-window table
CN = {"i": "(i) kept by the stored rules", "ii": "(ii) dropped by the selector only", "iii": "(iii) fewer than 6 known bursts", "iii-nk2": "(iii) 2 known", "iii-nk3": "(iii) 3 known", "iii-nk4": "(iii) 4 known", "iii-nk5": "(iii) 5 known", "iv": "(iv) floor from 2-4 bursts", "open": "the whole open set"}


def bin_of(x):
    if x != x:
        return len(EDGES) + 1
    for i, e in enumerate(EDGES):
        if x <= e:
            return i
    return len(EDGES)


def dd_of(rows):
    """rows = [(t_close, usd)] in exit order; the realised drawdown, start 0, exits of one second together"""
    eq = peak = dd = 0.0
    for i, (t, u) in enumerate(rows):
        eq += u
        if i + 1 < len(rows) and rows[i + 1][0] // 1000 == t // 1000:
            continue
        peak = max(peak, eq)
        dd = max(dd, peak - eq)
    return dd


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader((l for l in f if not l.startswith("#")), delimiter="\t"))


def stats(rows):
    n = len(rows)
    net = sum(u for _, u in rows)
    w = sum(1 for _, u in rows if u > 0)
    return n, net, (100.0 * w / n if n else float("nan")), dd_of(rows)


def f1(x, fmt="{:.1f}"):
    return "" if x != x else fmt.format(x)


long_rows = []  # tsv
md = {}  # (src, class) -> lines
ctl_lines, ctl_bad, ctl_n = [], 0, 0
armed_rows = []
amd = {}
for c in CLASSES:
    d = f"{root}/l-{c}"
    if not os.path.exists(f"{d}/positions.tsv"):
        continue
    pos = rd(f"{d}/positions.tsv")
    book = {(r["cell"], r["part"], r["block"]): r for r in rd(f"{d}/book.tsv")}
    wn = rd(f"{d}/windows-nat.tsv")
    for cid, name in CELLS.items():
        mine = [r for r in pos if r["cell"] == cid]
        # control against the engine book: all positions of (cell, phase, month)
        for ph in PHASES:
            for m in MONTHS:
                rows = [(int(r["t_close"]), float(r["usd"])) for r in mine if r["phase"] == ph and r["block"] == m]
                bk = book.get((cid, ph, m))
                if bk is None:
                    continue
                ctl_n += 1
                n, net, _, dd = stats(rows)
                if n != int(bk["n_pos"]) or abs(net - float(bk["net"])) > 0.01 or abs(dd - float(bk["dd"])) > 0.01:
                    ctl_bad += 1
                    ctl_lines.append(f"MISMATCH class {c} cell {cid} phase {ph} {m}: positions {n} vs book {bk['n_pos']}, net {net:.3f} vs {bk['net']}, dd {dd:.3f} vs {bk['dd']}")
        for src, col in (("3h", "natr3_pct"), ("24h", "natr24_pct")):
            res = {}  # (month, phase, bin) -> stats
            for ph in PHASES:
                for m in MONTHS:
                    by = {b: [] for b in range(len(BINS))}
                    for r in mine:
                        if r["phase"] == ph and r["block"] == m:
                            by[bin_of(float(r[col]))].append((int(r["t_close"]), float(r["usd"])))
                    for b in by:
                        res[(m, ph, b)] = stats(by[b])
                        n, net, wr, dd = res[(m, ph, b)]
                        long_rows.append([name, c, src, m, ph, BINS[b], n, f"{net:.2f}", f1(wr), f"{dd:.2f}"])
            lines = md.setdefault((src, c), [])
            lines.append(f"\n#### {name}, class {CN[c]}, NATR {src}: per bin and month, median over the 4 phases (positions | net $ | win rate % | realised drawdown $, reset at each month start)\n")
            lines.append("| NATR at the entry = the decision second of the first fill (% of the price) | " + " | ".join(MN[m] for m in MONTHS) + " |")
            lines.append("|---|" + "---|" * len(MONTHS))
            for b in range(len(BINS)):
                cells = []
                for m in MONTHS:
                    v = [res[(m, ph, b)] for ph in PHASES]
                    n = st.median(x[0] for x in v)
                    net = st.median(x[1] for x in v)
                    wrs = [x[2] for x in v if x[2] == x[2]]
                    ddm = st.median(x[3] for x in v)
                    cells.append(f"{n:g} \\| {net:.0f} \\| {f1(st.median(wrs)) if wrs else ''} \\| {ddm:.0f}")
                lines.append(f"| {BINS[b]} | " + " | ".join(cells) + " |")
        # armed windows by bin (windows with an armed second), per month
        for src, col in (("3h", "natr3_pct"), ("24h", "natr24_pct")):
            lines = amd.setdefault((src, c), [])
            lines.append(f"\n#### {name}, class {CN[c]}, NATR {src} at the window's first armed second: armed windows per bin and month (count | share of the month's armed windows %, median over the 4 phases; `ran` = windows that reached the cell, `armed` = with an armed second)\n")
            lines.append("| NATR (% of the price) | " + " | ".join(MN[m] for m in MONTHS) + " |")
            lines.append("|---|" + "---|" * len(MONTHS))
            cnt = {}
            for ph in PHASES:
                for m in MONTHS:
                    rows = [r for r in wn if r["cell"] == cid and r["phase"] == ph and r["block"] == m]
                    arm = [r for r in rows if int(r["armed_s"]) > 0 and r["status"] == "0"]
                    cnt[(ph, m, "ran")] = len(rows)
                    cnt[(ph, m, "armed")] = len(arm)
                    for b in range(len(BINS)):
                        k = sum(1 for r in arm if bin_of(float(r[col])) == b)
                        cnt[(ph, m, b)] = k
                        armed_rows.append([name, c, src, m, ph, BINS[b], k, f"{100.0 * k / len(arm):.2f}" if arm else ""])
            for b in range(len(BINS)):
                cells = []
                for m in MONTHS:
                    ks = [cnt[(ph, m, b)] for ph in PHASES]
                    shs = [100.0 * cnt[(ph, m, b)] / cnt[(ph, m, "armed")] for ph in PHASES if cnt[(ph, m, "armed")]]
                    cells.append(f"{st.median(ks):g} \\| {f1(st.median(shs)) if shs else ''}")
                lines.append(f"| {BINS[b]} | " + " | ".join(cells) + " |")
            lines.append("| ran / armed windows | " + " | ".join(f"{st.median(cnt[(ph, m, 'ran')] for ph in PHASES):g} / {st.median(cnt[(ph, m, 'armed')] for ph in PHASES):g}" for m in MONTHS) + " |")


def tsv(name, head, rows):
    with open(f"{out}/{name}", "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(head) + "\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")


tsv("label-bins.tsv", ["centre", "class", "src", "month", "phase", "bin", "positions", "net_usd", "win_rate_pct", "dd_usd"], long_rows)
tsv("armed-windows-bins.tsv", ["centre", "class", "src", "month", "phase", "bin", "armed_windows", "share_pct"], armed_rows)
for (src, c), lines in md.items():
    with open(f"{out}/label-{c}-{src}.md", "w", encoding="utf-8", newline="") as f:
        f.write("\n".join(lines) + "\n")
for (src, c), lines in amd.items():
    with open(f"{out}/armed-{c}-{src}.md", "w", encoding="utf-8", newline="") as f:
        f.write("\n".join(lines) + "\n")
with open(f"{out}/label-control.txt", "w", encoding="utf-8", newline="") as f:
    f.write(f"control (cell, phase, month) rows {ctl_n}, mismatching the engine book (positions, net, realised drawdown) {ctl_bad}\n" + "\n".join(ctl_lines[:50]) + "\n")
print(f"control rows {ctl_n}, mismatches {ctl_bad}; files in {out}")
