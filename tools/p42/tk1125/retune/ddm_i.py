#!/usr/bin/env python3
"""TK-1125 retune run I, the drawdown measures D1 – D7 of the turbo-critic list (docs/research/reviews/tk1125-turbo-critic-2026-12-20-runh-dd-vol.md § 1) with FIX 1, 2, 3, 5.

Glue over the files of `alpha-wickentry retune run --marks` (`marks.tsv`, `positions.tsv`, `endlots.tsv`, `book.tsv`, `run.json`): sums, percentiles, counts and ratios of the engine's own columns; no trade is simulated here.
Owner: «не мы пока считаем по месяцам. с обнулением» — D1, D2, D3, D7 per CALENDAR MONTH (October, November, Dec 1-18), each month's series restarted at 0, per phase (4); NO continuous 79-day series.
D0 = 10 000 $. Every % is also given on the book's own peak open notional (FIX 5).
usage: ddm_i.py <ddm dir with t<timeout>/ and cells-ddm.map> <out dir>
"""
import csv, json, os, sys, collections, datetime, statistics as st

root, out = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/")
os.makedirs(out, exist_ok=True)
D0 = 10000.0
BLOCKS = ["2026-10", "2026-11", "2026-12"]
BN = {"2026-10": "October", "2026-11": "November", "2026-12": "Dec 1-18"}
PHASES = ["0", "250", "500", "750"]
TO = [600, 3600, 21600]
MAP = []
with open(f"{root}/cells-ddm.map", encoding="utf-8") as f:
    for ln in f:
        t = ln.rstrip("\n").split("\t")
        if len(t) >= 2:
            MAP.append((t[0], t[1]))
LABEL = dict(MAP)
IDS = [i for i, _ in MAP]
EDGE_OVER_RANK7 = 644.0  # run H: the best book's net over rank 7's (9 853 − 9 209 $), the turbo-critic's yardstick for D6
D6_BAR = EDGE_OVER_RANK7 / 2


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        rows = [ln for ln in f if not ln.startswith("#")]
    return list(csv.DictReader(rows, delimiter="\t"))


def med(v):
    return st.median(v) if v else float("nan")


