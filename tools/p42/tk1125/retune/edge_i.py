#!/usr/bin/env python3
"""TK-1125 retune run I, step 5: glue over the reducer's STORED columns (no engine run, no money computed here).

Reads run I's stage `edge` (`cells.tsv`, `book.tsv`), the reducer's two readings (`registered/`, `label/`, see run_i.sh) and run H's stored rows (the three re-run cells are compared byte for byte).
It only filters, groups, counts and takes medians of those columns; every money number (S, month %, drawdown, win rate, positions, peak open notional) is the reducer's / the book's.
Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels (printed with the positions and money they would remove).
usage: edge_i.py <run-I root with cells.tsv, book.tsv, registered/, label/> <run-H root with edge/, registered/> <out dir> [<N = 20 twins root: cells.tsv, registered/>]
"""
import csv, sys, collections

ri, rh, out = (a.rstrip("/") + "/" for a in sys.argv[1:4])
n20 = sys.argv[4].rstrip("/") + "/" if len(sys.argv) > 4 else None
AXES = ["E1", "K2", "K3", "E6", "K4"]
UNIT = {"E1": "burst window W (s)", "K2": "exit-memory factor f", "K3": "innovation clip (sigma)", "E6": "ladder scale s", "K4": "sigma window NW (s)"}
MONTH = ["2026-10", "2026-11", "2026-12"]
MNAME = {"2026-10": "October", "2026-11": "November", "2026-12": "Dec 1-18"}
D0 = 10000.0
REJECT = "aep"
LABEL = "bcdh"
RUN_H_BEST_CANON_CELL_H = "2"  # run H's best cell (E11 0, E1 120, K2 0.125, K3 2); row 0 of run I re-runs it


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        rows = [ln for ln in f if not ln.startswith("#")]
    return list(csv.DictReader(rows, delimiter="\t"))


def med(v):
    v = sorted(v)
    n = len(v)
    return v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2


def fnum(x, d=2):
    try:
        return f"{float(x):.{d}f}"
    except (TypeError, ValueError):
        return str(x)


md = []


def P(s=""):
    md.append(s)


def table(head, rows):
    P("| " + " | ".join(head) + " |")
    P("|" + "---|" * len(head))
    for r in rows:
        P("| " + " | ".join(str(x) for x in r) + " |")
    P("")


