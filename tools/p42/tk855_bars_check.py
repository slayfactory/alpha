#!/usr/bin/env python3
"""TK-855 phase 1: can today's 1-minute bars be built from aggTrades (the live collector has no klines)?
For each symbol: 1-minute bars from the day's aggTrades zip vs the Binance 1m klines zip of the same day — open, high, low, close, volume,
quote volume, trade count (Σ last − first + 1), taker-buy volume and quote. Prints the number of minutes and the mismatches per field. srv only, stdlib.

  python3 tk855_bars_check.py <aggtrades tree> <klines tree> <day> SYM [SYM ...]
"""
from __future__ import annotations

import csv
import io
import os
import sys
import zipfile
from decimal import Decimal

FIELDS = ("open", "high", "low", "close", "volume", "quote", "count", "tb_vol", "tb_quote")


def read_zip(p):
    with zipfile.ZipFile(p) as z:
        return [r for r in csv.reader(io.StringIO(z.read(z.namelist()[0]).decode())) if r and r[0].isdigit()]


def bars_from_trades(rows):
    b = {}
    for r in rows:
        px, q, f, l, t, bm = Decimal(r[1]), Decimal(r[2]), int(r[3]), int(r[4]), int(r[5]), r[6].strip().lower() == "true"
        m = t // 60_000 * 60_000
        x = b.get(m)
        if x is None:
            x = b[m] = {"open": px, "high": px, "low": px, "close": px, "volume": Decimal(0), "quote": Decimal(0), "count": 0, "tb_vol": Decimal(0), "tb_quote": Decimal(0)}
        x["high"] = max(x["high"], px)
        x["low"] = min(x["low"], px)
        x["close"] = px
        x["volume"] += q
        x["quote"] += px * q
        x["count"] += l - f + 1
        if not bm:
            x["tb_vol"] += q
            x["tb_quote"] += px * q
    return b


def main(at, kt, day, syms):
    for s in syms:
        tb = bars_from_trades(read_zip(os.path.join(at, s, f"{s}-aggTrades-{day}.zip")))
        kb = {}
        for r in read_zip(os.path.join(kt, s, f"{s}-1m-{day}.zip")):
            kb[int(r[0])] = {"open": Decimal(r[1]), "high": Decimal(r[2]), "low": Decimal(r[3]), "close": Decimal(r[4]), "volume": Decimal(r[5]),
                             "quote": Decimal(r[7]), "count": int(r[8]), "tb_vol": Decimal(r[9]), "tb_quote": Decimal(r[10])}
        traded = [m for m in kb if kb[m]["count"] > 0]
        bad = {k: 0 for k in FIELDS}
        quote_rel = 0.0
        for m in traded:
            x, y = tb.get(m), kb[m]
            if x is None:
                for k in FIELDS:
                    bad[k] += 1
                continue
            for k in FIELDS:
                if k in ("quote", "tb_quote"):
                    if y[k] and abs(x[k] - y[k]) / y[k] > Decimal("1e-6"):
                        bad[k] += 1
                    if y[k]:
                        quote_rel = max(quote_rel, float(abs(x[k] - y[k]) / y[k]))
                elif x[k] != y[k]:
                    bad[k] += 1
        print(s, "minutes traded", len(traded), "minutes in trades", len(tb), "no-trade minutes in klines", len(kb) - len(traded), "mismatch", bad, "quote max rel", f"{quote_rel:.2e}")


if __name__ == "__main__":
    if len(sys.argv) < 5:
        print(__doc__)
        sys.exit(2)
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:])
