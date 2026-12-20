#!/usr/bin/env python3
"""TK-1125 retune run J, step 3: glue over the reducer's STORED columns (no engine run, no money computed here except the sums the amendment L-1049 names).

Reads run J's stage `edge` (`cells.tsv`, `book.tsv`), the reducer's reading (`registered/`, `label/`) and run I's stored rows (cells 0 and 32 re-run run I's `edge:36` and `edge:0`; compared column by column).
Per cell: S, the month % of D0 = 10 000 $ and of the book's OWN peak open notional, S_own = S x D0 / peak open (S is linear in the month %; recomputed from `book.tsv` here as a check), the realised drawdown per
calendar month from 0. It picks the books for the marks pass (top 5 distinct by S among the cells that pass (a), (e), (p); the best S_own; run H's best = cell 32). Under В-350 only (a), (e), (p) reject.
usage: edge_j.py <run-J root> <run-I root> <out dir>
"""
import csv, sys, collections, statistics as st

rj, ri, out = (a.rstrip("/") + "/" for a in sys.argv[1:4])
AXES = ["E6", "E1", "K2", "K3"]
MONTH = ["2026-10", "2026-11", "2026-12"]
MNAME = {"2026-10": "October", "2026-11": "November", "2026-12": "Dec 1-18"}
D0 = 10000.0
H_BEST = "edge:32"  # run H's best book (E6 0.5): row 32
I_BEST = "edge:0"   # run I's best book re-run (E6 0.25): row 0
md = []


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        rows = [ln for ln in f if not ln.startswith("#")]
    return list(csv.DictReader(rows, delimiter="\t"))


def med(v):
    return st.median(v) if v else float("nan")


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


def book(path):
    rows = collections.OrderedDict()
    with open(path, encoding="utf-8") as f:
        f.readline()
        hdr = f.readline().rstrip("\n").split("\t")
        for ln in f:
            t = ln.rstrip("\n").split("\t")
            rows[("edge:" + t[0], t[1], t[2])] = t
    return rows, hdr


cells = rd(rj + "edge/cells.tsv")
brow, bhdr = book(rj + "edge/book.tsv")
sc = {r["cell"]: r for r in rd(rj + "registered/cells-scored.tsv")}
lsc = {r["cell"]: r for r in rd(rj + "label/cells-scored.tsv")}
info = {"edge:" + r["cell"]: {a: r["V_" + a] for a in AXES + ["K4", "E11", "E9"]} for r in cells}
ks = list(info)
col = lambda t, n: t[bhdr.index(n)]
parts = sorted({p for (_, p, _) in brow})
days = {b: int(col(t, "days")) for (c, p, b), t in brow.items() if c == ks[0] and p == parts[0]}


def rows_of(k):
    return {(p, b): t for (c, p, b), t in brow.items() if c == k}


peak, pos_med, net_by, dd_by, pct_by, fpall = {}, {}, {}, {}, {}, {}
for k in ks:
    r = rows_of(k)
    peak[k] = max(float(col(t, "peak_open")) for t in r.values())
    pos_med[k] = med([sum(int(col(r[(p, b)], "n_pos")) for b in MONTH) for p in parts])
    net_by[k] = {(p, b): float(col(t, "net")) for (p, b), t in r.items()}
    dd_by[k] = {(p, b): float(col(t, "dd")) for (p, b), t in r.items()}
    pct_by[k] = {(p, b): float(col(t, "net_pct30")) for (p, b), t in r.items()}
    fpall[k] = hash(tuple(col(r[key], "fp_all") for key in sorted(r)))


def S_of(k):
    # S = median over phases of (min over blocks of m(p, b)) - 1/2 (max - min over phases of that min); m = month % per 30 days of D0 (book column net_pct30)
    mins = [min(pct_by[k][(p, b)] for b in MONTH) for p in parts]
    return med(mins) - 0.5 * (max(mins) - min(mins))


