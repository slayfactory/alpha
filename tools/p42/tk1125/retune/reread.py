#!/usr/bin/env python3
"""TK-1125 retune, re-read without bar (b): glue over the reducer's STORED columns (no engine run, no money computed here).

Reads, per reading, the reducer's `cells-scored.tsv`, `calmonth-finalists.tsv`, `retune-report.md`, `rings-to-run.tsv`
(`alpha-wick retune-report --min-pos-per30 <bar> --top-plateau 5`) and the stage cell files `<root>/<stage>/cells.tsv`.
It only filters, groups, counts and ranks those columns; every money number (S, month %, drawdown, win rate, positions) is the reducer's.
usage: reread.py <retune root> <out dir> <name=reducer dir> ...   (the first reading is the registered one, bar 100)
"""
import csv, itertools, re, sys, collections
import numpy as np

AX = ["E11", "E2", "E1", "E3", "E9", "E13"]
COND = "abcdehp"
root, out = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/"
readings = [a.split("=", 1) for a in sys.argv[3:]]
REG = readings[0][0]


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return None


scored = {n: {r["cell"]: r for r in rd(d.rstrip("/") + "/cells-scored.tsv")} for n, d in readings}
cellfile = {}
for st in ("s2", "s2r3"):
    for r in rd(root + st + "/cells.tsv"):
        cellfile[st + ":" + r["cell"]] = r
md = []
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


# ---------------------------------------------------------------- 1. the conditions, registered reading, per stage
reg = scored[REG]
groups = [("s1", lambda r: r["stage"] == "s1"), ("s1b", lambda r: r["stage"] == "s1b"),
          ("s2 R1", lambda r: r["stage"] == "s2" and r["region"] == "R1"),
          ("s2 R2", lambda r: r["stage"] == "s2" and r["region"] == "R2"),
          ("s2 R3", lambda r: r["stage"] == "s2" and r["region"] == "R3"),
          ("s2 all", lambda r: r["stage"] == "s2")]
rows1 = []
for g, sel in groups:
    rs = [r for r in reg.values() if sel(r)]
    n = len(rs)
    adm = sum(r["admitted"] == "1" for r in rs)
    for c in COND:
        fails = sum(r[c] == "0" for r in rs)
        unk = sum(r[c] == "" for r in rs)
        only = sum(r[c] == "0" and all(r[o] == "1" for o in COND if o != c) for r in rs)
        rows1.append((g, n, adm, c, fails, f"{100.0 * fails / n:.1f}", only, f"{100.0 * only / n:.1f}", unk))
    rows1.append((g, n, adm, "f(mark)", sum(r["f_flag"] == "1" for r in rs), "", "", "", ""))
tsv("conditions.tsv", ["group", "cells", "admitted", "cond", "fails", "fails_pct", "only_it", "only_it_pct", "unknown"], rows1)
P("## Conditions by stage (registered reading; `fails` = cells with that condition 0, `only it` = it is 0 and all other six are 1)\n")
table(["group", "cells", "admitted", "cond", "fails", "% of cells", "only it", "% of cells", "unknown"], rows1)

# ---------------------------------------------------------------- 2. the plateau, per reading
regions = collections.defaultdict(list)
for k, r in cellfile.items():
    regions[r["group"].split(":", 1)[1]].append(k)


def lattice(ks):
    vals = {}
    for a in AX:
        vs = {(num(cellfile[k]["V_" + a]) if num(cellfile[k]["V_" + a]) is not None else cellfile[k]["V_" + a]) for k in ks}
        vals[a] = sorted(vs, key=lambda x: (isinstance(x, str), x))
    rank = {a: {v: i for i, v in enumerate(vals[a])} for a in AX}
    shape = tuple(len(vals[a]) for a in AX)
    coord = {}
    for k in ks:
        coord[k] = tuple(rank[a][num(cellfile[k]["V_" + a]) if num(cellfile[k]["V_" + a]) is not None else cellfile[k]["V_" + a]] for a in AX)
    return shape, coord