def pct(v, q):
    """the q-quantile (0..1) by the nearest rank on the sorted list"""
    v = sorted(v)
    if not v:
        return float("nan")
    return v[min(len(v) - 1, max(0, int(q * len(v) + 0.999999) - 1))]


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
    with open(f"{out}/{name}", "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(head) + "\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")


def f1(x, d=1):
    return f"{x:.{d}f}"


data = {}
for T in TO:
    d = f"{root}/t{T}"
    if not os.path.exists(f"{d}/marks.tsv"):
        continue
    mk = {(r["cell"], r["phase"], r["block"]): r for r in rd(f"{d}/marks.tsv")}
    pos = collections.defaultdict(list)
    for r in rd(f"{d}/positions.tsv"):
        pos[(r["cell"], r["phase"])].append(r)
    el = collections.defaultdict(list)
    for r in rd(f"{d}/endlots.tsv"):
        el[(r["cell"], r["phase"])].append(r)
    bk = {}
    with open(f"{d}/book.tsv", encoding="utf-8") as f:
        f.readline()
        hdr = f.readline().rstrip("\n").split("\t")
        for ln in f:
            t = ln.rstrip("\n").split("\t")
            bk[(t[0], t[1], t[2])] = dict(zip(hdr, t))
    try:
        rj = json.load(open(f"{d}/run.json", encoding="utf-8"))
    except Exception:
        rj = {}
    data[T] = {"mk": mk, "pos": pos, "el": el, "bk": bk, "rj": rj}
assert 600 in data, "the 600 s run is the base"
base = data[600]


def num(r, k):
    return float(r[k])


def worst_phase(cell, key, T=600):
    """(value, phase) of the largest `key` over the 4 phases of one month: the worst phase"""
    return None


P("# TK-1125 retune run I — the drawdown, realised and marked (D1 – D7 of the turbo-critic list; tune months only)\n")
P("Every number comes from the engine's `--marks` run of the books below (the kept windows of the stored rules, 4 phases, the tune months). **Each calendar month restarts at 0** (the owner: «не мы пока считаем по месяцам. с обнулением»); "
  "there is no continuous 79-day series in this document. D0 = 10 000 $; % of peak = on the book's OWN peak open notional (max over the 4 phases and 3 months). "
  "A position open across a month boundary keeps its marks in both months (its entry price stays the entry price). The engine marks at the 1-s close of the tape (D1 close) and at the worst print inside the second (D1 worst print: the lowest print of a long, the highest of a short).\n")
P("Books: " + "; ".join(f"`{i}` = {LABEL[i]}" for i in IDS) + ".\n")

# ---- peak open and the checks against the stored book
peak = {}
for c in IDS:
    peak[c] = max(num(r, "peak_notional_usd") for (cc, p, b), r in base["mk"].items() if cc == c)
n_chk = n_eq = 0
mx_diff = 0.0
for (c, p, b), r in base["mk"].items():
    br = base["bk"].get((c, p, b))
    if br is None:
        continue
    n_chk += 1
    dd_book = float(br["dd"])
    mx_diff = max(mx_diff, abs(dd_book - num(r, "dd_real_usd")))
    n_eq += abs(dd_book - num(r, "dd_real_usd")) < 5e-3 and int(br["n_pos"]) == int(r["positions"])
P(f"**Check against the book (600 s): the engine's realised drawdown at 1-s resolution against the book's `dd`: {n_eq} of {n_chk} (cell, phase, month) rows equal (positions and drawdown to 0.005 $); largest difference {mx_diff:.4f} $** "
  "(the book's `dd` steps at each exit event, the marks' realised series at each second: two exits of opposite sign in one second may differ).\n")

# ---- D1 + D2: per month, per phase; worst phase named
P("## D1 / D2 — the drawdown per calendar month, each month from 0 (% of D0 = 10 000 $; median over the 4 phases and the WORST phase)\n")
P("Columns: D2 = realised drawdown (the series of closed positions at 1-s resolution; FIX 1: realised, median phase, each month from 0 — **a floor**); D1 close = the marked drawdown with every open lot marked at the 1-s close; "
  "D1 worst = the same with the worst print of the second. Worst phase = the phase with the largest D1 worst print drawdown of that month.\n")
rows1, tsv1 = [], []
agg = {}
for c in IDS:
    row = [f"`{c}` {LABEL[c]}", f"{peak[c]:,.0f}"]
    wmax = (-1.0, None, None)
    wreal = (-1.0, None, None)
    for b in BLOCKS:
        r4 = {p: base["mk"][(c, p, b)] for p in PHASES if (c, p, b) in base["mk"]}
        real = {p: num(r, "dd_real_usd") for p, r in r4.items()}
        cl = {p: num(r, "dd_mtm_close_usd") for p, r in r4.items()}
        wo = {p: num(r, "dd_mtm_worst_usd") for p, r in r4.items()}
        pw = max(wo, key=wo.get)
        pr = max(real, key=real.get)
        wmax = max(wmax, (wo[pw], b, pw))
        wreal = max(wreal, (real[pr], b, pr))
        pk = peak[c]
        row += [f"{100 * med(list(real.values())) / D0:.2f} ({100 * real[pr] / D0:.2f}, ph {pr})", f"{100 * med(list(cl.values())) / D0:.2f} ({100 * max(cl.values()) / D0:.2f})",
                f"{100 * med(list(wo.values())) / D0:.2f} ({100 * wo[pw] / D0:.2f}, ph {pw})", f"{100 * wo[pw] / pk:.1f}"]
        for p in PHASES:
            tsv1.append([c, LABEL[c], b, p, f"{real[p]:.2f}", f"{cl[p]:.2f}", f"{wo[p]:.2f}", f"{num(r4[p], 'net_real_usd'):.2f}", f"{pk:.0f}"])
    agg[c] = {"d1": wmax, "d2": wreal}
    row += [f"{wmax[0]:,.0f} $ = {100 * wmax[0] / D0:.2f} % of D0 = {100 * wmax[0] / peak[c]:.1f} % of peak ({BN[wmax[1]]}, phase {wmax[2]})"]
    rows1.append(row)
h1 = ["book", "peak open $"]
for b in BLOCKS:
    h1 += [f"{BN[b]}: D2 realised, median (worst phase)", f"{BN[b]}: D1 close, median (worst)", f"{BN[b]}: D1 worst print, median (worst phase)", f"{BN[b]}: D1 worst phase, % of peak open"]
h1 += ["the worst phase of the three months (D1 worst print)"]
table(h1, rows1)
tsv("d1-d2-months.tsv", ["cell", "book", "month", "phase", "dd_real_usd", "dd_mtm_close_usd", "dd_mtm_worst_usd", "net_real_usd", "peak_open_usd"], tsv1)

# ---- D3: the worst instant per book (over months and phases)
P("## D3 — the worst instant: U_min = the lowest sum of the marks of the open lots (unrealised result), the worst print of the second (each month from 0; the worst of 3 months × 4 phases per book)\n")
rows3 = []
for c in IDS:
    best = None
    for (cc, p, b), r in base["mk"].items():
        if cc != c:
            continue
        u = num(r, "float_min_worst_usd")
        if best is None or u < best[0]:
            best = (u, p, b, r)
    u, p, b, r = best
    t = int(float(r["t_umin_unix_s"])) if r["t_umin_unix_s"] not in ("", "-1") else None
    when = datetime.datetime.fromtimestamp(t, datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%S UTC") if t else "n/a"
    nt = num(r, "notional_umin_usd")
    rows3.append([f"`{c}` {LABEL[c]}", f"{BN[b]}, phase {p}", when, r["coins_umin"] or "n/a", r["lots_umin"], f"{nt:,.0f}", f"{u:,.0f}", f"{100 * u / D0:.2f}", f"{100 * u / nt:.2f}" if nt else "n/a",
                  f"{100 * u / peak[c]:.1f}"])
table(["book", "month, phase", "second", "coins (symbol:lots)", "lots open", "open notional $", "U_min $", "% of D0", "% of that notional", "% of peak open"], rows3)
tsv("d3.tsv", ["book", "month_phase", "second", "coins", "lots", "notional", "u_min", "pct_d0", "pct_notional", "pct_peak"], rows3)

# ---- D4: adverse move per position
P("## D4 — the adverse move of each position (the engine's `mae`: the worst print against the entry before the exit, in % of the entry notional; a position's value = the mean over its lots, equal lots)\n")
P("Counts of positions beyond −10 / −20 / −33 / −50 / −100 % of notional (≙ liquidated at an isolated 10× / 5× / 3× / 2× / 1×; maintenance margin ignored, so these are the earliest liquidation moves; for a short the −100 % is the price doubling). Median over the 4 phases; the worst phase is the one with the deepest single position.\n")
rows4, tsv4 = [], []
d4max = {}
for c in IDS:
    per = {}
    for p in PHASES:
        v = [float(r["mae_mean_bps"]) / 100 for r in base["pos"].get((c, p), [])]
        w = [float(r["mae_worst_bps"]) / 100 for r in base["pos"].get((c, p), [])]
        per[p] = (v, w)
    ph_w = min(PHASES, key=lambda p: min(per[p][0]) if per[p][0] else 0.0)
    q = lambda f: med([f(per[p][0]) for p in PHASES])
    # p50 / p90 / p99 of the adverse magnitude = quantiles of the signed values from the deep side
    p50 = q(lambda v: -pct([-x for x in v], 0.5))
    p90 = q(lambda v: -pct([-x for x in v], 0.9))
    p99 = q(lambda v: -pct([-x for x in v], 0.99))
    mxm = min(min(per[p][0]) if per[p][0] else 0.0 for p in PHASES)
    mxl = min(min(per[p][1]) if per[p][1] else 0.0 for p in PHASES)
    cnt = {th: med([sum(1 for x in per[p][0] if x <= -th) for p in PHASES]) for th in (10, 20, 33, 50, 100)}
    cnt_w = {th: max(sum(1 for x in per[p][0] if x <= -th) for p in PHASES) for th in (10, 20, 33, 50, 100)}
    n = med([len(per[p][0]) for p in PHASES])
    d4max[c] = mxm
    rows4.append([f"`{c}` {LABEL[c]}", f"{n:.0f}", f"{p50:.2f}", f"{p90:.2f}", f"{p99:.2f}", f"{mxm:.1f} (phase {ph_w})", f"{mxl:.1f}"] + [f"{cnt[t]:.0f} ({cnt_w[t]})" for t in (10, 20, 33, 50, 100)])
    tsv4.append([c, LABEL[c], n, p50, p90, p99, mxm, mxl] + [cnt[t] for t in (10, 20, 33, 50, 100)])
table(["book", "positions per phase (median)", "p50 %", "p90 %", "p99 %", "max % (the deepest position of the 4 phases)", "deepest single lot %", "beyond −10 %", "beyond −20 %", "beyond −33 %", "beyond −50 %", "beyond −100 % (a short at 1× isolated is gone)"], rows4)
P("The five count columns: median over the phases (the most in any phase).\n")
tsv("d4.tsv", ["cell", "book", "positions_per_phase", "p50", "p90", "p99", "max_position", "max_lot", "n_lt_10", "n_lt_20", "n_lt_33", "n_lt_50", "n_lt_100"], tsv4)

# ---- D5: the smallest deposit
P("## D5 — the smallest deposit that never falls below the maintenance margin (profits are not a cushion: D_min = max over time of [−U(t) + mmr × N(t)], U = the marked result of the open lots at the worst print, N = the open notional)\n")
rows5 = []
for c in IDS:
    out5 = []
    for col, nm in (("d_min_1pct_usd", "1 %"), ("d_min_2_5pct_usd", "2.5 %")):
        best = max(((num(r, col), p, b) for (cc, p, b), r in base["mk"].items() if cc == c))
        out5.append((best, nm))
    pk = peak[c]
    row = [f"`{c}` {LABEL[c]}"]
    for (v, p, b), nm in out5:
        row += [f"{v:,.0f} ({BN[b]}, ph {p})", f"{100 * v / D0:.1f}", f"{pk / v:.2f}" if v > 0 else "n/a"]
    rows5.append(row)
table(["book", "D_min at mmr 1 % $", "% of D0", "L_max = peak open / D_min ×", "D_min at mmr 2.5 % $", "% of D0", "L_max ×"], rows5)
tsv("d5.tsv", ["book", "dmin_1pct", "pct_d0_1", "lmax_1", "dmin_2_5pct", "pct_d0_2_5", "lmax_2_5"], rows5)

# ---- D6: the lots the end of the tape closes
P("## D6 — the lots closed by the end of the tape (the engine's `how` 3), at the tape kept after a window's end of 600 s (the engine's TIMEOUT), 3 600 s and 21 600 s\n")
rows6, tsv6 = [], []
d6net = {}
for c in IDS:
    for T in TO:
        if T not in data:
            continue
        dT = data[T]
        n_end, net_end, net_all = [], [], []
        secs, nets = [], []
        for p in PHASES:
            ee = dT["el"].get((c, p), [])
            n_end.append(len(ee))
            net_end.append(sum(float(r["net_usd"]) for r in ee))
            secs += [float(r["seconds"]) for r in ee]
            nets += [float(r["net_usd"]) for r in ee]
            net_all.append(sum(num(dT["bk"][(c, p, b)], "net") for b in BLOCKS))
        wo = max(num(dT["mk"][(c, p, b)], "dd_mtm_worst_usd") for p in PHASES for b in BLOCKS)
        d6net[(c, T)] = (med(net_all), med(net_end), med(n_end))
        rows6.append([f"`{c}` {LABEL[c]}", T, f"{med(n_end):.0f}", f"{med(net_end):,.0f}", f"{med(net_all):,.0f}", f"{pct(secs, 0.5):,.0f}" if secs else "—", f"{min(secs):,.0f}" if secs else "—",
                      f"{med(nets):,.1f}" if nets else "—", f"{100 * wo / D0:.2f}"])
        tsv6.append(rows6[-1])
table(["book", "tape kept after the window end, s", "end-of-tape lots (median phase)", "their net $ (median phase)", "net $ of the book (3 months, median phase)", "seconds fill → forced close, p50", "min", "net $ per lot, median", "D1 worst print, worst month × phase, % of D0"], rows6)
tsv("d6.tsv", ["book", "timeout_s", "n_end", "net_end", "net_all", "sec_p50", "sec_min", "net_per_lot_median", "d1_worst_pct"], tsv6)
rjl = []
for T in TO:
    if T in data:
        rj = data[T]["rj"]
        dr = {c["block"]: c.get("wins_dropped_at_tape_end", 0) for c in rj.get("contexts", [])}
        rjl.append(f"{T} s: {rj.get('windows')} windows in the three blocks, dropped at the end of the tape " + ", ".join(f"{BN[b]} {dr.get(b, 0)}" for b in BLOCKS) + f" (total {sum(dr.values())})")
P("Windows the runs read (the engine drops a window whose tape need runs past the last readable day, so a longer kept tape drops more windows at the end of the tape, and their net leaves the book: part of any fall of the net below is that, not the tail): " + "; ".join(rjl) + ".\n")

# ---- D7: time under water
P("## D7 — the time under water: the share of the in-market seconds with the marked open result below −1 % / −5 % of D0 (worst print; each month from 0; median over the phases and the worst phase)\n")
rows7 = []
for c in IDS:
    row = [f"`{c}` {LABEL[c]}"]
    for b in BLOCKS:
        s1 = {p: 100 * num(base["mk"][(c, p, b)], "u1_worst_s") / max(num(base["mk"][(c, p, b)], "in_market_s"), 1) for p in PHASES}
        s5 = {p: 100 * num(base["mk"][(c, p, b)], "u5_worst_s") / max(num(base["mk"][(c, p, b)], "in_market_s"), 1) for p in PHASES}
        row += [f"{med(list(s1.values())):.2f} ({max(s1.values()):.2f})", f"{med(list(s5.values())):.2f} ({max(s5.values()):.2f})"]
    rows7.append(row)
h7 = ["book"]
for b in BLOCKS:
    h7 += [f"{BN[b]}: U < −1 % of D0, %", f"{BN[b]}: U < −5 %, %"]
table(h7, rows7)
P("Each cell: median over the 4 phases (the worst phase).\n")
tsv("d7.tsv", h7, rows7)

# ---- the read rule
P("## The read rule (written before the numbers; a label, no book is removed)\n")
P("«the small drawdown holds marked» if D1 worst phase ≤ 2 × D2 and D4 max is better than −33 %; «the small drawdown is the realised measure's, the book carries an open tail» if D1 > 2 × D2, or D4 max is beyond −50 %, "
  f"or D6 shows the net of the book at 3 600 / 21 600 s falling below its 600 s net by more than {D6_BAR:.0f} $ (half of the {EDGE_OVER_RANK7:.0f} $ edge of run H's best book over rank 7). "
  "D1 = the largest marked drawdown at the worst print over the 3 months × 4 phases; D2 = the largest realised drawdown over the same; both each month from 0. A book that meets neither is «between».\n")
rrows = []
for c in IDS:
    d1 = agg[c]["d1"][0]
    d2 = agg[c]["d2"][0]
    ratio = d1 / d2 if d2 > 0 else float("inf")
    mr = max((num(r, "dd_mtm_worst_usd") / num(r, "dd_real_usd")) for (cc, p, b), r in base["mk"].items() if cc == c and num(r, "dd_real_usd") > 0)
    dn = [d6net[(c, T)][0] - d6net[(c, 600)][0] for T in (3600, 21600) if (c, T) in d6net]
    d6_fall = min(dn) if dn else float("nan")
    holds = ratio <= 2 and d4max[c] > -33
    tail = ratio > 2 or d4max[c] <= -50 or (dn and d6_fall < -D6_BAR)
    lab = "the small drawdown holds marked" if holds and not tail else ("the small drawdown is the realised measure's, the book carries an open tail" if tail else "between (neither rule fires)")
    rrows.append([f"`{c}` {LABEL[c]}", f"{d1:,.0f}", f"{d2:,.0f}", f"{ratio:.2f}", f"{mr:.2f}", f"{d4max[c]:.1f}", f"{d6_fall:,.0f}" if dn else "n/a", lab])
table(["book", "D1 worst phase $", "D2 worst phase $", "D1 / D2", "largest D1/D2 of one month × phase", "D4 max %", "D6: net at 3 600 / 21 600 s minus net at 600 s (the lower), $", "label"], rrows)
tsv("read-rule.tsv", ["book", "d1", "d2", "ratio", "max_month_ratio", "d4_max", "d6_fall", "label"], rrows)

with open(f"{out}/ddm-i.md", "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(md) + "\n")
print("ok", out, len(IDS), "books")