def tsv(name, head, rows):
    with open(out + name, "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(head) + "\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")


def book_rows(path, prefix):
    rows = {}
    with open(path, encoding="utf-8") as f:
        f.readline()
        hdr = f.readline().rstrip("\n").split("\t")
        for ln in f:
            t = ln.rstrip("\n").split("\t")
            rows[(prefix + t[0], t[1], t[2])] = t
    return rows, hdr


cells = rd(ri + "cells.tsv")
brow, bhdr = book_rows(ri + "book.tsv", "edge:")
hcells = rd(rh + "edge/cells.tsv")
hbrow, hhdr = book_rows(rh + "edge/book.tsv", "edge:")
COMMON = [c for c in bhdr if c in hhdr]  # run H wrote schema v2 (no refusal counters d_*), run I schema v3: only the shared columns are compared
NEWCOLS = [c for c in bhdr if c not in hhdr]
scored = {n: {r["cell"]: r for r in rd(ri + n + "/cells-scored.tsv")} for n in ("registered", "label")}
hsc = {r["cell"]: r for r in rd(rh + "registered/cells-scored.tsv")}
fin = collections.defaultdict(lambda: collections.defaultdict(list))
for r in rd(ri + "registered/calmonth-finalists.tsv"):
    fin[r["cell"]][r["key"]].append(r)
hfin = collections.defaultdict(lambda: collections.defaultdict(list))
for r in rd(rh + "registered/calmonth-finalists.tsv"):
    hfin[r["cell"]][r["key"]].append(r)

info = {"edge:" + r["cell"]: {a: r["V_" + a] for a in AXES + ["E11", "E12", "E9"]} for r in cells}
CEN = "edge:0"  # the re-run of run H's best book
S = lambda k: float(scored["registered"][k]["S"])
sc = scored["registered"]


def col(t, name):
    return t[bhdr.index(name)]


def pos_med(rows, cell):
    acc = collections.defaultdict(int)
    for (c, part, blk), t in rows.items():
        if c == cell:
            acc[part] += int(col(t, "n_pos"))
    return med(list(acc.values())) if acc else float("nan")


def peak_usd(rows, cell):
    v = [float(col(t, "peak_open")) for (c, part, blk), t in rows.items() if c == cell]
    return max(v) if v else float("nan")


pos = {k: pos_med(brow, k) for k in info}
peak = {k: peak_usd(brow, k) for k in info}
_fall = collections.defaultdict(list)
for (c, part, blk), t in sorted(brow.items()):
    _fall[c].append(col(t, "fp_all"))
BOOK = {c: hash(tuple(v)) for c, v in _fall.items()}
classes = collections.defaultdict(list)
for k in info:
    classes[BOOK[k]].append(k)

P("# TK-1125 retune run I — the edges of run H's best book (tune months only, Feb – Jul unread)\n")
P(f"Cells {len(cells)} = 1 re-run of run H's best book + 35 grid cells (E1 {{45, 60, 90, 120}} s × K2 f {{0.03, 0.06, 0.125}} × K3 {{1.5, 2, 2.5}} σ, E11 0) + 4 one-axis cells (E6 0.25 / 0.75, K4 1 200 / 3 600 s); "
  f"{len({r['canon'] for r in cells})} distinct base strings, **{len(classes)} distinct books** (the book's fingerprint `fp_all` over every part and block; измерено). Units in words; S = the reducer's score (SPEC § 6.2); "
  "% of D0 = 10 000 $ for the calendar block (October 31 d, November 30 d, Dec 1-18 18 d). Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels.\n")

# ---- 0. equality with run H (the three re-runs, matched by the base string)
P("## 0. Equality: the cells that re-run a cell of run H (matched by the base string; all book columns except the cell id)\n")
hc = {r["canon"]: r["cell"] for r in hcells}
eq_rows = []
for r in cells:
    h = hc.get(r["canon"])
    if h is None:
        continue
    k, hk = "edge:" + r["cell"], "edge:" + h
    n = same = 0
    diff, mx = collections.Counter(), {}
    for (c, part, blk), t in brow.items():
        if c != k:
            continue
        o = hbrow.get((hk, part, blk))
        n += 1
        if o is None:
            diff["missing"] += 1
            continue
        d = [c for c in COMMON[1:] if t[bhdr.index(c)] != o[hhdr.index(c)]]
        same += not d
        for x in d:
            diff[x] += 1
            try:
                mx[x] = max(mx.get(x, 0.0), abs(float(t[bhdr.index(x)]) - float(o[hhdr.index(x)])))
            except ValueError:
                mx[x] = float("nan")
    eq_rows.append([k, hk, n, same, ", ".join(f"{x}: {v} rows, max abs diff {mx.get(x, 0):.2e}" for x, v in diff.items()) or "none",
                    fnum(sc[k]["S"], 4), fnum(hsc[hk]["S"], 4)])
P(f"Compared: {len(COMMON) - 1} columns present in both books; run I is book schema v3, run H wrote v2, so the {len(NEWCOLS)} refusal counters ({', '.join(NEWCOLS[:3])} …) exist only in run I.\n")
table(["run I cell", "run H cell", "book rows (part × block)", "byte-equal rows", "differing columns", "S run I", "S run H"], eq_rows)
tsv("equality.tsv", ["run_i_cell", "run_h_cell", "rows", "equal_rows", "differing_columns", "S_run_i", "S_run_h"], eq_rows)

# ---- 1. bars
P("## 1. Which bars reject and which label (В-350), over the 40 cells\n")
rej = {k for k in info if any(sc[k][b] == "0" for b in REJECT)}
elig = [k for k in info if k not in rej]
tot_pos = sum(pos.values())
tot_net = sum(float(sc[k]["net_usd"]) for k in info)
lrows = []
for bar, what, kind in [("a", "(a) net $ < 0 in a tune block of some phase", "REJECTS"), ("e", "(e) peak open notional above D0 = 10 000 $", "REJECTS"),
                        ("p", "(p) a phase the header lists has no rows", "REJECTS"), ("b", "(b) positions per 30 days < 100 in some tune block of some phase", "label"),
                        ("c", "(c) net $ without the 3 best coins < 0", "label"), ("d", "(d) end-of-tape exits > 5 % of fills or > 10 % of |net|", "label"),
                        ("h", "(h) net $ per 1 000 $ of mean open notional < 0.9 × the live control's", "label")]:
    f = [k for k in info if sc[k][bar] == "0"]
    lrows.append([what, kind, f"{len(f)} of {len(info)}", f"{sum(pos[k] for k in f):.0f} of {tot_pos:.0f}", f"{sum(float(sc[k]['net_usd']) for k in f):,.0f} of {tot_net:,.0f}",
                  ", ".join(f"{k.split(':')[1]}" for k in sorted(f, key=lambda x: -S(x))[:6]) or "—", f"{max([S(k) for k in f], default=float('nan')):.2f}" if f else "—"])
table(["bar", "in this run", "cells failing", "positions in those cells (3 tune months, median phase)", "net $ in those cells (tune; alternatives, a size indicator)", "the first 6 by S (cell ids)", "highest S among them"], lrows)
tsv("labels.tsv", ["bar", "in_this_run", "cells_failing", "positions", "net_usd", "first6_by_S", "highest_S"], lrows)
P(f"Rejected by (a) / (e) / (p): {len(rej)} of {len(info)} cells ({', '.join(sorted(r.split(':')[1] for r in rej))}); eligible {len(elig)}. "
  f"Peak open notional as a share of D0 (max over phases and blocks): min {min(peak[k] for k in info) / D0:.2f}, median {med([peak[k] for k in info]) / D0:.2f}, max {max(peak[k] for k in info) / D0:.2f}.\n")

# ---- 2. the top 5 distinct books
by_s = sorted(elig, key=lambda k: (-S(k), int(k.split(":")[1])))
top, seen = [], set()
for k in by_s:
    if BOOK[k] in seen:
        continue
    seen.add(BOOK[k])
    top.append(k)
    if len(top) == 5:
        break
P("## 2. The top 5 distinct books by S among the cells that pass (a), (e), (p)\n")
P("Row 0 re-runs run H's best book (E11 0, E12 2 880, E1 120, K2 0.125, K3 2, E6 0.5, K4 1 800); a run-I cell above it by more than the larger phase band of the lowest block is «improves on run H's best» (rule written in the amendment, a label).\n")
MON = {"2026-10": "October", "2026-11": "November", "2026-12": "December"}


def mrow(fn, cell):
    o = []
    for key in MONTH:
        rs = fn.get(cell, {}).get(key, [])
        if not rs:
            o.append([""] * 8)
            continue
        p = sorted(float(r["pct"]) for r in rs)
        dd = [float(r["dd_pct"]) for r in rs]
        lr = [float(r["loss_run"]) for r in rs]
        usd = med([float(r["usd"]) for r in rs])
        ddu = med([float(r["dd_usd"]) for r in rs])
        o.append([f"{med([float(r['positions']) for r in rs]):.0f}", f"{med(p):.2f}", f"{p[0]:.1f} … {p[-1]:.1f}", f"{med(dd):.2f} ({max(dd):.2f})", f"{med([float(r['wr']) for r in rs]):.1f}",
                  f"{med(lr):.0f} ({max(lr):.0f})", usd, ddu])
    return o


def mcompact(fn, cell):
    return [f"{x[0]} · {x[1]} · {x[3]} · {x[4]} · {x[5].split(' ')[0]}" for x in mrow(fn, cell)]


def failing(r, bars):
    return [b for b in bars if r[b] == "0"]


def vals(k):
    v = info[k]
    return [v[a] for a in AXES]


def line(label, k, v, fn=fin, pk=None):
    r = sc[k]
    lab = failing(r, LABEL)
    p = peak.get(k) if pk is None else pk
    return [label] + v + [fnum(r["S"]), r["min_block"].split()[0], f"{float(r['band_hi']) - float(r['band_lo']):.2f}", f"{pos.get(k, float('nan')):.0f}", fnum(r["net_usd"], 0), fnum(r["pos30_min"], 0)] \
        + mcompact(fn, k) + [("(" + ") (".join(lab) + ")") if lab else "none", f"{p / D0:.2f}" if p == p else ""]


head = ["rank", "E1 (s)", "K2 (f)", "K3 (σ)", "E6 (s)", "K4 (s)", "S", "lowest block", "phase band of it, %", "positions (3 tune months)", "net $ (tune)", "pos/30d min",
        "October", "November", "Dec 1-18", "labels failing", "peak open / D0"]
trows = []
for i, k in enumerate(top, 1):
    trows.append(line(f"{i}: edge:{k.split(':')[1]}" + (" (= run H's best)" if k == CEN else ""), k, vals(k)))
if CEN not in top:
    trows.append(line("run H's best (re-run, row 0)", CEN, vals(CEN)))
hk_best = "edge:" + RUN_H_BEST_CANON_CELL_H
for k in ("ctrl:0", "ctrl:1"):
    r = sc[k]
    trows.append([k + (" (live R3)" if k == "ctrl:0" else " (live R2)")] + ["—"] * 5 + [fnum(r["S"]), r["min_block"].split()[0], f"{float(r['band_hi']) - float(r['band_lo']):.2f}", "", fnum(r["net_usd"], 0), fnum(r["pos30_min"], 0)]
                 + mcompact(fin, k) + ["", ""])
if "s2:3916" in sc:
    trows.append(["`s2:3916` (the centre of run H)"] + ["—"] * 5 + [fnum(sc["s2:3916"]["S"]), sc["s2:3916"]["min_block"].split()[0], f"{float(sc['s2:3916']['band_hi']) - float(sc['s2:3916']['band_lo']):.2f}", "",
                                                                  fnum(sc["s2:3916"]["net_usd"], 0), fnum(sc["s2:3916"]["pos30_min"], 0)] + mcompact(fin, "s2:3916") + ["", ""])
table(head, trows)
tsv("top5.tsv", head, trows)
P("Month cell = positions · % of D0 · realised drawdown % of D0 (median phase) · win rate % · longest loss run (median over the 4 phases). The drawdown here is **realised, median phase, each month from 0 — a floor**; the worst phase and the marked measures are in the drawdown section.\n")

# ---- 3. months in full
P("## 3. The calendar months in full (% of D0 with the min … max over the 4 phases; dd = realised drawdown, median phase (worst phase), % of D0 and % of the book's own peak open notional)\n")
mh = ["cell", "peak open $ (max)"]
for key in MONTH:
    mh += [f"{MNAME[key]} positions", f"{MNAME[key]} % of D0 (band)", f"{MNAME[key]} % of peak open", "dd % D0 (worst phase)", "dd % peak open", "wr %", "loss run"]
mrows = []
months_tsv = []
rowsrc = [(f"{i}: edge:{k.split(':')[1]}", k, fin, peak.get(k)) for i, k in enumerate(top, 1)]
if CEN not in top:
    rowsrc.append(("run H best (row 0)", CEN, fin, peak.get(CEN)))
rowsrc += [("ctrl:0", "ctrl:0", fin, None), ("ctrl:1", "ctrl:1", fin, None), ("s2:3916", "s2:3916", fin, None)]
for tag, k, fn, pk in rowsrc:
    pkv = pk
    if pkv is None:
        v = [float(col(t, "peak_open")) for (c, part, blk), t in brow.items() if c == k]
        pkv = max(v) if v else float("nan")
    r = [tag, f"{pkv:,.0f}" if pkv == pkv else ""]
    for key, m in zip(MONTH, mrow(fn, k)):
        if not m[0]:
            r += [""] * 7
            continue
        ddm = float(m[3].split()[0])
        r += [m[0], f"{m[1]} ({m[2]})", f"{100 * m[6] / pkv:.1f}" if pkv == pkv else "", m[3], f"{100 * m[7] / pkv:.2f}" if pkv == pkv else "", m[4], m[5]]
        months_tsv.append([tag, key, m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], pkv])
    mrows.append(r)
