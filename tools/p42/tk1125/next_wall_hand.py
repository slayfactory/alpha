# Glue: TK-1125 hand check of 3 events of `alpha-look next-wall`; shares no code with the reader; nothing rests on it.
# Prints are the exchange's own daily aggTrades (data.binance.vision), not our tick store; mark rows are the stored .mk files.
# python3 next_wall_hand.py <events.tsv> <marks25.tsv> <mark dir> [<mark dir> ...]
import csv, datetime as dt, io, struct, sys, urllib.request, zipfile

events_path, ends_path, dirs = sys.argv[1], sys.argv[2], sys.argv[3:]
events = list(csv.DictReader(open(events_path, encoding="utf-8"), delimiter="\t"))
ends = {(r["coin"], r["sd"], r["t0"]): r for r in csv.DictReader(open(ends_path, encoding="utf-8"), delimiter="\t")}
picked = [events[len(events) * k // 6] for k in (1, 3, 5)]


def trades(sym, t):
    day = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m-%d")
    url = f"https://data.binance.vision/data/futures/um/daily/aggTrades/{sym}/{sym}-aggTrades-{day}.zip"
    raw = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=180).read()
    z = zipfile.ZipFile(io.BytesIO(raw))
    out = []
    for c in csv.reader(io.TextIOWrapper(z.open(z.namelist()[0]))):
        if c[0][0].isdigit():
            out.append((int(c[5]), float(c[1]), c[6].lower() == "true"))
    return out


def mark_rows(sym):
    rows = {}
    for d in dirs:
        try:
            raw = open(f"{d}/{sym}.mk", "rb").read()
        except OSError:
            continue
        for i in range(0, len(raw) - 23, 24):
            t, m, x = struct.unpack_from("<qqq", raw, i)
            rows[t] = (m / 1e8, x / 1e8)
    return sorted((t, m, x) for t, (m, x) in rows.items())


def last_at(rows, t):
    best = None
    for k, r in enumerate(rows):
        if r[0] > t:
            break
        best = k
    return best if best is not None and t - rows[best][0] <= 1500 else None


bad = 0
for e in picked:
    sym, sd, t0, bound = e["coin"], int(e["sd"]), int(e["t0"]), float(e["bound"])
    up = -sd
    until = max(int(ends[(sym, e["sd"], e["t0"])]["t_e"] or t0), t0 + 1000)
    tape, rows = trades(sym, t0), mark_rows(sym)
    own = [(t, p) for t, p, bm in tape if bm == (sd > 0)]
    for t, p in own:
        if t0 <= t <= until:
            k = last_at(rows, t)
            if k is not None and up * (p / (rows[k][1] * (1 + up * bound)) - 1) > -0.02:
                break
    t_dec = t + 4
    r = last_at(rows, t_dec - 95)
    (_, m0, _), (_, m1, i1) = rows[r - 1], rows[r]
    held = abs(abs(m1 / m0 - 1) * 100 - 3) <= 0.001 and (m1 > m0) == (up > 0)
    gap = up * (i1 / m1 - 1) * 100
    size = min(gap, 3.0) if held and gap > 0 else None
    left = rows[r + 1][0] - t_dec
    one = up * (rows[r + 1][1] / m1 - 1) * 100
    two = up * (rows[r + 2][1] / m1 - 1) * 100
    wall = m1 * (1 + up * bound)

    def came_to(line):
        return any(t_dec < t <= t_dec + 10_000 and up * (p - line) >= 0 for t, p in own)

    mine = {"t_dec": t_dec, "a_one": size, "left_ms": left, "came_one": one, "came_two": two, "wall": wall,
            "new_wall": None if size is None else int(came_to(wall * (1 + up * size / 100))), "past_half": int(came_to(wall * (1 + up * 0.005)))}
    print(f"{sym} sd {sd} t0 {t0}: row stamp {rows[r][0]}, mark {m0} -> {m1}, index {i1}")
    for name, value in mine.items():
        theirs = e[name]
        same = theirs == "-" if value is None else theirs != "-" and abs(float(theirs) - value) <= 1e-5
        bad += not same
        print(f"  {name}: reader {theirs}, hand {value} {'ok' if same else 'DIFFERS'}")
print(f"events {len(picked)}, differences {bad}")