def block_stack(arr, shape):
    """arr: the lattice array; returns the (729, n_interior) stack of the 3^6 neighbourhood and the interior coordinates."""
    inner = tuple(slice(1, n - 1) for n in shape)
    st = []
    for d in itertools.product((-1, 0, 1), repeat=6):
        sl = tuple(slice(1 + di, n - 1 + di) for di, n in zip(d, shape))
        st.append(arr[sl].reshape(-1))
    return np.array(st), inner


bar_of = {n: None for n, _ in readings}
res = {}  # (reading, region) -> dict
cand_rows = []
regional = []
for name, d in readings:
    sc = scored[name]
    for rg, ks in sorted(regions.items()):
        shape, coord = lattice(ks)
        adm = np.full(shape, np.nan)
        S = np.full(shape, np.nan)
        p30 = np.full(shape, np.nan)
        p30m = np.full(shape, np.nan)
        for k in ks:
            r = sc.get(k)
            if r is None:
                continue
            adm[coord[k]] = 1.0 if r["admitted"] == "1" else 0.0
            S[coord[k]] = float(r["S"])
            p30[coord[k]] = float(r["pos30_min"])
            p30m[coord[k]] = float(r["pos30_med"])
        A, inner = block_stack(adm, shape)
        complete = ~np.isnan(A).any(axis=0)
        share = np.where(complete, np.nansum(A, axis=0) / 729.0, np.nan)
        Sb, _ = block_stack(S, shape)
        plat = np.where(complete, np.nanpercentile(np.where(np.isnan(Sb), 0, Sb), 25, axis=0), np.nan)
        med = np.where(complete, np.nanmedian(np.where(np.isnan(Sb), 0, Sb), axis=0), np.nan)
        me = S[inner].reshape(-1)
        spike_ok = me <= 1.5 * med
        qual = complete & (share >= 0.9) & (plat > 0) & spike_ok
        P30b, _ = block_stack(p30, shape)
        P30mb, _ = block_stack(p30m, shape)
        inv = {v: k for k, v in coord.items()}
        inner_coords = np.array(list(itertools.product(*[range(1, n - 1) for n in shape])))
        n_complete = int(complete.sum())
        order = np.argsort(-np.where(complete, share, -1), kind="stable")
        bi = int(order[0])
        best_cell = inv.get(tuple(int(x) for x in inner_coords[bi]), "")
        bc = tuple(int(x) for x in inner_coords[bi])
        bkeys = [inv[tuple(c + di for c, di in zip(bc, dd))] for dd in itertools.product((-1, 0, 1), repeat=6) if tuple(c + di for c, di in zip(bc, dd)) in inv]
        res[(name, rg)] = dict(bkeys=bkeys, 
            cells=len(ks), admitted=int(np.nansum(adm)), complete=n_complete, best=float(share[bi]), best_cell=best_cell,
            ge=lambda t, share=share: int((share >= t - 1e-12).sum()),
            qual=int(qual.sum()),
            best_p30min=(float(np.min(P30b[:, bi])), float(np.median(P30b[:, bi]))),
            best_p30med=(float(np.min(P30mb[:, bi])), float(np.median(P30mb[:, bi]))),
            best_lt=[int((P30b[:, bi] < t).sum()) for t in (100, 50, 25)],
        )
        # candidates in plateau order (those that qualify first), the reducer's own order of § 6
        idx = [i for i in range(len(share)) if complete[i]]
        idx.sort(key=lambda i: (-plat[i], i))
        for rank_, i in enumerate(idx[:40]):
            if rank_ < 3:
                ck = inv.get(tuple(int(x) for x in inner_coords[i]), "")
                cc = tuple(int(x) for x in inner_coords[i])
                bk = [inv[tuple(c + di for c, di in zip(cc, dd))] for dd in itertools.product((-1, 0, 1), repeat=6)]
                bp = [float(sc[k]["pos30_min"]) for k in bk]
                regional.append((name, rg, rank_ + 1, ck, f"{float(sc[ck]['S']):.2f}", f"{plat[i]:.2f}", f"{100 * share[i]:.1f}", "pass" if qual[i] else "FAIL",
                                 f"{float(sc[ck]['pos30_min']):.0f} / {float(sc[ck]['pos30_med']):.0f}", f"{min(bp):.0f} / {float(np.median(bp)):.0f}",
                                 " / ".join(f"{float(sc[ck]['m_' + m]):.1f}" for m in ("October 2026", "November 2026", "December 1–18 2026"))))
            cand_rows.append((name, rg, rank_ + 1, inv.get(tuple(int(x) for x in inner_coords[i]), ""), f"{plat[i]:.4f}", f"{100 * share[i]:.1f}", int(qual[i])))