table(mh, mrows)
tsv("months-top5.tsv", mh, mrows)


_bp, _cp = peak.get(top[0]), peak.get(CEN)
if top[0] != CEN and _bp and _cp:
    _d0 = [float(x[1]) for x in mrow(fin, top[0])]
    _d1 = [float(x[1]) for x in mrow(fin, CEN)]
    _u0 = [x[6] for x in mrow(fin, top[0])]
    _u1 = [x[6] for x in mrow(fin, CEN)]
    P(f"**The gain over run H's best, on D0 and on each book's own peak open notional** (month net, median phase): on D0 = 10 000 $ " + ", ".join(f"{MNAME[k]} {a - b:+.1f} pp" for k, a, b in zip(MONTH, _d0, _d1))
      + f"; on the own peak open ({_bp:,.0f} $ against {_cp:,.0f} $) " + ", ".join(f"{MNAME[k]} {100 * a / _bp - 100 * b / _cp:+.1f} pp" for k, a, b in zip(MONTH, _u0, _u1)) + ". The best cell carries "
      f"{_bp / _cp:.2f} × the peak open notional of run H's best; part of its gain on D0 is more money at risk, not more money per unit at risk.\n")

# run H's rank 7 (E1 180, K2 0.25, K3 2.5; run H cell 18) beside them, from run H's stored rows
for hk, tag in (("edge:18", "run H rank 7 (E1 180, K2 0.25, K3 2.5; run H cell 18)"),):
    if hk in hsc:
        v = [float(col(t, "peak_open")) for (c, part, blk), t in hbrow.items() if c == hk]
        pk = max(v)
        P(f"{tag}: S {fnum(hsc[hk]['S'])}, lowest block {hsc[hk]['min_block'].split()[0]}, peak open {pk:,.0f} $ ({pk / D0:.2f} of D0); months (positions · % · dd · wr · loss run): " + "; ".join(
            f"{MNAME[key]} {c}" for key, c in zip(MONTH, mcompact(hfin, hk))) + ".\n")

