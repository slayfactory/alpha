#!/usr/bin/env python3
"""TK-1125 retune run H: glue over the reducer's STORED columns (no engine run, no money computed here).

Reads the joint stage (`edge/cells.tsv`, `edge/book.tsv`; the stage label `edge` is the one the run-F reducer knows), the reducer's two readings (`registered/`, `label/`, see run_h.sh),
the stage-2 book of the centre, the control books, and run F's stored rows of the single-axis cells of the same centre. It only filters, groups, counts and takes medians of those columns.
Every money number (S, month %, drawdown, win rate, positions, peak open notional) is the reducer's / the book's.
Under В-350 only (a), (e), (p) reject here; (b), (c), (d), (h) are labels (their flags are the reducer's, printed with the positions and money they would remove).
usage: joint_h.py <retune root> <run-H root with edge/, registered/, label/> <run-F root> <out dir>
"""
import csv, sys, collections

root, hr, fr, out = (a.rstrip("/") + "/" for a in sys.argv[1:5])
NAMES = ["B0", "E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8", "E9", "E11", "E12", "E13", "E14", "E16", "K1", "K2", "K3", "K4", "K5"]
GRID = ["E11", "E12", "E1", "K2", "K3"]
UNIT = {"E11": "known wicks to arm (count)", "E12": "arming window (min)", "E1": "burst window W (s)", "K2": "exit-memory factor f", "K3": "innovation clip (sigma)"}
MONTH = ["2026-10", "2026-11", "2026-12"]
MNAME = {"2026-10": "October", "2026-11": "November", "2026-12": "Dec 1-18"}
D0 = 10000.0
REJECT = "aep"  # В-350: the bars that still reject in this run
LABEL = "bcdh"  # the bars that only label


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


def book_stats(path, prefix):
    """positions of the 3 tune blocks per cell (median over the phases of the sum over the blocks) and the book rows by (cell, part, block)."""
    acc = collections.defaultdict(lambda: collections.defaultdict(int))
    rows = {}
    with open(path, encoding="utf-8") as f:
        f.readline()
        hdr = f.readline().rstrip("\n").split("\t")
        ic, ip, ib, in_ = hdr.index("cell"), hdr.index("part"), hdr.index("block"), hdr.index("n_pos")
        for ln in f:
            t = ln.rstrip("\n").split("\t")
            acc[prefix + t[ic]][t[ip]] += int(t[in_])
            rows[(prefix + t[ic], t[ip], t[ib])] = t
    return {k: med(list(v.values())) for k, v in acc.items()}, rows, hdr


scored = {n: {r["cell"]: r for r in rd(hr + n + "/cells-scored.tsv")} for n in ("registered", "label")}
cells = rd(hr + "edge/cells.tsv")
fin = collections.defaultdict(lambda: collections.defaultdict(list))
for r in rd(hr + "label/calmonth-finalists.tsv"):
    fin[r["cell"]][r["key"]].append(r)
pos, brow, bhdr = book_stats(hr + "edge/book.tsv", "edge:")
_, s2rows, s2hdr = book_stats(root + "s2/book.tsv", "s2:")
# the same fill set / the same book: the tuple of fp_in / fp_all over every (part, block) row of the cell
_ifp, _iall = bhdr.index("fp_in"), bhdr.index("fp_all")
_fi, _fa = collections.defaultdict(list), collections.defaultdict(list)
for (c, part, blk), t in sorted(brow.items()):
    _fi[c].append(t[_ifp])
    _fa[c].append(t[_iall])
FSET = {c: hash(tuple(v)) for c, v in _fi.items()}  # the fill set (entry side)
BOOK = {c: hash(tuple(v)) for c, v in _fa.items()}  # the whole book (entry + exit)
_, crow_, chdr = book_stats(root + "ctrl/book.tsv", "ctrl:")

rows_sorted = sorted(cells, key=lambda r: int(r["cell"]))
cen = rows_sorted[0]
CEN = "edge:" + cen["cell"]
PARENT = cen["group"].split(":", 1)[1]  # edge:s2:3916 -> s2:3916
grid = rows_sorted[1:]
info = {}
for r in grid:
    info["edge:" + r["cell"]] = {a: r["V_" + a] for a in GRID}

