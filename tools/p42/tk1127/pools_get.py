# Glue: TK-1127 H-565 downloads only (pool minute candles, Binance's BNB index, the vendor's free BNB ticker); every number is made in Rust (alpha-look).
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

AGENT = {"User-Agent": "research-client", "Accept": "application/json"}
GECKO = "https://api.geckoterminal.com/api/v2/networks/bsc"
DAYS = [1790812800, 1793491200, 1796083200]  # 1 October, 1 November, 1 December 2026 UTC
# GeckoTerminal's free limit is lower than our own 2 a second
GECKO_PAUSE = 3.0
# coin -> (pool, token); the controls are the pools behind the index's own pancakeswapV3 parts
POOLS = {
    "哈基米": ("0xc33bacff9141da689875e6381c1932348ab4c5cb", "0x82ec31d69b3c289e541b50e30681fd1acad24444"),
    "CLO": ("0x8d23f1230c18b8a6e2c7fd5f74fb5b11e3c023018438328022278fd8cd015263", "0x81d3a238b02827f62b9f390f947d36d4a5bf89d2"),
    "ON": ("0x4620f5c127a6055fbebb1f71327d60ff079c9060", "0x0e4f6209ed984b21edea43ace6e09559ed051d48"),
}


def get(url, path, pause):
    """One file, once; an address that refuses stops the run."""
    if os.path.exists(path):
        return
    time.sleep(pause)
    refused = 0
    while True:
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=60) as r:
                body = r.read()
            break
        except urllib.error.HTTPError as e:
            if e.code != 429 or refused:
                sys.exit(f"refused {e.code}: {url}")
            refused += 1
            time.sleep(65)
    if not body:
        sys.exit(f"empty answer: {url}")
    with open(path + ".part", "wb") as f:
        f.write(body)
    os.replace(path + ".part", path)


def candles(out, coin, pool, token):
    """Minute candles of the three days in the quote token's own units, newest page first; a day needs a candle before it."""
    for day in DAYS:
        before, page = day + 86400 + 600, 0
        while True:
            path = f"{out}/ohlcv-{coin}-{day}-{page}.json"
            get(f"{GECKO}/pools/{pool}/ohlcv/minute?aggregate=1&limit=1000&currency=token&token={token}&before_timestamp={before}", path, GECKO_PAUSE)
            with open(path, encoding="utf-8") as f:
                rows = json.load(f)["data"]["attributes"]["ohlcv_list"]
            if not rows:
                break
            oldest = min(r[0] for r in rows)
            if oldest <= day - 600:
                break
            before, page = oldest, page + 1


def marks(out):
    """The vendor's free ticker of the three coins (the mark price), 1st of a month."""
    for day in DAYS:
        date = time.strftime("%Y/%m/%d", time.gmtime(day))
        for coin in POOLS:
            sym = urllib.parse.quote(f"{coin}USDT")
            get(f"https://datasets.tardis.dev/v1/binance-futures/derivative_ticker/{date}/{sym}.csv.gz", f"{out}/marktick-{coin}-{day}.csv.gz", 1.0)


def bnb(out):
    for day in DAYS:
        for k, start in enumerate((day - 3600, day - 3600 + 1500 * 60)):
            get(f"https://fapi.binance.com/fapi/v1/indexPriceKlines?pair=BNBUSDT&interval=1m&startTime={start * 1000}&limit=1500", f"{out}/bnbidx-{day}-{k}.json", 0.5)
        date = time.strftime("%Y/%m/%d", time.gmtime(day))
        get(f"https://datasets.tardis.dev/v1/binance-futures/derivative_ticker/{date}/BNBUSDT.csv.gz", f"{out}/bnbtick-{day}.csv.gz", 1.0)


if __name__ == "__main__":
    what, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    if what == "candles":
        for coin, (pool, token) in POOLS.items():
            candles(out, coin, pool, token)
            print(coin, "done", flush=True)
        bnb(out)
        marks(out)
    else:
        sys.exit("candles")
    print("ok", len(os.listdir(out)))
