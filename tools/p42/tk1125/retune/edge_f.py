#!/usr/bin/env python3
"""TK-1125 retune run F: glue over the reducer's STORED columns (no engine run, no money computed here).

Reads the edge stage (`edge/cells.tsv`, `edge/book.tsv`), the reducer's two readings of bar (b) (`registered/`, `label/`, see run_f.sh) and the stage-2 books of the three centres.
It only filters, groups, counts and takes medians of those columns. Every money number (S, month %, drawdown, win rate, positions) is the reducer's / the book's.
usage: edge_f.py <retune root> <run-F root with edge/, registered/, label/> <out dir>
"""
import csv, sys, collections

root, fr, out = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/", sys.argv[3].rstrip("/") + "/"
NAMES = ["B0", "E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8", "E9", "E11", "E12", "E13", "E14", "E16", "K1", "K2", "K3", "K4", "K5"]
UNIT = {
    "E1": "burst window W, seconds", "E6": "ladder scale (a factor on every rung multiple)", "E11": "known wicks needed to arm (count)",
    "E12": "arming window, minutes", "K2": "factor f on the exit-centre gain (memory 1/(f·kg) seconds, f = 1 is the base's own centre)",
    "K3": "innovation clip, in sigma", "K4": "sigma window NW, seconds", "K5": "sigma floor, share of the price",
}
ORDER = ["E1", "E11", "E12", "K2", "K3", "K4", "K5", "E6"]
MONTH = ["2026-10", "2026-11", "2026-12"]
MNAME = {"2026-10": "October", "2026-11": "November", "2026-12": "Dec 1-18"}
READ = ["registered", "label"]


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        rows = [ln for ln in f if not ln.startswith("#")]
    return list(csv.DictReader(rows, delimiter="\t"))


def med(v):
    v = sorted(v)
    n = len(v)
    return v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2


def vtxt(ax, v):
    if ax == "K5":
        return f"{v} ({float(v) * 100:g} % of the price)"
    if ax == "K2":
        return f"f = {v}"
    unit = {"E1": " s", "E12": " min", "K4": " s", "K3": " sigma", "E6": " x", "E11": " wicks"}.get(ax, "")
    return f"{v}{unit}"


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


scored = {n: {r["cell"]: r for r in rd(fr + n + "/cells-scored.tsv")} for n in READ}
cells = rd(fr + "edge/cells.tsv")
fin = collections.defaultdict(lambda: collections.defaultdict(list))
for r in rd(fr + "label/calmonth-finalists.tsv"):
    fin[r["cell"]][r["key"]].append(r)


def book_stats(path, prefix):
    """positions of the 3 tune blocks per cell: median over the phases of the sum over the blocks; the book rows by (cell, part, block)."""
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


pos, brow, bhdr = book_stats(fr + "edge/book.tsv", "edge:")
_, s2rows, s2hdr = book_stats(root + "s2/book.tsv", "s2:")

# ---- the cells: centre row of each group, moved axes
groups = collections.OrderedDict()
for r in cells:
    groups.setdefault(r["group"], []).append(r)
info = {}  # edge cell key -> dict
for g, rs in groups.items():
    rs = sorted(rs, key=lambda r: int(r["cell"]))
    cen = rs[0]
    parent = g.split(":", 1)[1]  # edge:s2:3916 -> s2:3916
    for r in rs:
        moved = [(a, r["V_" + a]) for a in NAMES if r["V_" + a] != cen["V_" + a]]
        info["edge:" + r["cell"]] = {"group": g, "parent": parent, "centre": "edge:" + cen["cell"], "moved": moved, "row": r}
CENTRES = [("edge:" + sorted(rs, key=lambda r: int(r["cell"]))[0]["cell"], g.split(":", 1)[1]) for g, rs in groups.items()]

P("# TK-1125 retune run F — the edge levels around the three centres (tune months only, Feb – Jul unread)\n")
P(f"Cells {len(cells)} = {len(groups)} centres x (1 re-run of the centre + {(len(cells) - len(groups)) // max(len(groups), 1)} edge cells). Units in words; S = the reducer's score, % of D0 = 10 000 $ per 30 days (Dec 1-18: its own 18 days, % of D0 for the block); month cell = positions · % of D0 · dd % of D0 · win rate % · longest loss run (median over the 4 phases).\n")