classes = collections.defaultdict(list)  # book class -> grid cells
for k in info:
    classes[BOOK[k]].append(k)
n_books, n_fsets = len(classes), len({FSET[k] for k in info})
P("# TK-1125 retune run H — the joint grid around `s2:3916` (tune months only, Feb – Jul unread)\n")
P(f"Cells {len(cells)} = 1 re-run of the centre + {len(grid)} grid cells ({len({r['canon'] for r in cells})} distinct base strings). Units in words; S = the reducer's score (SPEC § 6.2), % of D0 = 10 000 $ for the calendar block (October 31 d, November 30 d, Dec 1-18 18 d); "
  "month cell = positions · % of D0 · realised drawdown % of D0 · win rate % · longest loss run (median over the 4 phases). Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels.\n")
P(f"**Distinct results among the {len(info)} grid cells (измерено, the book's fingerprints `fp_in` / `fp_all` over every part and block): {n_fsets} distinct fill sets, {n_books} distinct books.** Two cells with the same book are one trial, not two.\n")
# which cells repeat: E11 = 1 at E12 4320 / 5760 against E11 = 0 at the same other axes
_key = lambda k: tuple(info[k][a] for a in ("E1", "K2", "K3"))
_e0 = {_key(k): k for k in info if info[k]["E11"] == "0"}
rep = []
for e12 in ("2880", "4320", "5760"):
    ks = [k for k in info if info[k]["E11"] == "1" and info[k]["E12"] == e12]
    eqb = sum(1 for k in ks if BOOK[k] == BOOK[_e0[_key(k)]])
    eqf = sum(1 for k in ks if FSET[k] == FSET[_e0[_key(k)]])
    rep.append([f"E11 = 1, E12 = {e12} min", len(ks), f"{eqf} of {len(ks)}", f"{eqb} of {len(ks)}"])
P("### Is E11 = 1 the same as E11 = 0 at a long arming window? (cells paired by the other three axes E1, K2, K3)\n")
table(["cells", "pairs", "same fill set as the E11 = 0 cell", "same book as the E11 = 0 cell"], rep)

# ---- 0. equality: the re-run centre against the stored stage-2 rows
P("## 0. Equality: the re-run centre cell against the stored stage-2 rows (all book columns except the cell id)\n")
n = same = 0
diff_cols = collections.Counter()
mx = {}
for (c, part, blk), t in brow.items():
    if c != CEN:
        continue
    o = s2rows.get((PARENT, part, blk))
    n += 1
    if o is None:
        diff_cols["missing"] += 1
        continue
    d = [bhdr[i] for i in range(1, len(bhdr)) if t[i] != o[i]]
    if not d:
        same += 1
    for x in d:
        diff_cols[x] += 1
        try:
            mx[x] = max(mx.get(x, 0.0), abs(float(t[bhdr.index(x)]) - float(o[bhdr.index(x)])))
        except ValueError:
            mx[x] = float("nan")
sa, sb = scored["registered"].get(CEN), scored["registered"].get(PARENT)
eq = [[CEN, PARENT, n, same, ", ".join(f"{k}: {v} rows, max abs diff {mx.get(k, 0):.2e}" for k, v in diff_cols.items()) or "none", sa["S"] if sa else "", sb["S"] if sb else ""]]
table(["re-run cell", "stored cell", "book rows (part x block)", "byte-equal rows", "differing columns", "S re-run", "S stored"], eq)
tsv("equality.tsv", ["rerun_cell", "stored_cell", "rows", "equal_rows", "differing_columns", "S_rerun", "S_stored"], eq)


def mrow(cell):
    o = []
    for key in MONTH:
        rs = fin.get(cell, {}).get(key, [])
        if not rs:
            o.append(["", "", "", "", "", ""])
            continue
        p = sorted(float(r["pct"]) for r in rs)
        lr = [float(r["loss_run"]) for r in rs]
        o.append([f"{med([float(r['positions']) for r in rs]):.0f}", f"{med(p):.2f}", f"{p[0]:.1f} … {p[-1]:.1f}",
                  f"{med([float(r['dd_pct']) for r in rs]):.2f}", f"{med([float(r['wr']) for r in rs]):.1f}", f"{med(lr):.0f} ({max(lr):.0f})"])
    return o