tsv("plateau-candidates-top40.tsv", ["reading", "region", "rank_by_plateau", "cell", "plateau_S25", "block_admitted_pct", "qualifies"], cand_rows)
P("## The plateau by reading (blocks of 3^6 = 729 cells; the bar of the block is 90 %)\n")
rows2 = []
for name, d in readings:
    for rg in sorted(regions):
        x = res[(name, rg)]
        rows2.append((name, rg, x["cells"], x["admitted"], x["complete"], f"{100 * x['best']:.1f}", x["best_cell"], x["ge"](0.9), x["ge"](0.85), x["ge"](0.8), x["ge"](0.7), x["ge"](0.5), x["qual"]))
tsv("plateau-readings.tsv", ["reading", "region", "cells", "admitted", "complete_blocks", "best_share_pct", "best_cell", "blocks_ge90", "blocks_ge85", "blocks_ge80", "blocks_ge70", "blocks_ge50", "qualify_before_ring"], rows2)
table(["reading", "region", "cells", "admitted", "complete blocks", "best block %", "best cell", "≥90", "≥85", "≥80", "≥70", "≥50", "qualify (before ring)"], rows2)
tsv("plateau-top3-per-region.tsv", ["reading", "region", "rank_by_plateau", "cell", "S", "plateau_S25", "block_admitted_pct", "qualifies_before_ring", "cell_pos30_min_med", "block_pos30_min_min_median", "m_Oct_Nov_Dec1-18_pct_per30"], regional)
P("## The best three candidates of each region by plateau score (own S and plateau in % of D0 per 30 days; positions per 30 days of the cell and, in the block, the lowest / median of its 729 cells' pos30_min; m = the cell's month % per 30 days, median over phases)\n")
table(["reading", "region", "#", "cell", "own S", "plateau", "block adm %", "qualifies", "cell pos30 min / med", "block pos30_min: lowest / median", "m Oct / Nov / Dec1–18"], regional)
P("## Positions per 30 days inside the best block of each region (pos30_min of a cell = its lowest (phase, tune block) value; pos30_med = the median of them)\n")
rows2b = []
for name, d in readings:
    for rg in sorted(regions):
        x = res[(name, rg)]
        rows2b.append((name, rg, x["best_cell"], f"{100 * x['best']:.1f}", f"{x['best_p30min'][0]:.1f}", f"{x['best_p30min'][1]:.1f}", f"{x['best_p30med'][0]:.1f}", f"{x['best_p30med'][1]:.1f}", x["best_lt"][0], x["best_lt"][1], x["best_lt"][2]))
tsv("best-block-positions.tsv", ["reading", "region", "best_cell", "share_pct", "pos30_min_min", "pos30_min_median", "pos30_med_min", "pos30_med_median", "cells_lt100", "cells_lt50", "cells_lt25"], rows2b)
table(["reading", "region", "best cell", "share %", "pos30_min: min", "median", "pos30_med: min", "median", "cells < 100", "< 50", "< 25"], rows2b)

