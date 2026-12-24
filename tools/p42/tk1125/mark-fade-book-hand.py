# Glue: fetches the vendor's raw book and trade rows of three lots printed by `alpha-look mark-fade-book` to check them by hand; nothing rests on it.
"""TK-1125 / H-549 step 1 (srv): python3 -I mark-fade-book-hand.py BOOK_TXT. An own reading, no code of `alpha-look`.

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


def fetch(coin, hour, kind, columns):
    at = datetime.datetime.fromtimestamp(hour * 3600, datetime.timezone.utc)
    url = f"{BASE}/{at:%Y-%m-%d/%H}/{urllib.parse.quote(coin)}_{kind}.parquet"
    req = urllib.request.Request(url)
    # an unredirected header does not follow a redirect to another host
    req.add_unredirected_header("X-API-Key", os.environ["CRYPTOHFTDATA_API_KEY"])
    req.add_header("User-Agent", "alpha-hand-check")
    blob = urllib.request.urlopen(req, timeout=300).read()
    if not blob.startswith(b"PAR1"):
        blob = subprocess.run(["zstd", "-d", "-c"], input=blob, capture_output=True, check=True).stdout
    return pq.ParquetFile(io.BytesIO(blob))


def rows(coin, hour, kind, columns):
    """The rows of a vendor's file in file order, a batch at a time: a book's hour does not fit memory as objects."""
    for batch in fetch(coin, hour, kind, columns).iter_batches(batch_size=50_000, columns=list(columns)):
        yield from zip(*(batch.column(batch.schema.get_field_index(n)).to_pylist() for n in columns))


def text(x):
    return x.decode() if isinstance(x, bytes) else x


def book_at(coin, q):
    """The levels of both sides after every message of transaction time <= q."""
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


def walk(levels, usd=None, coins=None):
    """Mean price of one market order over levels given best first; by $ or by coins."""
    got_usd = got = 0.0
    used = []
    for p, s in levels:
        take = min(s, (usd - got_usd) / p if usd is not None else coins - got)
        got_usd += take * p
        got += take
        used.append((p, take))
        if (usd is not None and got_usd >= usd - 1e-6) or (coins is not None and got >= coins - 1e-12):
            break
    else:
        print("    the book does not hold the size")
    return got_usd / got, got, used


def print_price(coin, x, buy, usd=500.0):
    """The mean price of the first `usd` of our side's takers from x on (a buy takes the prints where the buyer was the taker)."""
    columns = ("trade_time", "trade_id", "is_buyer_maker", "price", "quantity")
    near = sorted(
        (time, n, maker, price, qty)
        for n, (time, _, maker, price, qty) in enumerate(rows(coin, x // HOUR, "trades", columns))
        if x <= time < x + 10_000
    )
    got_usd = got = 0.0
    for time, _, maker, price, qty in near:
        # the taker sold where the buyer was the maker
        if (str(text(maker)).lower() in ("true", "1")) == buy:
            continue
        p, s = float(text(price)), float(text(qty))
        take = min(s, (usd - got_usd) / p)
        got_usd += take * p
        got += take
        if got_usd >= usd - 0.01:
            return got_usd / got, time - x
    return float("nan"), -1


def main(path):
    for line in open(path, encoding="utf-8"):
        if not line.startswith("hand\t"):
            continue
        _, coin, s, side, last, src, entry, exit_, coins, lot = line.rstrip("\n").split("\t")
        s, buy = int(s), side == "buy"
        print(f"== {coin} stamp {s} {side} source {src}; reader: entry {float(entry):.10g} exit {float(exit_):.10g} lot {float(lot):+.4f} %")
        bids, asks, age_in = book_at(coin, s + 250)
        ours = sorted(asks.items()) if buy else sorted(bids.items(), reverse=True)
        pi, held, used = walk(ours, usd=500.0)
        print(f"  in  at +250: bid {max(bids)} ask {min(asks)} age {age_in} ms; levels taken {[(p, round(q, 6)) for p, q in used[:6]]} -> {pi:.10g}")
        bids, asks, age_out = book_at(coin, s + 10_000)
        theirs = sorted(bids.items(), reverse=True) if buy else sorted(asks.items())
        po, _, used = walk(theirs, coins=held)
        print(f"  out at +10 s: bid {max(bids)} ask {min(asks)} age {age_out} ms; levels taken {[(p, round(q, 6)) for p, q in used[:6]]} -> {po:.10g}")
        mine = (1 if buy else -1) * (po / pi - 1) * 100
        print(f"  by hand, level by level: lot {mine:+.4f} % (reader, bands: {float(lot):+.4f} %)")
        a, ms_in = print_price(coin, s + 250, buy)
        b, ms_out = print_price(coin, s + 10_000, not buy)
        print(f"  by the prints: in {a:.10g} ({ms_in} ms) out {b:.10g} ({ms_out} ms) lot {(1 if buy else -1) * (b / a - 1) * 100:+.4f} %; last price before stamp {float(last):.10g}")


main(sys.argv[1])