def mcompact(cell):
    return [f"{x[0]} · {x[1]} · {x[3]} · {x[4]} · {x[5].split(' ')[0]}" for x in mrow(cell)]


def peak_of(rows, cell):
    v = [float(t[bhdr.index("peak_open")]) for (c, part, blk), t in rows.items() if c == cell]
    return max(v) / D0 if v else float("nan")


def flags(r):
    return " ".join(x + "=" + r[x] for x in "abcdehp")


def failing(r, bars):
    return [b for b in bars if r[b] == "0"]


S = lambda k: float(scored["registered"][k]["S"])
peak = {k: peak_of(brow, k) for k in list(info) + [CEN]}
peak_c = {k: max([float(t[chdr.index("peak_open")]) for (c, part, blk), t in crow_.items() if c == k] or [float("nan")]) / D0 for k in ("ctrl:0", "ctrl:1")}

# ---- 1. admission under В-350
P("## 1. Which bars reject and which label (В-350), over the grid cells\n")
rej_cells = {k for k in info if failing(scored["registered"][k], REJECT)}
elig = [k for k in info if k not in rej_cells]
tot_pos = sum(pos.get(k, 0) for k in info)
tot_net = sum(float(scored["registered"][k]["net_usd"]) for k in info)
lrows = []
for bar, what, kind in [("a", "(a) net $ < 0 in a tune block of some phase (owner «not minus» per month; every phase / block is ours)", "REJECTS"),
                        ("e", "(e) peak open notional above D0 = 10 000 $ (his «без плеча», our value)", "REJECTS"),
                        ("p", "(p) a phase the header lists has no rows (structural)", "REJECTS"),
                        ("b", "(b) positions per 30 days < 100 in some tune block of some phase (ours)", "label"),
                        ("c", "(c) net $ without the 3 best coins < 0 (ours)", "label"),
                        ("d", "(d) end-of-tape exits too many: > 5 % of fills or > 10 % of |net| (levels ours, F10; MOVED to a label in this run)", "label"),
                        ("h", "(h) net $ per 1 000 $ of mean open notional < 0.9 x the live control's (ours)", "label")]:
    f = [k for k in info if scored["registered"][k][bar] == "0"]
    fp = sum(pos.get(k, 0) for k in f)
    fn = sum(float(scored["registered"][k]["net_usd"]) for k in f)
    lrows.append([what, kind, f"{len(f)} of {len(info)}", f"{fp:.0f} of {tot_pos:.0f}", f"{fn:,.0f} of {tot_net:,.0f}",
                  f"{max([S(k) for k in f], default=float('nan')):.2f}" if f else "—"])
table(["bar", "in this run", "cells failing", "positions in those cells (3 tune months, median phase)", "net $ in those cells (tune; alternatives, a size indicator)", "highest S among them"], lrows)
tsv("labels.tsv", ["bar", "in_this_run", "cells_failing", "positions", "net_usd", "highest_S"], lrows)
P(f"Rejected by (a) / (e) / (p): {len(rej_cells)} of {len(info)} cells; eligible for the top 10: {len(elig)}. Peak open notional over the grid cells, max over phases and blocks, as a share of D0: "
  f"min {min(peak[k] for k in info):.2f}, median {med([peak[k] for k in info]):.2f}, max {max(peak[k] for k in info):.2f}; cells above 1.00: {sum(1 for k in info if peak[k] > 1.0)}; "
  f"the centre {peak[CEN]:.2f}, ctrl:0 {peak_c['ctrl:0']:.2f}, ctrl:1 {peak_c['ctrl:1']:.2f}.\n")

