# Glue: a check of three pairs from raw prints by other code; no result rests on it (the words are the Rust reader's)
"""`python3 -I hand.py <pairs.tsv> <workdir> <SYMBOL:stamp_ms> ...`: h, our price from h + 30 s and h + 5 s, the way out."""
import csv, io, sys, urllib.request, zipfile
from datetime import datetime, timezone

_, pairs, work, *want = sys.argv
URL = "https://data.binance.vision/data/futures/um/daily/aggTrades"


def prints(sym, day):
    name = f"{sym}-aggTrades-{day}"
    raw = urllib.request.urlopen(f"{URL}/{sym}/{name}.zip", timeout=300).read()
    with zipfile.ZipFile(io.BytesIO(raw)) as z, z.open(z.namelist()[0]) as f:
        for row in csv.reader(io.TextIOWrapper(f)):
            if row[0].isdigit():
                yield int(row[5]), float(row[1]), row[6].lower() == "true"


def day(ms):
    return datetime.fromtimestamp(ms / 1000, timezone.utc).strftime("%Y-%m-%d")


for item in want:
    sym, st = item.split(":")
    st = int(st)
    lo, hi = st - 700_000, st + 7_200_000
    x = [p for d in sorted({day(lo), day(st), day(hi)}) for p in prints(sym, d) if lo <= p[0] < hi]
    p0 = [p for p in x if p[0] < st][-1][1]
    h = next(t for t, p, _ in x if st <= t < st + 120_000 and abs(p / p0 - 1) >= 0.01 - 1e-12)
    for sec in (5, 30):
        start = h + sec * 1000
        i = next(k for k, (t, _, sell) in enumerate(x) if t >= start and not sell)
        t0 = x[i][0]
        near = [(p, -t, k) for k, (t, p, sell) in enumerate(x[i:], i) if t <= t0 + 1000 and not sell]
        price, _, k = max(near)
        te = x[k][0]
        end, net, last = "Neither", None, price
        for t, p, _ in x[k + 1:]:
            if t > te + 3_600_000:
                break
            way = p / price - 1
            if way >= 0.10 - 1e-12:
                end, net = "Far", 10.0 - 0.1
                break
            if way <= -0.05 + 1e-12:
                out = next((q for u, q, sell in x if u >= t + 100 and sell), p)
                end, net = "Near", (out / price - 1) * 100 - 0.1
                break
            last = p
        if net is None:
            net = (last / price - 1) * 100 - 0.1
        print(f"{sym}\t{day(st)}\th_ms={h - st}\tfrom_h+{sec}\tentry_ms={te - st}\tprice={price}\t{end}\tnet={net:+.2f}")
