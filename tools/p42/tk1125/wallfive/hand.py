# Glue: prints the raw prints, mark rows and fills of six cases (three blows, three events) beside what `alpha-look wall-five` wrote,
# for a check by eye; no number of the study rests on it.
"""TK-1125 PS-1566, the hand check. Usage on srv: python3 hand.py <out dir of the reader>. Shares no code with the reader."""
import csv
import datetime
import struct
import subprocess
import sys

OUT = sys.argv[1]
DAY = 86_400_000
RUN = "/data/tk1125/recheck/run/p{}/{}.tsv"


def varint(buf, at):
    value, shift = 0, 0
    while True:
        byte = buf[at]
        at += 1
        value |= (byte & 0x7F) << shift
        if byte < 0x80:
            return value, at
        shift += 7


def tape(coin, a, b):
    """(t ms, price, buyer was maker) of a <= t < b"""
    out = []
    for day in range(a // DAY, (b - 1) // DAY + 1):
        date = datetime.date(1970, 1, 1) + datetime.timedelta(days=day)
        with open(f"/data/p42-tk599/tick-store/{coin}/{coin}-{date}.tk", "rb") as f:
            head = f.read()
        size = struct.unpack_from("<I", head, 68)[0]
        raw = subprocess.run(["zstd", "-dcq"], input=head[96:96 + size], capture_output=True, check=True).stdout
        count = struct.unpack_from("<I", head, 28)[0]
        price, step = struct.unpack_from("<qQ", raw, 0)
        at, off = 16, 0
        for _ in range(count):
            z, at = varint(raw, at)
            price += ((z >> 1) ^ -(z & 1)) * step
            w, at = varint(raw, at)
            off += w >> 1
            t = day * DAY + off
            if a <= t < b:
                out.append((t, price / 1e8, bool(w & 1)))
    return out


def rows(coin):
    """stamp -> (mark, index)"""
    out = {}
    for d in ("/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"):
        try:
            with open(f"{d}/{coin}.mk", "rb") as f:
                raw = f.read()
        except FileNotFoundError:
            continue
        for t, m, i in struct.iter_unpack("<qqq", raw[: len(raw) // 24 * 24]):
            out.setdefault(t, (m / 1e8, i / 1e8))
    return sorted(out.items())


def table(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def blow(x):
    sd, t0, bound = int(x["sd"]), int(x["t_blow"]), float(x["bound"])
    up = -sd
    marks = rows(x["sym"])
    own = [p for p in tape(x["sym"], t0, t0 + 75_001) if p[2] == (sd > 0)]

    def row_at(t):
        return [r for r in marks if r[0] <= t][-1]

    for i, (t, p, _) in enumerate(own):
        stamp, (mark, _) = row_at(t)
        wall = mark * (1 + up * bound)
        if t - stamp <= 1500 and up * (p / wall - 1) * 100 > -0.1:
            break
    print(f"  touch {t} print {p} against wall {wall:.8g} (row {stamp}, mark {mark}); reader {x['t_touch']} {x['old_line']}")
    far = p
    for u, q, _ in own[i:]:
        if u > t + 10_000:
            break
        if up * (q - far) > 0:
            far = q
        over, back = up * (q / wall - 1) * 100, -up * (q / far - 1) * 100
        if over >= 0.5 or back >= 2:
            kind = 1 if back < 2 else 2
            s, (m, _) = row_at(u)
            print(f"  first of the two at +{u - t} ms: print {q}, furthest {far}, past {over:.2f} %, back {back:.2f} %; "
                  f"wall then {m * (1 + up * bound):.8g} -> kind {kind}; reader kind {x['kind']}")
            return
    print(f"  neither in 10 s, furthest {far} -> kind 3; reader kind {x['kind']}")


def event(x):
    coin, sd, send = x["coin"], int(x["sd"]), int(x["send"])
    stamp, (_, index) = [r for r in rows(coin) if r[0] <= send][-1]
    price = float(x["price"])
    before = [p[1] for p in tape(coin, send - 2000, send + 1) if p[2] == (sd > 0)]
    total, grids = 0.0, 0
    for g in (0, 250, 500, 750):
        book = [q for q in table(RUN.format(g, "blow-orders"))
                if q["cell"] == x["cell"] and q["coin"] == coin and q["sd"] == x["sd"]]
        mine = [q for q in book if q["t_blow_ms"] == x["t_blow"]]
        if not mine:
            continue
        o = mine[0]
        later = [int(q["t_order_ms"]) for q in book if int(q["t_order_ms"]) > int(o["t_order_ms"])
                 and abs(float(q["price"]) / float(o["price"]) - 1) < 1e-6]
        end = min(later, default=1 << 62)
        lots = [float(f["net_usd"]) for f in table(RUN.format(g, "fills"))
                if f["cell"] == x["cell"] and f["coin"] == coin and f["sd"] == x["sd"]
                and int(o["t_order_ms"]) <= int(f["t_in_ms"]) < end
                and abs(float(f["level"]) / float(o["price"]) - 1) < 1e-6]
        if lots:
            total += sum(lots)
            grids += 1
    gap = -sd * (price / index - 1) * 100
    print(f"  order {price} at send {send}; index {index} of row {stamp} ({send - stamp} ms old); gap {gap:.4f}, reader {x['gap']}")
    reach = (min if sd > 0 else max)(before) if before else None
    print(f"  own side's prints in the 2 s before the send reach {reach}")
    print(f"  R {total / grids / 5:.4f} over {grids} grids, reader {x['r']}")


wall = [x for x in table(f"{OUT}/a-blows.tsv") if x["line"] == "wall"]
for kind in ("1", "2", "3"):
    x = next((x for x in wall if x["kind"] == kind), None)
    if x:
        print(f"A kind {kind}: {x['sym']} sd {x['sd']} blow {x['t_blow']} bound {x['bound']}")
        blow(x)
events = [x for x in table(f"{OUT}/b-events.tsv") if x["cell"] == "1701" and x["gap"] != "-"]
for weight, lo, hi in (("0.25+", 4.75, 5.25), ("0", 6, 8), ("<0.25", 0, 3)):
    x = next(x for x in events if x["weight"] == weight and lo <= float(x["gap"]) < hi)
    print(f"B {x['coin']} sd {x['sd']} blow {x['t_blow']} weight {weight} gap {x['gap']}")
    event(x)