# ---- 2. the top 10
P("## 2. Top 10 by S among the cells that pass (a), (e), (p), against the centre and both live controls\n")
by_s = sorted(elig, key=lambda k: (-S(k), info[k]["E11"] != "0", int(k.split(":")[1])))
lit10 = by_s[:10]
# one row per distinct book (the first cell of a book in S order; E11 = 0 first); the equal cells are listed in the last column
top, seen = [], set()
for k in by_s:
    if BOOK[k] in seen:
        continue
    seen.add(BOOK[k])
    top.append(k)
    if len(top) == 10:
        break
same_as = {k: [x for x in classes[BOOK[k]] if x != k] for k in top}
sc = scored["registered"]
P(f"The literal first 10 cells by S are {len({BOOK[k] for k in lit10})} distinct books (equal cells repeat the same trade list), so the table gives the **top 10 distinct books**; the cells that repeat a row are named in its last column "
  f"(E11 · E12 of the equal cells; ids in `cells-joint-scored.tsv`).\n")


def line(label, k, vals):
    r = sc[k]
    lab = failing(r, LABEL)
    return [label] + vals + [fnum(r["S"]), r["min_block"].split()[0], f"{float(r['band_hi']) - float(r['band_lo']):.2f}", f"{pos.get(k, 0):.0f}" if k in pos else "", fnum(r["net_usd"], 0),
            fnum(r["pos30_min"], 0)] + mcompact(k) + [("(" + ") (".join(lab) + ")") if lab else "none", f"{(peak.get(k, peak_c.get(k, float('nan')))):.2f}"]


head = ["rank", "E11 (wicks)", "E12 (min)", "E1 (s)", "K2 (f)", "K3 (sigma)", "S", "lowest block", "phase band of it, %", "positions (3 tune months)", "net $ (tune)", "pos/30d min",
        "October", "November", "Dec 1-18", "labels failing", "peak open / D0", "equal cells (E11·E12)"]
trows = []
for i, k in enumerate(top, 1):
    v = info[k]
    trows.append(line(str(i), k, [v["E11"], v["E12"], v["E1"], v["K2"], v["K3"]]) + [", ".join(f"{info[x]['E11']}·{info[x]['E12']}" for x in same_as[k]) or "—"])
cv = [cen["V_E11"], cen["V_E12"], cen["V_E1"], cen["V_K2"], cen["V_K3"]]
trows.append(line("centre `s2:3916` (re-run)", CEN, cv) + ["—"])
trows.append(line("ctrl:0 (live R3)", "ctrl:0", ["—"] * 5) + ["—"])
trows.append(line("ctrl:1 (live R2)", "ctrl:1", ["—"] * 5) + ["—"])
table(head, trows)
tsv("top10.tsv", head, [[x for x in r] for r in trows])

# the three months of each of the top 10 in full (band, drawdown, win rate, loss run)
P("### The calendar months of the top 10 in full (% of D0 with the min … max over the 4 phases; dd = realised drawdown % of D0; wr = win rate %; loss run = longest run of losing positions, median (max))\n")
mh = ["cell", "E11 · E12 · E1 · K2 · K3"]
for key in MONTH:
    mh += [f"{MNAME[key]} positions", f"{MNAME[key]} % of D0 (band)", "dd %", "wr %", "loss run"]
mrows = []
for tag, k in [(str(i), k) for i, k in enumerate(top, 1)] + [("centre", CEN), ("ctrl:0", "ctrl:0"), ("ctrl:1", "ctrl:1")]:
    lab = "·".join([info[k][a] for a in ("E11", "E12", "E1", "K2", "K3")]) if k in info else ("·".join(cv) if k == CEN else "live")
    r = [tag, lab]
    for m in mrow(k):
        r += [m[0], f"{m[1]} ({m[2]})", m[3], m[4], m[5]]
    mrows.append(r)
table(mh, mrows)
tsv("months-top10.tsv", mh, mrows)

# ---- 3. edge of the new ranges
P("## 3. Does the best sit at an edge of the new ranges?\n")
ranges = {a: sorted({float(info[k][a]) for k in info}) for a in GRID}
erows = []
for a in GRID:
    lo, hi = ranges[a][0], ranges[a][-1]

    def where(k):
        v = float(info[k][a])
        return "low edge" if v == lo else ("high edge" if v == hi else "interior")

    best = top[0]
    cnt = collections.Counter(where(k) for k in top)
    erows.append([a + " — " + UNIT[a], " … ".join(f"{x:g}" for x in (lo, hi)) + f" ({len(ranges[a])} levels)", info[best][a], where(best),
                  ", ".join(f"{c} {w}" for w, c in sorted(cnt.items())), ", ".join(sorted({info[k][a] for k in top}, key=float))])
