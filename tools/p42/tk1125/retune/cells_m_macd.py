#!/usr/bin/env python3
"""TK-1125 retune run M-MACD, the cells generator (pre-registration `kb/task/TK-1125/retune/result/run-m-macd/prereg.md`). GLUE ONLY (В-339): it appends the exit tail
(stop keys, then MACD keys, the text of `tools/p42/tk1125/combos_cells.py` of the combos branch) to the host rows of run M's `cells-m.tsv` and numbers the rows; no number is computed here.

  python3 cells_m_macd.py <cells-m.tsv> <out dir> [chunk size]

Hosts (written before the run, no result is read): the ladder cells of run M with NO cap (the arm's same-side cap field 0: ids 1 - 240 -> 80 hosts = first rung 5 x spacing 4 x rungs 4) + the centre row 0
(run J's cell 0 = the combos' host H-J, cap 10) + the references 241 (run L 183), 242 (run L 245), 243 (run K 2874): 84 hosts, in the order of their ids.
Rows of a host (default setting 2 / 39 / 15): OFF; OFF + stop for each X; per combo C1 - C4 the combo without a stop (the stage-B twin) and with each X. Host 0 carries both settings of the combos
(`best` per rule and mode of H-J, then `default`), so its rows repeat the combos grid's H-J rows at G 10 s (the equality control). X in {0.1, 0.3, 0.5, 0.7, 1} %, G 10 s, `sr=w` (the default, not printed), `sp=1`.
Passes: the hosts are cut into chunks of `chunk size` (default 21) in id order; a pass = one chunk x one phase (0 / 250 / 500 / 750 ms, `mo` 0 / 62 / 125 / 187); the id of a pass is `M<chunk>-p<phase>`.
Output: <out>/<pass id>/cells.tsv, cellmap.tsv; <out>/cells-m-macd.tsv (every row of every pass of phase 0, the tail without `mo`), <out>/sha256.txt, <out>/counts.txt."""
import csv
import hashlib
import os
import sys

STOPS = ["0.1", "0.3", "0.5", "0.7", "1"]  # X in %, the owner's levels (combos amendment 1)
G = "10"  # s
PHASES = {0: 0, 250: 62, 500: 125, 750: 187}  # phase ms -> the bucket offset `mo`
BEST = {("R", 1): (6, 52, 21), ("T", 1): (6, 52, 21), ("R", 2): (6, 52, 21), ("T", 2): (6, 39, 21)}  # H-J, the combos' table (stage-B best cells), host 0 only
DEFAULT = (2, 39, 15)
COMBOS = [("C1", "R", 1), ("C2", "T", 1), ("C3", "R", 2), ("C4", "T", 2)]
REFS = [0, 241, 242, 243]


def arm_cap(base):
    return base.split("@2:", 1)[1].split(":", 1)[0]


def hosts(rows):
    out = []
    for r in rows:
        cid = int(r[0])
        if cid in REFS or (1 <= cid <= 240 and arm_cap(r[2]) == "0"):
            out.append(r)
    return out


def host_rows(cid):
    """(role, combo, rule, mode, setting, (f, s, g), X) per row of a host."""
    out = [("off", "-", "-", 0, "-", (0, 0, 0), "")]
    for x in STOPS:
        out.append(("stop", "-", "-", 0, "-", (0, 0, 0), x))
    settings = ("best", "default") if cid == 0 else ("default",)
    for setting in settings:
        for c, rule, mode in COMBOS:
            fsg = BEST[(rule, mode)] if setting == "best" else DEFAULT
            out.append(("combo0", c, rule, mode, setting, fsg, ""))
            for x in STOPS:
                out.append(("combo", c, rule, mode, setting, fsg, x))
    return out


def tail(row, mo):
    role, combo, rule, mode, setting, (f, s, g), x = row
    t = ";ihs=%s;sg=%s" % (x, G) if x else ""
    if role in ("combo", "combo0"):
        t += ";mx=%d;mr=%s;mi=0;mf=%d;ms=%d;mg=%d;mo=%s" % (mode, rule, f, s, g, mo)
    return t


def main():
    src, out = sys.argv[1], sys.argv[2]
    csize = int(sys.argv[3]) if len(sys.argv) > 3 else 21
    with open(src, encoding="utf-8", newline="") as fh:
        allrows = list(csv.reader(fh, delimiter="\t"))
    head, body = allrows[0], allrows[1:]
    hs = hosts(body)
    chunks = [hs[i : i + csize] for i in range(0, len(hs), csize)]
    os.makedirs(out, exist_ok=True)
    sha, nrows, bases = [], 0, set()
    allmap = ["chunk\tid\thost\tls\tlk\tln\tlr\tcap\trole\tcombo\trule\tmode\tsetting\tfast\tslow\tsig\tX_pct\tG_s\ttail"]
    for k, ch in enumerate(chunks):
        for ph, mo in PHASES.items():
            pid = "M%d-p%d" % (k, ph)
            d = os.path.join(out, pid)
            os.makedirs(d, exist_ok=True)
            n = 0
            with open(os.path.join(d, "cells.tsv"), "w", encoding="utf-8", newline="\n") as fc, open(os.path.join(d, "cellmap.tsv"), "w", encoding="utf-8", newline="\n") as fm:
                fc.write("\t".join(head) + "\n")
                fm.write("id\thost\trole\tcombo\trule\tmode\tsetting\tfast\tslow\tsig\tX_pct\ttail\n")
                for h in ch:
                    keys = dict(kv.split("=", 1) for kv in h[2].split(";") if "=" in kv)
                    for r in host_rows(int(h[0])):
                        t = tail(r, mo)
                        f = list(h)
                        f[0] = str(n)
                        f[2] = h[2] + t
                        f[3] = h[3] + t
                        fc.write("\t".join(f) + "\n")
                        role, combo, rule, mode, setting, (fa, sl, sg), x = r
                        fm.write("%d\t%s\t%s\t%s\t%s\t%d\t%s\t%d\t%d\t%d\t%s\t%s\n" % (n, h[0], role, combo, rule, mode, setting, fa, sl, sg, x or "-", t))
                        if ph == 0:
                            tn = tail(r, "")  # the tail without `mo`
                            tn = tn[: tn.rfind(";mo=")] if ";mo=" in tn else tn
                            allmap.append("%d\t%d\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%d\t%s\t%d\t%d\t%d\t%s\t%s\t%s" % (k, n, h[0], keys.get("ls", ""), keys.get("lk", ""), keys.get("ln", ""), keys.get("lr", "0"), arm_cap(h[2]), role, combo, rule, mode, setting, fa, sl, sg, x or "-", G if x else "-", tn))
                            bases.add(h[2] + tn)
                        n += 1
            nrows += n
            with open(os.path.join(d, "cells.tsv"), "rb") as fb:
                sha.append("%s  %s/cells.tsv  %d rows" % (hashlib.sha256(fb.read()).hexdigest(), pid, n))
    with open(os.path.join(out, "cells-m-macd.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(allmap) + "\n")
    with open(os.path.join(out, "sha256.txt"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(sha) + "\n")
    c = "hosts %d, chunks %d (sizes %s), phases 4, rows (all passes) %d, rows per phase %d, distinct base strings %d" % (len(hs), len(chunks), "/".join(str(len(x)) for x in chunks), nrows, nrows // 4, len(bases))
    with open(os.path.join(out, "counts.txt"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(c + "\n")
    print(c)


if __name__ == "__main__":
    main()
