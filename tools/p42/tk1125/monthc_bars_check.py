#!/usr/bin/env python3
"""TK-1125 month C minute bars: compare an old `.m42` directory with the merged one (glue; srv; `zstd` CLI for the day chunks).

  monthc_bars_check.py <old_dir> <new_dir> <first_day YYYY-MM-DD> <n_days> [files_changed.txt]

Per coin file: every day chunk and the funding block of the old file must be byte-identical in the new file (0 diffs required);
the new file must hold exactly the days first_day .. first_day + n_days - 1 more than the old one, or none (a coin with no kline of the window).
Prints: coins old / new, files changed (also to the list file), old chunk diffs, funding diffs, coins x days added, minutes with a bar per added day.
Exit 1 on any diff or a day outside the window.
FUND_EXT=1 (TK-1125 `bars-fund`): the old funding block must be a PREFIX of the new one (rows appended after it), a file whose funding grew counts as changed,
the appended rows are totalled; without it the funding block must be byte-identical.
"""
import datetime
import os
import struct
import subprocess
import sys
from pathlib import Path

import numpy as np

DAY0 = datetime.date(1970, 1, 1)


def parse(path):
    b = Path(path).read_bytes()
    assert b[:4] == b"M42\x01", path
    nd, nf = struct.unpack_from("<II", b, 4)
    idx = {}
    for i in range(nd):
        d, off, ln = struct.unpack_from("<iII", b, 12 + 12 * i)
        idx[d] = b[off:off + ln]
    fund = b[12 + 12 * nd:12 + 12 * nd + 24 * nf]
    return idx, fund


def minutes_with_bar(chunk):
    raw = subprocess.run(["zstd", "-dc"], input=chunk, capture_output=True, check=True).stdout
    a = np.frombuffer(raw, dtype=np.uint8).reshape(5, 8, 1440)
    v = np.zeros((5, 1440), dtype=np.uint64)
    for k in range(8):
        v |= a[:, k, :].astype(np.uint64) << np.uint64(8 * k)
    s = (v >> np.uint64(1)).astype(np.int64) ^ (-(v & np.uint64(1)).astype(np.int64))
    o = np.zeros(1440, dtype=np.int64)
    c = np.zeros(1440, dtype=np.int64)
    prev = 0
    for i in range(1440):
        o[i] = prev + s[0, i]
        c[i] = o[i] + s[3, i]
        prev = c[i]
    return int((o != 0).sum())


def main():
    old_dir, new_dir, first, n = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], int(sys.argv[4])
    d0 = (datetime.date.fromisoformat(first) - DAY0).days
    want = set(range(d0, d0 + n))
    old = {p.name: p for p in old_dir.glob("*.m42")}
    new = {p.name: p for p in new_dir.glob("*.m42")}
    fund_ext = os.environ.get("FUND_EXT") == "1"
    changed, chunk_diff, fund_diff, bad_days, added_total, fund_rows_added, fund_files = [], 0, 0, 0, 0, 0, 0
    per_day_cnt = {d: 0 for d in sorted(want)}
    per_day_min = {d: 0 for d in sorted(want)}
    missing_new = sorted(set(old) - set(new))
    for name in sorted(old):
        if name not in new:
            continue
        oi, of = parse(old[name])
        ni, nf = parse(new[name])
        if fund_ext:
            if nf[:len(of)] != of:
                fund_diff += 1
            elif len(nf) > len(of):
                fund_rows_added += (len(nf) - len(of)) // 24
                fund_files += 1
        elif of != nf:
            fund_diff += 1
        for d, ch in oi.items():
            if ni.get(d) != ch:
                chunk_diff += 1
        extra = set(ni) - set(oi)
        if extra - want:
            bad_days += len(extra - want)
        if extra or (fund_ext and len(nf) > len(of)):
            changed.append(name)
            added_total += len(extra)
            for d in extra & want:
                per_day_cnt[d] += 1
                per_day_min[d] += minutes_with_bar(ni[d])
    new_only = sorted(set(new) - set(old))
    print(f"coins old {len(old)}, new {len(new)}, missing in new {len(missing_new)}, only in new {len(new_only)}")
    print(f"files changed {len(changed)}; coin-days added {added_total}; old chunk diffs {chunk_diff}; funding diffs {fund_diff}; days outside window {bad_days}")
    if fund_ext:
        print(f"funding: files with appended rows {fund_files}, rows appended {fund_rows_added}")
    for d in sorted(want):
        print(f"{DAY0 + datetime.timedelta(days=d)} coins {per_day_cnt[d]} minutes {per_day_min[d]}")
    if len(sys.argv) > 5:
        Path(sys.argv[5]).write_text("".join(f"{x}\n" for x in changed))
    sys.exit(1 if (chunk_diff or fund_diff or bad_days or missing_new) else 0)


if __name__ == "__main__":
    main()
