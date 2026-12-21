"""TK-1125 offstop S-part (PS-1452 / PS-1453 N3 / PS-1459 § 3): the list of the lots that are out of one pass, from the fill-real participation of THAT pass's `fills.tsv`.

Glue only (В-339): the participation is the Rust tool's (`alpha-wickentry retune fill-real`, `liquidity-lots.tsv`, column `part_in_fill` = the entry's participation in the window `fill` = [t, t + 1 s)); this script joins
it to the lot's key and applies the bar written before the run. It computes no market number.

  python -I offstop_spart_list.py <pass out dir with fills.tsv> <fill-real out dir with liquidity-lots.tsv> <drop file out> <stats out>

Rule (PS-1453 N3): a lot is out if its entry participation is above 100 % (`part_in_fill` > 1; +inf = no market $ at our side and price counts as above); a lot whose window could not be read (nan) stays in.
Key = (coin, side, rung, entry time). The out-status is decided once per pass: a key is out if it is above the bar in ANY row (cell) of the pass where it appears, and the file is read by every cell of the pass, so
the lot leaves every row where it appears. Books are named `c<cell id>` in the fill-real run.
The stats file has one line per cell: lots, lots with the window unread (nan, they stay in), lots above the bar in that row by its own participation, lots taken out of that row by the pass-wide rule.
"""
import csv
import sys

FILLS, LOTS, DROP, STATS = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
BAR = 1.0


def rows(path):
    with open(path, encoding="utf-8", newline="") as fh:
        yield from csv.DictReader(fh, delimiter="\t")


def num(v):
    try:
        return float(v)
    except ValueError:
        return float("nan")


rung = {}   # (cell, job, coin, pos, lot) -> (coin, sd, rung, t_in)
cells = []
for r in rows(FILLS + "/fills.tsv"):
    rung[(r["cell"], r["job"], r["coin"], r["pos"], r["lot"])] = (r["coin"], r["sd"], r["rung"], r["t_in_ms"])
    if not cells or cells[-1] != r["cell"]:
        cells.append(r["cell"])

out = set()                 # keys above the bar in any row
per_cell = {}               # cell -> [lots, nan, above]
rowkey = {}                 # cell -> set of keys of the lots in that row
n_lots = 0
for r in rows(LOTS + "/liquidity-lots.tsv"):
    cell = r["book"][1:] if r["book"].startswith("c") else r["book"]
    k = rung.get((cell, r["job"], r["coin"], r["pos"], r["lot"]))
    if k is None:
        sys.exit("fills.tsv has no lot %s %s %s %s %s" % (cell, r["job"], r["coin"], r["pos"], r["lot"]))
    n_lots += 1
    p = num(r["part_in_fill"])
    c = per_cell.setdefault(cell, [0, 0, 0])
    c[0] += 1
    rowkey.setdefault(cell, set()).add(k)
    if p != p:
        c[1] += 1
    elif p > BAR:
        c[2] += 1
        out.add(k)
if n_lots != len(rung):
    sys.exit("fill-real read %d lots, fills.tsv has %d" % (n_lots, len(rung)))

with open(DROP, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("coin\tsd\trung\tt_in_ms\n")
    for k in sorted(out, key=lambda k: (k[0], int(k[3]), int(k[2]), int(k[1]))):
        fh.write("%s\t%s\t%s\t%s\n" % k)
with open(STATS, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("cell\tlots\tunread_nan\tabove_bar_own_row\tout_by_pass_rule\n")
    for cell in cells:
        c = per_cell.get(cell, [0, 0, 0])
        fh.write("%s\t%d\t%d\t%d\t%d\n" % (cell, c[0], c[1], c[2], len(rowkey.get(cell, set()) & out)))
print("pass %s: %d lots in %d cells, %d keys out (any row above %.0f %%), %d lots with the window unread" % (
    FILLS, n_lots, len(cells), len(out), BAR * 100, sum(c[1] for c in per_cell.values())))
