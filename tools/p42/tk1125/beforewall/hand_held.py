# Glue: TK-1125 H-537 second page, step 1: five lots of the main cell redone by hand - one cut in size, one the first page did not have - from the PUBLIC aggTrades zips (not our tick store), the raw rows of
# the mark stream and the book store's files (decoded here by their written layout, zstd by the system's tool). A check of the reader; no table rests on it.
# usage: python3 -I hand_held.py <h-lots.tsv> <h-walk.tsv> <mark dir> <book store> <exinfo.json>
import bisect, csv, datetime as dt, io, json, math, struct, subprocess, sys, urllib.parse, urllib.request, zipfile

lots_path, walk_path, mark_dir, store, exinfo = sys.argv[1:6]
bounds = json.load(open(exinfo))
table = lambda p: list(csv.DictReader(open(p, encoding="utf-8"), delimiter="\t"))
rows = table(lots_path)
walk = {r["pos"]: r for r in table(walk_path)}
tapes = {}
FEE = 0.00049


def utc(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc)


def day_tape(sym, day):
    if (sym, day) not in tapes:
        q = urllib.parse.quote(sym)
        url = "https://data.binance.vision/data/futures/um/daily/aggTrades/%s/%s-aggTrades-%s.zip" % (q, q, day)
        raw = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=180).read()
        z = zipfile.ZipFile(io.BytesIO(raw))
        # (ms, price 1e8, $, buyer was the maker)
        tapes[(sym, day)] = [(int(c[5]), int(round(float(c[1]) * 1e8)), float(c[1]) * float(c[2]), c[6].strip().lower() == "true")
                             for c in csv.reader(io.TextIOWrapper(z.open(z.namelist()[0]))) if c[0].isdigit()]
    return tapes[(sym, day)]


def prints(sym, a, b):
    out, d = [], utc(a).date()
    while d <= utc(b).date():
        out += [x for x in day_tape(sym, d.isoformat()) if a <= x[0] <= b]
        d += dt.timedelta(days=1)
    return out


def marks(sym):
    raw = open("%s/%s.mk" % (mark_dir, sym), "rb").read()
    return [struct.unpack_from("<qqq", raw, i)[:2] for i in range(0, len(raw), 24)]


def varint(b, i):
    v = s = 0
    while True:
        c = b[i]
        i += 1
        v |= (c & 0x7F) << s
        s += 7
        if c < 0x80:
            return v, i


def unzip(b):
    return subprocess.run(["zstd", "-d", "-q", "-c"], input=b, stdout=subprocess.PIPE, check=True).stdout


def book(sym, q):
    """The book of the store at moment q: ({price: coins} bids, asks, ms of its last message)."""
    hour = utc(q).strftime("%Y-%m-%d-%H")
    f = open("%s/%s/%s.bk" % (store, sym, hour), "rb").read()
    assert f[:4] == b"TKBK"
    ver, pdp, qdp, tick, lot, length, crc, head_len, n_breaks, n_seg, snap, _, _, n_win = struct.unpack_from("<HBBQQQIIIIQQQQ", f, 4)
    at = 4 + struct.calcsize("<HBBQQQIIIIQQQQ") + 8 * n_breaks + 16 * n_win
    index = [struct.unpack_from("<qqQIIIIII", f, at + 48 * k) for k in range(n_seg)]
    seg = [e for e in index if e[0] <= q][-1]
    _, t, off, ck, _, delta, _, _, _ = seg
    b, i = unzip(f[off:off + ck]), 0
    sides = []
    for _ in range(2):
        n, i = varint(b, i)
        levels, p = {}, 0
        for _ in range(n):
            step, i = varint(b, i)
            p += step
            levels[p], i = varint(b, i)
        sides.append(levels)
    bids, asks = sides
    b, i, cur = unzip(f[off + ck:off + ck + delta]), 0, 0
    while i < len(b):
        ms, j = varint(b, i)
        if t + ms > q:
            break
        head, j = varint(b, j)
        if head & 1:
            bids, asks = {}, {}
        for _ in range(head >> 1):
            key, j = varint(b, j)
            z = key >> 1
            cur += (z >> 1) if not z & 1 else -(z >> 1) - 1
            lots, j = varint(b, j)
            (bids if key & 1 else asks)[cur] = lots
        t, i = t + ms, j
    real = lambda side: {k * tick / 10 ** pdp: v * lot / 10 ** qdp for k, v in side.items() if v}
    return real(bids), real(asks), t


def walked(sym, sd, coins, q):
    """A taking exit of `coins` at q: the book's levels in order, none better than our side's last print newer than the book."""
    bids, asks, t_book = book(sym, q)
    tp = prints(sym, q - 600_000, q)
    own = [x for x in tp if x[3] == (sd > 0)]
    cap = (own[-1][1] if own and own[-1][0] > t_book else tp[-1][1]) / 1e8
    side = sorted(bids.items(), reverse=True) if sd > 0 else sorted(asks.items())
    left, paid = coins, 0.0
    for p, c in side:
        if (p - cap) * sd > 1e-12:
            continue
        take = min(left, c)
        paid, left = paid + take * p, left - take
        if left <= 0:
            break
    px = paid / (coins - left)
    return (min(px, cap) if sd > 0 else max(px, cap)), cap, q - t_book


