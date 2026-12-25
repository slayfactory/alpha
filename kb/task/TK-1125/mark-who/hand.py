# Glue: re-reads 3 drawn rows a question from the raw mark rows, vendor files and tick files to check the Rust reader; no number of a result rests on it
"""usage: python3 hand.py q2-hand.tsv q1-hand.tsv   (on srv; shares no code with `alpha-look mark-who`)"""
import datetime as dt
import math
import struct
import subprocess
import sys
from decimal import Decimal

import pyarrow.parquet as pq

DAY = 86_400_000
MARKS = ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"]
TICKS = "/data/p42-tk599/tick-store"
LIQ = "/data/liq-vendor/all"


def date(ms):
    return dt.datetime.fromtimestamp(ms // 1000, dt.timezone.utc).strftime("%Y-%m-%d")


def varint(buf, i):
    r = s = 0
    while True:
        c = buf[i]
        i += 1
        r |= (c & 0x7F) << s
        if c < 0x80:
            return r, i
        s += 7


def unz(b):
    return subprocess.run(["zstd", "-dcq"], input=b, capture_output=True, check=True).stdout


def ticks(coin, t):
    """prints of the day of `t`: (ms, price x 1e8, $, the taker sold)"""
    b = open(f"{TICKS}/{coin}/{coin}-{date(t)}.tk", "rb").read()
    u32 = lambda o: struct.unpack_from("<I", b, o)[0]
    n, ca, qd = u32(28), u32(68), u32(76)
    lot = struct.unpack_from("<Q", b, 80)[0]
    raw, q = unz(b[96:96 + ca]), unz(b[96 + ca:])
    px, grid = struct.unpack_from("<qq", raw, 0)
    i, j, off, out, start = 16, 0, 0, [], t // DAY * DAY
    for _ in range(n):
        z, i = varint(raw, i)
        px += ((z >> 1) ^ -(z & 1)) * grid
        w, i = varint(raw, i)
        off += w >> 1
        k, j = varint(q, j)
        out.append((start + off, px, px / 1e8 * k * lot / 10 ** qd, w & 1 == 1))
    return out


def marks(coin):
    rows = {}
    for d in MARKS:
        try:
            b = open(f"{d}/{coin}.mk", "rb").read()
        except OSError:
            continue
        for o in range(0, len(b), 24):
            t, m, _ = struct.unpack_from("<qqq", b, o)
            rows.setdefault(t, m)
    return sorted(rows.items())


def usd(tape, side_up, a, b):
    """$ of the takers that buy (side_up) or sell in [a, b)"""
    return sum(p[2] for p in tape if a <= p[0] < b and p[3] != side_up)


def y(tape, t, up):
    m60 = sum(p[2] for p in tape if t - 60_000 <= p[0] < t)
    u = 0.002 * m60 + 10
    w, wb = usd(tape, up, t, t + 300), usd(tape, up, t - 400, t - 100)
    return w, wb, m60, math.log((w + u) / (wb + u))


def table(path):
    lines = open(path).read().splitlines()
    head = lines[0].split("\t")
    return [dict(zip(head, x.split("\t"))) for x in lines[1:]]


def check(name, mine, theirs, tol=0.0):
    ok = abs(mine - theirs) <= tol
    print(f"    {name}: hand {mine} reader {theirs} {'ok' if ok else 'DIFFERS'}")
    return ok


def question2(path):
    good = True
    for r in table(path):
        coin, t = r["coin"], int(r["stamp"])
        v = marks(coin)
        k = next(i for i, x in enumerate(v) if x[0] == t)
        p0, p1 = v[k - 1][1], v[k][1]
        up = p1 > p0
        tape = ticks(coin, t)
        before = [p[1] for p in tape if p[0] < t - 1000][-1:]
        path_ = before + [p[1] for p in tape if t - 1000 <= p[0] < t]
        last = min(path_) if up else max(path_)
        end = min(p1, last) if up else max(p1, last)
        # round prices as decimals: two figures of the price of this row
        price = Decimal(p1) / Decimal(10 ** 8)
        step = Decimal(1).scaleb(price.adjusted() - 1)
        a, b = Decimal(p0) / 10 ** 8, Decimal(end) / 10 ** 8
        n = int(min(a, b) / step) - 2
        levels = []
        while n * step <= max(a, b) + step:
            level = n * step
            if (a < level <= b) if up else (b <= level < a):
                levels.append(level)
            n += 1
        w, wb, m60, got = y(tape, t, up)
        w2 = usd(tape, up, t + 500, t + 800)
        print(f"  {coin} {t} {date(t)} row {p0} -> {p1} last {last} end {end} step {step} round prices in the way {[str(x) for x in levels]}")
        for name, mine, theirs, tol in [
            ("p0", p0, int(r["p0_e8"]), 0), ("p1", p1, int(r["p1_e8"]), 0), ("last", last, int(r["last_e8"]), 0),
            ("end", end, int(r["end_e8"]), 0), ("crossed", int(bool(levels)), int(r["crossed"]), 0),
            ("W", round(w, 2), float(r["w"]), 0.02), ("W before", round(wb, 2), float(r["wb"]), 0.02),
            ("W later", round(w2, 2), float(r["w2"]), 0.02), ("$ of the minute", round(m60, 2), float(r["m60"]), 0.02),
            ("y", round(got, 6), float(r["y"]), 2e-6),
        ]:
            good &= check(name, mine, theirs, tol)
    return good


def orders(coin, t):
    out = []
    for h in (-1, 0, 1):
        stamp = dt.datetime.fromtimestamp((t + h * 3_600_000) // 1000, dt.timezone.utc).strftime("%Y-%m-%d")
        hour = (t // 3_600_000 + h) % 24
        import glob
        for f in glob.glob(f"{LIQ}/{stamp}?{hour:02d}*"):
            tab = pq.read_table(f, columns=["sym", "side", "trade_time", "event_time", "qty", "avg_px"]).to_pylist()
            out += [x for x in tab if x["sym"] == coin and t // 1000 * 1000 <= x["event_time"] < t // 1000 * 1000 + 25_000]
    return [dict(x) for x in {tuple(sorted(o.items())) for o in out}]


def question1(path):
    good = True
    for r in table(path):
        coin, t = r["coin"], int(r["stamp"])
        up = float(r["moved"]) > 0
        s = t // 1000 * 1000
        tape = ticks(coin, t)
        near = sorted(orders(coin, t), key=lambda o: o["event_time"])
        inside = [o for o in near if s <= o["trade_time"] < s + 1000]
        mine = [o for o in inside if (o["side"] != "SELL") == up]
        known = sum(o["qty"] * o["avg_px"] for o in mine)
        w, wb, m60, got = y(tape, t, up)
        print(f"  {coin} {t} {date(t)} kind {r['kind']}: orders of the 25 s from the second (E - T, T - s, side, $) "
              f"{[(o['event_time'] - o['trade_time'], o['trade_time'] - s, o['side'], round(o['qty'] * o['avg_px'])) for o in near[:6]]}")
        twin = []
        for item in r["twins (coin, stamp, way)"].split("; "):
            c, tt, way = item.split()
            tt = int(tt)
            twin.append(y(ticks(c, tt), tt, way == "1")[3])
            v = marks(c)
            k = next(i for i, x in enumerate(v) if x[0] == tt)
            move = abs(v[k][1] / v[k - 1][1] - 1) * 100
            quiet = [o for o in orders(c, tt) if tt // 1000 * 1000 <= o["trade_time"] < tt // 1000 * 1000 + 1000]
            print(f"    twin {c} {tt} way {way}: row moved {move:.4f} %, orders traded in its second {len(quiet)}")
        for name, a, b, tol in [
            ("known order $", round(known, 2), float(r["known_usd"]), 0.02), ("W", round(w, 2), float(r["w"]), 0.02),
            ("W before", round(wb, 2), float(r["wb"]), 0.02), ("$ of the minute", round(m60, 2), float(r["m60"]), 0.02),
            ("y", round(got, 6), float(r["y"]), 2e-6), ("excess", round(got - sum(twin) / len(twin), 6), float(r["excess"]), 2e-5),
        ]:
            good &= check(name, a, b, tol)
    return good


if __name__ == "__main__":
    print("question 2")
    a = question2(sys.argv[1])
    print("question 1")
    b = question1(sys.argv[2])
    print("all equal" if a and b else "SOMETHING DIFFERS")
