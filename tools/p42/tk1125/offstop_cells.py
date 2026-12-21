#!/usr/bin/env python3
"""TK-1125 OFF + tight stop vs MACD C2 / C4 at equal drawdown: the cells generator (pre-registration `kb/task/TK-1125/macd-exit/offstop-prereg.md`).
GLUE ONLY (В-339): it appends exit tails to the host's base and canon columns of run J's cells-j.tsv, numbers the rows and writes the table
views (cellmap subsets); no number is computed here.

  python offstop_cells.py <cells-j.tsv> <out root>

Writes, per pass <host>-p<phase>: cells.tsv (148 rows), cellmap.tsv (all rows, with the cost row) and views/<view>.tsv (the cellmap of one
table view); <out root>/views.txt lists the 40 views. Rows per cost row (c0, c1, c2, c3), 37 each: OFF; OFF + stop at 24 tails; C2 / C4 (rule T, the old reading) and C2P / C4P
(rule P, `mr=P`, amendment 6 = decision В-354: the owner's «трейл макди»; amendment 5's rule G rows C2G / C4G are void) at the
`best` and the default setting, no stop (for P, `best` is the chart setting 6 / 52 / 21, not P's own best: stage B has no P cells); C2 / C4 best + the stop at G 5 s, X 0.1 / 0.3 % (amendment 1, the owner's «макди + стоп» where the stop
can arm under a MACD hold). The OFF row of c0 is id 0 (the combos gate compares cell 0 with run J's book).
A view = one cost row and one reference: `<cost>-off` (reference OFF: every row of the cost row; `retune combos-tables` also gives each MACD + stop row
its band against its no-stop twin, `twin_*`, and against OFF + the same stop, `stop_*`), `<cost>-<combo>-<setting>` (reference = that MACD row, written
with role «off» so that `retune combos-tables` compares every stop row with it; OFF is not in it) or `<cost>-sstar` (amendment 3: reference = S*,
written with role «off», and the four MACD + stop rows, role «combo», so that each gets its band against S* as `off_*`; nothing else is in it).
"""
import os
import sys

HOSTS = {"H-J": "0", "H-H": "32"}  # run J cell ids of the host books (as combos_cells.py)
PHASES = [0, 250, 500, 750]
MO = {0: 0, 250: 62, 500: 125, 750: 187}  # the bucket offset paired with the phase (as combos_cells.py)
# the best stage-B cells (as combos_cells.py, named before the combos grid): (fast, slow, signal) per (rule, mode)
# amendment 6: rule P has no stage-B cells (stage B ran R, G, T and their unions), so its «best» is NOT named by the stage-B rule: the chart setting
# 6 / 52 / 21, the setting of the owner's ATUSDT lot (PS-1455 § 7), named before any P cell was run (the string stays `best`: combos-tables reads `best` / `default`)
BEST = {
    "H-J": {("T", 1): (6, 52, 21), ("T", 2): (6, 39, 21), ("P", 1): (6, 52, 21), ("P", 2): (6, 52, 21)},
    "H-H": {("T", 1): (6, 52, 21), ("T", 2): (6, 52, 21), ("P", 1): (6, 52, 21), ("P", 2): (6, 52, 21)},
}
DEFAULT = (2, 39, 15)
# the MACD references: T (the old reading of «трейл макди») and P (amendment 6, decision В-354; the owner 21.12: «выход должжен был быть как только тренд зеленых прервется» ·
# «сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход»); rule G (amendment 5) is not in the grid
COMBOS = [("C2", "T", 1), ("C4", "T", 2), ("C2P", "P", 1), ("C4P", "P", 2)]
# the MACD + stop rows exist for the T references only (amendment 1)
STOP_COMBOS = [c for c in COMBOS if c[1] == "T"]
# the stop grid (pre-registration § 3): G in s x X in %, the reference sr=w and sp=1 (engine defaults, not printed)
GRACE = [5, 10, 30, 60]
XS = ["0.05", "0.1", "0.3", "0.5", "0.7", "1"]
# the cost rows (pre-registration § 4, amendment 1 adds c3 = the slip stress): ml = exit order delay ms (-1 = stored: zero for the stop, the engine's
# for a signal), mt = ticks against the position
COSTS = [("c0", ""), ("c1", "ml=100;mt=2"), ("c2", "ml=250;mt=2"), ("c3", "ml=100;mt=5")]
# amendment 1: MACD + stop rows (best setting only), the stop at the shortest grace
MACD_STOPS = ["ihs=0.1;sg=5", "ihs=0.3;sg=5"]
# S*, the one tail named before the run (pre-registration § 3); amendment 3 reads the MACD + stop rows against it in the view <cost>-sstar
S_STAR = "ihs=0.1;sg=10"


def tails():
    return ["ihs=%s;sg=%d" % (x, g) for g in GRACE for x in XS]


assert S_STAR in tails() and all(s in tails() for s in MACD_STOPS), "S* and the MACD stops are tails of the grid"


def check_keys(t):
    """The key ranges of src/wickentry/run.rs (the engine refuses outside them); a dry check, the engine is not run."""
    for kv in [p for p in t.split(";") if p]:
        k, v = kv.split("=")
        if k == "ihs":
            assert 0 < float(v) < 100, kv
        elif k == "sg":
            assert 0 <= int(v) <= 3600, kv
        elif k == "ml":
            assert -1 <= int(v) <= 10000, kv
        elif k == "mt":
            assert 0 <= int(v) <= 100, kv
        elif k == "mo":
            assert 0 <= int(v) < 250, kv
        elif k in ("mx", "mf", "ms", "mg", "mi"):
            int(v)
        elif k == "mr":
            assert v in ("R", "G", "T", "P"), kv  # P = the peak rule of В-354 (branch t3/tk1125-macd-01s-exit-rule-p)
        else:
            raise AssertionError("unknown key %s" % kv)