P("## Who refuses the missing cells of the best block (registered reading)\n")
rows_bb = []
for rg in sorted(regions):
    x = res[(REG, rg)]
    rs = [scored[REG][k] for k in x["bkeys"]]
    ref = [r for r in rs if r["admitted"] != "1"]
    b_only = [r for r in ref if r["b"] == "0" and all(r[c] == "1" for c in "acdehp")]
    b_and = [r for r in ref if r["b"] == "0" and r not in b_only]
    oth = [r for r in ref if r["b"] != "0"]
    mdn = lambda v: f"{sorted(v)[len(v) // 2]:.2f}" if v else ""
    rows_bb.append((rg, x["best_cell"], len(rs), len(rs) - len(ref), len(ref), len(b_only), len(b_and), len(oth),
                    f"{min(float(r['S']) for r in b_only):.2f} / {mdn([float(r['S']) for r in b_only])}" if b_only else "",
                    f"{min(float(r['pos30_min']) for r in b_only):.0f} / {mdn([float(r['pos30_min']) for r in b_only])}" if b_only else ""))
tsv("best-block-refusals.tsv", ["region", "best_cell", "block_cells", "admitted", "refused", "refused_by_b_only", "refused_by_b_and_others", "refused_not_by_b", "S_min_median_of_b_only", "pos30_min_min_median_of_b_only"], rows_bb)
table(["region", "best cell", "block cells", "admitted", "refused", "by (b) only", "by (b) and others", "not by (b)", "S of the (b)-only: lowest / median", "pos30_min of the (b)-only: lowest / median"], rows_bb)

# cross-check: the readings' admission recomputed from the REGISTERED reading's columns (bar b replaced), against the reducer's own run
P("## Cross-check: admission recomputed in glue from the registered reading's stored columns against each reducer run\n")
bars = {}
for name, d in readings:
    m = re.search(r"min-pos-per30[= ](\S+)", open(d.rstrip("/") + "/cmd.txt").read()) if False else None
    bars[name] = None
rows_x = []
for name, d in readings:
    try:
        txt = open(d.rstrip("/") + "/retune-report.md", encoding="utf-8").read()
    except OSError:
        txt = ""
    m = re.search(r"bar \(b\) is (\d+) positions per 30 days", txt)
    bar = float(m.group(1)) if m else 100.0
    bars[name] = bar
    bad = 0
    n = 0
    sdiff = 0.0
    for k, r in reg.items():
        o = scored[name].get(k)
        if o is None:
            bad += 1
            continue
        n += 1
        b_ok = float(r["pos30_min"]) >= bar if r["pos30_min"] not in ("", "none") else False
        others = all(r[c] == "1" for c in "acdehp")
        mine = 1 if (b_ok and others) else 0
        bad += int(mine != int(o["admitted"]))
        sdiff = max(sdiff, abs(float(r["S"]) - float(o["S"])))
    rows_x.append((name, f"{bar:g}", n, bad, f"{sdiff:.6f}"))
tsv("crosscheck.tsv", ["reading", "bar_b", "cells", "admission_mismatches", "max_abs_S_diff_vs_registered"], rows_x)
table(["reading", "bar (b)", "cells", "admission mismatches (glue vs reducer)", "max |S − S registered|"], rows_x)

# ---------------------------------------------------------------- 3. the top centres by calendar month
MONTH = {"2026-10": "October (31 d)", "2026-11": "November (30 d)", "2026-12": "December 1–18 (18 d)"}
fin = {}
for name, d in readings:
    rows = rd(d.rstrip("/") + "/calmonth-finalists.tsv")
    by = collections.defaultdict(lambda: collections.defaultdict(list))
    for r in rows:
        if r["key"] in MONTH:
            by[r["cell"]][r["key"]].append(r)
    fin[name] = by


