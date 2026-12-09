#!/usr/bin/env python3
"""TK-973 v3: 2025 Binance USDT-M aggTrades (data.binance.vision daily zips) → per-day npz (t0 = [first ms, first price e8], dt / dp int32
deltas — price in ticks —, sd int8 aggressor +1 buyer / −1 seller, tick e8; `load25` rebuilds t, p) in <out>/<SYM>/<SYM>-<date>.npz; the zip is deleted after conversion.
  python3 dl25.py <out> <SYM,SYM> <from> <to>"""
import datetime as dt
import io
import os
import sys
import time
import urllib.request
import zipfile

import numpy as np

URL = "https://data.binance.vision/data/futures/um/daily/aggTrades/{s}/{s}-aggTrades-{d}.zip"


def conv(raw):
    zf = zipfile.ZipFile(io.BytesIO(raw))
    data = zf.read(zf.namelist()[0])
    first = data[:data.index(b"\n")]
    import pyarrow as pa
    import pyarrow.csv as pc
    names = ["id", "p", "q", "f", "l", "t", "m"]
    ro = pc.ReadOptions(column_names=names, skip_rows=1 if first[:1].isalpha() else 0, block_size=1 << 26)
    co = pc.ConvertOptions(column_types={"p": pa.float64(), "t": pa.int64(), "m": pa.bool_()}, include_columns=["p", "t", "m"])
    tb = pc.read_csv(io.BytesIO(data), read_options=ro, convert_options=co)
    p = np.round(tb["p"].to_numpy() * 1e8).astype(np.int64)      # ≤ 8 decimals, < 1e6 $: exact in float64
    t = tb["t"].to_numpy()
    sd = np.where(tb["m"].to_numpy(zero_copy_only=False), -1, 1).astype(np.int8)
    o = np.argsort(t, kind="stable")
    t, p, sd = t[o], p[o], sd[o]
    dp = np.abs(np.diff(p))
    tick = int(np.gcd.reduce(dp[dp > 0])) if (dp > 0).any() else 1
    return t, p, sd, tick


def load25(path):
    z = np.load(path)
    t0, p0 = int(z["t0"][0]), int(z["t0"][1])
    t = np.concatenate([[t0], t0 + np.cumsum(z["dt"].astype(np.int64))])
    p = np.concatenate([[p0], p0 + np.cumsum(z["dp"].astype(np.int64)) * int(z["tick"])])
    return t, p, z["sd"], int(z["tick"])


def main(out, syms, d0, d1):
    for s in syms.split(","):
        os.makedirs(f"{out}/{s}", exist_ok=True)
        d = dt.date.fromisoformat(d0)
        while d <= dt.date.fromisoformat(d1):
            f = f"{out}/{s}/{s}-{d.isoformat()}.npz"
            if not os.path.exists(f):
                for k in range(4):
                    try:
                        raw = urllib.request.urlopen(URL.format(s=s, d=d.isoformat()), timeout=300).read()
                        t, p, sd, tick = conv(raw)
                        np.savez_compressed(f + ".tmp.npz", t0=np.array([t[0], p[0]]), dt=np.diff(t).astype(np.int32),
                                            dp=(np.diff(p) // tick).astype(np.int32), sd=sd, tick=np.array(tick))
                        os.replace(f + ".tmp.npz", f)
                        break
                    except urllib.error.HTTPError as e:
                        print(s, d, "HTTP", e.code, flush=True)
                        break
                    except Exception as e:  # noqa: BLE001
                        print(s, d, "retry", k, repr(e)[:120], flush=True)
                        time.sleep(10)
            d += dt.timedelta(days=1)
        print(s, "done", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:5])
