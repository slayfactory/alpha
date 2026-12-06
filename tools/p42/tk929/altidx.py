#!/usr/bin/env python3
"""TK-929 (PS-1200): the alt-market minute series for the far-part keys `fzy` / `fzm` → the engine file `P42_ALT`.

  python3 altidx.py <m42 store dir (/data/bars/m42)> <first day YYYY-MM-DD> <out file>

Per minute m (absolute, UTC minutes since the epoch), over all contracts of the store:
  inc[m]   = median of ln(c_m / c_{m−1}) over contracts with close > 0 in both minutes (none → 0);  I[m] = Σ inc (chained index)
  alt24[m] = median of c_m / c_{m−1440} − 1 over contracts with close > 0 in both minutes (none → missing)
File (little endian): b"ALT1", m0 i64 (the first minute), n u32, I[n] i64 (ln ×1e9), alt24[n] i64 (thousandths of a percent; i64::MIN — missing).
"""
import datetime as dt
import os
import struct
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import bars42 as B  # noqa: E402

D = 1440
NONE = np.iinfo(np.int64).min


def main():
    src, first, out = sys.argv[1], sys.argv[2], sys.argv[3]
    d0 = (dt.date.fromisoformat(first) - dt.date(1970, 1, 1)).days
    stores = []
    dmax = d0
    for fn in sorted(os.listdir(src)):
        if not fn.endswith(".m42"):
            continue
        b, days, _ = B.read_store(f"{src}/{fn}")
        idx = {d: (off, ln) for d, off, ln in days}
        if idx:
            dmax = max(dmax, max(idx))
        stores.append((b, idx))
    ns = len(stores)
    nd = dmax - d0 + 1
    print(f"{ns} contracts, days {d0}..{dmax} ({nd})", flush=True)
    I = np.zeros(nd * D, np.int64)
    A = np.full(nd * D, NONE, np.int64)
    prev = np.zeros((ns, D))
    for k, d in enumerate(range(d0 - 1, dmax + 1)):
        cur = np.zeros((ns, D))
        for j, (b, idx) in enumerate(stores):
            if d in idx:
                off, ln = idx[d]
                cur[j] = B.decode_day(b[off:off + ln])[3]
        if d >= d0:
            lag = np.concatenate([prev[:, -1:], cur[:, :-1]], axis=1)
            ok = (cur > 0) & (lag > 0)
            r = np.where(ok, np.log(np.where(ok, cur, 1.0) / np.where(ok, lag, 1.0)), np.nan)
            with np.errstate(all="ignore"):
                inc = np.nanmedian(r, axis=0)
            inc = np.nan_to_num(inc, nan=0.0)
            ok24 = (cur > 0) & (prev > 0)
            q = np.where(ok24, np.where(ok24, cur, 1.0) / np.where(ok24, prev, 1.0) - 1.0, np.nan)
            with np.errstate(all="ignore"):
                a24 = np.nanmedian(q, axis=0)
            base = (d - d0) * D
            I[base:base + D] = np.round(inc * 1e9).astype(np.int64)
            A[base:base + D] = np.where(np.isnan(a24), NONE, np.round(np.nan_to_num(a24) * 1e5)).astype(np.int64)
        prev = cur
        if k % 50 == 0:
            print(f"day {d}", flush=True)
    I = np.cumsum(I)
    with open(out + ".tmp", "wb") as f:
        f.write(b"ALT1" + struct.pack("<qI", d0 * D, nd * D))
        f.write(I.astype("<i8").tobytes())
        f.write(A.astype("<i8").tobytes())
    os.replace(out + ".tmp", out)
    have = A != NONE
    print(f"done: {nd * D} minutes, alt24 present {have.mean():.4f}, I range {I.min() / 1e9:.3f}..{I.max() / 1e9:.3f}")


if __name__ == "__main__":
    main()