# ---- 0. equality: the re-run centre cells against the stored stage-2 rows
P("## 0. Equality: the re-run centre cell against the stored stage-2 rows (all book columns except the cell id)\n")
eq_rows = []
for ek, parent in CENTRES:
    n = same = 0
    diff_cols = collections.Counter()
    mx = {}
    for (c, part, blk), t in brow.items():
        if c != ek:
            continue
        o = s2rows.get((parent, part, blk))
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
    sa, sb = scored["registered"].get(ek), scored["registered"].get(parent)
    eq_rows.append([ek, parent, n, same, ", ".join(f"{k}: {v} rows, max abs diff {mx.get(k, 0):.2e}" for k, v in diff_cols.items()) or "none", sa["S"] if sa else "", sb["S"] if sb else ""])
table(["edge cell", "stored cell", "book rows (part x block)", "byte-equal rows", "differing columns", "S edge", "S stored"], eq_rows)
tsv("equality.tsv", ["edge_cell", "stored_cell", "rows", "equal_rows", "differing_columns", "S_edge", "S_stored"], eq_rows)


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
    m = mrow(cell)
    return [f"{x[0]} · {x[1]} · {x[3]} · {x[4]} · {x[5].split(' ')[0]}" for x in m]


def fnum(x, d=2):
    try:
        return f"{float(x):.{d}f}"
    except (TypeError, ValueError):
        return str(x)


FLAGS = "abcdehp"


def flags(r):
    return " ".join(x + "=" + r[x] for x in FLAGS)


def failing(r, bars):
    return [b for b in bars if r[b] == "0"]


# ---- 1. per axis
allrows = []
verdicts = []
info_best = {}
for ax in ORDER:
    P(f"## {ax} — {UNIT[ax]}\n")
    head = ["centre", "value", "where the value sits", "S", "dS vs centre", "lowest block", "positions (3 tune months)", "net $ (tune)", "pos/30d min",
            "October", "November", "Dec 1-18", "(b) (c) (h) would remove", "(a) (d) (e) reject"]
    rows = []
    per_centre = []
    for ek, parent in CENTRES:
        cen = scored["registered"][ek]
        cr = info[ek]["row"]
        list_levels = {"E1": "5…120", "E11": "1…3", "E12": "360…2880", "K2": "0.5…2", "K3": "2.5…6", "K4": "600…3600", "K5": "0.0001…0.0004", "E6": "0.5…2"}[ax]
        own = cr["V_" + ax]
        rows.append([parent + " (centre)", vtxt(ax, own), f"stage-1 list {list_levels}", fnum(cen["S"]), "—", cen["min_block"], f"{pos.get(ek, 0):.0f}", fnum(cen["net_usd"], 0),
                     fnum(cen["pos30_min"], 0)] + mcompact(ek) + ["—", "—"])
        best = None
        gains = []
        for k, v in info.items():
            if v["centre"] != ek or len(v["moved"]) != 1 or v["moved"][0][0] != ax:
                continue
            r = scored["registered"][k]
            lab = failing(r, "bch")
            rej = failing(r, "ade")
            d = float(r["S"]) - float(cen["S"])
            gains.append((float(r["S"]), v["moved"][0][1], d))
            rows.append([parent, vtxt(ax, v["moved"][0][1]), "beyond the list" if True else "", fnum(r["S"]), f"{d:+.2f}", r["min_block"], f"{pos.get(k, 0):.0f}", fnum(r["net_usd"], 0),
                         fnum(r["pos30_min"], 0)] + mcompact(k) + [("(" + ") (".join(lab) + ")") if lab else "none", ("(" + ") (".join(rej) + ")") if rej else "none"])
            allrows.append([parent, ax, v["moved"][0][1], r["S"], f"{d:.4f}", r["min_block"], f"{pos.get(k, 0):.0f}", r["net_usd"], r["pos30_min"], flags(r),
                            scored["label"][k]["admitted"], r["admitted"]] + [x for m in mrow(k) for x in m[:1] + m[1:2] + m[3:6]])
        best = max(gains) if gains else None
        per_centre.append((parent, float(cen["S"]), own, best, gains, float(cen["band_hi"]) - float(cen["band_lo"])))
        info_best[(ax, parent)] = (best, gains)
    table(head, rows)
    ups = [(p, b) for p, s, o, b, g, w in per_centre if b and b[2] > 0]
    verdicts.append([ax, UNIT[ax], len(per_centre), len(ups), ";".join(f"{p}:{b[1]}:{b[2]:+.2f}" for p, s, o, b, g, w in per_centre if b),
                     ";".join(f"{p}:{w:.2f}" for p, s, o, b, g, w in per_centre)])

tsv("cells-edge-scored.tsv", ["centre", "axis", "value", "S", "dS_vs_centre", "lowest_block", "positions_tune_median_phase", "net_usd_tune", "pos30_min", "flags_registered(1=pass)",
                              "admitted_label", "admitted_registered"] + [f"{MNAME[k]}_{x}" for k in MONTH for x in ("positions", "pct", "dd_pct", "wr", "loss_run")], allrows)

