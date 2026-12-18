#!/usr/bin/env python3
"""TK-1125 R7: counts on the prepared context of the second month (glue only: counts files and cells, computes no strategy number).

  python r7_inputs_check.py <ctx dir> <month start ms> <month end ms> [tick store]    (srv; the context dir = windows.tsv, tk.tsv, rank.tsv, natr/<SYM>.f32)

Prints: windows (by src), coins, windows that start before the month start / end after the month end, the tick-store day files every window's slice needs
([D - 7 200 000 ms, wend + 600 000 + 60 000 ms], `src/wickentry/run.rs`) and how many are missing, the NATR value at the minute of each window start (NaN count), the rows of tk.tsv and rank.tsv against the coins of the windows, the md5 of every file.
"""
import datetime as dt
import hashlib
import os
import struct
import sys

WARM, TIMEOUT = 7_200_000, 600_000
DAY_MS = 86_400_000
EPOCH = dt.date(1970, 1, 1)
DAY0 = (dt.date(2025, 12, 12) - EPOCH).days             # the NATR series of a coin starts at DAY0 (`wickfit::natr::natr_at`: index = (t - DAY0 x day) / 60 s)


def md5(path):
    h = hashlib.md5()
    with open(path, "rb") as f:
        for ch in iter(lambda: f.read(1 << 20), b""):
            h.update(ch)
    return h.hexdigest()


def main():
    ctx, ms0, ms1 = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    root = sys.argv[4] if len(sys.argv) > 4 else "/data/p42-tk599/tick-store"
    rows = [ln.split("\t") for ln in open(f"{ctx}/windows.tsv", encoding="utf-8").read().splitlines()[1:] if ln]
    bysrc, coins, pre, post, miss, nan_natr = {}, set(), 0, 0, 0, 0
    missing_days, win_miss, win_by_coin = set(), {}, {}
    for _c, sym, d, wend, src, dfl in rows:
        d, wend = int(d), int(wend)
        bysrc[src] = bysrc.get(src, 0) + 1
        coins.add(sym)
        win_by_coin[sym] = win_by_coin.get(sym, 0) + 1
        pre += d < ms0
        post += wend > ms1
        for day in range((d - WARM) // DAY_MS, (wend + TIMEOUT + 60_000) // DAY_MS + 1):
            iso = (EPOCH + dt.timedelta(days=day)).isoformat()
            p = f"{root}/{sym}/{sym}-{iso}.tk"
            if not (os.path.exists(p) and os.path.getsize(p) > 0):
                missing_days.add((sym, iso))
                win_miss.setdefault(sym, set()).add((d, wend))
        nf = f"{ctx}/natr/{sym}.f32"
        if os.path.exists(nf):
            pos = d // 60_000 - DAY0 * 1440                  # the minute of the window start (its NATR reads the 180 candles before it)
            with open(nf, "rb") as f:
                f.seek(4 * pos)
                v = struct.unpack("<f", f.read(4))[0]
            nan_natr += v != v
        else:
            nan_natr += 1
    miss = len(missing_days)
    tk = {ln.split("\t")[0] for ln in open(f"{ctx}/tk.tsv", encoding="utf-8").read().splitlines() if ln}
    rk = {ln.split("\t")[0] for ln in open(f"{ctx}/rank.tsv", encoding="utf-8").read().splitlines() if ln}
    print(f"windows {len(rows)}, src {dict(sorted(bysrc.items()))}, coins {len(coins)}")
    print(f"windows with D < month start: {pre}; with wend > month end: {post}")
    print(f"tick-store day files needed by the slices and missing: {miss}")
    print(f"coins with a missing day: {len(win_miss)}; windows whose slice needs a missing day: {sum(len(v) for v in win_miss.values())}")
    for sym in sorted(win_miss):                       # listed in full: nothing is dropped silently
        days = sorted(i for c, i in missing_days if c == sym)
        print(f"  missing {sym}: {len(days)} days {days}; windows affected {len(win_miss[sym])} of {win_by_coin[sym]}")
    print("windows per coin: " + " ".join(f"{c}={n}" for c, n in sorted(win_by_coin.items())))
    print(f"NATR at the minute of the window start: NaN or no file at {nan_natr} of {len(rows)} windows")
    print(f"tk.tsv coins {len(tk)}, rank.tsv coins {len(rk)}, coins of windows not in tk {len(coins - tk)}, not in rank {len(coins - rk)}, natr files {len(os.listdir(ctx + '/natr'))}")
    for fn in ("windows.tsv", "tk.tsv", "rank.tsv"):
        print(f"md5 {fn} {md5(f'{ctx}/{fn}')}")
    h = hashlib.md5()
    for fn in sorted(os.listdir(f"{ctx}/natr")):
        h.update(fn.encode())
        h.update(md5(f"{ctx}/natr/{fn}").encode())
    print(f"md5 natr/ (names + file md5s) {h.hexdigest()}")


if __name__ == "__main__":
    main()
