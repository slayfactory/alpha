"""TK-985 audit: shared readers for the vendor (CryptoHFTData) hourly files and our tick store (format v2).

Vendor file = zstd-wrapped parquet, `<dl>/<day>/<HH>/<SYM>_<type>.parquet[.zst]`; hour = RECEIVE-time hour (not event time).
All numeric string columns are converted to float64 here (price, quantity); integer ids stay int64.
"""
import io
import os
import sys

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq

HERE = os.path.dirname(os.path.abspath(__file__))
DAY_MS = 86_400_000
HOUR_MS = 3_600_000


def read_table(path):
    b = open(path, "rb").read()
    if b[:4] != b"PAR1":
        b = pa.CompressedInputStream(pa.BufferReader(b), "zstd").read()     # outer zstd wrapper; pyarrow only (the system python has numba, not zstandard)
    return pq.read_table(io.BytesIO(b))


def vpath(dl, day, hh, sym, typ):
    for suf in (".parquet.zst", ".parquet"):
        p = f"{dl}/{day}/{hh:02d}/{sym}_{typ}{suf}"
        if os.path.exists(p):
            return p
    return None


def load(dl, hours, sym, typ):
    """hours = [(day, hh), ...] -> dict of numpy arrays (concatenated in the given order), None if no file at all."""
    ts = []
    for day, hh in hours:
        p = vpath(dl, day, hh, sym, typ)
        if p:
            ts.append(read_table(p))
    if not ts:
        return None
    t = pa.concat_tables(ts).to_pydict()
    out = {}
    for k, v in t.items():
        if k in ("symbol", "side", "order_type", "time_in_force", "order_status", "event_type"):
            out[k] = np.array(v, dtype=object)
        elif k in ("price", "quantity", "average_price", "last_filled_quantity", "filled_quantity", "mark_price", "index_price",
                   "estimated_settle_price", "funding_rate", "sum_open_interest", "sum_open_interest_value"):
            out[k] = np.array([float(x) if x is not None else np.nan for x in v], dtype=np.float64)
        elif k == "is_buyer_maker":
            out[k] = np.array(v, dtype=bool)
        else:
            out[k] = np.array([x if x is not None else -1 for x in v], dtype=np.int64)
    return out


def recv_ms(a):
    return a["received_time"] // 1_000_000


def pct(a, qs=(0, 1, 5, 25, 50, 75, 95, 99, 100)):
    a = np.asarray(a, float)
    if len(a) == 0:
        return {}
    return {q: round(float(np.percentile(a, q)), 1) for q in qs}


def fmt_pct(a, qs=(0, 5, 50, 95, 100)):
    d = pct(a, qs)
    return " / ".join(f"{d[q]:g}" for q in qs) if d else "n/a"
