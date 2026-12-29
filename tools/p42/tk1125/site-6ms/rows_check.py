# Glue: TK-1125, gate: the page's counter (`sitecount-cli`, the code the page runs as wasm) on each book's feed against every row
# of `alpha-look assembly --site`'s summary.tsv: $, largest fall, trades, wins. usage: python3 -I rows_check.py <cli> <count dir> <tmp dir>
import gzip
import os
import subprocess
import sys

cli, out, tmp = sys.argv[1:4]
os.makedirs(tmp, exist_ok=True)
# (kind, limit): fixed; reinvest with the 1 000 $ ceiling (partial); reinvest with none (`-pn`, full)
MONEY = {("f", ""): "f", ("r", ""): "p", ("r", "-pn"): "c"}
MARKET = {"": "10", "-25": "25", "-100": "100"}
TAKE = {"": "0.5", "t": "0.3333333333333333", "n": "0", "h": "0.5"}
total = bad = 0
for book in "1234":
    with open(os.path.join(out, book, "summary.tsv"), encoding="utf-8") as fh:
        head = fh.readline().rstrip("\n").split("\t")
        rows = [dict(zip(head, line.rstrip("\n").split("\t"))) for line in fh]
    feed, spec = os.path.join(tmp, "feed.tsv"), os.path.join(tmp, "spec")
    with gzip.open(os.path.join(out, book, "feed.tsv.gz"), "rb") as fh, open(feed, "wb") as to:
        to.write(fh.read())
    with open(spec, "w", encoding="utf-8") as fh:
        for i, r in enumerate(rows):
            fh.write(f"r{i} {r['period']} {r['lev']} {MONEY[r['kind'], r['limit']]} 1000 100 500 {MARKET[r['market']]} {TAKE[r['take']]}\n")
    got = subprocess.run([cli, feed, spec], check=True, capture_output=True, text=True).stdout.splitlines()
    assert len(got) == len(rows), (book, len(got), len(rows))
    wrong = 0
    for r, line in zip(rows, got):
        f = line.split("\t")
        usd, fall, n, won = float(f[1]), float(f[2]), int(f[5]), float(f[6])
        same = abs(usd - float(r["usd"])) < 1e-3 and abs(fall - float(r["fall"])) < 1e-3 and n == int(r["trades"])
        same = same and abs(won - 100.0 * int(r["wins"]) / max(n, 1)) < 0.051
        if not same and wrong == 0:
            print("first different:", book, r, line)
        wrong += not same
    print(f"book {book}: {len(rows)} rows, {wrong} different")
    total += len(rows)
    bad += wrong
print(f"all: {total} rows, {bad} different")
