#!/usr/bin/env python3
"""TK-883 gate: the engine's live column (`breakout tick --ftab @hot` -> <out>/ftab-live.csv: sym,sig_ms,n60,nc24,h3) against a precomputed TK-878 table (`ftab_h3.py` output: sym,sig_ms,...,n60,nc24,...,h3)
on the same candidates. Exit 1 on any difference. Both runs must use the same trade tree (an archive-window table needs the archive-window run).

  python3 live_parity.py <ftab-live.csv> <ftab_h3 table.csv> [cut_ms: keys with sig_ms >= cut_ms are ignored (a live day that grows between the runs)]
"""
import csv
import sys


def load(p):
    return {(r["sym"], int(r["sig_ms"])): r for r in csv.DictReader(open(p))}


def num(x):
    return None if x in ("", None) else float(x)


def main(live, ref, cut="0"):
    cut = int(cut) or 1 << 62
    a, b = ({k: v for k, v in load(p).items() if k[1] < cut} for p in (live, ref))
    miss_ref = [k for k in a if k not in b]
    miss_live = [k for k in b if k not in a]
    bad = []
    for k in a:
        if k not in b:
            continue
        for c in ("n60", "nc24", "h3"):
            if num(a[k][c]) != num(b[k][c]):
                bad.append((k, c, a[k][c], b[k][c]))
    print(f"live rows {len(a)}, table rows {len(b)}, only in live {len(miss_ref)}, only in table {len(miss_live)}, differing cells {len(bad)}")
    for x in bad[:20]:
        print("DIFF", x)
    return 1 if bad or miss_ref or miss_live else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4]))