# ---- 4. the edges
P("## 4. Is the best still at an edge?\n")
best = top[0]
erows = []
for centre, ctag in ((best, "best cell"), (CEN, "run H's best, row 0")):
    if centre == best and centre == CEN:
        continue
    for a in AXES:
        lv = sorted({float(info[k][a]) for k in info})
        v = float(info[centre][a])
        where = "low edge" if v == lv[0] else ("high edge" if v == lv[-1] else "interior")
        sc_by = {}
        for k in info:
            if all(info[k][b] == info[centre][b] for b in AXES if b != a):
                sc_by[float(info[k][a])] = k
        nb = ", ".join(f"{x:g}: S {S(sc_by[x]):.2f} {''.join(sc[sc_by[x]][b] for b in 'aep')}" for x in sorted(sc_by))
        nb = nb if len(sc_by) > 1 else "not run (the one-axis cells of this run are cut at the row-0 plane: E6 0.5, K4 1 800)"
        erows.append([f"edge:{centre.split(':')[1]} ({ctag})", a + " — " + UNIT[a], " … ".join(f"{x:g}" for x in (lv[0], lv[-1])) + f" ({len(lv)} levels)", info[centre][a], where, nb])
table(["centre of the cross", "axis", "range tried in this run", "level at the centre", "sits at", "the cells that differ from the centre in this axis only (level: S, flags a e p; 1 = pass)"], erows)
tsv("edges.tsv", ["centre", "axis", "range", "level", "sits_at", "one_axis_neighbours"], erows)
P("Against the rule of the amendment: the best cell " + ("improves" if S(best) - S(CEN) > max(float(sc[best]["band_hi"]) - float(sc[best]["band_lo"]), float(sc[CEN]["band_hi"]) - float(sc[CEN]["band_lo"])) else "does not improve")
  + f" on run H's best: S {S(best):.2f} against {S(CEN):.2f}, difference {S(best) - S(CEN):+.2f}; phase band of the lowest block {float(sc[best]['band_hi']) - float(sc[best]['band_lo']):.2f} (best) / "
  f"{float(sc[CEN]['band_hi']) - float(sc[CEN]['band_lo']):.2f} (run H's best). A label, not a verdict.\n")

