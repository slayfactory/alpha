# Glue: three lots of the named cell, one of each way out, from the vendor's raw prints and book rows; nothing rests on it.
"""TK-1125 / H-549 step 2 (srv): python3 -I mark-fade-trade-hand.py LOTS_TSV. An own reading, no code of `alpha-look`.

The key is read from the unit's environment (`-p EnvironmentFile=`), sent only to the vendor's host and never printed."""

import datetime
import io
import os
import subprocess
import sys
import urllib.parse
import urllib.request

import pyarrow.parquet as pq

BASE = "https://api.cryptohftdata.com/v1/download?file=binance_futures"
HOUR = 3_600_000
CELL = "stop 1 push, O1"
CACHE = {}


def fetch(coin, hour, kind):
    if (coin, hour, kind) not in CACHE:
        at = datetime.datetime.fromtimestamp(hour * 3600, datetime.timezone.utc)
        url = f"{BASE}/{at:%Y-%m-%d/%H}/{urllib.parse.quote(coin)}_{kind}.parquet"
        req = urllib.request.Request(url)
        # an unredirected header does not follow a redirect to another host
        req.add_unredirected_header("X-API-Key", os.environ["CRYPTOHFTDATA_API_KEY"])
        req.add_header("User-Agent", "alpha-hand-check")
        blob = urllib.request.urlopen(req, timeout=300).read()
        if not blob.startswith(b"PAR1"):
            blob = subprocess.run(["zstd", "-d", "-c"], input=blob, capture_output=True, check=True).stdout
        CACHE[(coin, hour, kind)] = blob
    return pq.ParquetFile(io.BytesIO(CACHE[(coin, hour, kind)]))


def rows(coin, hour, kind, columns):
    for batch in fetch(coin, hour, kind).iter_batches(batch_size=50_000, columns=list(columns)):
        yield from zip(*(batch.column(batch.schema.get_field_index(n)).to_pylist() for n in columns))


def text(x):
    return x.decode() if isinstance(x, bytes) else x


