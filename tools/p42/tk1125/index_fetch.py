# Glue: TK-1125 H-535 step 1: Binance's public one-minute INDEX-price candles for the gate's coin-days (every len/20-th name of the mark candles' directory, as `wall_stream::gate_days`).
# usage: python3 -I index_fetch.py <mark candles dir> <out dir>. Computes nothing.
import io, os, sys, urllib.parse, urllib.request, zipfile

src, out = sys.argv[1], sys.argv[2]
names = sorted(n for n in os.listdir(src) if n.endswith(".csv") and "-1m-" in n)
step = max(len(names) // 20, 1)
os.makedirs(out, exist_ok=True)
got = missed = 0
for name in names[::step][:20]:
    sym = name.split("-1m-")[0]
    url = f"https://data.binance.vision/data/futures/um/daily/indexPriceKlines/{urllib.parse.quote(sym)}/1m/{urllib.parse.quote(name[:-4])}.zip"
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=60) as r:
            z = zipfile.ZipFile(io.BytesIO(r.read()))
        with open(os.path.join(out, name), "wb") as f:
            f.write(z.read(z.namelist()[0]))
        got += 1
    except OSError as e:
        missed += 1
        print("missed", name, e)
print("fetched", got, "missed", missed)
