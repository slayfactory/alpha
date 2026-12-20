#!/usr/bin/env python3
"""TK-1125 retune run J, step 4: the marks pass (`--marks`, timeout 600 s) of the chosen books: the drawdown measured per calendar month from 0, and the margin label (`margin.tsv`, `margin-positions.tsv`).

Glue over the files of `alpha-wickentry retune run --marks` (`marks.tsv`, `positions.tsv`, `margin.tsv`, `margin-positions.tsv`, `book.tsv`): sums, medians, counts and ratios of the engine's own columns; no trade is simulated here.
Owner: «не мы пока считаем по месяцам. с обнулением» — every drawdown is per CALENDAR MONTH (October, November, Dec 1-18), each series restarted at 0, per phase (4); the worst phase is named.
D0 = 10 000 $. Every % is also given on the book's own peak open notional.
usage: ddm_j.py <ddm dir with t600/ (the marks run) and cells-ddm.txt (the cell ids, one per line)> <out dir> [<edge out dir with cells-j-scored.tsv>]
"""
import csv, os, sys, collections, statistics as st

root, out = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/")
edge_out = sys.argv[3].rstrip("/") if len(sys.argv) > 3 else None
os.makedirs(out, exist_ok=True)
D0 = 10000.0
BLOCKS = ["2026-10", "2026-11", "2026-12"]
BN = {"2026-10": "October", "2026-11": "November", "2026-12": "Dec 1-18"}
PHASES = ["0", "250", "500", "750"]
LABS = ["A1", "A2.5", "B2", "B3", "B5", "B10"]
LABNAME = {"A1": "margin call (cross, mmr 1 %)", "A2.5": "margin call (cross, mmr 2.5 %)", "B2": "liquidated at 2×", "B3": "liquidated at 3×", "B5": "liquidated at 5×", "B10": "liquidated at 10×"}
t = root + "/t600/"
IDS = [ln.strip() for ln in open(root + "/cells-ddm.txt", encoding="utf-8") if ln.strip()]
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
    with open(out + "/" + name, "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(head) + "\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")


def f(x):
    return float(x)


marks = collections.defaultdict(dict)          # cell -> (phase, block) -> row
for r in rd(t + "marks.tsv"):
    marks[r["cell"]][(r["phase"], r["block"])] = r
mg = collections.defaultdict(dict)
for r in rd(t + "margin.tsv"):
    mg[r["cell"]][(r["phase"], r["block"])] = r
pos = collections.defaultdict(list)
for r in rd(t + "positions.tsv"):
    pos[r["cell"]].append(r)
mpos = collections.defaultdict(list)
for r in rd(t + "margin-positions.tsv"):
    mpos[r["cell"]].append(r)
peak = {}
with open(t + "book.tsv", encoding="utf-8") as fh:
    fh.readline()
    hdr = fh.readline().rstrip("\n").split("\t")
    for ln in fh:
        tt = ln.rstrip("\n").split("\t")
        peak[tt[0]] = max(peak.get(tt[0], 0.0), f(tt[hdr.index("peak_open")]))
scored = {}
if edge_out and os.path.exists(edge_out + "/cells-j-scored.tsv"):
    scored = {r["cell"]: r for r in rd(edge_out + "/cells-j-scored.tsv")}
name = lambda c: f"edge:{c}"

P("# TK-1125 retune run J — the marked drawdown per calendar month and the margin label of the marks-pass books (tune months only, Feb – Jul unread)\n")
P("Every series restarts at 0 at the first second of the calendar block (the owner: «не мы пока считаем по месяцам. с обнулением»); 4 phases (0 / 250 / 500 / 750 ms); the engine's 1-s close and the worst print of the second; "
  "the end-of-tape time 600 s (the engine's default). Realised = the book's own `dd`; marked = the realised sum plus the open marks. D0 = 10 000 $; the own peak open = the maximum over phases and blocks of the book's `peak_open`.\n")

# ---- 1. realised and marked drawdown per month, phase by phase, worst phase named
P("## 1. Drawdown per calendar month from 0: realised against marked at the worst print, % of D0 and % of the book's own peak open; every phase, the worst phase named\n")
hd1 = ["book", "S", "S_own", "peak open $", "month", "realised dd % D0 (median phase · worst)", "marked dd % D0 at the worst print: phase 0 / 250 / 500 / 750", "median · worst", "worst % of own peak open", "marked / realised (worst phase)", "worst phase"]
r1, t1 = [], []
worst_by_book = {}
for c in IDS:
    wb = (-1.0, None)
    for b in BLOCKS:
        rr = [marks[c][(p, b)] for p in PHASES]
        real = [f(r["dd_real_usd"]) / D0 * 100 for r in rr]
        mk = [f(r["dd_mtm_worst_usd"]) / D0 * 100 for r in rr]
        mc = [f(r["dd_mtm_close_usd"]) / D0 * 100 for r in rr]
        iw = max(range(4), key=lambda i: mk[i])
        if mk[iw] > wb[0]:
            wb = (mk[iw], f"{BN[b]}, phase {PHASES[iw]}")
        pk = peak[c]
        r1.append([name(c), scored.get(c, {}).get("S", ""), scored.get(c, {}).get("S_own", ""), f"{pk:,.0f}", BN[b], f"{med(real):.2f} · {max(real):.2f}", " / ".join(f"{x:.1f}" for x in mk),
                   f"{med(mk):.2f} · {max(mk):.2f}", f"{max(mk) * D0 / 100 / pk * 100:.1f}", f"{max(mk) / max(max(real), 1e-9):.2f}", f"phase {PHASES[iw]}"])
        for p, a, bb, cc in zip(PHASES, real, mk, mc):
            t1.append([name(c), b, p, f"{a:.3f}", f"{cc:.3f}", f"{bb:.3f}", f"{bb * D0 / 100 / pk * 100:.2f}"])
    worst_by_book[c] = wb
table(hd1, r1)
tsv("ddm-months.tsv", ["book", "block", "phase", "dd_real_pct_D0", "dd_mtm_close_pct_D0", "dd_mtm_worst_pct_D0", "dd_mtm_worst_pct_own_peak"], t1)
P("**The worst (phase, month) of each book by the marked drawdown at the worst print:** " + "; ".join(f"{name(c)} {w[0]:.1f} % of D0 — {w[1]}" for c, w in worst_by_book.items()) + ".\n")

# ---- 2. positions beyond -50 / -100 % of notional
P("## 2. Positions with an adverse move beyond −50 % / −100 % of notional\n")
P("Two readings, both counts, nothing removed. (i) as in run I (D4): the engine's `mae` per position = the mean over its lots of the worst print against the entry before the exit, % of the entry notional. "
  "(ii) the position-level worst move of the margin step: the largest adverse move of its OPEN lots together at the worst print of a second, % of the open notional at that second (`margin.tsv` `beyond50`, `beyond100`). Sums over the 4 phases and the 3 months; the worst phase is the one with the most.\n")
r2 = []
for c in IDS:
    b50 = [0] * 4
    b100 = [0] * 4
    n_pos = [0] * 4
    for r in pos[c]:
        i = PHASES.index(r["phase"])
        n_pos[i] += 1
        m = f(r["mae_mean_bps"]) / 100
        b50[i] += m <= -50
        b100[i] += m <= -100
    c50 = [sum(int(mg[c][(p, b)]["beyond50"]) for b in BLOCKS) for p in PHASES]
    c100 = [sum(int(mg[c][(p, b)]["beyond100"]) for b in BLOCKS) for p in PHASES]
    deep = min((f(r["mae_mean_bps"]) / 100 for r in pos[c]), default=0.0)
    r2.append([name(c), f"{med(n_pos):.0f}", " / ".join(map(str, b50)), " / ".join(map(str, b100)), f"{deep:.1f}", " / ".join(map(str, c50)), " / ".join(map(str, c100)), f"phase {PHASES[max(range(4), key=lambda i: (b50[i], b100[i]))]}"])
table(["book", "positions per phase (median)", "(i) beyond −50 %, phase 0 / 250 / 500 / 750", "(i) beyond −100 %", "(i) deepest position %", "(ii) beyond −50 %", "(ii) beyond −100 %", "worst phase by (i)"], r2)
tsv("beyond.tsv", ["book", "positions_med", "mae_b50_by_phase", "mae_b100_by_phase", "mae_deepest_pct", "pos_b50_by_phase", "pos_b100_by_phase", "worst_phase"], r2)

# ---- 3. the margin label: per book per month, phase by phase
P("## 3. The margin label (a label: no position and no book is removed; the amendment L-1049 defines it)\n")
P("Per book and calendar month: the labelled positions (counted by their close block), their net $ as the backtest closed them, their result at liquidation, and the month % of D0 with the labelled positions at liquidation instead of their backtest exit "
  "(`month % = (the block's realised net + delta) / D0`; the realised net itself is the book's). Cell = n · net $ → result at liquidation $ · month % with them at liquidation (the book's own month % in the last column); every phase listed in `margin-months.tsv`.\n")
hd3 = ["book", "label", "month", "labelled positions: phase 0 / 250 / 500 / 750", "net $ (median phase)", "result at liquidation $ (median phase)", "month % of D0 with them at liquidation: phase 0 / 250 / 500 / 750", "the book's month % (median)", "worst phase (largest drop)"]
r3, t3 = [], []
sumrows = []
for c in IDS:
    for lab in LABS:
        for b in BLOCKS:
            rr = [mg[c][(p, b)] for p in PHASES]
            n = [int(r[f"{lab}_n"]) for r in rr]
            net = [f(r[f"{lab}_net_usd"]) for r in rr]
            liq = [f(r[f"{lab}_liq_usd"]) for r in rr]
            book = [f(r["book_net_usd"]) / D0 * 100 for r in rr]
            rep = [(f(r["book_net_usd"]) + f(r[f"{lab}_delta_usd"])) / D0 * 100 for r in rr]
            drop = [a - bb for a, bb in zip(book, rep)]
            iw = max(range(4), key=lambda i: drop[i])
            for p, r, x in zip(PHASES, rr, rep):
                t3.append([name(c), lab, b, p, r[f"{lab}_n"], r[f"{lab}_net_usd"], r[f"{lab}_liq_usd"], r[f"{lab}_delta_usd"], r["book_net_usd"], f"{f(r['book_net_usd']) / D0 * 100:.3f}", f"{x:.3f}"])
            if any(n):
                r3.append([name(c), lab, BN[b], " / ".join(map(str, n)), f"{med(net):,.0f}", f"{med(liq):,.0f}", " / ".join(f"{x:.1f}" for x in rep), f"{med(book):.1f}", f"phase {PHASES[iw]} ({drop[iw]:+.1f} pp)" if drop[iw] > 0 else "phase " + PHASES[iw]])
        tot = [sum(int(mg[c][(p, b)][f"{lab}_n"]) for b in BLOCKS) for p in PHASES]
        sumrows.append((c, lab, tot))
tsv("margin-months.tsv", ["book", "label", "block", "phase", "n_labelled", "net_usd_backtest", "liq_usd", "delta_usd", "book_net_usd", "book_month_pct_D0", "month_pct_with_labelled_at_liquidation"], t3)
if r3:
    table(hd3, r3)
else:
    P("No label of any kind fires in any (book, month, phase).\n")
P("**Labelled positions, all three months, per phase (phase 0 / 250 / 500 / 750):**\n")
head = ["book"] + [LABNAME[l] for l in LABS]
rows = []
for c in IDS:
    rows.append([name(c)] + [" / ".join(map(str, [x for (cc, ll, x) in sumrows if cc == c and ll == l][0])) for l in LABS])
table(head, rows)

# ---- 4. the account-level reading of the cross lines
P("## 4. The account's cross margin per calendar month (D0 = 10 000 $ at the first second, the realised result of the month, the open marks at the worst print): the lowest equity and how near the lines it came\n")
r4 = []
for c in IDS:
    for b in BLOCKS:
        rr = [mg[c][(p, b)] for p in PHASES]
        eq = [f(r["eq_min_usd"]) for r in rr]
        ra = [f(r["ratio_min"]) for r in rr]
        br1 = [int(r["A1_breach_s"]) for r in rr]
        br25 = [int(r["A2.5_breach_s"]) for r in rr]
        iw = min(range(4), key=lambda i: eq[i])
        r4.append([name(c), BN[b], f"{min(eq):,.0f}", f"{100 * min(eq) / D0:.1f}", f"phase {PHASES[iw]}", f"{min(ra):.2f}", " / ".join(map(str, br1)), " / ".join(map(str, br25))])
table(["book", "month", "lowest equity $ (worst phase)", "% of D0", "worst phase", "lowest equity / open notional", "seconds below mmr 1 %: phase 0 / 250 / 500 / 750", "seconds below mmr 2.5 %"], r4)
tsv("margin-account.tsv", ["book", "month", "eq_min_usd", "eq_min_pct_D0", "worst_phase", "ratio_min", "breach_s_1pct", "breach_s_2.5pct"], r4)

# ---- 5. the labelled positions listed
P("## 5. The labelled positions (coin, side, entry time GMT+4, worst move %, backtest exit %; `margin-positions-<cell>.tsv` lists every one with all six results at liquidation)\n")
for c in IDS:
    rows = mpos[c]
    with open(f"{out}/margin-positions-{c}.tsv", "w", encoding="utf-8", newline="") as fh:
        fh.write("\t".join(["cell", "phase", "block", "coin", "side", "t_open_gmt4", "t_close_gmt4", "lots", "notional_max_usd", "worst_move_pct", "t_worst_gmt4", "net_usd", "exit_pct", "liq_A1", "liq_A2.5", "liq_B2", "liq_B3", "liq_B5", "liq_B10"]) + "\n")
        for r in rows:
            fh.write("\t".join([r["cell"], r["phase"], r["block"], r["coin"], r["side"], r["t_open_gmt4"], r["t_close_gmt4"], r["lots"], r["notional_max_usd"], r["worst_move_pct"], r["t_worst_gmt4"], r["net_usd"], r["exit_pct"],
                                 r["liq_A1"], r["liq_A2.5"], r["liq_B2"], r["liq_B3"], r["liq_B5"], r["liq_B10"]]) + "\n")
    by_lab = collections.Counter()
    for r in rows:
        for l in LABS:
            by_lab[l] += r["liq_" + l] != ""
    P(f"**{name(c)}**: {len(rows)} labelled positions over the 4 phases ({', '.join(f'{l} {by_lab[l]}' for l in LABS)}); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):\n")
    deep = sorted(rows, key=lambda r: -f(r["worst_move_pct"]))[:25]
    table(["phase", "month", "coin", "side", "entry GMT+4", "worst move %", "backtest exit %", "net $", "labels"],
          [[r["phase"], BN.get(r["block"], r["block"]), r["coin"], r["side"], r["t_open_gmt4"], f"{f(r['worst_move_pct']):.1f}", f"{f(r['exit_pct']):.1f}", f"{f(r['net_usd']):,.1f}", ",".join(l for l in LABS if r["liq_" + l] != "")] for r in deep])

with open(out + "/ddm-j.md", "w", encoding="utf-8") as fh:
    fh.write("\n".join(md) + "\n")
print("ok", out, len(IDS), "books")