def book_at(coin, q):
    """Both sides after every message of transaction time <= q."""
    bids, asks = {}, {}
    open_snapshot, seen, last = None, False, None
    columns = ("transaction_time", "event_time", "event_type", "final_update_id", "last_update_id", "side", "price", "quantity")
    for tx, ev, kind, fin, lst, side, price, qty in rows(coin, q // HOUR, "orderbook", columns):
        time = tx if tx is not None else ev
        if time > q:
            break
        if text(kind) == "snapshot":
            key = (fin if fin is not None else lst, time)
            if key != open_snapshot:
                bids.clear()
                asks.clear()
                open_snapshot, seen = key, True
        else:
            open_snapshot = None
        book = bids if text(side) == "bid" else asks
        p, s = float(text(price)), float(text(qty))
        if s == 0:
            book.pop(p, None)
        else:
            book[p] = s
        last = time
    assert seen, "no snapshot before the moment"
    return bids, asks, q - last


def around(coin, q):
    """The transaction times of the book's messages within 1.5 s of q."""
    seen = []
    for tx, ev in rows(coin, q // HOUR, "orderbook", ("transaction_time", "event_time")):
        t = tx if tx is not None else ev
        if t > q + 1_500:
            break
        if t >= q - 1_500 and (not seen or seen[-1] != t):
            seen.append(t)
    gaps = sorted(b - a for a, b in zip(seen, seen[1:]))
    before = max((t for t in seen if t <= q), default=None)
    after = min((t for t in seen if t > q), default=None)
    return (gaps[len(gaps) // 2] if gaps else None, None if before is None else q - before, None if after is None else after - q)


def walk(levels, usd=None, coins=None):
    got_usd = got = 0.0
    used = []
    for p, s in levels:
        take = min(s, (usd - got_usd) / p if usd is not None else coins - got)
        got_usd += take * p
        got += take
        used.append((p, round(take, 6)))
        if (usd is not None and got_usd >= usd - 1e-6) or (coins is not None and got >= coins - 1e-12):
            break
    else:
        print("    the book does not hold the size")
    return got_usd / got, got, used


def prints(coin, a, b):
    """(ms, price, the taker sold, $) of [a, b] in trade-time order."""
    columns = ("trade_time", "is_buyer_maker", "price", "quantity")
    out = []
    for hour in range(a // HOUR, b // HOUR + 1):
        for n, (time, maker, price, qty) in enumerate(rows(coin, hour, "trades", columns)):
            if a <= time <= b:
                p = float(text(price))
                if p <= 0:  # the vendor's file has rows of price 0
                    continue
                out.append((time, hour, n, p, str(text(maker)).lower() in ("true", "1"), p * float(text(qty))))
    out.sort()
    return [(x[0], x[3], x[4], x[5]) for x in out]


def hand(lot):
    coin, s, buy = lot["coin"], int(lot["s"]), lot["side"] == "buy"
    side = 1 if buy else -1
    fill, at, colour = int(lot["fill"]), int(lot["at"]), int(lot["colour"])
    before = float(lot["before"])
    print(f"== {coin} stamp {s} {lot['side']} size {float(lot['usd']):.2f} $; reader: entry {float(lot['entry']):.10g} stop {float(lot['stop']):.10g} limit {float(lot['limit']):.10g} out +{at - fill} ms by {lot['how']} ret {float(lot['ret']):+.4f} %")
    tape = prints(coin, s - 2_000, max(at + 100, fill + 2_000))
    last = [p for t, p, _, _ in tape if t < s]
    far = [p for t, p, _, _ in tape if s <= t <= fill - 4]
    far = (min(far) if buy else max(far)) if far else before
    print(f"  last print before the stamp {last[-1] if last else 'none'} (reader {before}); furthest to the send {far}")
    bids, asks, age = book_at(coin, fill - 4)
    best = min(asks) if buy else max(bids)
    wide = min(far, best) if buy else max(far, best)
    stop_at_send = wide + (wide - before)
    cost = abs(stop_at_send - best) / best * 100 + 0.07
    usd = min(500.0, 5.0 / (cost / 100))
    print(f"  send: best {best} stop from it {stop_at_send:.10g} cost {cost:.4f} % size {usd:.2f} $")
    bids, asks, age = book_at(coin, fill)
    ours = sorted(asks.items()) if buy else sorted(bids.items(), reverse=True)
    entry, held, used = walk(ours, usd=usd)
    further = min(far, entry) if buy else max(far, entry)
    stop = further + (further - before)
    risk = -side * (stop - entry) / entry * 100
    limit = entry * (1 + side * (risk + 0.119) / 100)
    print(f"  fill: bid {max(bids)} ask {min(asks)} age {age} ms, levels {used[:5]} -> entry {entry:.10g}; stop {stop:.10g}; limit {limit:.10g}")
    bids, asks, _ = book_at(coin, fill + 8)
    other = max(bids) if buy else min(asks)
    print(f"  at fill + 8: the other side {other}: limit passed at arrival: {side * (other - limit) >= 0}")
    touch = next(((t, p) for t, p, _, _ in tape if t >= fill and side * (p - stop) <= 0), None)
    through = next(((t, p, usd_) for t, p, _, usd_ in tape if t >= fill + 8 and side * (p - limit) > 0), None)
    print(f"  stop touch {None if touch is None else (touch[0] - fill, touch[1])} -> arrives {None if touch is None else max(touch[0], fill + 4) + 4 - fill}; limit print {None if through is None else (through[0] - fill, through[1], round(through[2], 1))}; colour's bar end + {colour - fill if colour else 'none'} -> {colour + 4 - fill if colour else 'none'}")
    bids, asks, _ = book_at(coin, at)
    if lot["how"] == "Limit":
        exit_ = limit
    else:
        theirs = sorted(bids.items(), reverse=True) if buy else sorted(asks.items())
        exit_, _, used = walk(theirs, coins=usd / entry)
        print(f"  out by the book at +{at - fill}: levels {used[:5]} -> {exit_:.10g}")
    gap, since, until = around(coin, at)
    print(f"  the book's messages around the exit: median gap {gap} ms, last one {since} ms before it, next {until} ms after")
    if lot["how"] != "Limit":
        own = [(t, p) for t, p, sold, _ in prints(coin, at, at + 2_000) if sold == buy]
        print(f"  the first prints of our side from the exit on: {[(t - at, p) for t, p in own[:6]]}; stop line {stop:.10g}")
        for later in (100, 250):
            b2, a2, _ = book_at(coin, at + later)
            theirs = sorted(b2.items(), reverse=True) if buy else sorted(a2.items())
            x, _, _ = walk(theirs, coins=usd / entry)
            print(f"  the same order {later} ms later: {x:.10g}")
    fee = 0.035 + (0.014 if lot["how"] == "Limit" else 0.035)
    ret = side * (exit_ / entry - 1) * 100 - fee
    print(f"  by hand, level by level: ret {ret:+.4f} % (reader {float(lot['ret']):+.4f} %)")


def main(path):
    with open(path, encoding="utf-8") as f:
        head = f.readline().rstrip("\n").split("\t")
        lots = [dict(zip(head, line.rstrip("\n").split("\t"))) for line in f]
    mine = [x for x in lots if x["cell"] == CELL]
    for how in ("Stop", "Limit", "Colour"):
        some = [x for x in mine if x["how"] == how]
        if some:
            # a fixed pick: the middle lot of its kind
            hand(some[len(some) // 2])


main(sys.argv[1])