def rows(host):
    """(id, role, combo, rule, mode, setting, (f, s, g), stop, cost label, cost keys)."""
    out = []
    for cl, ck in COSTS:
        out.append(("off", "-", "-", 0, "-", (0, 0, 0), "", cl, ck))
        for s in tails():
            out.append(("stop", "-", "-", 0, "-", (0, 0, 0), s, cl, ck))
        for setting in ("best", "default"):
            for c, r, m in COMBOS:
                fsg = BEST[host][(r, m)] if setting == "best" else DEFAULT
                out.append(("combo0", c, r, m, setting, fsg, "", cl, ck))
        for c, r, m in STOP_COMBOS:
            for s in MACD_STOPS:
                out.append(("combo", c, r, m, "best", BEST[host][(r, m)], s, cl, ck))
    return list(enumerate(out))


def tail(c, mo):
    role, combo, rule, mode, setting, (f, s, g), stop, cl, ck = c
    t = ";" + stop if stop else ""  # the stop keys first (as combos_cells.py: the identity with the combos grid's rows at c0)
    if role in ("combo0", "combo"):
        t += ";mx=%d;mr=%s;mi=0;mf=%d;ms=%d;mg=%d;mo=%d" % (mode, rule, f, s, g, mo)
    if ck:
        t += ";" + ck
    return t


def views():
    v = []
    for cl, _ in COSTS:
        v.append(cl + "-off")
        for setting in ("best", "default"):
            for c, _, _ in COMBOS:
                v.append("%s-%s-%s" % (cl, c, setting))
        v.append(cl + "-sstar")
    return v


def view_rows(cells, view):
    """The cellmap rows of a view: (id, role, combo, setting, stop)."""
    cl, ref = view.split("-", 1)
    out = []
    for i, c in cells:
        role, combo, _, _, setting, _, stop, ccl, _ = c
        if ccl != cl:
            continue
        if ref == "off":
            out.append((i, role, combo, setting, stop or "-"))
        elif ref == "sstar":
            if role == "stop" and stop == S_STAR:
                out.append((i, "off", "-", "-", stop))
            elif role == "combo":
                out.append((i, "combo", combo, setting, stop))
        elif role == "stop":
            out.append((i, "stop", "-", "-", stop))
        elif role == "combo0" and "%s-%s" % (combo, setting) == ref:
            out.append((i, "off", combo, setting, "-"))
    return out


def main():
    src, root = sys.argv[1], sys.argv[2]
    with open(src, encoding="utf-8") as fh:
        lines = fh.read().rstrip("\n").split("\n")
    head = lines[0]
    by_id = {ln.split("\t")[0]: ln.split("\t") for ln in lines[1:]}
    vs = views()
    for host, cid in HOSTS.items():
        base = by_id.get(cid)
        assert base is not None, "host cell %s not in %s" % (cid, src)
        cells = rows(host)
        for ph in PHASES:
            d = os.path.join(root, "%s-p%d" % (host, ph))
            os.makedirs(os.path.join(d, "views"), exist_ok=True)
            with open(os.path.join(d, "cells.tsv"), "w", encoding="utf-8", newline="\n") as fh:
                fh.write(head + "\n")
                for i, c in cells:
                    t = tail(c, MO[ph])
                    check_keys(t)
                    f = list(base)
                    f[0] = str(i)
                    f[2] = f[2] + t
                    f[3] = f[3] + t
                    fh.write("\t".join(f) + "\n")
            with open(os.path.join(d, "cellmap.tsv"), "w", encoding="utf-8", newline="\n") as fh:
                fh.write("id\trole\tcombo\trule\tmode\tsetting\tfast\tslow\tsig\tstop\tcost\ttail\n")
                for i, c in cells:
                    role, combo, rule, mode, setting, (f, s, g), stop, cl, _ = c
                    fh.write("%d\t%s\t%s\t%s\t%s\t%s\t%d\t%d\t%d\t%s\t%s\t%s\n" % (i, role, combo, rule, mode, setting, f, s, g, stop or "-", cl, tail(c, MO[ph])))
            for v in vs:
                vr = view_rows(cells, v)
                assert sum(1 for r in vr if r[1] == "off") == 1, "view %s: one reference" % v
                if v.endswith("-off"):
                    # each MACD + stop row finds its no-stop twin and OFF + the same stop (the twin_* and stop_* bands of combos-tables)
                    keys = {(r[1], r[2], r[3], r[4]) for r in vr}
                    for r in vr:
                        if r[1] == "combo":
                            assert ("combo0", r[2], r[3], "-") in keys and ("stop", "-", "-", r[4]) in keys, "view %s: refs of %s" % (v, r)
                if v.endswith("-sstar"):
                    assert len(vr) == 1 + len(STOP_COMBOS) * len(MACD_STOPS) and vr[0][4] == S_STAR, "view %s: S* and the MACD + stop rows" % v
                with open(os.path.join(d, "views", v + ".tsv"), "w", encoding="utf-8", newline="\n") as fh:
                    fh.write("id\trole\tcombo\tsetting\tstop\n")
                    for r in vr:
                        fh.write("%d\t%s\t%s\t%s\t%s\n" % r)
        assert cells[0][1][0] == "off" and cells[0][1][7] == "c0", "id 0 must be OFF at c0 (the gate)"
        print("host %s: %d rows a pass x %d phases; views %d (%d rows each)" % (host, len(cells), len(PHASES), len(vs), len(view_rows(cells, vs[0]))))
    with open(os.path.join(root, "views.txt"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(vs) + "\n")


if __name__ == "__main__":
    main()