# ---- 2. does the best value move past the old end
P("## Does the best value move past the old end (label, not a verdict)\n")
P("Rule (ours, written before the numbers): per centre the best new level of the axis by S. «beats» = its S is above the centre's own S; «clears the band» = the gain is above the centre's phase band of its lowest block "
  "(band hi − lo of the month % over the 4 phases), the only noise yardstick the book has for one cell. Word: «yes» = beats in 3 of 3 AND clears in 3 of 3; «inside the band» = beats in 3 of 3, clears in fewer; «partly» = beats in 1 – 2 of 3; «no» = 0 of 3. "
  "The three centres are one lattice cluster (L-1043), so 3 of 3 is one finding with three names. «top of the new range» = the best level is the largest (or smallest) tested, so the new end may be an edge again.\n")
vrows = []
for ax, unit, n, k, best, band in verdicts:
    cl = 0
    top = []
    for ek, parent in CENTRES:
        b, gains = info_best[(ax, parent)]
        w = float(band.split(parent + ":")[1].split(";")[0])
        if b and b[2] > w:
            cl += 1
        if len(gains) > 1:
            vals = sorted(float(g[1]) for g in gains)
            top.append("yes" if float(b[1]) in (vals[0], vals[-1]) else "no")
        else:
            top.append("one level")
    word = "yes" if (k == n and cl == n) else ("inside the band" if k == n else ("partly" if k else "no"))
    vrows.append([ax, unit, f"{k} of {n}", f"{cl} of {n}", word, ", ".join(sorted(set(top))), best.replace(";", " · "), band.replace(";", " · ")])
table(["axis", "unit", "beats the centre", "clears the band", "moves past the old end", "best level at the top of the new range", "best new level: centre : value : dS", "centre's band, %"], vrows)
tsv("moves.tsv", ["axis", "unit", "beats", "clears_band", "word", "best_at_top_of_new_range", "best_new_level", "band"], vrows)

# ---- 3. the pair E1 x E11
P("## Pair E1 (burst window, seconds) x E11 (known wicks needed to arm = 0), at the new ends\n")
prow = []
for ek, parent in CENTRES:
    cen = scored["registered"][ek]
    for k, v in info.items():
        if v["centre"] != ek:
            continue
        mv = dict(v["moved"])
        if set(mv) == {"E1", "E11"}:
            r = scored["registered"][k]
            prow.append([parent, mv["E1"], mv["E11"], fnum(r["S"]), f"{float(r['S']) - float(cen['S']):+.2f}", r["min_block"], f"{pos.get(k, 0):.0f}", fnum(r["net_usd"], 0)] + mcompact(k))
table(["centre", "E1 (s)", "E11 (wicks)", "S", "dS vs centre", "lowest block", "positions", "net $ (tune)", "October", "November", "Dec 1-18"], prow)

# ---- 4. labels (b), (c), (h) and the rejecting bars (a), (d), (e), over the new cells
P("## What the labels (b), (c), (h) would have removed (registered reading of the bars; a cell is removed whole; positions = the 3 tune months, median phase; net $ = the reducer's tune net, the cells are alternatives, so the sum is a size indicator only)\n")
new = [k for k, v in info.items() if v["moved"]]
tot_pos = sum(pos.get(k, 0) for k in new)
tot_net = sum(float(scored["registered"][k]["net_usd"]) for k in new)
lrows = []
for bar, what in [("b", "(b) positions per 30 days in every tune block of every phase < 100 (ours; a label under В-350)"),
                  ("c", "(c) net $ without the 3 best coins < 0 (ours; a label under В-350)"),
                  ("h", "(h) net $ per 1 000 $ of mean open notional < 0.9 x the live control's (ours; a label under В-350)"),
                  ("a", "(a) net $ < 0 in a tune block of some phase (rejects as registered)"),
                  ("d", "(d) end-of-tape exits too many (ours F10 levels; rejects as registered)"),
                  ("e", "(e) peak open notional above D0 = 10 000 $ (his «без плеча» rule, our value; rejects as registered)")]:
    f = [k for k in new if scored["registered"][k][bar] == "0"]
    fp = sum(pos.get(k, 0) for k in f)
    fn = sum(float(scored["registered"][k]["net_usd"]) for k in f)
    lrows.append([what, f"{len(f)} of {len(new)}", f"{fp:.0f} of {tot_pos:.0f}", f"{fn:,.0f} of {tot_net:,.0f}", ", ".join(k.split(":")[1] for k in f) or "—"])
