#!/usr/bin/env python3
"""TK-985 audit: publication time of the vendor objects = S3 LastModified minus the end of the hour (the vendor buckets by receive hour).

  python3 vendor_lastmod.py <out csv> <hour> [<hour> ...]        hour = 'YYYY-MM-DD HH' (UTC); srv venv; key from env (never printed)

Per hour and data type (suffix of the object name): objects, lag minutes of LastModified after the hour end: min / p50 / p95 / max; LastModified is the upload time of the object
(a value months after the hour = a back-fill, e.g. open_interest of 2025 hours was written 2026-10-02).
"""
import csv
import datetime as dt
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chd  # noqa: E402


def list_hour_lm(prefix):
    out, tok = [], None
    while True:
        kw = dict(Bucket=chd.BUCKET, Prefix=prefix, MaxKeys=1000)
        if tok:
            kw["ContinuationToken"] = tok
        r = chd.client().list_objects_v2(**kw)
        out += [(o["Key"], o["LastModified"]) for o in r.get("Contents", [])]
        if not r.get("IsTruncated"):
            return out
        tok = r["NextContinuationToken"]


def main():
    out = sys.argv[1]
    w = csv.writer(open(out, "w", newline=""))
    w.writerow(["hour", "type", "objects", "lag_min_p0", "lag_min_p50", "lag_min_p95", "lag_min_p100"])
    for h in sys.argv[2:]:
        t0 = dt.datetime.strptime(h, "%Y-%m-%d %H").replace(tzinfo=dt.timezone.utc)
        end = t0 + dt.timedelta(hours=1)
        objs = list_hour_lm(f"binance_futures/{h[:10]}/{h[11:13]}/")
        by = {}
        for k, lm in objs:
            name = k.split("/")[-1]
            typ = name.split("_", 1)[1].split(".")[0] if "_" in name else name
            by.setdefault(typ, []).append((lm - end).total_seconds() / 60)
        for typ, v in sorted(by.items()):
            w.writerow([h, typ, len(v)] + [round(float(np.percentile(v, q)), 1) for q in (0, 50, 95, 100)])
        print(h, {t: len(v) for t, v in by.items()}, flush=True)


if __name__ == "__main__":
    main()