Sg = {k: float(sc[k]["S"]) for k in ks}
Sown = {k: Sg[k] * D0 / peak[k] for k in ks}
recon = max(abs(S_of(k) - Sg[k]) for k in ks)
band = {k: float(sc[k]["band_hi"]) - float(sc[k]["band_lo"]) for k in ks}
elig = [k for k in ks if all(sc[k][b] == "1" for b in "aep")]
rej = [k for k in ks if k not in elig]
cid = lambda k: k.split(":")[1]


def mrow(k, key):
    """month key -> (positions, % of D0 median, min, max, % of own peak median, dd % of D0 median, dd worst-phase %)"""
    ps = parts
    pos = med([int(col(rows_of(k)[(p, key)], "n_pos")) for p in ps])
    usd = [net_by[k][(p, key)] for p in ps]
    dd = [dd_by[k][(p, key)] for p in ps]
    return pos, med(usd) / D0 * 100, min(usd) / D0 * 100, max(usd) / D0 * 100, med(usd) / peak[k] * 100, med(dd) / D0 * 100, max(dd) / D0 * 100


P("# TK-1125 retune run J — below E6 0.25 around run I's best book, scored on D0 and on the book's own peak open (tune months only, Feb – Jul unread)\n")
P(f"Cells {len(ks)} = 32 (E6 {{0.1, 0.15, 0.2, 0.25}} × E1 {{90, 120}} s × K2 f {{0.06, 0.125}} × K3 {{2, 2.5}} σ; row 0 = run I's best `edge:36` re-run) + 1 (row 32 = run H's best, E6 0.5); {len({r['canon'] for r in cells})} distinct base strings; "
  f"{len(set(fpall.values()))} distinct books (the book's fingerprint `fp_all`; измерено). Units in words; S = the reducer's score (SPEC § 6.2); S_own = S × D0 / peak open; % of D0 = 10 000 $ per calendar block (October 31 d, November 30 d, Dec 1-18 18 d). "
  "Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels.\n")

# ---- 0. checks: S recomputed, equality with run I
P("## 0. Checks\n")
P(f"**S recomputed from `book.tsv` (`net_pct30`, median over phases of the lowest block minus half the spread) against the reducer's S, all {len(ks)} cells: largest difference {recon:.2e}** (the amendment: must agree to 4 digits: {'yes' if recon < 5e-5 else 'NO'}).\n")
bi, bihdr = book(ri + "edge/book.tsv")
common = [c for c in bhdr if c in bihdr]
eq_rows = []
for kj, ki in (("edge:0", "edge:36"), ("edge:32", "edge:0")):
    n = same = 0
    diff, mx = collections.Counter(), {}
    for (c, p, b), t in brow.items():
        if c != kj:
            continue
        o = bi.get((ki, p, b))
        n += 1
        if o is None:
            diff["missing"] += 1
            continue
        d = [x for x in common[1:] if t[bhdr.index(x)] != o[bihdr.index(x)]]
        same += not d
        for x in d:
            diff[x] += 1
            try:
                mx[x] = max(mx.get(x, 0.0), abs(float(t[bhdr.index(x)]) - float(o[bihdr.index(x)])))
            except ValueError:
                mx[x] = float("nan")
    isc = {r["cell"]: r for r in rd(ri + "registered/cells-scored.tsv")}
    eq_rows.append([kj, ki, n, same, ", ".join(f"{x}: {v} rows, max abs diff {mx.get(x, 0):.2e}" for x, v in diff.items()) or "none", f"{Sg[kj]:.4f}", isc[ki]["S"] if ki in isc else "?"])
table(["run J cell", "run I cell", "book rows (part × block)", "byte-equal rows", "differing columns", "S run J", "S run I"], eq_rows)
tsv("equality.tsv", ["run_j_cell", "run_i_cell", "rows", "equal_rows", "differing_columns", "S_run_j", "S_run_i"], eq_rows)