table(["axis", "range of this grid (low … high)", "level of the best cell", "the best cell sits at", "top 10: levels at edge / interior", "levels present in the top 10"], erows)
tsv("edges.tsv", ["axis", "range", "best_level", "best_sits", "top10_edge_interior", "levels_in_top10"], erows)

# run F's best single-axis cell at the same centre (stored rows; S as stored)
_fcells = rd(fr + "edge/cells.tsv")
_fsc = {r["cell"]: r for r in rd(fr + "registered/cells-scored.tsv")}
_fcen = next(r for r in sorted(_fcells, key=lambda r: int(r["cell"])) if r["group"] == cen["group"])
F_BEST = max(float(_fsc["edge:" + r["cell"]]["S"]) for r in _fcells if r["group"] == cen["group"] and r["cell"] != _fcen["cell"] and "edge:" + r["cell"] in _fsc)

# ---- 4. main effects: S by level (eligible cells)
P("## 4. S by level of each axis (eligible cells; median and best S, number of cells and distinct books; E12 only over E11 = 1)\n")
mrows4 = []
lv_tsv = []
for a in GRID:
    for v in sorted({info[k][a] for k in info}, key=float):
        ks = [k for k in elig if info[k][a] == v and not (a == "E12" and info[k]["E11"] == "0")]
        if not ks:
            continue
        ss = sorted(S(k) for k in ks)
        b = max(ks, key=S)
        mrows4.append([a, v, len(ks), len({BOOK[k] for k in ks}), f"{med(ss):.2f}", f"{ss[-1]:.2f}", b.split(":")[1], sum(1 for k in ks if S(k) > F_BEST)])
        lv_tsv.append(mrows4[-1])
table(["axis", "level", "eligible cells", "distinct books", "median S", "best S", "best cell id", f"cells with S above run F's best single ({F_BEST:.2f})"], mrows4)
tsv("levels.tsv", ["axis", "level", "cells", "distinct_books", "median_S", "best_S", "best_cell", "cells_above_F_best_single"], lv_tsv)
P("### E11 x E12 (E12 is inert at E11 = 0, so E11 = 0 has one row)\n")
xr = []
for e11 in ("0", "1"):
    for e12 in sorted({info[k]["E12"] for k in info if info[k]["E11"] == e11}, key=float):
        ks = [k for k in elig if info[k]["E11"] == e11 and info[k]["E12"] == e12]
        if ks:
            ss = sorted(S(k) for k in ks)
            xr.append([e11, e12 if e11 == "1" else f"{e12} (inert, the centre's)", len(ks), len({BOOK[k] for k in ks}), f"{med(ss):.2f}", f"{ss[-1]:.2f}"])
table(["E11", "E12 (min)", "eligible cells", "distinct books", "median S", "best S"], xr)

# ---- 5. against the single-axis cells of run F at the same centre
P("## 5. Does the combination add? Run F's single-axis cells at the same centre against the best grid cell\n")
fcells = rd(fr + "edge/cells.tsv")
fsc = {r["cell"]: r for r in rd(fr + "registered/cells-scored.tsv")}
fcen = next(r for r in sorted(fcells, key=lambda r: int(r["cell"])) if r["group"] == cen["group"])
f_rows = []
fbest = None
for r in sorted(fcells, key=lambda r: int(r["cell"])):
    if r["group"] != cen["group"] or r["cell"] == fcen["cell"]:
        continue
    mv = [(a, r["V_" + a]) for a in NAMES if r["V_" + a] != fcen["V_" + a]]
    k = "edge:" + r["cell"]
    if k not in fsc or len(mv) != 1:
        continue
    s_ = float(fsc[k]["S"])
    f_rows.append((s_, mv[0], fsc[k]))
