#!/usr/bin/env python3
"""TK-891 (В-257): the archive run of the line c5n (forward window T0 05.11, tree n2 of the day D) against what the paper bot traded (run/f190c, the same line, T0 05.11): trade by trade (sym, sig_ms), entry days LO … HI (UTC).
  python3 parity.py <archive run dir fwd/w-D/c5n> <bot run dir /data/tk855/bot/run/f190c> <LO ISO> <HI ISO>        (stdlib; prints the verdict, exit 0 even on differences — the caller logs it)
A row compared: entry_ms, exit_ms, kind, entry_px_e8, net (fees, funding, gross). Archive rows with kind `forced` (open at the window end) and the bot rows still open there are listed apart — not a difference."""
import csv
import datetime as dt
import sys

a_dir, b_dir, lo, hi = sys.argv[1:5]
T0 = dt.datetime(2026, 11, 5, tzinfo=dt.timezone.utc)


def load(d):
    out = {}
    for r in csv.DictReader(open(f"{d}/short-trades.csv")):
        day = (T0 + dt.timedelta(milliseconds=int(r["entry_ms"]))).date().isoformat()
        if lo <= day <= hi:
            out[(r["sym"], r["sig_ms"])] = r
    return out


A, B = load(a_dir), load(b_dir)
F = ("entry_ms", "exit_ms", "kind", "entry_px_e8", "net", "fees", "funding", "gross")
same, diff, forced = 0, [], []
for k in sorted(set(A) & set(B), key=lambda k: int(k[1])):
    a, b = A[k], B[k]
    if a["kind"] == "forced" or b["kind"] == "forced":
        forced.append(k)
        continue
    d = [f for f in F if a[f] != b[f]]
    if d:
        diff.append((k, [(f, a[f], b[f]) for f in d]))
    else:
        same += 1
only_a = [k for k in A if k not in B and A[k]["kind"] != "forced"]
only_b = [k for k in B if k not in A and B[k]["kind"] != "forced"]
print(f"parity {lo}…{hi}: archive {len(A)} · bot {len(B)} · equal {same} · differing {len(diff)} · only archive {len(only_a)} · only bot {len(only_b)} · forced/open {len(forced)}")
for k, d in diff:
    print("  differs", k[0], k[1], d)
for k in only_a:
    print("  only archive", k[0], k[1], A[k]["kind"], A[k]["net"])
for k in only_b:
    print("  only bot", k[0], k[1], B[k]["kind"], B[k]["net"])