# ---- 1. bars
P("## 1. Which bars reject and which label, over the 33 cells\n")
lrows = []
tot_pos = sum(pos_med.values())
for bar, what, kind in [("a", "(a) net $ < 0 in a tune block of some phase", "REJECTS"), ("e", "(e) peak open notional above D0 = 10 000 $", "REJECTS"), ("p", "(p) a phase the header lists has no rows", "REJECTS"),
                        ("b", "(b) positions per 30 days < 100 in some tune block of some phase", "label"), ("c", "(c) net $ without the 3 best coins < 0", "label"),
                        ("d", "(d) end-of-tape exits > 5 % of fills or > 10 % of |net|", "label"), ("h", "(h) net $ per 1 000 $ of mean open notional < 0.9 × the live control's", "label")]:
    f = [k for k in ks if sc[k][bar] == "0"]
    lrows.append([what, kind, f"{len(f)} of {len(ks)}", ", ".join(cid(k) for k in sorted(f, key=lambda x: -Sg[x])[:8]) or "—"])
table(["bar", "in this run", "cells failing", "the first 8 by S (cell ids)"], lrows)
tsv("labels.tsv", ["bar", "in_this_run", "cells_failing", "first8_by_S"], lrows)
P(f"Rejected by (a) / (e) / (p): {len(rej)} of {len(ks)} cells ({', '.join(sorted((cid(k) for k in rej), key=int)) or 'none'}); eligible {len(elig)}. "
  f"Peak open notional as a share of D0 (max over phases and blocks): min {min(peak.values()) / D0:.2f}, median {med(list(peak.values())) / D0:.2f}, max {max(peak.values()) / D0:.2f}.\n")

# ---- 2. the books for the marks pass
by_s = sorted(elig, key=lambda k: (-Sg[k], int(cid(k))))
top, seen = [], set()
for k in by_s:
    if fpall[k] in seen:
        continue
    seen.add(fpall[k])
    top.append(k)
    if len(top) == 5:
        break
by_own = sorted(elig, key=lambda k: (-Sown[k], int(cid(k))))
best_own = by_own[0]
marks_cells = list(top)
for k in (best_own, H_BEST):
    if k not in marks_cells:
        marks_cells.append(k)

P("## 2. The top 5 distinct books by S among the cells that pass (a), (e), (p), the best on own peak open, and run H's best\n")
hdr2 = ["rank by S", "cell", "E6 s", "E1 s", "K2 f", "K3 σ", "S", "lowest block", "band %", "peak open $", "peak / D0", "S_own", "rank by S_own", "positions", "net $", "pos/30d min", "labels failing"]
rk_own = {k: i for i, k in enumerate(by_own, 1)}
r2 = []
for i, k in enumerate(by_s[:12], 1):
    lab = "".join(f"({b})" for b in "bcdh" if sc[k][b] == "0")
    r2.append([i, f"edge:{cid(k)}" + (" (= run I's best)" if k == I_BEST else " (= run H's best)" if k == H_BEST else ""), info[k]["E6"], info[k]["E1"], info[k]["K2"], info[k]["K3"], f"{Sg[k]:.2f}", sc[k]["min_block"].split()[0],
               f"{band[k]:.2f}", f"{peak[k]:,.0f}", f"{peak[k] / D0:.2f}", f"{Sown[k]:.2f}", rk_own[k], f"{pos_med[k]:.0f}", f"{float(sc[k]['net_usd']):,.0f}", f"{float(sc[k]['pos30_min']):.0f}", lab or "none"])
P("The first 12 by S (eligible cells; cells with the same book are listed once in the marks pass):\n")
table(hdr2, r2)
tsv("top12.tsv", hdr2, r2)
P(f"**Marks pass books ({len(marks_cells)}): " + ", ".join(f"edge:{cid(k)}" for k in marks_cells) + f".** Top 5 distinct by S: {', '.join('edge:' + cid(k) for k in top)}; the best S_own: edge:{cid(best_own)} (S_own {Sown[best_own]:.2f}, S {Sg[best_own]:.2f}, peak open {peak[best_own]:,.0f} $); run H's best: edge:{cid(H_BEST)} (S {Sg[H_BEST]:.2f}, S_own {Sown[H_BEST]:.2f}, peak open {peak[H_BEST]:,.0f} $).\n")
with open(out + "marks-cells.txt", "w", encoding="utf-8") as f:
    f.write("\n".join(cid(k) for k in marks_cells) + "\n")

