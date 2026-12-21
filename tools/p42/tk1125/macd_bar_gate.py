#!/usr/bin/env python3
"""TK-1125 MACD bar gate (glue; pre-registration `kb/task/TK-1125/macd-exit/bar100-prereg.md` § 6): the 250-ms rows at the zero cost (c0) of every pass
equal the stored combos grid's no-stop default rows of the same combo (`combos-grid`, PS-1441), block by block (n_pos, n_fills, net, dd, fp_in,
fp_all as strings): the bar key `mw` at its default reproduces the stored books. No number is computed here, strings are compared.
  python3 macd_bar_gate.py <stored combos-grid root> <this run's root> [hosts...]"""
import os
import sys

PHASES = [0, 250, 500, 750]
COLS = ["n_pos", "n_fills", "net", "dd", "fp_in", "fp_all"]


def read(path):
    head, rows = None, []
    with open(path, encoding="utf-8") as fh:
        for ln in fh:
            if ln.startswith("#"):
                continue
            f = ln.rstrip("\n").split("\t")
            if head is None:
                head = f
            else:
                rows.append(dict(zip(head, f)))
    return rows


def ids(cellmap, cost):
    """combo -> id of the no-stop default row (role combo0, setting default; this run: cost c0, bar 250)."""
    out = {}
    for r in read(cellmap):
        if r.get("role") != "combo0" or r.get("setting") != "default" or r.get("stop") != "-":
            continue
        if cost and (r.get("cost") != cost or r.get("bar_ms") != "250"):
            continue
        out[r["combo"]] = r["id"]
    return out


# this run's combo -> the stored combos grid's combo of the same rule and mode (В-354: the stored C2 / C4 ran rule T, here C2T / C4T; this run's C2 / C4 run
# the peak rule P, which the stored grid does not have: no stored row, printed and skipped)
STORED = {"C1": "C1", "C3": "C3", "C2T": "C2", "C4T": "C4"}


def main():
    stored, root = sys.argv[1], sys.argv[2]
    hosts = sys.argv[3:] or ["H-J", "H-H"]
    bad = n = skipped = 0
    for h in hosts:
        for p in PHASES:
            ps = os.path.join(stored, "%s-p%d" % (h, p))
            pr = os.path.join(root, "%s-p%d" % (h, p))
            want_id, got_id = ids(os.path.join(ps, "cellmap.tsv"), None), ids(os.path.join(pr, "cellmap.tsv"), "c0")
            want_b, got_b = read(os.path.join(ps, "out", "book.tsv")), read(os.path.join(pr, "out", "book.tsv"))
            for combo in sorted(got_id):
                if combo not in STORED:
                    skipped += 1
                    continue
                sc = STORED[combo]
                if sc not in want_id:
                    print("MISSING stored row", h, p, combo, sc)
                    bad += 1
                    continue
                w = {r["block"]: r for r in want_b if r["cell"] == want_id[sc] and r["part"] == str(p)}
                g = {r["block"]: r for r in got_b if r["cell"] == got_id[combo] and r["part"] == str(p)}
                for blk, wr in sorted(w.items()):
                    gr = g.get(blk)
                    n += 1
                    if gr is None or any(gr.get(c) != wr.get(c) for c in COLS):
                        bad += 1
                        print("DIFF", h, p, combo, blk, [(c, gr.get(c) if gr else None, wr.get(c)) for c in COLS if not gr or gr.get(c) != wr.get(c)])
    print("bar gate: %d blocks compared (250-ms c0 rows R / T vs the stored combos grid), %d differ; %d rule-P rows have no stored twin" % (n, bad, skipped))
    sys.exit(1 if bad or n == 0 else 0)


main()
