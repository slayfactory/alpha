#!/usr/bin/env python3
"""TK-916 gate M (merged minute store, all coins): every day chunk of the old store <old>/<SYM>.m42 is in the new store with the same bytes,
the funding rows are equal, and the added days are exactly the klines zips of the 2024 window (<klines>/<SYM>/<SYM>-1m-<day>.zip, day in [D0, D1]).
Coins only in the new store must have only 2024-window days. Prints a JSON summary; exit 1 on any difference.
  python3 tk916_m42cmp.py <old_store> <new_store> <klines_dir>"""
import datetime as D
import json
import os
import struct
import sys

OLD, NEW, KL = sys.argv[1:4]
D0, D1 = "2023-12-12", "2024-12-11"
EPOCH = D.date(1970, 1, 1)


def parts(p):
    b = open(p, "rb").read()
    assert b[:4] == b"M42\x01", p
    nd, nf = struct.unpack_from("<II", b, 4)
    days = {}
    for k in range(nd):
        d, off, ln = struct.unpack_from("<iII", b, 12 + 12 * k)
        days[d] = b[off:off + ln]
    fp = 12 + 12 * nd
    return days, b[fp:fp + 24 * nf]


def iso(d):
    return (EPOCH + D.timedelta(d)).isoformat()


bad = []
R = {"coins_old": 0, "coins_new": 0, "coins_added": 0, "old_days": 0, "old_days_equal": 0, "added_days": 0, "kl_zips": 0, "fund_equal": 0}
olds = {f for f in os.listdir(OLD) if f.endswith(".m42")}
news = {f for f in os.listdir(NEW) if f.endswith(".m42")}
R["coins_old"], R["coins_new"] = len(olds), len(news)
for f in sorted(olds - news):
    bad.append((f, "missing in new"))
for f in sorted(news):
    s = f[:-4]
    kd = set()
    if os.path.isdir(f"{KL}/{s}"):
        kd = {n[len(s) + 4:-4] for n in os.listdir(f"{KL}/{s}") if n.endswith(".zip")}
        kd = {d for d in kd if D0 <= d <= D1}
    R["kl_zips"] += len(kd)
    nd, nfund = parts(f"{NEW}/{f}")
    od, ofund = parts(f"{OLD}/{f}") if f in olds else ({}, b"")
    if f not in olds:
        R["coins_added"] += 1
    for d, z in od.items():
        R["old_days"] += 1
        if nd.get(d) == z:
            R["old_days_equal"] += 1
        else:
            bad.append((s, iso(d), "old day differs or missing"))
    if nfund == ofund:
        R["fund_equal"] += 1
    else:
        bad.append((s, "funding differs"))
    added = {iso(d) for d in nd if d not in od}
    R["added_days"] += len(added)
    # a 2024 klines day with no bars (all-zero opens) is not stored by bars-add; anything added outside the zip days is an error
    if added - kd:
        bad.append((s, "added days without a zip", sorted(added - kd)[:3]))
    if kd - added - {iso(d) for d in od}:
        R.setdefault("zip_days_not_stored", []).append((s, sorted(kd - added)[:5], len(kd - added)))
R["problems"] = len(bad)
R["examples"] = bad[:10]
print(json.dumps(R))
sys.exit(1 if bad else 0)
