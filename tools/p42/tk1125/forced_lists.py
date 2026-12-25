# Glue: TK-1125 H-566, a fetch only: each exchange's public instrument list and daily candles for the coins of the 5 % blows.
"""forced_lists.py <marks25.tsv> <out dir>

names.tsv: coin, venue, inst (the exchange's name), ctval (coins in one unit of the quantity), listed (in today's list),
days (epoch days with volume, comma separated; 1 October - 18 December 2026 only, later days are not asked).
A refusal (403 / 429 / empty 202) stops the exchange; nothing is gone round."""

import json
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

D0, D1 = 20727, 20805  # 1 October, 18 December 2026
DAY = 86_400_000


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": "research-client"})
    for k in range(3):
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                if r.status != 200:
                    raise SystemExit(f"refused {r.status} {url}")
                return json.load(r)
        except urllib.error.HTTPError as e:
            if e.code in (403, 418, 429):
                raise SystemExit(f"refused {e.code} {url}")
            return {"http": e.code}
        except OSError:
            time.sleep(2 * (k + 1))
    raise SystemExit(f"no answer {url}")


def blow_coins(path):
    out = set()
    with open(path) as f:
        h = f.readline().rstrip("\n").split("\t")
        c, t, ref, ext = (h.index(x) for x in ("coin", "t0", "ref", "ext"))
        for line in f:
            x = line.rstrip("\n").split("\t")
            if x[c] != "LYNUSDT" and D0 <= int(x[t]) // DAY <= D1 and abs(float(x[ext]) / float(x[ref]) - 1) >= 0.05:
                out.add(x[c])
    return sorted(out)


def split(coin):
    """Binance name -> (bare base, coins in one unit of Binance's own quantity)."""
    base = coin[:-4]
    m = re.match(r"^(1000000|1000|1M)(?=[A-Z])", base)
    if m:
        return base[m.end() :], 1000 if m.group(1) == "1000" else 1_000_000
    return base, 1


def okx_list():
    d = get("https://www.okx.com/api/v5/public/instruments?instType=SWAP")["data"]
    return {x["instId"]: float(x["ctVal"]) * float(x["ctMult"] or 1) for x in d if x["instId"].endswith("-USDT-SWAP")}


def bybit_list():
    out, cur = {}, ""
    while True:
        r = get(f"https://api.bybit.com/v5/market/instruments-info?category=linear&limit=1000&cursor={cur}")["result"]
        out.update({x["symbol"]: 1.0 for x in r["list"]})
        cur = urllib.parse.quote(r.get("nextPageCursor") or "")
        if not cur:
            return out


def bitget_list():
    d = get("https://api.bitget.com/api/v2/mix/market/contracts?productType=USDT-FUTURES")["data"]
    return {x["symbol"]: 1.0 for x in d}


def guesses(venue, coin):
    base, mult = split(coin)
    if venue == "okx_futures":
        return [f"{base}-USDT-SWAP"]
    if venue == "bitget_futures":
        return [f"{base}USDT", coin]
    names = [coin, f"{base}USDT"]
    if mult > 1:
        names += [f"{base}{mult}USDT", f"1000{base}USDT", f"10000{base}USDT"]
    return names


def days(venue, inst):
    a, z = (D0 - 1) * DAY, (D1 + 1) * DAY
    inst = urllib.parse.quote(inst)
    if venue == "okx_futures":
        r = get(f"https://www.okx.com/api/v5/market/history-candles?instId={inst}&bar=1Dutc&after={z}&limit=100")
        rows = [(int(x[0]), float(x[5])) for x in r.get("data") or []]
    elif venue == "bybit":
        r = get(f"https://api.bybit.com/v5/market/kline?category=linear&symbol={inst}&interval=D&start={a}&end={z - 1}&limit=200")
        rows = [(int(x[0]), float(x[5])) for x in (r.get("result") or {}).get("list") or []]
    else:
        r = get(f"https://api.bitget.com/api/v2/mix/market/history-candles?symbol={inst}&productType=USDT-FUTURES&granularity=1Dutc&endTime={z}&limit=90")
        rows = [(int(x[0]), float(x[5])) for x in r.get("data") or []]
    time.sleep(0.12)
    return sorted({t // DAY for t, v in rows if v > 0 and D0 <= t // DAY <= D1})


def main(marks, out):
    coins = blow_coins(marks)
    lists = {"okx_futures": okx_list(), "bybit": bybit_list(), "bitget_futures": bitget_list()}
    rows = []
    for venue, known in lists.items():
        for coin in coins:
            names = guesses(venue, coin)
            inst = next((n for n in names if n in known), None)
            got = []
            if inst:
                got = days(venue, inst)
            else:
                # not in today's list: delisted since, or never there; its candles say which where the exchange still gives them
                for n in names:
                    got = days(venue, n)
                    if got:
                        inst = n
                        break
            unit = known.get(inst, float("nan")) if inst else float("nan")
            rows.append((coin, venue, inst or names[0], unit, int(inst in known), ",".join(map(str, got))))
        print(venue, sum(1 for r in rows if r[1] == venue and r[5]), "of", len(coins), "coins with a traded day", flush=True)
    with open(f"{out}/names.tsv", "w") as f:
        f.write("coin\tvenue\tinst\tctval\tlisted\tdays\n")
        for r in rows:
            f.write("\t".join(map(str, r)) + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
