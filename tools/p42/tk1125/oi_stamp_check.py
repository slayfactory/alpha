"""TK-1125, PS-1511 B: which moment does a row of the exchange's daily `metrics` file carry? A check script; no reading rests on R.

Two facts of the row itself are held against the exchange's public 1m klines of the same coin-day:
  value / open interest = the mark price at the snapshot: compared with the mark price at stamp + k minutes;
  sum_taker_long_short_vol_ratio = taker buys over taker sells of a 5 min window: compared with the windows around the stamp.
Argv: <stored metrics dir> <work dir> <number of coin-days>. Fetches the 1m files into the work dir (8 at a time).
"""

import csv
import datetime as dt
import io
import os
import sys
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor

METRICS, WORK, N = sys.argv[1], sys.argv[2], int(sys.argv[3])
BASE = "https://data.binance.vision/data/futures/um/daily"


def rows(path):
    with zipfile.ZipFile(path) as z:
        text = z.read(z.namelist()[0]).decode()
    return list(csv.reader(io.StringIO(text)))


def minute(stamp):
    t = dt.datetime.strptime(stamp, "%Y-%m-%d %H:%M:%S").replace(tzinfo=dt.timezone.utc)
    return int(t.timestamp()) // 60, t.second


def fetch(job):
    kind, coin, day = job
    path = f"{WORK}/{kind}-{coin}-{day}.zip"
    if not os.path.exists(path):
        try:
            urllib.request.urlretrieve(f"{BASE}/{kind}/{coin}/1m/{coin}-1m-{day}.zip", path + ".part")
            os.rename(path + ".part", path)
        except OSError:
            return None
    return path


def klines(path):
    out = {}
    for r in rows(path):
        if r[0].isdigit():
            # open, close, volume, taker buy volume
            out[int(r[0]) // 60000] = (float(r[1]), float(r[4]), float(r[5]), float(r[9]))
    return out


def median(v):
    return sorted(v)[len(v) // 2] if v else float("nan")


os.makedirs(WORK, exist_ok=True)
names = sorted(os.listdir(METRICS))
pick = names[:: max(1, len(names) // N)][:N]
jobs = [(k, n[:-15], n[-14:-4]) for n in pick for k in ("markPriceKlines", "klines")]
with ThreadPoolExecutor(8) as pool:
    got = dict(zip(jobs, pool.map(fetch, jobs)))
price = {k: [] for k in range(-5, 7)}
taker = {k: [] for k in (-10, -5, 0, 5)}
off_grid = total = 0
shown = []
# how late: rows whose own minute moved 0.5 % and more - is value/OI nearer the minute's open (the stamp) or its close (59 s on)?
within = []
for n in pick:
    coin, day = n[:-15], n[-14:-4]
    mp, kp = got[("markPriceKlines", coin, day)], got[("klines", coin, day)]
    if mp is None or kp is None:
        continue
    mark, last = klines(mp), klines(kp)
    head, *body = rows(f"{METRICS}/{n}")
    at = {c: i for i, c in enumerate(head)}
    for r in body:
        m, sec = minute(r[at["create_time"]])
        total += 1
        off_grid += sec != 0 or m % 5 != 0
        oi, val = float(r[at["sum_open_interest"]] or 0), float(r[at["sum_open_interest_value"]] or 0)
        if oi <= 0:
            continue
        implied = val / oi
        if m in mark and m + 5 in mark:
            o, c = mark[m][0], mark[m][1]
            if abs(c / o - 1) >= 0.005 and abs(implied / o - 1) <= abs(implied / mark[m + 5][0] - 1):
                within.append((abs(implied / o - 1) * 1e4, abs(implied / c - 1) * 1e4))
        # only rows where the price moved in the 10 min around tell the offsets apart
        if not all(m + k in mark for k in range(-6, 8)):
            continue
        if abs(mark[m + 5][0] / mark[m - 5][0] - 1) < 0.01:
            continue
        for k in price:
            price[k].append(abs(implied / mark[m + k][0] - 1) * 1e4)
        ratio = r[at["sum_taker_long_short_vol_ratio"]]
        if ratio:
            for k in taker:
                w = [last[x] for x in range(m + k, m + k + 5) if x in last]
                buy, vol = sum(x[3] for x in w), sum(x[2] for x in w)
                if vol > buy:
                    taker[k].append(abs(float(ratio) / (buy / (vol - buy)) - 1) * 100)
        if len(shown) < 5:
            shown.append((coin, r[at["create_time"]], implied, [mark[m + k][0] for k in (-5, 0, 1, 5)]))
print(f"rows {total}, off the 5 min grid {off_grid}, rows with a move of 1 % around {len(price[0])}")
print("price: value/OI against the mark open at stamp + k min (median |diff| bps, share under 1 bps)")
for k, v in price.items():
    print(f"  k {k:+d}: {median(v):8.2f}  {sum(x < 1 for x in v) / max(1, len(v)):.3f}")
print("taker ratio against the 5 min window that starts at stamp + k min (median |diff| %, share under 0.5 %)")
for k, v in taker.items():
    print(f"  k {k:+d}: {median(v):8.3f}  {sum(x < 0.5 for x in v) / max(1, len(v)):.3f}")
print(
    f"rows stamped at the snapshot whose minute moved 0.5 %: {len(within)}, nearer the open than the close {sum(a < b for a, b in within) / max(1, len(within)):.3f}, "
    f"median |diff| to the open {median([a for a, _ in within]):.1f} bps, to the close {median([b for _, b in within]):.1f} bps"
)
print("5 rows: coin | stamp | value/OI | mark at stamp -5, 0, +1, +5 min")
for coin, stamp, implied, m in shown:
    print(f"  {coin} | {stamp} | {implied:.8g} | " + " ".join(f"{x:.8g}" for x in m))