f_rows.sort(key=lambda x: -x[0])
fr_rows = []
for s_, (a, v), row in f_rows[:6]:
    fr_rows.append([f"{a} = {v}", fnum(s_), row["min_block"].split()[0], f"{float(row['band_hi']) - float(row['band_lo']):.2f}", fnum(row["net_usd"], 0), fnum(row["pos30_min"], 0)])
fr_rows.append(["centre (run F re-run)", fnum(fsc["edge:" + fcen["cell"]]["S"]), fsc["edge:" + fcen["cell"]]["min_block"].split()[0], "", "", ""])
table(["run F single-axis cell at `s2:3916`", "S", "lowest block", "phase band, %", "net $ (tune)", "pos/30d min"], fr_rows)
b0 = top[0]
fs0 = f_rows[0][0] if f_rows else float("nan")
band_b = float(sc[b0]["band_hi"]) - float(sc[b0]["band_lo"])
band_f = float(f_rows[0][2]["band_hi"]) - float(f_rows[0][2]["band_lo"]) if f_rows else float("nan")
gain = S(b0) - fs0
P(f"Best grid cell S {S(b0):.2f} against run F's best single-axis cell S {fs0:.2f} ({f_rows[0][1][0]} = {f_rows[0][1][1]}): difference {gain:+.2f}; phase band of the lowest block {band_b:.2f} (grid) / {band_f:.2f} (run F); "
  f"rule written before the numbers: «the combination adds» = the difference above the larger band → **{'yes' if gain > max(band_b, band_f) else 'no'}** (a label, not a verdict). "
  f"Grid cells with S above the centre's {S(CEN):.2f}: {sum(1 for k in info if S(k) > S(CEN))} of {len(info)}; above run F's best single {fs0:.2f}: {sum(1 for k in info if S(k) > fs0)} of {len(info)}; S over the grid: "
  f"min {min(S(k) for k in info):.2f}, median {med([S(k) for k in info]):.2f}, max {max(S(k) for k in info):.2f}.\n")

# ---- 6. where the gain sits: the lowest block, the 3 best coins
P("## 6. Where the gain sits: the lowest block of the centre, the top 10 against the centre (3 best coins of the block taken out; median phase)\n")
BLK = {"October": "2026-10", "November": "2026-11", "December": "2026-12"}


def blk_vals(cell, blk, cols):
    vs = [[float(t[bhdr.index(c)]) for c in cols] for (cc, part, b), t in brow.items() if cc == cell and b == blk]
    return [med([v[i] for v in vs]) for i in range(len(cols))]


cb = BLK[sc[CEN]["min_block"].split()[0]]
cn = blk_vals(CEN, cb, ["n_pos", "net", "no_top3"])
crows = [["centre", cb, f"{cn[0]:.0f}", f"{cn[1]:,.0f}", f"{cn[2]:,.0f}", f"{100 * (cn[1] - cn[2]) / max(cn[1], 1e-9):.0f}"]]
for i, k in enumerate(top, 1):
    n_ = blk_vals(k, cb, ["n_pos", "net", "no_top3"])
    crows.append([f"{i}: " + "·".join(info[k][a] for a in ("E11", "E12", "E1", "K2", "K3")), cb, f"{n_[0]:.0f}", f"{n_[1]:,.0f}", f"{n_[2]:,.0f}", f"{100 * (n_[1] - n_[2]) / max(n_[1], 1e-9):.0f}"])
table(["cell (E11·E12·E1·K2·K3)", "block", "positions", "net $", "net $ without the 3 best coins", "share of net held by the 3 best coins, %"], crows)

# ---- 6b. (d) and (h) labels of the top 10 books: what the end-of-tape exits and the exposure ratio are
P("## 6b. The labels (d) and (h) of the top 10 books: end-of-tape exits and money per open notional (3 tune months, median phase; the live control's guard for (h) is 0.9 x its median)\n")


def book_sums(cell, cols):
    per = collections.defaultdict(lambda: [0.0] * len(cols))
    for (c, part, blk), t in brow.items():
        if c == cell:
            for i, col in enumerate(cols):
                per[part][i] += float(t[bhdr.index(col)])
    return [med([v[i] for v in per.values()]) for i in range(len(cols))]


