#!/usr/bin/env python3
"""TK-1125 data to 19.12 (glue; srv, read-only): coverage of the new days — coins x days written, and the missing coin-days with the reason.

  ext_cover.py <coins.txt> <first-day> <n-days> <ext_dl_logs,comma> <kzips_dl_log> [out.txt]
Ticks: `<store>/<SYM>/<SYM>-<day>.tk` with a valid TK42 header (version 2, length = header + both blocks); rows from the header. Bars: the day index of `/data/bars/m42/<SYM>.m42`.
A missing coin-day is explained by the source log (`MISS` = HTTP 404 on data.binance.vision, `BAD` = a failed download) or, when the zip was downloaded, by `NOT WRITTEN`."""
import datetime as dt
import os
import struct
import sys

STORE = "/data/p42-tk599/tick-store"
M42 = "/data/bars/m42"
DAY0 = dt.date(1970, 1, 1)


def tk_rows(sym, day):
    p = "%s/%s/%s-%s.tk" % (STORE, sym, sym, day)
    try:
        with open(p, "rb") as f:
            h = f.read(96)
            ln = os.fstat(f.fileno()).st_size
    except OSError:
        return None
    if len(h) < 96 or h[:4] != b"TK42":
        return None
    ver = struct.unpack_from("<I", h, 4)[0]
    comp_a, comp_q = struct.unpack_from("<I", h, 68)[0], struct.unpack_from("<I", h, 92)[0]
    return struct.unpack_from("<Q", h, 32)[0] if ver == 2 and ln == 96 + comp_a + comp_q else None


def m42_days(sym):
    try:
        b = open("%s/%s.m42" % (M42, sym), "rb").read(12 + 12 * 4000)
    except OSError:
        return set()
    nd = struct.unpack_from("<I", b, 4)[0]
    return {struct.unpack_from("<i", b, 12 + 12 * i)[0] for i in range(nd)}


def log_state(paths):
    st = {}
    for p in paths:
        if not os.path.exists(p):
            continue
        for line in open(p, encoding="utf-8", errors="replace"):
            f = line.split()
            if len(f) >= 3:
                st[(f[1], f[2])] = f[0]
    return st


def main():
    coins = sorted(open(sys.argv[1]).read().split())
    first, n = dt.date.fromisoformat(sys.argv[2]), int(sys.argv[3])
    days = [(first + dt.timedelta(days=i)).isoformat() for i in range(n)]
    agg = log_state(sys.argv[4].split(","))
    kl = log_state([sys.argv[5]])
    out = []
    tk_tot = bar_tot = 0
    miss_tk, miss_bar = [], []
    for day in days:
        d = (dt.date.fromisoformat(day) - DAY0).days
        c_tk = rows = c_bar = 0
        for s in coins:
            r = tk_rows(s, day)
            if r is None:
                miss_tk.append((s, day, {"MISS": "404 on data.binance.vision", "BAD": "download failed"}.get(agg.get((s, day)), "NOT WRITTEN")))
            else:
                c_tk += 1
                rows += r
            if d in m42_days(s):
                c_bar += 1
            else:
                miss_bar.append((s, day, {"MISS": "404 on data.binance.vision", "BAD": "download failed"}.get(kl.get((s, day)), "NOT WRITTEN")))
        tk_tot += c_tk
        bar_tot += c_bar
        out.append("%s ticks coins %d of %d, rows %d | bars coins %d of %d" % (day, c_tk, len(coins), rows, c_bar, len(coins)))
    out.append("TOTAL coin-days: ticks %d of %d, bars %d of %d" % (tk_tot, len(coins) * n, bar_tot, len(coins) * n))
    out.append("missing ticks (%d): %s" % (len(miss_tk), "; ".join("%s %s %s" % x for x in miss_tk)))
    out.append("missing bars (%d): %s" % (len(miss_bar), "; ".join("%s %s %s" % x for x in miss_bar)))
    txt = "\n".join(out) + "\n"
    sys.stdout.write(txt)
    if len(sys.argv) > 6:
        open(sys.argv[6], "w").write(txt)


if __name__ == "__main__":
    main()