def med(rs, col):
    v = sorted(float(r[col]) for r in rs)
    n = len(v)
    return v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2


def mrow(by, cell):
    out_ = []
    for key in MONTH:
        rs = by.get(cell, {}).get(key, [])
        if not rs:
            out_.append(("", "", "", "", "", ""))
            continue
        p = sorted(float(r["pct"]) for r in rs)
        out_.append((f"{med(rs, 'positions'):.0f}", f"{med(rs, 'pct'):.2f}", f"{p[0]:.1f} … {p[-1]:.1f}", f"{med(rs, 'dd_pct'):.2f}", f"{med(rs, 'wr'):.1f}", f"{med(rs, 'pct30'):.2f}"))
    return out_


top_rows = []
P("## The top 5 centres of each reading, tune months from the stored book (median over the 4 phases; % of D0 = 10 000 $; the phase band is min … max of the month %)\n")
for name, d in readings:
    txt = open(d.rstrip("/") + "/retune-report.md", encoding="utf-8").read()
    tops = re.findall(r"^### `([^`]+)` — top plateau #(\d+) \(block admitted ([\d.]+) %, qualifies (yes|no)\)", txt, flags=re.M)
    tops = sorted(tops, key=lambda t: int(t[1]))
    P(f"### Reading `{name}` (bar (b) {bars[name]:g} positions per 30 days)\n")
    heads = ["cell", "region", "rank", "block adm %", "qual", "S", "pos30 min / med"]
    for key in MONTH:
        heads += [f"{key[5:]} pos", "%", "band", "dd %", "wr %"]
    heads += [f"{key[5:]} %/30 d" for key in MONTH]
    rows = []
    for cell, rk, sh, q in tops:
        s = scored[name][cell]
        mr = mrow(fin[name], cell)
        rows.append([cell, s["region"], rk, sh, q, f"{float(s['S']):.2f}", f"{float(s['pos30_min']):.0f} / {float(s['pos30_med']):.0f}"] + [x for m in mr for x in m[:5]])
        rows[-1] += [m[5] for m in mr]
        top_rows.append([name] + rows[-1])
    ctrl = []
    for c in ("ctrl:0", "ctrl:1"):
        s = scored[name][c]
        mr = mrow(fin[name], c)
        ctrl.append([c + " (live " + ("R3" if c == "ctrl:0" else "R2") + ")", "", "", "", "", f"{float(s['S']):.2f}", f"{float(s['pos30_min']):.0f} / {float(s['pos30_med']):.0f}"] + [x for m in mr for x in m[:5]] + [m[5] for m in mr])
    table(heads, rows + ctrl)
tsv("top5-by-month.tsv", ["reading", "cell", "region", "rank", "block_adm_pct", "qualifies", "S", "pos30_min_med"] + [f"{k}_{c}" for k in MONTH for c in ("positions", "pct", "pct_band", "dd_pct", "wr")] + [f"{k}_pct30" for k in MONTH], top_rows)

# ---------------------------------------------------------------- 4. is a centre good only because it trades little?
P("## Does S depend on the reading, or on the positions? (stage 2, all regions)\n")
s2 = [r for r in reg.values() if r["stage"] == "s2"]
P(f"S is computed from the month % only, never from bar (b): the maximum |S − S registered| over the 44 741 cells is in the cross-check table above (0 = equal in every reading).\n")


def ranks(v):
    o = np.argsort(v, kind="stable")
    r = np.empty(len(v))
    r[o] = np.arange(len(v), dtype=float)
    # average ties
    vs = np.asarray(v)[o]
    i = 0
    while i < len(vs):
        j = i
        while j + 1 < len(vs) and vs[j + 1] == vs[i]:
            j += 1
        r[o[i:j + 1]] = (i + j) / 2.0
        i = j + 1
    return r