# ---- 3. months for these books
P("## 3. The calendar months of the marks-pass books (positions · month % of D0 (min … max over the 4 phases) · month % of the book's own peak open · realised drawdown % of D0 (worst phase))\n")
mh = ["book", "peak open $", "S", "S_own"]
for key in MONTH:
    mh.append(MNAME[key])
mrows, mtsv = [], []
for k in marks_cells:
    r = [f"edge:{cid(k)}" + (" (run H's best)" if k == H_BEST else ""), f"{peak[k]:,.0f}", f"{Sg[k]:.2f}", f"{Sown[k]:.2f}"]
    for key in MONTH:
        pos, u, lo, hi, up, d, dw = mrow(k, key)
        r.append(f"{pos:.0f} · {u:.2f} ({lo:.1f} … {hi:.1f}) · {up:.2f} · {d:.2f} ({dw:.2f})")
        mtsv.append([f"edge:{cid(k)}", key, f"{pos:.0f}", f"{u:.3f}", f"{lo:.3f}", f"{hi:.3f}", f"{up:.3f}", f"{d:.3f}", f"{dw:.3f}", f"{peak[k]:.0f}"])
    mrows.append(r)
table(mh, mrows)
tsv("months-marks-books.tsv", ["book", "block", "positions_med", "pct_D0_med", "pct_D0_min", "pct_D0_max", "pct_own_peak_med", "dd_real_pct_D0_med", "dd_real_pct_D0_worst_phase", "peak_open_usd"], mtsv)

# ---- 4. the E6 levels: best cell per level on D0 and on own peak open; the reading rule (3)
P("## 4. S by E6 level: the best eligible cell per level on D0 and on the own peak open; does the gain over run H's best hold on the own peak open (rule 3 of the amendment; a label)\n")
lv = sorted({float(info[k]["E6"]) for k in ks})
hb = H_BEST
rows4 = []
for v in lv:
    kk = [k for k in elig if float(info[k]["E6"]) == v]
    if not kk:
        rows4.append([f"{v:g}", 0, "", "", "", "", "", "", ""])
        continue
    b1 = max(kk, key=lambda k: (Sg[k], -int(cid(k))))
    b2 = max(kk, key=lambda k: (Sown[k], -int(cid(k))))
    gain_d0 = Sg[b1] - Sg[hb]
    thr_d0 = max(band[b1], band[hb])
    gain_own = Sown[b2] - Sown[hb]
    thr_own = max(band[b2] * D0 / peak[b2], band[hb] * D0 / peak[hb])
    rows4.append([f"{v:g}", len(kk), f"edge:{cid(b1)}", f"{Sg[b1]:.2f}", f"{peak[b1]:,.0f}", f"{Sown[b1]:.2f}", f"edge:{cid(b2)}", f"{Sown[b2]:.2f} (S {Sg[b2]:.2f}, peak {peak[b2]:,.0f})",
                  ("improves on D0" if gain_d0 > thr_d0 else "no gain on D0") + " / " + ("holds on own peak open" if gain_own > thr_own else "does not hold on own peak open") + f" (own gain {gain_own:+.2f}, bar {thr_own:.2f})"])
table(["E6 (s)", "eligible cells", "best by S", "its S", "its peak open $", "its S_own", "best by S_own", "its S_own", "reading vs run H's best (E6 0.5)"], rows4)
tsv("levels-e6.tsv", ["E6", "eligible", "best_S_cell", "S", "peak", "S_own_of_it", "best_Sown_cell", "S_own", "reading"], rows4)

# ---- 5. the other axes at the best cell
best = top[0]
P("## 5. Does the best (by S) sit at an edge of this run's levels\n")
erows = []
for a in AXES:
    levels = sorted({float(info[k][a]) for k in ks if a != "E6" or info[k]["E6"] != "0.5"})
    v = float(info[best][a])
    where = "low edge" if v == levels[0] else ("high edge" if v == levels[-1] else "interior")
    nb = {}
    for k in ks:
        if all(info[k][b] == info[best][b] for b in AXES if b != a):
            nb[float(info[k][a])] = k
    P_ = ", ".join(f"{x:g}: S {Sg[nb[x]]:.2f} / S_own {Sown[nb[x]]:.2f} {''.join(sc[nb[x]][b] for b in 'aep')}" for x in sorted(nb))
    erows.append([f"edge:{cid(best)}", a, f"{levels[0]:g} … {levels[-1]:g}", info[best][a], where, P_])
