#!/usr/bin/env python3
"""TK-985 audit: download a handful of CryptoHFTData coin-hours (S3 path of tk931/chd.py) to <out>/<day>/<HH>/<SYM>_<type>.parquet[.zst] (raw bytes, as stored by the vendor);
optionally also fetch the same object through the REST /v1/download path (tk932/chft.py) and compare the bytes (--rest).

  python3 dl_probe.py <out dir> <days> <hours> <symbols> <types> [--rest]     or     dl_probe.py <out dir> @<file of `day HH SYM type` lines> [--rest]       (srv venv /data/tk931/venv; key from env CRYPTOHFTDATA_API_KEY, never printed)
  example: dl_probe.py /data/tk985/audit/dl 2025-10-10 20,21,22 BTCUSDT,ETHUSDT liquidations,aggTrades,price,interest

Also prints the object LastModified per file (the vendor's publication time) and the size.
"""
import hashlib
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chd  # noqa: E402


def get_s3(day, hh, sym, typ):
    for suf in (".parquet.zst", ".parquet"):
        key = f"binance_futures/{day}/{hh:02d}/{sym}_{typ}{suf}"
        try:
            r = chd.client().get_object(Bucket=chd.BUCKET, Key=key)
            return key, r["Body"].read(), r["LastModified"]
        except Exception as e:  # noqa
            if "NoSuchKey" in repr(e) or "404" in repr(e):
                continue
            raise
    return None, None, None


def jobs():
    if sys.argv[2].startswith("@"):                      # @file: one `day HH SYM type` per line
        for ln in open(sys.argv[2][1:]):
            if ln.strip():
                d, h, s, t = ln.split()
                yield d, int(h), s, t
        return
    days, hours, syms, typs = sys.argv[2:6]
    for day in days.split(","):
        for hh in map(int, hours.split(",")):
            for sym in syms.split(","):
                for typ in typs.split(","):
                    yield day, hh, sym, typ


def main():
    out = sys.argv[1]
    rest = "--rest" in sys.argv
    for day, hh, sym, typ in jobs():
        key, b, lm = get_s3(day, hh, sym, typ)
        if b is None:
            print("MISSING", day, hh, sym, typ)
            continue
        p = f"{out}/{day}/{hh:02d}/{os.path.basename(key)}"
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, "wb").write(b)
        line = f"{day} {hh:02d} {sym} {typ} bytes={len(b)} lastmod={lm.isoformat()} sha={hashlib.sha256(b).hexdigest()[:12]}"
        if rest:
            import chft
            q = p + ".rest"
            st, n = chft.fetch(sym, day, hh, typ, q)
            if st == "ok":
                rb = open(q, "rb").read()
                line += f" REST bytes={len(rb)} sha={hashlib.sha256(rb).hexdigest()[:12]} identical={rb == b}"
            else:
                line += f" REST {st}"
        print(line, flush=True)


if __name__ == "__main__":
    main()
