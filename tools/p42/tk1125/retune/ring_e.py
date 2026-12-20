#!/usr/bin/env python3
"""TK-1125 retune run E: glue over the reducer's STORED columns (no engine run, no money computed here).

Reads the reducer's output of the two readings of bar (b) (`alpha-wick retune-report --min-pos-per30 100 | 0 --top-plateau 5`, see run_e.sh)
and the stage files; it only filters, groups, counts and takes medians of those columns. Every money number (S, month %, drawdown, win rate, positions) is the reducer's / the book's.
usage: ring_e.py <retune root> <reducer root with registered/ and label/> <out dir> <centre> [<centre> ...]     (centre = s2:<id>)
"""
import csv, re, sys, collections
import numpy as np

root, red, out = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/", sys.argv[3].rstrip("/") + "/"
CENTRES = sys.argv[4:]
AX = ["E11", "E2", "E1", "E3", "E9", "E13"]
COND = "abcdehp"
MONTH = ["2026-10", "2026-11", "2026-12"]
MNAME = {"2026-10": "October", "2026-11": "November", "2026-12": "Dec 1-18"}
READ = [("registered", "(b) = 100 rejects (as registered)"), ("label", "(b) = 0, label only (L-1043)")]


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return None


def pct(v, q):
    v = sorted(x for x in v if x == x)
    if not v:
        return float("nan")
    pos = q / 100.0 * (len(v) - 1)
    lo = int(np.floor(pos))
    a = v[lo]
    b = v[lo + 1] if lo + 1 < len(v) else a
    return a + (b - a) * (pos - lo)


def med(v):
    v = sorted(v)
    n = len(v)
    return v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2


scored = {n: {r["cell"]: r for r in rd(red + n + "/cells-scored.tsv")} for n, _ in READ}
text = {n: open(red + n + "/retune-report.md", encoding="utf-8").read() for n, _ in READ}
s2 = {"s2:" + r["cell"]: r for r in rd(root + "s2/cells.tsv")}
ringcells = {"ring:" + r["cell"]: r for r in rd(root + "ring/cells.tsv")}
md, P = [], None
P = md.append


def table(head, rows):
    P("| " + " | ".join(head) + " |")
    P("|" + "|".join("---" for _ in head) + "|")
    for r in rows:
        P("| " + " | ".join(str(x) for x in r) + " |")
    P("")