dh = []
for i, k in enumerate(top, 1):
    nf, ne, net, en = book_sums(k, ["n_fills", "n_end", "net", "end_net"])
    r = sc[k]
    dh.append([i, "·".join(info[k][a] for a in ("E11", "E12", "E1", "K2", "K3")), f"{nf:.0f}", f"{ne:.0f}", f"{100 * ne / max(nf, 1):.1f}", f"{net:,.0f}", f"{en:,.0f}",
               f"{100 * abs(en) / max(abs(net), 1e-9):.1f}", f"{float(r['ratio_per_k_open']):,.0f}", ("(d)" if r["d"] == "0" else "") + ("(h)" if r["h"] == "0" else "")])
for k in ("ctrl:0", "ctrl:1"):
    r = sc[k]
    dh.append([k, "live", "", "", "", "", "", "", f"{float(r['ratio_per_k_open']):,.0f}", ""])
r = sc[CEN]
nf, ne, net, en = book_sums(CEN, ["n_fills", "n_end", "net", "end_net"])
dh.append(["centre", "·".join(cv), f"{nf:.0f}", f"{ne:.0f}", f"{100 * ne / max(nf, 1):.1f}", f"{net:,.0f}", f"{en:,.0f}", f"{100 * abs(en) / max(abs(net), 1e-9):.1f}", f"{float(r['ratio_per_k_open']):,.0f}", ""])
table(["rank", "E11·E12·E1·K2·K3", "fills", "end-of-tape exits", "% of fills", "net $", "net $ of the end-of-tape exits", "% of |net|", "net $ per 1 000 $ of mean open notional", "labels (d) (h)"], dh)
tsv("labels-d-h-top10.tsv", ["rank", "cell", "fills", "n_end", "pct_fills", "net", "end_net", "pct_abs_net", "net_per_k_open", "labels"], dh)

# ---- 7. the cells that fail a rejecting bar
P("## 7. Grid cells that fail a rejecting bar (a), (e), (p) (registered reading of the flags)\n")
frows = []
for k in sorted(info, key=lambda k: -S(k)):
    r = sc[k]
    f = failing(r, REJECT)
    if f:
        frows.append(["·".join(info[k][a] for a in ("E11", "E12", "E1", "K2", "K3")), "".join(f), fnum(r["S"]), f"{pos.get(k, 0):.0f}", fnum(r["pos30_min"], 0), fnum(r["net_usd"], 0), k.split(":")[1]])
if frows:
    table(["cell (E11·E12·E1·K2·K3)", "failing bars", "S", "positions", "pos/30d min", "net $ (tune)", "cell id"], frows)
else:
    P("None: 0 of %d grid cells fail (a), (e) or (p); the labelled cells are in § 1 and § 6b, every cell with its flags in `cells-joint-scored.tsv`.\n" % len(info))

# ---- 8. the full table of all cells
allrows = []
for k in sorted(info, key=lambda k: -S(k)):
    r = sc[k]
    allrows.append([k.split(":")[1]] + [info[k][a] for a in GRID] + [r["S"], r["min_block"], f"{pos.get(k, 0):.0f}", r["net_usd"], r["pos30_min"], flags(r), f"{peak[k]:.3f}", scored["label"][k]["admitted"], r["admitted"]]
                   + [x for m in mrow(k) for x in m[:1] + m[1:2] + m[3:6]])
tsv("cells-joint-scored.tsv", ["cell"] + GRID + ["S", "lowest_block", "positions_tune_median_phase", "net_usd_tune", "pos30_min", "flags(1=pass)", "peak_open_over_D0", "admitted_label", "admitted_registered"]
    + [f"{MNAME[k]}_{x}" for k in MONTH for x in ("positions", "pct", "dd_pct", "wr", "loss_run")], allrows)

with open(out + "run-h.md", "w", encoding="utf-8") as f:
    f.write("\n".join(md) + "\n")
print("ok", out, len(info), "grid cells,", len(elig), "eligible")
