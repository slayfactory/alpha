#!/usr/bin/env python3
"""TK-878: hot-last-hour skip flag h3 (ALL coins, no NATR30 restriction) for the engine candidate table (`breakout tick --ftab`), added to an existing TK-867 ftab (keeps its columns).

  python3 ftab_h3.py <ftab0 in.csv (TK-867 columns)> <T0 yyyy-mm-dd of the window> <ftab out.csv>        (srv, venv python with numpy / numba / pandas; tape.py of TK-864, the tick store)

Same feature code as TK-874 (`tools/p42/tk874/ftab_h.py`: feats() and the tape sources are imported, not copied). One row per candidate (sym, sig_ms relative to T0). Causal: only prints with t < abs signal ms.
  l685_n = n60 / (nc24 / 24)     h3 = 1 if l685_n >= 1.25   (H3 HOT-N, all coins; 1 = skip)
No print in the 24 h before the signal -> h3 empty (the engine lets the candidate pass). NATR30 is NOT used (the difference to h1).
"""
import csv
import datetime as dt
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
for p in (HERE, "/data/tk874/code", os.path.join(HERE, "..", "tk874")):
    sys.path.insert(0, p)
import ftab_h as H  # noqa: E402  (TK-874: feats(), the tape patch)
import tape as TP  # noqa: E402

HOT_N = 1.25
NEW = ["n60", "nc24", "qv60", "qv24", "l685_n", "l685_qv", "h3"]


def main(fin, t0, fout):
    base = int(dt.datetime.strptime(t0, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    rows = list(csv.DictReader(open(fin)))
    cols = list(rows[0].keys()) if rows else ["sym", "sig_ms", "natr30"]
    by = {}
    for i, r in enumerate(rows):
        by.setdefault(r["sym"], []).append(i)
    out = [None] * len(rows)
    undefined = 0
    for sym, idx in by.items():
        tape = TP.Tape(sym, keep=4)
        for i in idx:
            f = H.feats(tape, base + int(rows[i]["sig_ms"]))
            o = {c: "" for c in NEW}
            if f is None:
                undefined += 1
            else:
                o.update({c: f"{f[c]:.10g}" for c in NEW[:-1]})
                o["h3"] = str(int(f["l685_n"] >= HOT_N))
            out[i] = o
    with open(fout, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(cols + NEW)
        for r, o in zip(rows, out):
            w.writerow([r[c] for c in cols] + [o[c] for c in NEW])
    n3 = sum(1 for o in out if o["h3"] == "1")
    sys.stderr.write(f"ftab_h3: {len(rows)} candidates, h3 = 1: {n3}, undefined (no print in the 24 h): {undefined} -> {fout}\n")


if __name__ == "__main__":
    main(*sys.argv[1:4])
