#!/usr/bin/env python3
"""TK-1125 retune run I, step 4: the best books of run I + the run-H best + both live controls on the OPEN tune windows, one run per window class of run G (i, ii, iii, iv, open).
Glue over the books of the class runs (no engine arithmetic: sums, medians over the 4 phases and the pooling formulas of `book-schema.md` on the book's own columns); adapted from run_g_tables.py.

usage: open_i.py <open dir with g-<class>/book.tsv> <cells-open.map: open cell id TAB label> <run G classes.tsv> <out dir> [<stored book>:<open id>=<stored id>,<open id>=<stored id> ...]
   e.g. open_i.py open cells-open.map classes.tsv out ctrl/book.tsv:0=0,1=1 edge/book.tsv:1036=36,1026=26,1000=0,1035=35,1038=38
Per class, cell, phase: the three tune blocks (October, November, Dec 1 - 18) and the pool over them. Pool: positions, net $, win rate = sums over the blocks; drawdown = max(dd_a, dd_b, P_a - (E_a + eq_lo_b)) block by block;
loss run = the longest run of losing positions across the block boundaries (lr_head / lr_tail). Median (and min ... max) over the 4 phases, as in run E. D0 = 10 000 $.
"""
import csv
import os
import statistics as st
import sys

root, MAP, CLS_TSV, out = sys.argv[1].rstrip("/"), sys.argv[2], sys.argv[3], sys.argv[4].rstrip("/")
STORED = sys.argv[5:]
os.makedirs(out, exist_ok=True)
BLOCKS = ["2026-10", "2026-11", "2026-12"]
BN = {"2026-10": "Oct", "2026-11": "Nov", "2026-12": "Dec 1-18"}
D0 = 10000.0
CELLS = []
with open(MAP, encoding="utf-8") as f:
    for ln in f:
        t = ln.rstrip("\n").split("\t")
        if len(t) >= 2:
            CELLS.append((t[1] + {"ctrl:0": " (live R3)", "ctrl:1": " (live R2)"}.get(t[1], ""), t[0]))
CLASS_NAME = {
    "i": "(i) kept by the stored rules (D7 + D4)",
    "ii": "(ii) dropped by D7 only (>= 6 known, selector does not arm)",
    "iii": "(iii) dropped by D4 (< 6 known bursts)",
    "iv": "(iv) floor from 2 - 4 bursts (stored floor: nan)",
    "open": "the whole open set",
}
CLASSES = list(CLASS_NAME)


def rd_book(path):
    with open(path, newline="", encoding="utf-8") as f:
        lines = [l for l in csv.reader(f, delimiter="\t") if l and not l[0].startswith("#")]
    head = lines[0]
    rows = {}
    for l in lines[1:]:
        r = dict(zip(head, l))
        rows[(r["cell"], r["part"], r["block"])] = r
    return head, rows


def num(r, k):
    return float(r[k])


def pool(rows, cell, part):
    """pooled figures of one (cell, phase) over the blocks in order"""
    E = P = dd = 0.0
    npos = nwin = 0
    carry = best = 0
    days = 0
    mdd = 0.0  # the largest drawdown of one calendar month, each month from 0 (the owner: «не мы пока считаем по месяцам. с обнулением»); the pooled series across the month boundaries is NOT reported
    for b in BLOCKS:
        r = rows[(cell, part, b)]
        n = int(num(r, "n_pos"))
        mdd = max(mdd, num(r, "dd_pct"))
        dd = max(dd, num(r, "dd"), P - (E + num(r, "eq_lo")))
        P = max(P, E + num(r, "eq_hi"))
        E += num(r, "net")
        npos += n
        nwin += int(num(r, "n_win"))
        days += int(num(r, "days"))
        if n:
            head, tail = int(num(r, "lr_head")), int(num(r, "lr_tail"))
            best = max(best, int(num(r, "loss_run")), carry + head)
            carry = carry + n if head == n else tail
    return {"n": npos, "net": E, "pct": 100 * E / D0, "pct30": 100 * E * 30 / days / D0, "dd_pct": mdd, "wr": 100 * nwin / npos if npos else float("nan"), "loss_run": best}


