# Glue: TK-1125, gate of the Bybit reader - a second, independent reading of one day file (RPI rows out; consecutive rows of one ms, side and price joined) compared with the line `alpha-wickentry bybit gate` printed.
# Usage: python3 -I bybit_gate.py <SYMBOL> <YYYY-MM-DD> "<the line of the binary>". No number of the study rests on it.
import gzip
import io
import sys
import urllib.request
from decimal import Decimal

sym, day, line = sys.argv[1], sys.argv[2], sys.argv[3]
url = f"https://public.bybit.com/trading/{sym}/{sym}{day}.csv.gz"
text = gzip.decompress(urllib.request.urlopen(url).read()).decode()
rows = io.StringIO(text)
head = rows.readline().strip().split(",")
at = {name: i for i, name in enumerate(head)}
data = []
for row in rows:
    f = row.strip().split(",")
    sec, _, frac = f[at["timestamp"]].partition(".")
    ms = int(sec) * 1000 + int((frac + "000")[:3])
    data.append((ms, f[at["side"]], Decimal(f[at["price"]]), Decimal(f[at["size"]]), "RPI" in at and f[at["RPI"]] == "1"))
data.sort(key=lambda x: x[0])
prints = []
for ms, side, price, size, rpi in data:
    if rpi:
        continue
    if prints and prints[-1][:3] == [ms, side, price]:
        prints[-1][3] += size
    else:
        prints.append([ms, side, price, size])
e8 = lambda x: int(x * 100_000_000)
mine = {
    "prints": str(len(prints)),
    "first": str(e8(prints[0][2])),
    "last": str(e8(prints[-1][2])),
    "high": str(e8(max(p[2] for p in prints))),
    "low": str(e8(min(p[2] for p in prints))),
}
words = line.split()
got = {words[i]: words[i + 1] for i in range(2, len(words) - 1, 2)}
size_got = Decimal(got["size_units"]).scaleb(-int(got["dec"]))
size_mine = sum(p[3] for p in prints)
bad = [k for k, v in mine.items() if got[k] != v] + (["size"] if size_got != size_mine else [])
print(sym, day, "prints", mine["prints"], "size", size_mine, "EQUAL" if not bad else f"DIFFER {bad} {mine}")