main = [r for r in rows if r["run"] == "main" and r["place_pct"] == "1.5" and r["kept"] == "1"]
first = {(r["coin"], r["sd"], r["t_in"]) for r in rows if r["run"] == "gate 95 ms" and r["place_pct"] == "1.5"}
cut = [r for r in main if float(r["cut"]) < 0.5 * float(r["size"])]
new = [r for r in main if (r["coin"], r["sd"], r["t_in"]) not in first]
picked = [cut[len(cut) // 2], new[len(new) // 2]]
for k in (1, 2, 3):
    r = main[k * len(main) // 4]
    picked.append(r if r not in picked else main[k * len(main) // 4 + 1])

good = 0
for r in picked:
    sym, sd, t_in, arm = r["coin"], int(r["sd"]), int(r["t_in"]), int(r["arm_ms"])
    price, stop, step = int(r["price"]), int(r["stop"]), int(r["step"])
    b = float(bounds[sym][0])
    mk = marks(sym)
    at = [x[0] for x in mk]
    row = lambda t: mk[bisect.bisect_right(at, t - 250) - 1]
    wall = lambda t: row(t)[1] * (1 - sd * b)
    steps = wall(t_in - 4) * (1 + sd * 0.015) / step
    my_price = (math.ceil(steps - 1e-6) if sd > 0 else math.floor(steps + 1e-6)) * step
    around = prints(sym, arm - 10_000, t_in + 1_000)
    ts = [x[0] for x in around]
    # the machine arms on a print, not on a millisecond: the furthest of the prints of the arming's millisecond, the blow's way
    arm_px = min((x[1] for x in around if x[0] == arm), key=lambda v: sd * v)
    ref = around[bisect.bisect_right(ts, arm - 1_000) - 1][1]
    move = (arm_px / ref - 1) * 100
    near = sd * (arm_px - wall(arm)) / wall(arm) * 100
    filled = any(x[0] == t_in and sd * (price - x[1]) > 0 for x in around)
    my_stop = round(round(wall(t_in)) * (1 - sd * 0.005))
    t_dec, t_out, out_px = int(r["t_dec"]), int(r["t_out"]), int(r["out_px"])
    held = prints(sym, t_in, max(t_dec, t_out) + 1)
    touch = next((x[0] for x in held if sd * (my_stop - x[1]) >= 0), None)
    way = (touch == t_dec) if r["how"] == "stop" else (touch is None or touch > t_dec)
    arrive = max(t_dec, t_in + 4) + 4
    my_out = next((x[1] for x in held if x[0] >= arrive and x[3] == (sd > 0)), None)
    size = min(5 / (abs(price - stop) / price + FEE), 500)
    traded = sum(x[2] for x in prints(sym, t_in, t_in + 1_000) if sd * (price - x[1]) >= 0)
    my_cut = min(size, traded)
    w = walk[r["id"]]
    px_table = float(w["own_px"]) if w["status"] == "walked" else out_px / 1e8
    if w["status"] == "walked":
        px_hand, cap, age = walked(sym, sd, my_cut / (price / 1e8), arrive)
        how_book = "book %d ms old, cap %g" % (age, cap)
    else:
        px_hand, how_book = out_px / 1e8, "no book (%s): the tape" % w["status"]
    R = lambda px: (sd * (px - price / 1e8) / (price / 1e8) - FEE) / (abs(price - stop) / price + FEE)
    gap = (px_hand / px_table - 1) * 1e4
    same = [abs(my_price - price) <= 0, filled, abs(move) >= 1 - 1e-9 and near <= 8, abs(my_stop - stop) <= 1, way, my_out == out_px, abs(my_cut - float(r["cut"])) < 0.01 + 0.001 * my_cut, abs(gap) < 5]
    good += all(same)
    print("%s %s %s | armed %s: move %+.2f %%, %.2f %% from the wall | price %g (hand %g) | filled %s | stop %g (hand %g), %s | exit on the tape %g (hand %g) | size %.1f $, printed at it or beyond %.0f $, held %.1f $ (table %.1f) | exit at the book %g (hand %g, %+.1f bps; %s) | R %+.3f (hand %+.3f) | %s%s" % (
        utc(t_in).strftime("%d.%m %H:%M:%S.") + "%03d" % (t_in % 1000), sym, "buy" if sd > 0 else "sell", utc(arm).strftime("%H:%M:%S"), move, near, price / 1e8, my_price / 1e8, "yes" if filled else "NO", stop / 1e8, my_stop / 1e8,
        r["how"], out_px / 1e8, (my_out or 0) / 1e8, size, traded, my_cut, float(r["cut"]), px_table, px_hand, gap, how_book, R(px_table), R(px_hand),
        "new to the first page | " if (r["coin"], r["sd"], r["t_in"]) not in first else "", "SAME" if all(same) else "DIFFERS " + "".join("1" if x else "0" for x in same)))
print("same %d of %d (times UTC; the eight checks: price, fill, arming, stop, way out, tape exit, size, book price within 5 bps)" % (good, len(picked)))
