# Glue: TK-1125 H-537 step 0: Binance's public one-minute MARK-price candles of every contract, 30 Sep - 18 Dec 2026, into <out>/<SYM>.csv as "open_ms,high,low". Computes nothing: the hours are
# counted by `before-wall hours`. usage: python3 -I markm_fetch.py <symbols.txt> <out dir>
import concurrent.futures, io, os, sys, time, urllib.error, urllib.parse, urllib.request, zipfile

symbols = [s.strip() for s in open(sys.argv[1], encoding="utf-8").read().replace(",", "\n").split("\n") if s.strip() and s.strip() != "LYNUSDT"]
out = sys.argv[2]
os.makedirs(out, exist_ok=True)
BASE = "https://data.binance.vision/data/futures/um"
PARTS = [("daily", "2026-09-30"), ("monthly", "2026-10"), ("monthly", "2026-11")] + [("daily", "2026-12-%02d" % d) for d in range(1, 19)]


def one(sym, kind, date):
    q = urllib.parse.quote(sym)
    url = "%s/%s/markPriceKlines/%s/1m/%s-1m-%s.zip" % (BASE, kind, q, q, date)
    for attempt in range(4):
        try:
            raw = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=60).read()
            z = zipfile.ZipFile(io.BytesIO(raw))
            lines = []
            for ln in z.read(z.namelist()[0]).decode().splitlines():
                c = ln.split(",")
                if c[0].isdigit():
                    lines.append("%s,%s,%s\n" % (c[0], c[2], c[3]))
            return lines, "ok"
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return [], "404"
            time.sleep(1 + attempt)
        except Exception:
            time.sleep(1 + attempt)
    return [], "failed"


def coin(sym):
    path = os.path.join(out, sym + ".csv")
    got = {"ok": 0, "404": 0, "failed": 0}
    lines = []
    for kind, date in PARTS:
        part, how = one(sym, kind, date)
        got[how] += 1
        lines += part
    with open(path + ".part", "w", encoding="utf-8") as f:
        f.writelines(lines)
    os.replace(path + ".part", path)
    return sym, got, len(lines)


start = time.time()
total = {"ok": 0, "404": 0, "failed": 0}
minutes, empty = 0, []
with concurrent.futures.ThreadPoolExecutor(32) as pool:
    for n, (sym, got, lines) in enumerate(pool.map(coin, symbols)):
        for k, v in got.items():
            total[k] += v
        minutes += lines
        if not lines:
            empty.append(sym)
        if (n + 1) % 100 == 0:
            print("coins %d of %d" % (n + 1, len(symbols)), flush=True)
print("coins %d files_ok %d files_404 %d files_failed %d minutes %d coins_without_any %d wall_s %d" % (len(symbols), total["ok"], total["404"], total["failed"], minutes, len(empty), time.time() - start))
print("without: " + " ".join(empty))
