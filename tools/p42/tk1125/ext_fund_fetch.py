#!/usr/bin/env python3
"""TK-1125 data to 19.12 (glue; srv): funding rows per coin from Binance's public funding-rate endpoint -> `<out>/<SYM>.csv` (the store's funding.csv format),
for `alpha breakout bars-fund` (the Rust merge into the `.m42` funding blocks). Reuses `fetch` of tools/p42/tk1047/funding_fill.py (rate-limit pause, retries, paging).

  ext_fund_fetch.py <coins.txt> <out_dir> <first_day YYYY-MM-DD> <last_day YYYY-MM-DD>

Rows with first_day 00:00 UTC <= funding_time < last_day + 1 day. A coin whose file exists is skipped (resumable); a coin with no row writes no file and is listed in `<out>/no_rows.txt`."""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import funding_fill as ff  # noqa: E402  (copied next to this file on srv)


def main():
    coins = [c for c in open(sys.argv[1]).read().split() if c]
    out, d0, d1 = sys.argv[2], sys.argv[3], sys.argv[4]
    os.makedirs(out, exist_ok=True)
    start, end = ff.day_ms(d0), ff.day_ms(d1) + ff.DAY_MS
    none, n_rows = [], 0
    for i, s in enumerate(coins):
        p = os.path.join(out, s + ".csv")
        if os.path.exists(p):
            continue
        rows = ff.fetch(s, start, end)
        if not rows:
            none.append(s)
            continue
        tmp = p + ".tmp"
        with open(tmp, "w") as f:
            f.write(ff.HEADER + ff.fmt(rows))
        os.replace(tmp, p)
        n_rows += len(rows)
        if i % 50 == 0:
            print("%d/%d coins, %d rows" % (i, len(coins), n_rows), flush=True)
    with open(os.path.join(out, "no_rows.txt"), "w") as f:
        f.write("\n".join(none) + ("\n" if none else ""))
    print("done: %d coins, rows %d, no rows %d" % (len(coins), n_rows, len(none)))


if __name__ == "__main__":
    main()