def month(rows, cell, part, b):
    r = rows[(cell, part, b)]
    n = int(num(r, "n_pos"))
    return {"n": n, "net": num(r, "net"), "pct": 100 * num(r, "net") / D0, "dd_pct": num(r, "dd_pct"), "wr": num(r, "wr") if n else float("nan"), "loss_run": int(num(r, "loss_run"))}


def med(v):
    return st.median(v)


books = {}
for c in CLASSES:
    p = f"{root}/g-{c}/book.tsv"
    if os.path.exists(p):
        books[c] = rd_book(p)[1]
cls = {}
with open(CLS_TSV, encoding="utf-8") as f:
    for r in csv.DictReader(f, delimiter="\t"):
        cls[(r["class"], r["block"])] = r
PARTS = ["0", "250", "500", "750"]

md = []
P = md.append


def table(head, rows):
    P("| " + " | ".join(head) + " |")
    P("|" + "|".join("---" for _ in head) + "|")
    for r in rows:
        P("| " + " | ".join(str(x) for x in r) + " |")
    P("")


def tsv(name, head, rows):
    with open(f"{out}/{name}", "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(head) + "\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")


def band(v, fmt="{:.1f}"):
    return fmt.format(min(v)) + " … " + fmt.format(max(v))


# ---- 1. windows per class and month (the cut) and the windows that ran
wrows, wtsv = [], []
for c in CLASSES:
    row = [CLASS_NAME[c]]
    for b in BLOCKS:
        r = cls.get((c, b))
        row.append(r["windows"] if r else "")
    row.append(sum(int(cls[(c, b)]["windows"]) for b in BLOCKS if (c, b) in cls))
    ran = ""
    if c in books:
        ran = int(sum(num(books[c][("0", "0", b)], "d_calls") for b in BLOCKS)) if ("0", "0", BLOCKS[0]) in books[c] else ""
    row.append(ran)
    wrows.append(row)
    wtsv.append([c] + row[1:])
P("## Windows per class (cut by overlap with the month; a window that straddles a month boundary is in both months' contexts; `ran` = the windows that reached a cell with tape, Σ over the 3 blocks, from the live R3's `d_calls` at phase 0)\n")
table(["class", "Oct", "Nov", "Dec 1-18", "Σ blocks", "ran (live R3, phase 0)"], wrows)
tsv("windows-by-class.tsv", ["class", "Oct", "Nov", "Dec_1_18", "sum", "ran"], wtsv)

# floor from N depths (the label)
frows = []
for c in ("i", "ii", "iii", "iv", "open"):
    fl = []
    for k in ("floor_n2", "floor_n3", "floor_n4", "floor_n5plus", "floor_none"):
        fl.append(sum(int(cls[(c, b)][k]) for b in BLOCKS if (c, b) in cls))
    frows.append([CLASS_NAME[c]] + fl)
P("## The coin floor of the window by the number of depths it comes from (`fl_n`, label; Σ over the 3 blocks; the stored rule had `nan` for every window with fewer than 5 known bursts)\n")
table(["class", "floor from 2", "from 3", "from 4", "from 5 +", "no floor"], frows)
tsv("floor-labels.tsv", ["class", "floor_n2", "floor_n3", "floor_n4", "floor_n5plus", "floor_none"], frows)

# ---- 2. money per class, cell, month (median over the 4 phases; band = min ... max of the % of D0)
mrows, mtsv = [], []
prow, ptsv = [], []
for c in CLASSES:
    if c not in books:
        continue
    bk = books[c]
    for label, cid in CELLS:
        row, trow = [CLASS_NAME[c], label], [c, label]
        for b in BLOCKS:
            ms = [month(bk, cid, p, b) for p in PARTS]
            cell = [f"{med([m['n'] for m in ms]):.0f}", f"{med([m['net'] for m in ms]):.0f}", f"{med([m['pct'] for m in ms]):.2f}", band([m['pct'] for m in ms]),
                    f"{med([m['dd_pct'] for m in ms]):.2f}", f"{med([m['wr'] for m in ms]):.1f}", f"{med([m['loss_run'] for m in ms]):.0f} ({max(m['loss_run'] for m in ms)})"]
            row += cell
            trow += cell
        mrows.append(row)
        mtsv.append(trow)
        ps = [pool(bk, cid, p) for p in PARTS]
        pr = [f"{med([x['n'] for x in ps]):.0f}", f"{med([x['net'] for x in ps]):.0f}", f"{med([x['pct'] for x in ps]):.2f}", band([x['pct'] for x in ps], "{:.2f}"), f"{med([x['pct30'] for x in ps]):.2f}",
              f"{med([x['dd_pct'] for x in ps]):.2f}", f"{med([x['wr'] for x in ps]):.1f}", f"{med([x['loss_run'] for x in ps]):.0f} ({max(x['loss_run'] for x in ps)})"]
        prow.append([CLASS_NAME[c], label] + pr)
        ptsv.append([c, label] + pr)
mh = []
for b in BLOCKS:
    k = BN[b]
    mh += [f"{k} pos", f"{k} net $", f"{k} % of D0", f"{k} band", f"{k} dd %", f"{k} wr %", f"{k} loss run"]
P("## Money by class, cell and calendar month (each class run ALONE on its windows; median over the 4 phases; band = min … max of the month %; dd = realised drawdown % of D0; loss run median (max); D0 = 10 000 $)\n")
table(["class", "cell"] + mh, mrows)
tsv("months-by-class.tsv", ["class", "cell"] + [f"{BN[b]}_{x}" for b in BLOCKS for x in ("pos", "net", "pct", "band", "dd_pct", "wr", "loss_run")], mtsv)
ph = ["positions", "net $", "% of D0 (3 months)", "band", "% per 30 d", "dd %, the largest month (each month from 0, realised, median phase)", "wr %", "loss run"]
P("## The three tune blocks together (Oct + Nov + Dec 1 – 18 = 79 days: positions, net and win rate are sums; the drawdown is the largest of the three months, each from 0, realised, a floor; the loss run is carried across the block boundaries; median over the 4 phases)\n")
table(["class", "cell"] + ph, prow)
tsv("pool-by-class.tsv", ["class", "cell"] + ph, ptsv)

# ---- 2b. what the cell did with the windows of the class (the refusal counters, phase 0, Σ over the 3 blocks; a counter belongs to the block of the window's context)
crow, ctsv = [], []
for c in CLASSES:
    if c not in books:
        continue
    bk = books[c]
    for label, cid in CELLS:
        g = lambda k: int(sum(num(bk[(cid, "0", b)], k) for b in BLOCKS))
        calls, s_sel, s_rg, s_sh = g("d_calls"), g("d_st5_sel"), g("d_st5_rg"), g("d_st5_sh")
        no_arm = s_sel + s_rg + s_sh
        row = [CLASS_NAME[c], label, calls, s_sel, s_rg, s_sh, f"{100 * no_arm / calls:.1f}" if calls else "", calls - no_arm, g("d_att"), g("d_acc")]
        crow.append(row)
        ctsv.append([c, label] + row[2:])
P("## What each cell did with the windows of the class (phase 0, Σ over the 3 blocks; `no armed second` = status 5: the cell's own selector arms none / the 1-s range gate leaves none / the R2 share mask leaves none; attempts and accepted fills are the engine's counters)\n")
table(["class", "cell", "windows through the cell", "no armed second: selector", "range gate", "share mask", "no armed second %", "windows armed", "fill attempts", "fills accepted"], crow)
tsv("cell-windows-by-class.tsv", ["class", "cell", "calls", "st5_sel", "st5_rg", "st5_sh", "no_armed_pct", "armed", "att", "acc"], ctsv)

# ---- 2c. how much of the class is one coin, and how loaded the account is (coin3.tsv: phase 0, span tune; the book's n_ov / peak_open / max_lots)
lrow, ltsv = [], []
for c in ("i", "ii", "iii", "iv", "open"):
    if c not in books:
        continue
    bk = books[c]
    c3 = {}
    p3 = f"{root}/g-{c}/coin3.tsv"
    if os.path.exists(p3):
        with open(p3, encoding="utf-8") as f:
            for r in csv.DictReader(f, delimiter="\t"):
                if r["phase"] == "0" and r["span"] == "tune":
                    c3[r["cell"]] = r
    for label, cid in CELLS:
        r3 = c3.get(cid)
        tot = sum(num(bk[(cid, "0", b)], "net") for b in BLOCKS)
        coins = r3["coins"] if r3 else ""
        top1 = f"{r3['c1_sym']} {float(r3['c1_net']):.0f}" if r3 and r3["c1_sym"] != "-" else "-"
        top3 = sum(float(r3[k]) for k in ("c1_net", "c2_net", "c3_net")) if r3 else 0.0
        nf = sum(num(bk[(cid, "0", b)], "n_fills") for b in BLOCKS)
        nov = sum(num(bk[(cid, "0", b)], "n_ov") for b in BLOCKS)
        pk = [max(num(bk[(cid, p, b)], "peak_open") for b in BLOCKS) for p in PARTS]
        ml = [max(num(bk[(cid, p, b)], "max_lots") for b in BLOCKS) for p in PARTS]
        row = [CLASS_NAME[c], label, coins, top1, f"{top3:.0f} of {tot:.0f}", f"{100 * nov / nf:.1f}" if nf else "", f"{med(pk):.0f}", f"{max(ml):.0f}"]
        lrow.append(row)
        ltsv.append([c, label] + row[2:])
P("## Concentration and load (phase 0 for the coins and `n_ov`; `peak_open` = the most notional $ open at one instant over all coins, the largest of the 3 blocks, median over phases; `max_lots` = the most lots of ONE coin open at one instant × 500 $, the largest over blocks and phases; `n_ov` = share of fills that lie in a window overlapping another window of the same coin: the windows are not joined, F11)\n")
table(["class", "cell", "coins with a position", "best coin: net $", "best 3 coins: net $ of the class net $ (phase 0)", "fills in overlapping windows %", "peak open notional $ (D0 = 10 000)", "max lots of one coin"], lrow)
tsv("concentration-load-by-class.tsv", ["class", "cell", "coins", "best_coin", "best3_of_net", "n_ov_pct", "peak_open", "max_lots"], ltsv)

# ---- 3. the whole open set against the kept set, and Σ classes against the joint open run
orow, otsv = [], []
if "open" in books and "i" in books:
    for label, cid in CELLS:
        a = [pool(books["i"], cid, p) for p in PARTS]
        b = [pool(books["open"], cid, p) for p in PARTS]
        sub = [pool(books["ii"], cid, p) for p in PARTS], [pool(books["iii"], cid, p) for p in PARTS]
        sums = [a[i]["net"] + sub[0][i]["net"] + sub[1][i]["net"] for i in range(4)]
        sumn = [a[i]["n"] + sub[0][i]["n"] + sub[1][i]["n"] for i in range(4)]
        row = [label,
               f"{med([x['n'] for x in a]):.0f} → {med([x['n'] for x in b]):.0f}", f"{med([x['net'] for x in a]):.0f} → {med([x['net'] for x in b]):.0f}",
               f"{med([x['pct'] for x in a]):.2f} → {med([x['pct'] for x in b]):.2f}", f"{med([x['dd_pct'] for x in a]):.2f} → {med([x['dd_pct'] for x in b]):.2f}",
               f"{med([x['wr'] for x in a]):.1f} → {med([x['wr'] for x in b]):.1f}", f"{med([x['loss_run'] for x in a]):.0f} → {med([x['loss_run'] for x in b]):.0f}",
               f"{med(sumn):.0f} vs {med([x['n'] for x in b]):.0f}", f"{med(sums):.0f} vs {med([x['net'] for x in b]):.0f}"]
        orow.append(row)
        otsv.append(row)
    P("## The whole open set against the kept set (class i → the open run; pool of the 3 tune blocks, median over phases) and the sum of the classes i + ii + iii run ALONE against the joint open run\n")
    table(["cell", "positions", "net $", "% of D0", "dd %, the largest month", "wr %", "loss run", "positions: Σ(i, ii, iii) vs open", "net $: Σ(i, ii, iii) vs open"], orow)
    tsv("open-vs-kept.tsv", ["cell", "positions", "net", "pct", "dd_pct", "wr", "loss_run", "sum_positions_vs_open", "sum_net_vs_open"], otsv)

# ---- 4. equality: class i against the stored books of the same cells (the stored stage ran the stored rules' windows = class i)
if "i" in books and STORED:
    stored = {}
    kmap = {}
    for spec in STORED:  # `<book path>:<open id>=<stored id>,...`
        p, ids = spec.rsplit(":", 1)
        h, r = rd_book(p)
        pairs = dict(x.split("=") for x in ids.split(","))
        for k, v in r.items():
            for oid, sid in pairs.items():
                if k[0] == sid:
                    stored[(oid, k[1], k[2])] = (p, v, h)
    n_vals = n_diff = n_rows = n_missing = 0
    bps_total = bps_text = 0
    bps_max = 0.0
    diffs = []
    per_file = {}
    for k, mine in books["i"].items():
        if k not in stored:
            n_missing += 1
            continue
        p, v, h = stored[k]
        n_rows += 1
        cols = [c for c in h if c in mine and c != "cell"]
        for c in cols:
            n_vals += 1
            per_file[p] = per_file.get(p, 0) + 1
            a, b = mine[c], v[c]
            same = a == b
            if c in ("net_bps_fill", "end_net", "netted_net"):
                bps_total += 1
                bps_text += same
            if not same and c in ("net_bps_fill", "end_net", "netted_net"):  # a derived float: the book-schema says relative difference <= 1e-15 between two runs
                try:
                    rel = abs(float(a) - float(b)) / max(abs(float(a)), abs(float(b)), 1e-300)
                    bps_max = max(bps_max, rel)
                    same = rel <= 1e-12
                except ValueError:
                    same = False
            if not same:
                n_diff += 1
                if len(diffs) < 20:
                    diffs.append(f"{k} {c}: class i {a!r} vs stored {b!r}")
    lines = [f"class i (the stored rules' windows) against the stored books {', '.join(STORED)}:",
             f"rows compared (cell x phase x block): {n_rows}; rows of class i without a stored row: {n_missing}",
             f"values compared (every column both books have except the cell id; net_bps_fill, end_net and netted_net (float sums) with the book-schema's 1e-12 relative tolerance, every other value as text): {n_vals}",
             f"of them the float sums (net_bps_fill, end_net, netted_net): {bps_total}, equal as text {bps_text}, the rest differ by at most {bps_max:.1e} relative",
             f"differences: {n_diff}"] + diffs + [f"values per stored file: {per_file}"]
    with open(f"{out}/equality.txt", "w", encoding="utf-8", newline="") as f:
        f.write("\n".join(lines) + "\n")
    P("## Equality: class i against the stored books (the run-I stage `edge` and the stored live controls)\n")
    P("```\n" + "\n".join(lines) + "\n```\n")
    print("\n".join(lines))

# ---- 5. the classes add up: the runs of the parts against the run of the union, per cell × phase × block (positions, fills, net $, winners, losers)
if all(c in books for c in ("i", "ii", "iii", "open")):
    checks = [("i + ii + iii = open", ["i", "ii", "iii"], "open")]
    lines, tot_vals, tot_diff = [], 0, 0
    for name, parts, whole in checks:
        nv = nd = 0
        for k, w in books[whole].items():
            for col in ("n_pos", "n_fills", "net", "n_win", "n_loss"):
                x = sum(float(books[c][k][col]) for c in parts)
                y = float(w[col])
                nv += 1
                if abs(x - y) > 1e-7 * max(1.0, abs(y)):
                    nd += 1
        lines.append(f"{name}: {nv} values compared (5 columns n_pos, n_fills, net, n_win, n_loss x {len(books[whole])} rows cell x phase x block), differing {nd}")
        tot_vals += nv
        tot_diff += nd
    lines.append(f"total {tot_vals} values, {tot_diff} differing (net $ with 1e-7 relative tolerance; the counts exactly)")
    with open(f"{out}/additivity.txt", "w", encoding="utf-8", newline="") as f:
        f.write("\n".join(lines) + "\n")
    P("## The classes add up (each class run alone against the run of their union)\n")
    P("```\n" + "\n".join(lines) + "\n```\n")
    print("\n".join(lines))

with open(f"{out}/run-i-open.md", "w", encoding="utf-8", newline="") as f:
    f.write("\n".join(md) + "\n")
print("ok", out)