table(["bar", "cells failing", "positions in those cells", "net $ in those cells", "edge cell ids"], lrows)
tsv("labels.tsv", ["bar", "cells_failing", "positions", "net_usd", "ids"], lrows)
rows = []
for k in new:
    r = scored["registered"][k]
    f = failing(r, "abcdehp")
    if f:
        v = info[k]
        rows.append([info[k]["parent"], "+".join(f"{a}={x}" for a, x in v["moved"]), "".join(f), fnum(r["S"]), f"{pos.get(k, 0):.0f}", fnum(r["pos30_min"], 0), fnum(r["net_usd"], 0), k.split(":")[1]])
P("### The cells that fail at least one bar (registered reading)\n")
table(["centre", "moved", "failing bars", "S", "positions", "pos/30d min", "net $ (tune)", "edge cell"], rows)

# ---- 4b. the cells refused by (d): how much of their fills / net is an end-of-tape exit (the book's n_end / end_net; median over phases of the sum over the 3 blocks)
def book_sums(cell, cols):
    per = collections.defaultdict(lambda: [0.0] * len(cols))
    for (c, part, blk), t in brow.items():
        if c == cell:
            for i, col in enumerate(cols):
                per[part][i] += float(t[bhdr.index(col)])
    return [med([v[i] for v in per.values()]) for i in range(len(cols))]


drows = []
for k in new:
    if scored["registered"][k]["d"] == "0":
        nf, ne, net, en = book_sums(k, ["n_fills", "n_end", "net", "end_net"])
        drows.append([info[k]["parent"], "+".join(f"{a}={x}" for a, x in info[k]["moved"]), k.split(":")[1], f"{nf:.0f}", f"{ne:.0f}", f"{100 * ne / max(nf, 1):.1f}",
                      f"{net:,.0f}", f"{en:,.0f}", f"{100 * abs(en) / max(abs(net), 1e-9):.1f}"])
P("### The cells refused by (d) (rejects as registered): end-of-tape exits in them (3 tune months, median phase)\n")
table(["centre", "moved", "edge cell", "fills", "end-of-tape exits", "% of fills", "net $", "net $ of end-of-tape exits", "% of |net|"], drows)

# ---- 4c. where the gain sits: the lowest block of the centre (November), the best three coins (book columns `net`, `no_top3`; median over phases)
BLK = {"October": "2026-10", "November": "2026-11", "December": "2026-12"}


def blk_vals(cell, blk, cols):
    vs = [[float(t[bhdr.index(c)]) for c in cols] for (cc, part, b), t in brow.items() if cc == cell and b == blk]
    return [med([v[i] for v in vs]) for i in range(len(cols))]


crow = []
for ek, parent in CENTRES:
    cb = BLK[scored["registered"][ek]["min_block"].split()[0]]
    cn = blk_vals(ek, cb, ["n_pos", "net", "no_top3"])
    crow.append([parent + " (centre)", "—", cb, f"{cn[0]:.0f}", f"{cn[1]:,.0f}", f"{cn[2]:,.0f}", f"{100 * (cn[1] - cn[2]) / max(cn[1], 1e-9):.0f}", "—", "—", "—"])
    for k, v in info.items():
        if v["centre"] != ek or not v["moved"]:
            continue
        r = scored["registered"][k]
        if float(r["S"]) <= float(scored["registered"][ek]["S"]):
            continue
        n = blk_vals(k, cb, ["n_pos", "net", "no_top3"])
        crow.append([parent, "+".join(f"{a}={x}" for a, x in v["moved"]), cb, f"{n[0]:.0f}", f"{n[1]:,.0f}", f"{n[2]:,.0f}", f"{100 * (n[1] - n[2]) / max(n[1], 1e-9):.0f}",
                     f"{n[0] - cn[0]:+.0f}", f"{n[1] - cn[1]:+,.0f}", f"{n[2] - cn[2]:+,.0f}"])
P("## Where the gain sits: the centre's lowest block, cells with S above their centre's (3 best coins of the block taken out; median phase)\n")
table(["centre", "moved", "block", "positions", "net $", "net $ without the 3 best coins", "share of net held by the 3 best coins, %", "d positions", "d net $", "d net $ without the 3 best coins"], crow)

# ---- 5. admission summary and S of all new cells
adm = {n: sum(1 for k in new if scored[n][k]["admitted"] == "1") for n in READ}
P(f"Admitted: registered reading {adm['registered']} of {len(new)} new cells, label reading {adm['label']} of {len(new)}.\n")

with open(out + "run-f.md", "w", encoding="utf-8") as f:
    f.write("\n".join(md) + "\n")
print("ok", out, len(new), "new cells")