# ---- 5. the grid E1 x K2 x K3 at E6 0.5, K4 1800: S by level
P("## 5. S by level of each axis of the 3-axis grid (eligible cells of the 36: the re-run + 35; median and best S)\n")
grid = [k for k in info if info[k]["E6"] == "0.5" and info[k]["K4"] == "1800"]
rows5 = []
for a in ("E1", "K2", "K3"):
    for v in sorted({info[k][a] for k in grid}, key=float):
        ks = [k for k in grid if info[k][a] == v and k in elig]
        if ks:
            ss = sorted(S(k) for k in ks)
            rows5.append([a, v, len(ks), f"{med(ss):.2f}", f"{ss[-1]:.2f}", max(ks, key=S).split(":")[1]])
table(["axis", "level", "eligible cells", "median S", "best S", "best cell id"], rows5)
tsv("levels.tsv", ["axis", "level", "cells", "median_S", "best_S", "best_cell"], rows5)

# ---- 6. (d) / (h) of the top 5
P("## 6. The labels (d) and (h) of the top 5 and the controls: end-of-tape exits and money per open notional (3 tune months, median phase)\n")


def book_sums(rows, cell, cols):
    per = collections.defaultdict(lambda: [0.0] * len(cols))
    for (c, part, blk), t in rows.items():
        if c == cell:
            for i, cn in enumerate(cols):
                per[part][i] += float(col(t, cn))
    return [med([v[i] for v in per.values()]) for i in range(len(cols))] if per else [float("nan")] * len(cols)


