#!/usr/bin/env python3
"""TK-1114 part S: per-trade parity of a weighted cell — «engine trade × weight» — written independently of the grid's weight code.

usage: wt_parity.py <xref root> <parity root> <weights dir> <suffix:column> [<suffix:column> …] [--tol 1e-9] [--tamper]
  <xref root>     the engine's per-trade files, layout <root>/<window>/<entry id>/xref-<cell>.csv (what `P42_XCELLS` wrote beside the tables)
  <parity root>   the `--out` of `xgrid --variants <cells> --parity`, layout <root>/<window>/<cell>.csv; a plain cell `<c>` and its weighted twins `<c><suffix>` (`<c><suffix> … wt=<column>`)
  <weights dir>   wts-<window>.csv (sym,sig_ms,<column>…): the importer's own input; the weight is read here from the text, `value = round(text × 1000)` to the importer's scale, then
                  q = round(value × 2^20 / 1000) in units of 2^-20 by integer arithmetic (half up); `nan` = no value = weight 0
Per weighted twin and trade: (1) the same set of trades as the plain cell (a weight changes no decision); (2) every money field of the trade (gross, fees, funding, net) equals the plain cell's
field times q × 2^-20 to the bit — the product in the order the grid does it, `(x × q) × 2^-20`; (3) and the engine's field × weight, within `--tol` $ — except on the trades where the plain cell itself differs from the engine (the stored panel's own parity gap, counted apart: the weighted twin
differs there by the same times the weight). `--tamper` adds one to the weight of one trade: the check must find exactly it (the negative control)."""
import csv, glob, os, sys
from decimal import Decimal, ROUND_HALF_UP

MONEY = ("gross", "fees", "funding", "net")
SCALE = 1000


def rows(path):
    out = {}
    with open(path, newline="") as fh:
        for r in csv.DictReader(fh):
            out[(r["sym"], r["level"], r["sig_ms"])] = r
    return out


def weight_q(text):
    if text.strip().lower() == "nan":
        return 0, True
    v = int((Decimal(text) * SCALE).to_integral_value(rounding=ROUND_HALF_UP))
    assert 0 <= v <= SCALE, text
    return ((v << 20) * 2 + SCALE) // (2 * SCALE), False


def weights(path, col):
    out = {}
    with open(path, newline="") as fh:
        r = csv.reader(fh)
        head = next(r)
        ci = head.index(col)
        for row in r:
            out[(row[0], row[1])] = weight_q(row[ci])
    return out


def main():
    args = [a for a in sys.argv[1:]]
    tol = 1e-9
    if "--tol" in args:
        i = args.index("--tol")
        tol = float(args[i + 1])
        del args[i : i + 2]
    tamper = "--tamper" in args
    args = [a for a in args if a != "--tamper"]
    xref_root, par_root, wdir = args[:3]
    twins = [a.split(":", 1) for a in args[3:]]
    tot = dict(cells=0, trades=0, missing=0, extra=0, bits=0, engine=0, explained=0, noweight=0, zero=0)
    maxd = 0.0
    bad = []
    tampered = False
    for pw in sorted(glob.glob(os.path.join(par_root, "*"))):
        w = os.path.basename(pw)
        wfile = os.path.join(wdir, f"wts-{w}.csv")
        if not os.path.exists(wfile):
            continue
        cache = {}
        for pc in sorted(glob.glob(os.path.join(pw, "*.csv"))):
            cell = os.path.basename(pc)[:-4]
            if any(cell.endswith(s) for s, _ in twins):
                continue
            cands = glob.glob(os.path.join(xref_root, w, "*", f"xref-{cell}.csv")) + glob.glob(os.path.join(xref_root, w, f"xref-{cell}.csv"))
            plain = rows(pc)
            eng = rows(cands[0]) if cands else None
            for suf, col in twins:
                wc = os.path.join(pw, f"{cell}{suf}.csv")
                if not os.path.exists(wc):
                    continue
                if col not in cache:
                    cache[col] = weights(wfile, col)
                wt = cache[col]
                got = rows(wc)
                tot["cells"] += 1
                tot["trades"] += len(plain)
                for k in plain.keys() - got.keys():
                    tot["missing"] += 1
                    bad.append((w, cell + suf, k, "missing in the weighted cell"))
                for k in got.keys() - plain.keys():
                    tot["extra"] += 1
                    bad.append((w, cell + suf, k, "extra in the weighted cell"))
                for k in plain.keys() & got.keys():
                    # the key of the weights file is (coin, absolute sig_ms); the trace's sig_ms is the table's: the importer matched them by the table, the same two strings here when the export is raw
                    q, unk = wt.get((k[0], k[2]), (None, True))
                    if q is None:
                        tot["noweight"] += 1
                        q = 0
                    if tamper and not tampered:
                        q += 1
                        tampered = True
                    if q == 0:
                        tot["zero"] += 1
                    for c in MONEY:
                        want = (float(plain[k][c]) * q) * 2.0**-20
                        have = float(got[k][c])
                        if have != want:
                            tot["bits"] += 1
                            bad.append((w, cell + suf, k, f"{c}: {have!r} != {want!r}"))
                        if eng is not None and k in eng:
                            d = abs(float(eng[k][c]) * q * 2.0**-20 - have)
                            maxd = max(maxd, d)
                            if d > tol:
                                # where the PLAIN cell already differs from the engine (the stored panel's own parity gap) the weighted one differs by that times the weight: explained, not new
                                if abs(float(eng[k][c]) - float(plain[k][c])) > tol:
                                    tot["explained"] += 1
                                else:
                                    tot["engine"] += 1
                                    bad.append((w, cell + suf, k, f"{c}: engine×weight differs by {d:.3e}"))
    print(
        f"wt parity: weighted cells {tot['cells']}, trades {tot['trades']}, missing {tot['missing']}, extra {tot['extra']}, money fields not equal to plain×weight to the bit {tot['bits']}, "
        f"not within {tol:g} of engine×weight {tot['engine']} (+ {tot['explained']} fields of trades where the plain cell itself differs from the engine), max |Δ| vs engine×weight {maxd:.3e} $, trades without a row in the weights file {tot['noweight']}, trades at weight 0 {tot['zero']}"
    )
    for b in bad[:20]:
        print("  ", *b)
    if tamper:
        ok = tot["bits"] >= 1 and tot["bits"] <= 4
        print("negative control:", "the one changed weight was found" if ok else "NOT FOUND")
        sys.exit(0 if ok else 1)
    sys.exit(1 if (tot["missing"] or tot["extra"] or tot["bits"] or tot["engine"] or tot["noweight"] or not tot["cells"]) else 0)


main()
