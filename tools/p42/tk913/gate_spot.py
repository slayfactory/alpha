"""TK-913 gate: a `.b42` (grid start P42_T0 = <t0>) against the raw klines CSV of that day: every row → its
minute, open/high/low/close at 1e-8 and quote volume at 1e-5 (truncated, as `parse_dec`), exact integers; 1440 filled minutes expected.
Usage: gate_spot.py <b42> <csv> <P42_T0 YYYY-MM-DD>"""
import datetime as dt
import struct
import sys
from decimal import Decimal


def fx(s, digits):
    # parse_dec drops extra digits (truncation toward zero)
    return int((Decimal(s) * (10 ** digits)).to_integral_value(rounding="ROUND_DOWN"))


def main():
    b42, csv, day = sys.argv[1:4]  # day = the grid start
    t0 = int(dt.datetime.strptime(day, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    raw = open(b42, "rb").read()
    assert raw[:4] == b"B42\x01", "magic"
    n = struct.unpack_from("<I", raw, 4)[0]
    cols = [struct.unpack_from(f"<{n}q", raw, 8 + k * 8 * n) for k in range(5)]
    want = {}
    units = set()
    for line in open(csv, encoding="ascii"):
        f = line.strip().split(",")
        if not f[0][:1].isdigit():
            continue
        t = int(f[0])
        units.add(len(f[0]))
        ms = t // 1000 if t >= 10**14 else t
        want[(ms - t0) // 60000] = (fx(f[1], 8), fx(f[2], 8), fx(f[3], 8), fx(f[4], 8), fx(f[7], 5))
    filled = [i for i in range(n) if cols[0][i] != 0]
    bad = [m for m, v in want.items() if tuple(c[m] for c in cols) != v]
    extra = sorted(set(filled) - set(want))
    ok = len(want) == 1440 and filled == sorted(want) and not bad and not extra
    print(f"  spot check {day}: csv rows {len(want)} (open_time digits {sorted(units)}), b42 filled minutes {len(filled)}, "
          f"mismatches {len(bad)}, extra {len(extra)} -> {'EQUAL' if ok else 'FAIL'}")
    sys.exit(0 if ok else 1)


main()