def spearman(x, y):
    rx, ry = ranks(np.asarray(x)), ranks(np.asarray(y))
    return float(np.corrcoef(rx, ry)[0, 1])


rows4 = []
for g in ("R1", "R2", "R3", "all"):
    rs = [r for r in s2 if g == "all" or r["region"] == g]
    S = [float(r["S"]) for r in rs]
    p = [float(r["pos30_min"]) for r in rs]
    ok_other = [all(r[c] == "1" for c in "acdehp") for r in rs]
    so = [s for s, o in zip(S, ok_other) if o]
    po = [x for x, o in zip(p, ok_other) if o]
    rows4.append((g, len(rs), f"{spearman(S, p):+.3f}", len(so), f"{spearman(so, po):+.3f}" if len(so) > 2 else ""))
tsv("spearman-S-vs-positions.tsv", ["region", "cells", "spearman_S_pos30min_all", "cells_passing_all_but_b", "spearman_S_pos30min_those"], rows4)
P("Spearman rank correlation of S with pos30_min (all cells; and only the cells that pass every condition except (b)):\n")
table(["region", "cells", "ρ(S, pos30_min), all", "cells passing a, c, d, e, h, p", "ρ, those"], rows4)
P("Cells by positions per 30 days (pos30_min), stage 2, all regions:\n")
bk = [(0, 25), (25, 50), (50, 100), (100, 1e9)]
rows4b = []
for lo, hi in bk:
    rs = [r for r in s2 if lo <= float(r["pos30_min"]) < hi]
    ok = [r for r in rs if all(r[c] == "1" for c in "acdehp")]
    Sall = sorted(float(r["S"]) for r in rs)
    So = sorted(float(r["S"]) for r in ok)
    mdn = lambda v: f"{(v[len(v) // 2] if len(v) % 2 else (v[len(v) // 2 - 1] + v[len(v) // 2]) / 2):.2f}" if v else ""
    rows4b.append((f"{lo:g} – {hi:g}" if hi < 1e8 else f"≥ {lo:g}", len(rs), f"{100.0 * sum(s > 0 for s in Sall) / max(1, len(Sall)):.1f}", mdn(Sall), len(ok), f"{100.0 * sum(s > 0 for s in So) / max(1, len(So)):.1f}" if So else "", mdn(So), f"{max(Sall):.2f}" if Sall else ""))
tsv("pos30-buckets.tsv", ["pos30_min", "cells", "S_gt0_pct", "S_median", "pass_all_but_b", "S_gt0_pct_those", "S_median_those", "S_max"], rows4b)
table(["pos30_min", "cells", "S > 0, %", "median S", "pass all but (b)", "S > 0, % of those", "median S of those", "max S"], rows4b)
P("The top 5 admitted stage-2 cells by S in each reading, with their positions:\n")
rows4c = []
for name, d in readings:
    adm = [r for r in scored[name].values() if r["stage"] == "s2" and r["admitted"] == "1"]
    adm.sort(key=lambda r: -float(r["S"]))
    for i, r in enumerate(adm[:5]):
        by = fin[name]
        mr = mrow(by, r["cell"])
        rows4c.append([name, i + 1, r["cell"], r["region"], f"{float(r['S']):.2f}", f"{float(r['pos30_min']):.0f} / {float(r['pos30_med']):.0f}", reg[r["cell"]]["admitted"]] + [f"{m[0]} / {m[1]}" for m in mr])
tsv("top5-admitted-by-S.tsv", ["reading", "rank", "cell", "region", "S", "pos30_min_med", "admitted_registered", "Oct_pos_pct", "Nov_pos_pct", "Dec_pos_pct"], rows4c)
table(["reading", "#", "cell", "region", "S", "pos30 min / med", "admitted, registered", "Oct pos / %", "Nov pos / %", "Dec 1–18 pos / %"], rows4c)

open(out + "reread.md", "w", encoding="utf-8").write("\n".join(md))
print("wrote", out)
