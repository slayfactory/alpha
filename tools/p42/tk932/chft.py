#!/usr/bin/env python3
"""TK-930 (copied for TK-932, market argument added): CryptoHFTData hourly files (Binance USDT-M futures / spot) — download + read.

The key comes from the environment (CRYPTOHFTDATA_API_KEY, srv /root/.chft.env); it is passed to curl through a header file, never printed.
Files are zstd-compressed parquet; a 404 = the hour is missing on the provider (logged, not «no data»).
"""
import io
import os
import subprocess
import tempfile

import pyarrow.parquet as pq
import zstandard

URL = "https://api.cryptohftdata.com/v1/download?file={mk}/{d}/{h:02d}/{s}_{k}.parquet"
_HDR = None


def _hdr():
    global _HDR
    if _HDR is None:
        fd, p = tempfile.mkstemp(prefix="chft-", suffix=".hdr")
        with os.fdopen(fd, "w") as f:
            f.write("X-API-Key: " + os.environ["CRYPTOHFTDATA_API_KEY"] + "\n")
        _HDR = p
    return _HDR


def fetch(s, d, h, k, path, mk="binance_futures"):
    """-> (status, bytes). status 'ok' / '404' / 'err NNN'. Writes path atomically on ok."""
    tmp = path + ".tmp"
    r = subprocess.run(["curl", "-sL", "--retry", "3", "-H", "@" + _hdr(), "-o", tmp, "-w", "%{http_code}", URL.format(mk=mk, d=d, h=h, s=s, k=k)],
                       capture_output=True, text=True, timeout=600)
    code = r.stdout.strip()
    if code == "200":
        os.replace(tmp, path)
        return "ok", os.path.getsize(path)
    if os.path.exists(tmp):
        os.remove(tmp)
    return ("404" if code == "404" else f"err {code}"), 0


def read(path, columns=None):
    b = open(path, "rb").read()
    if b[:4] != b"PAR1":
        b = zstandard.ZstdDecompressor().stream_reader(io.BytesIO(b)).read()
    return pq.read_table(io.BytesIO(b), columns=columns)
