#!/usr/bin/env python3
"""TK-903: the union trade list of several engine cells (window loader of tk894_trades.py) — input for tk894_fetch.py / tk894_oi.py (OI features at the signal).
  python3 oi_union.py <out.csv> <root>:<cell>[,<cell>…] …       (srv, stdlib)
One row per (sym, entry_ms); exit_ms = the latest exit among the cells (only the fetch day range uses it; the lever uses d24h / lvl7 at the signal)."""
import csv
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk894"))
import tk894_trades as TT  # noqa: E402


def rows(root, cell):
    for name, t0, lo, hi in TT.WIN + [TT.FWD]:
        path = f"{root}/{'fwd' if name == 'fwd' else 'hist/' + name}/{cell}/short-trades.csv"
        for r in csv.DictReader(open(path, newline="")):
            ent = TT.ms(t0) + int(r["entry_ms"])
            d = TT.day(ent)
            if not (lo <= d <= hi) or (name == "fwd" and d > TT.DROP_AFTER and r["kind"] == "forced"):
                continue
            yield r["sym"], TT.ms(t0) + int(r["sig_ms"]), ent, TT.ms(t0) + int(r["exit_ms"])


def main(out, specs):
    u = {}
    for spec in specs:
        root, cells = spec.rsplit(":", 1)
        for cell in cells.split(","):
            for sym, sig, ent, ext in rows(root, cell):
                k = (sym, ent)
                if k in u:
                    assert u[k][0] == sig, (k, u[k][0], sig)
                    u[k][1] = max(u[k][1], ext)
                else:
                    u[k] = [sig, ext]
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig_ms", "entry_ms", "exit_ms"])
        for (sym, ent), (sig, ext) in sorted(u.items(), key=lambda x: x[1][0]):
            w.writerow([sym, sig, ent, ext])
    print(f"union {len(u)} trades -> {out}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