table(["centre of the cross", "axis", "range in the grid (E6 without the 0.5 row)", "level", "sits at", "one-axis neighbours (level: S / S_own, flags a e p)"], erows)
tsv("edges.tsv", ["centre", "axis", "range", "level", "sits_at", "neighbours"], erows)
P(f"Against rule (2) of the amendment: the best S of this run {Sg[best]:.2f} (edge:{cid(best)}) against run I's best {Sg[I_BEST]:.2f}: difference {Sg[best] - Sg[I_BEST]:+.2f}; larger phase band of the two {max(band[best], band[I_BEST]):.2f} → "
  + ("«improves on run I's best»" if Sg[best] - Sg[I_BEST] > max(band[best], band[I_BEST]) else "«does not improve on run I's best»") + " (a label, not a verdict).\n")

# ---- 6. S by level of the three other axes
P("## 6. S by level of each axis over the eligible cells (E6 0.5 row excluded; median and best S, and the same on the own peak open)\n")
rows6 = []
grid = [k for k in elig if info[k]["E6"] != "0.5"]
for a in AXES:
    for v in sorted({info[k][a] for k in grid}, key=float):
        kk = [k for k in grid if info[k][a] == v]
        ss = sorted(Sg[k] for k in kk)
        so = sorted(Sown[k] for k in kk)
        rows6.append([a, v, len(kk), f"{med(ss):.2f}", f"{ss[-1]:.2f}", f"{med(so):.2f}", f"{so[-1]:.2f}", f"{med([peak[k] for k in kk]) / D0:.2f}"])
table(["axis", "level", "eligible cells", "median S", "best S", "median S_own", "best S_own", "median peak open / D0"], rows6)
tsv("levels.tsv", ["axis", "level", "cells", "median_S", "best_S", "median_S_own", "best_S_own", "median_peak_over_D0"], rows6)

# ---- 7. all cells
allrows = []
for k in sorted(ks, key=lambda k: -Sg[k]):
    r = sc[k]
    m = [mrow(k, key) for key in MONTH]
    allrows.append([cid(k)] + [info[k][a] for a in AXES] + [f"{Sg[k]:.4f}", r["min_block"], f"{band[k]:.3f}", f"{pos_med[k]:.0f}", r["net_usd"], r["pos30_min"], "".join(r[x] for x in "abcdehp"), f"{peak[k]:.0f}", f"{peak[k] / D0:.3f}", f"{Sown[k]:.4f}"]
                   + [f"{x[1]:.2f}" for x in m] + [f"{x[4]:.2f}" for x in m] + [f"{x[5]:.2f}" for x in m] + [f"{x[6]:.2f}" for x in m] + [fpall[k]])
tsv("cells-j-scored.tsv", ["cell"] + AXES + ["S", "lowest_block", "band", "positions_med", "net_usd_tune", "pos30_min", "flags_abcdehp(1=pass)", "peak_open_usd", "peak_over_D0", "S_own",
                          "oct_pct_D0", "nov_pct_D0", "dec_pct_D0", "oct_pct_peak", "nov_pct_peak", "dec_pct_peak", "oct_dd_real_pct", "nov_dd_real_pct", "dec_dd_real_pct",
                          "oct_dd_real_worst", "nov_dd_real_worst", "dec_dd_real_worst", "book_fp"], allrows)

with open(out + "run-j.md", "w", encoding="utf-8") as f:
    f.write("\n".join(md) + "\n")
print("ok", out, len(ks), "cells,", len(elig), "eligible,", len(set(fpall.values())), "distinct books, top", [cid(k) for k in top], "best_own", cid(best_own), "recon", f"{recon:.2e}")