dh = []
for i, k in enumerate(top, 1):
    nf, ne, net, en = book_sums(brow, k, ["n_fills", "n_end", "net", "end_net"])
    r = sc[k]
    dh.append([f"{i}: edge:{k.split(':')[1]}", f"{nf:.0f}", f"{ne:.0f}", f"{100 * ne / max(nf, 1):.1f}", f"{net:,.0f}", f"{en:,.0f}", f"{100 * abs(en) / max(abs(net), 1e-9):.1f}",
               f"{float(r['ratio_per_k_open']):,.0f}", ("(d)" if r["d"] == "0" else "") + ("(h)" if r["h"] == "0" else "")])
for k in ("ctrl:0", "ctrl:1"):
    dh.append([k, "", "", "", "", "", "", f"{float(sc[k]['ratio_per_k_open']):,.0f}", ""])
table(["book", "fills", "end-of-tape exits", "% of fills", "net $", "net $ of the end-of-tape exits", "% of |net|", "net $ per 1 000 $ of mean open notional", "labels (d) (h)"], dh)
tsv("labels-d-h.tsv", ["book", "fills", "n_end", "pct_fills", "net", "end_net", "pct_abs_net", "net_per_k_open", "labels"], dh)

# ---- 6c. FIX 6: the N = 20 twin beside every finalist (E9 = 20 instead of 25: his notion is «топ 20»; a value other than 20 is ours)
if n20:
    P("## 6c. The N = 20 twin beside every finalist (E9 = topn 20 instead of 25; his notion is «топ 20», 25 is ours; every other axis equal)\n")
    tcells = rd(n20 + "cells.tsv")
    tsc = {r["cell"]: r for r in rd(n20 + "registered/cells-scored.tsv")}
    tfin = collections.defaultdict(lambda: collections.defaultdict(list))
    for r in rd(n20 + "registered/calmonth-finalists.tsv"):
        tfin[r["cell"]][r["key"]].append(r)
    tcanon = {r["cell"]: r["canon"] for r in tcells}
    # twin id order of run_i_twins: run I 36, 26, 0, 35, 38, then run H 18 and the centre s2:3916 (ids 2001, 2003, ...)
    pairs = [("edge:%s" % k.split(":")[1], sc, k, "2%03d" % (2 * i + 1)) for i, k in enumerate(top)]
    pairs += [("run H rank 7 (run H cell 18)", hsc, "edge:18", "2011"), ("`s2:3916`", sc, "s2:3916", "2013")]
    trows20, ok = [], True
    for tag, src, k, tid in pairs:
        tk = "edge:" + tid
        base_canon = {**{"edge:" + r["cell"]: r["canon"] for r in cells}, **{"edge:" + r["cell"] + "@H": r["canon"] for r in hcells}}.get(k if not tag.startswith("run H") else "edge:18@H")
        if base_canon is not None and base_canon.replace("topn=25", "topn=20") != tcanon.get(tid):
            ok = False
        a, b = src[k], tsc[tk]
        fl = failing(b, LABEL)
        trows20.append([tag, fnum(a["S"]), fnum(b["S"]), f"{float(b['S']) - float(a['S']):+.2f}", fnum(a["net_usd"], 0), fnum(b["net_usd"], 0), fnum(b["pos30_min"], 0), b["min_block"].split()[0]]
                        + mcompact(tfin, tk) + ["(" + ") (".join(fl) + ")" if fl else "none", "".join(b[x] for x in REJECT)])
    P(f"Twin cells: every base string equals the finalist's with `topn=20` in place of `topn=25`: {'yes' if ok else 'NO (see the cells files)'} (checked for the 6 finalists whose base string this run holds). The reducer pass over the twins only: srv `/data/tk1125/retune-i/n20/(registered, label)` (the same pool and bars as the main pass; the twins are the only cells of the `edge` stage there).\n")
    table(["finalist", "S (N = 25)", "S (N = 20)", "difference", "net $ N = 25", "net $ N = 20", "pos/30d min (N = 20)", "lowest block (N = 20)", "October (N = 20)", "November (N = 20)", "Dec 1-18 (N = 20)", "labels failing (N = 20)", "(a)(e)(p) at N = 20, 1 = pass"], trows20)
    rk25 = [r[0] for r in sorted(trows20[:5], key=lambda r: -float(r[1]))]
    rk20 = [r[0] for r in sorted(trows20[:5], key=lambda r: -float(r[2]))]
    P(f"Order of the five run-I finalists by S: N = 25 {' > '.join(rk25)}; N = 20 {' > '.join(rk20)}; **{'same order' if rk25 == rk20 else 'the order changes'}**.\n")
    tsv("twins-n20.tsv", ["finalist", "S_n25", "S_n20", "diff", "net_n25", "net_n20", "pos30_min_n20", "lowest_block_n20", "oct_n20", "nov_n20", "dec_n20", "labels_n20", "aep_n20"], trows20)

# ---- 7. all cells
allrows = []
for k in sorted(info, key=lambda k: -S(k)):
    r = sc[k]
    allrows.append([k.split(":")[1]] + [info[k][a] for a in AXES] + [r["S"], r["min_block"], f"{pos[k]:.0f}", r["net_usd"], r["pos30_min"], "".join(r[x] for x in "abcdehp"), f"{peak[k] / D0:.3f}", scored["label"][k]["admitted"], r["admitted"]])
tsv("cells-i-scored.tsv", ["cell"] + AXES + ["S", "lowest_block", "positions_tune_median_phase", "net_usd_tune", "pos30_min", "flags_abcdehp(1=pass)", "peak_open_over_D0", "admitted_label", "admitted_registered"], allrows)

with open(out + "run-i.md", "w", encoding="utf-8") as f:
    f.write("\n".join(md) + "\n")
print("ok", out, len(info), "cells,", len(elig), "eligible,", len(classes), "distinct books, top", [k.split(":")[1] for k in top])
