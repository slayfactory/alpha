#!/usr/bin/env python3
"""TK-916 final check (copy of TK-901, per month): every listing coin-day of the 2024 window has
  aggTrades: a sparse stub <root>/aggtrades/<SYM>/<SYM>-aggTrades-<day>.zip of the listed size and a `.tk` in <root>/tick-store whose header = stub size + mtime;
  klines 1m: <root>/klines/<SYM>/<SYM>-1m-<day>.zip of the listed size.
Also: store size per month, `.tk` files outside the listing, free space. JSON to stdout; exit 1 if anything is missing.
  python3 tk916_final.py <plan_dir> <root>"""
import json
import os
import re
import struct
import sys
from collections import defaultdict

PLAN, ROOT = sys.argv[1:3]
STORE = ROOT + "/tick-store"


def hdr(p):
    try:
        with open(p, "rb") as f:
            h = f.read(28)
    except OSError:
        return None
    if len(h) < 28 or h[:4] != b"TK42":
        return None
    size, sec = struct.unpack_from("<QQ", h, 8)
    return size, sec * 10**9 + struct.unpack_from("<I", h, 24)[0]


M = defaultdict(lambda: defaultdict(int))
miss = defaultdict(list)
listed_tk = set()
for bid in [b["id"] for b in json.load(open(PLAN + "/batches.json"))]:
    for line in open(f"{PLAN}/{bid}/missing.tsv", encoding="utf-8"):
        kind, s, d, size, _ = line.rstrip("\n").split("\t")
        m = M[d[:7]]
        size = int(size)
        if kind == "aggTrades":
            m["agg_listed"] += 1
            m["agg_listed_bytes"] += size
            p = f"{ROOT}/aggtrades/{s}/{s}-aggTrades-{d}.zip"
            try:
                st = os.lstat(p)
            except OSError:
                miss["agg_no_stub"].append((s, d))
                continue
            if st.st_size != size:
                miss["agg_size"].append((s, d))
                continue
            if st.st_blocks != 0:
                m["agg_not_stub"] += 1
            tk = f"{STORE}/{s}/{s}-{d}.tk"
            listed_tk.add(tk)
            h = hdr(tk)
            if h is None:
                miss["no_tk"].append((s, d))
                continue
            if h != (st.st_size, st.st_mtime_ns):
                miss["tk_key"].append((s, d))
                continue
            m["tk_ok"] += 1
            m["tk_bytes"] += os.path.getsize(tk)
        else:
            m["kl_listed"] += 1
            m["kl_listed_bytes"] += size
            p = f"{ROOT}/klines/{s}/{s}-1m-{d}.zip"
            try:
                st = os.lstat(p)
            except OSError:
                miss["kl_no_zip"].append((s, d))
                continue
            if st.st_size != size:
                miss["kl_size"].append((s, d))
                continue
            m["kl_ok"] += 1
            m["kl_bytes_disk"] += st.st_blocks * 512
extra = 0
tot_tk = 0
for dent in os.scandir(STORE):
    for f in os.scandir(dent.path):
        if f.name.endswith(".tk"):
            tot_tk += f.stat().st_size
            extra += f.path not in listed_tk
for m in M.values():
    m["agg_missing"] = m["agg_listed"] - m["tk_ok"]
    m["kl_missing"] = m["kl_listed"] - m["kl_ok"]
st = os.statvfs(ROOT)
R = {"month": {k: dict(v) for k, v in sorted(M.items())},
     "total": {k: sum(v[k] for v in M.values()) for k in ("agg_listed", "tk_ok", "agg_missing", "agg_not_stub", "kl_listed", "kl_ok", "kl_missing",
                                                         "agg_listed_bytes", "kl_listed_bytes", "tk_bytes", "kl_bytes_disk")},
     "store_bytes_all": tot_tk, "tk_outside_listing": extra,
     "problems": {k: len(v) for k, v in miss.items()}, "examples": {k: v[:10] for k, v in miss.items()},
     "free_gib": round(st.f_bavail * st.f_frsize / 2**30, 1)}
print(json.dumps(R, indent=1))
sys.exit(1 if miss or extra else 0)
