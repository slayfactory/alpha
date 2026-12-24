# Glue: reads the tape and mark rows of three lots already printed by `alpha-look mark-fade`, to check them by hand; nothing rests on it.
"""TK-1125 / H-548 (srv): python3 -I mark-fade-hand.py COIN STAMP_MS [COIN STAMP_MS ...]. An own reading, no code of `alpha-look`."""

import datetime
import struct
import subprocess
import sys

DAY = 86_400_000


def unzstd(blob):
    return subprocess.run(["zstd", "-d", "-c"], input=blob, capture_output=True, check=True).stdout


def varint(buf, i):
    value = shift = 0
    while True:
        byte = buf[i]
        i += 1
        value |= (byte & 0x7F) << shift
        if byte < 0x80:
            return value, i
        shift += 7


def tape(coin, day):
    date = datetime.date(1970, 1, 1) + datetime.timedelta(days=day)
    blob = open(f"/data/p42-tk599/tick-store/{coin}/{coin}-{date}.tk", "rb").read()

    def u32(o):
        return struct.unpack_from("<I", blob, o)[0]

    n, comp, qcomp = u32(28), u32(68), u32(92)
    raw = unzstd(blob[96 : 96 + comp])
    px, grid = struct.unpack_from("<qQ", raw, 0)
    i, off, prints = 16, 0, []
    for _ in range(n):
        z, i = varint(raw, i)
        px += ((z >> 1) ^ -(z & 1)) * grid
        w, i = varint(raw, i)
        off += w >> 1
        prints.append([day * DAY + off, px / 1e8, bool(w & 1)])
    qty = unzstd(blob[96 + comp : 96 + comp + qcomp])
    step = struct.unpack_from("<Q", blob, 80)[0]
    scale = 10 ** u32(76)
    i = 0
    for p in prints:
        q, i = varint(qty, i)
        p.append(p[1] * (q * step / scale))
    return prints


def mark_rows(coin, stamp):
    rows = {}
    for folder in ("/dev/shm/tk1125-mev-mark", "/dev/shm/tk1125-mark"):
        try:
            blob = open(f"{folder}/{coin}.mk", "rb").read()
        except FileNotFoundError:
            continue
        for t, mark, index in struct.iter_unpack("<qqq", blob[: len(blob) // 24 * 24]):
            if abs(t - stamp) <= 2_500:
                rows[t] = (mark / 1e8, index / 1e8)
    return sorted(rows.items())


def fill(prints, start, buy, want=500.0):
    usd = qty = 0.0
    used = []
    for t, price, sell, value in prints:
        if t < start or sell == buy:
            continue
        if t >= start + 10_000:
            break
        take = min(value, want - usd)
        usd += take
        qty += take / price
        used.append((t - start, price, round(take, 1)))
        if usd >= want - 0.01:
            return usd / qty, used
    return float("nan"), used


def main(args):
    for coin, stamp in zip(args[::2], map(int, args[1::2])):
        prints = tape(coin, stamp // DAY)
        rows = mark_rows(coin, stamp)

        def last(x):
            return [p for p in prints if p[0] <= x][-1]

        before, earlier, after = last(stamp - 1), last(stamp - 10_001), last(stamp + 200)
        at = [k for k, (t, _) in enumerate(rows) if t == stamp][0]
        moved = (rows[at][1][0] / rows[at - 1][1][0] - 1) * 100
        way = -1.0 if moved < 0 else 1.0
        buy = way < 0
        price_in, used_in = fill(prints, stamp + 250, buy)
        price_out, used_out = fill(prints, stamp + 10_000, not buy)
        when = datetime.datetime.fromtimestamp(stamp / 1000, datetime.timezone.utc)
        print(f"## {coin} stamp {stamp} ({when:%Y-%m-%d %H:%M:%S} UTC)")
        for t, (mark, index) in rows:
            print(f"mark row {t - stamp:+6d} ms  mark {mark:.8g}  index {index:.8g}")
        print(f"row {moved:+.3f} %; last print before {before[1]:.8g} ({before[0] - stamp} ms); 10 s earlier {earlier[1]:.8g}: move {(before[1] / earlier[1] - 1) * 100:+.3f} %")
        print(f"last at + 200 ms {after[1]:.8g}: push {way * (after[1] / before[1] - 1) * 100:+.3f} % the row's way")
        print(f"we {'buy' if buy else 'sell'} from + 250 ms (ms after, price, $): {used_in[:6]}{' ...' if len(used_in) > 6 else ''} -> {price_in:.10g}")
        print(f"we {'sell' if buy else 'buy'} from + 10 000 ms: {used_out[:6]}{' ...' if len(used_out) > 6 else ''} -> {price_out:.10g}")
        print(f"result {-way * (price_out / price_in - 1) * 100 - 0.07:+.3f} % after 0.07")


main(sys.argv[1:])