def tsv(name, head, rows):
    with open(out + name, "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(head) + "\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")


# ---- positions per cell (median over phases of the sum over the three tune blocks), from the stored books
pos_sum = {}
for st in ("s2", "ring"):
    acc = collections.defaultdict(lambda: collections.defaultdict(int))
    with open(root + st + "/book.tsv", encoding="utf-8") as f:
        f.readline()
        hdr = f.readline().rstrip("\n").split("\t")
        ic, ip, ib, in_ = hdr.index("cell"), hdr.index("part"), hdr.index("block"), hdr.index("n_pos")
        for ln in f:
            t = ln.rstrip("\n").split("\t")
            acc[st + ":" + t[ic]][t[ip]] += int(t[in_])
    for k, v in acc.items():
        pos_sum[k] = med(list(v.values()))

# ---- the lattice of each region's cells: the 3^6 block around a centre = every axis within one lattice step
def vkey(r, a):
    x = num(r["V_" + a])
    return x if x is not None else r["V_" + a]


region_cells = collections.defaultdict(list)
for k, r in s2.items():
    region_cells[r["group"]].append(k)
rank = {}
for g, ks in region_cells.items():
    rank[g] = {}
    for a in AX:
        vs = sorted({vkey(s2[k], a) for k in ks}, key=lambda x: (isinstance(x, str), x))
        rank[g][a] = {v: i for i, v in enumerate(vs)}


def coord(k):
    g = s2[k]["group"]
    return tuple(rank[g][a][vkey(s2[k], a)] for a in AX)


def block_of(c):
    g = s2[c]["group"]
    cc = coord(c)
    return [k for k in region_cells[g] if all(abs(x - y) <= 1 for x, y in zip(coord(k), cc))]


def parent_of(rid):
    return ringcells[rid]["group"].split(":", 1)[1]  # ring:s2:3916 -> s2:3916


# ---- 1. the rings
P("## The rings of the carried centres (SPEC § 6.3: p25 of S over the ring cells > 0; the reducer reads S of every ring cell, admitted or not)\n")
ring_rows, ring_tsv = [], []
for c in CENTRES:
    rids = [k for k in ringcells if parent_of(k) == c]
    for name, desc in READ:
        sc = scored[name]
        got = [k for k in rids if k in sc]
        S = [float(sc[k]["S"]) for k in got]
        adm = [k for k in got if sc[k]["admitted"] == "1"]
        Sa = [float(sc[k]["S"]) for k in adm]
        fails = {x: sum(sc[k][x] == "0" for k in got) for x in COND}
        only_b = sum(sc[k]["b"] == "0" and all(sc[k][o] == "1" for o in COND if o != "b") for k in got)
        p25 = pct(S, 25)
        p25a = pct(Sa, 25) if Sa else float("nan")
        ring_tsv.append((name, c, len(rids), len(got), len(adm), f"{p25:.4f}", "yes" if p25 > 0 else "NO",
                         f"{p25a:.4f}" if Sa else "n/a", "yes" if Sa and p25a > 0 else ("n/a" if not Sa else "NO"),
                         f"{min(S):.4f}" if S else "", sum(x <= 0 for x in S), fails["a"], fails["b"], only_b, fails["c"], fails["h"],
                         f"{min(float(sc[k]['pos30_min']) for k in got):.0f}", f"{med([float(sc[k]['pos30_min']) for k in got]):.0f}"))
tsv("rings.tsv", ["reading", "centre", "ring_cells_made", "ring_cells_scored", "ring_admitted", "p25_S_all_ring_cells", "ring_positive_registered_rule",
                  "p25_S_admitted_ring_cells", "positive_if_only_admitted_count", "min_S", "cells_S_le_0", "fail_a", "fail_b", "fail_b_only", "fail_c", "fail_h",
                  "pos30_min_lowest", "pos30_min_median"], ring_tsv)
table(["reading", "centre", "ring cells", "admitted", "p25 S (all ring cells) = the rule", "ring positive", "p25 S (admitted only)", "min S", "cells S ≤ 0", "fail (a) / (b) / (b) only / (c) / (h)", "pos30_min lowest / median"],
      [(r[0], r[1], f"{r[3]} of {r[2]}", r[4], r[5], r[6], r[7], r[9], r[10], f"{r[11]} / {r[12]} / {r[13]} / {r[14]} / {r[15]}", f"{r[16]} / {r[17]}") for r in ring_tsv])

# ---- 2. the plateau block and the carried list by the reducer, both readings
P("## The reducer's plateau list for the three centres, both readings of (b) (the ring column is the reducer's)\n")
rows = []
for name, desc in READ:
    sec = text[name].split("## 6. Stage 2: plateau, ring, carried centres", 1)[1].split("\n## ", 1)[0]
    for ln in sec.splitlines():
        cols = [x.strip() for x in ln.split("|")]
        if len(cols) > 8 and cols[2] in CENTRES:
            rows.append([name] + cols[1:13])
table(["reading", "#", "cell", "region", "own S", "plateau (p25)", "block", "admitted %", "block median S", "spike test", "qualifies before the ring", "ring", "carried"], rows)

# ---- 3. what (b) removes from the blocks and the rings of the centres (cells; positions in the 3 tune months, median phase; net $ over the tune months as the reducer prints it)
P("## What bar (b) would remove, per centre: the cells of the 3^6 block and of the ring that fail it at 100 (the registered reading), with and without\n")
brow, btsv = [], []
for c in CENTRES:
    blk = block_of(c)
    rids = [k for k in ringcells if parent_of(k) == c]
    for label, ks in (("block 729", blk), ("ring", rids)):
        for name, desc in READ[:1]:
            sc = scored[name]
            got = [k for k in ks if k in sc]
            rem = [k for k in got if sc[k]["b"] == "0"]
            alone = [k for k in rem if all(sc[k][o] == "1" for o in COND if o != "b")]
            keep = [k for k in got if k not in rem]
            pos_all = sum(pos_sum.get(k, 0) for k in got)
            pos_rem = sum(pos_sum.get(k, 0) for k in rem)
            net_all = sum(float(sc[k]["net_usd"]) for k in got)
            net_rem = sum(float(sc[k]["net_usd"]) for k in rem)
            net_alone = sum(float(sc[k]["net_usd"]) for k in alone)
            # the registered reducer: block share admitted; the label reading: block share admitted with (b) off
            adm_reg = sum(sc[k]["admitted"] == "1" for k in got)
            lab = scored["label"]
            adm_lab = sum(lab[k]["admitted"] == "1" for k in got if k in lab)
            btsv.append((c, label, len(got), len(rem), len(alone), f"{pos_all:.0f}", f"{pos_rem:.0f}", f"{100 * pos_rem / pos_all:.1f}" if pos_all else "",
                         f"{net_all:.0f}", f"{net_rem:.0f}", f"{net_alone:.0f}", f"{100 * net_rem / net_all:.1f}" if net_all else "", adm_reg, adm_lab,
                         f"{pct([float(sc[k]['S']) for k in got], 25):.4f}", f"{pct([float(sc[k]['S']) for k in keep], 25):.4f}" if keep else ""))
tsv("b-removed.tsv", ["centre", "set", "cells", "fail_b", "fail_b_only", "positions_all", "positions_in_failing_b", "positions_removed_pct", "net_usd_all", "net_usd_failing_b",
                       "net_usd_fail_b_only", "net_removed_pct", "admitted_registered", "admitted_label", "p25_S_all", "p25_S_without_failing_b"], btsv)
table(["centre", "set", "cells", "fail (b)", "(b) only", "positions (3 tune months, median phase): all → in cells failing (b) (%)", "net $ over tune, summed over the cells (alternatives, not a portfolio; size only): all → failing (b) → (b) only (share of all)", "admitted: (b)=100 → (b) off", "p25 S: all cells → without those failing (b)"],
      [(r[0], r[1], r[2], r[3], r[4], f"{r[5]} → {r[6]} ({r[7]} %)", f"{r[8]} → {r[9]} → {r[10]} ({r[11]} %)", f"{r[12]} → {r[13]}", f"{r[14]} → {r[15]}") for r in btsv])

# ---- 4. calendar months of the centres against both live controls, from the stored book (median over the 4 phases)
fin = collections.defaultdict(lambda: collections.defaultdict(list))
for r in rd(red + "label/calmonth-finalists.tsv"):
    fin[r["cell"]][r["key"]].append(r)


def mrow(cell):
    o = []
    for key in MONTH:
        rs = fin.get(cell, {}).get(key, [])
        if not rs:
            o.append([""] * 7)
            continue
        p = sorted(float(r["pct"]) for r in rs)
        lr = [float(r["loss_run"]) for r in rs]
        o.append([f"{med([float(r['positions']) for r in rs]):.0f}", f"{med([float(r['pct']) for r in rs]):.2f}", f"{p[0]:.1f} … {p[-1]:.1f}",
                  f"{med([float(r['dd_pct']) for r in rs]):.2f}", f"{med([float(r['wr']) for r in rs]):.1f}", f"{med(lr):.0f} ({max(lr):.0f})",
                  f"{med([float(r['pct30']) for r in rs]):.2f}"])
    return o


P("## Calendar months on D0 = 10 000 $ (median over the 4 phases; band = min … max of the month %; dd = realised drawdown % of D0; wr = win rate %; loss run = longest run of losing positions, median (max) over phases; Dec 1 – 18 is 18 days, the last column is % per 30 days)\n")
head = ["cell"]
for key in MONTH:
    k = MNAME[key]
    head += [f"{k} positions", "% of D0", "band", "dd %", "wr %", "loss run"]
head += [f"{MNAME[k]} % / 30 d" for k in MONTH]
mrows, mtsv = [], []
for cell, lab in [(c, "") for c in CENTRES] + [("ctrl:0", " (live R3)"), ("ctrl:1", " (live R2)")]:
    mr = mrow(cell)
    mrows.append([cell + lab] + [x for m in mr for x in m[:6]] + [m[6] for m in mr])
    mtsv.append([cell] + [x for m in mr for x in m[:6]] + [m[6] for m in mr])
table(head, mrows)
tsv("months.tsv", ["cell"] + [f"{MNAME[k]}_{x}" for k in MONTH for x in ("positions", "pct", "band", "dd_pct", "wr", "loss_run")] + [f"{MNAME[k]}_pct30" for k in MONTH], mtsv)

# ---- 5. the centres' own admission and positions, both readings
P("## The centres and the controls: admission, S, positions per 30 days (the reducer's columns)\n")
rows = []
for c in CENTRES + ["ctrl:0", "ctrl:1"]:
    for name, desc in READ:
        r = scored[name].get(c)
        if r:
            rows.append((c, name, r["S"], r["admitted"], " ".join(x + "=" + r[x] for x in COND), f"{float(r['pos30_min']):.0f} / {float(r['pos30_med']):.0f}", r["net_usd"]))
table(["cell", "reading", "S", "admitted", "a b c d e h p", "pos30 min / med", "net $ (tune)"], rows)

with open(out + "run-e.md", "w", encoding="utf-8") as f:
    f.write("\n".join(md) + "\n")
print("ok", out)
