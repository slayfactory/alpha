# Glue: TK-1125 hand check of 3 second moments of `alpha-look next-wall`; shares no code with the reader; nothing rests on it.
# Prints are the exchange's own daily aggTrades (data.binance.vision), not our tick store; mark rows are the stored .mk files.
# python3 next_wall_hand2.py <moments.tsv> <marks25.tsv> <exinfo.json> <mark dir> [<mark dir> ...]
import csv, datetime as dt, io, json, struct, sys, urllib.request, zipfile

moments_path, ends_path, exinfo, dirs = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
moments = list(csv.DictReader(open(moments_path, encoding="utf-8"), delimiter="\t"))
ends = {(r["coin"], r["sd"], r["t0"]): r for r in csv.DictReader(open(ends_path, encoding="utf-8"), delimiter="\t")}
bounds = json.load(open(exinfo))
first = {}
for m in moments:
    if m["same_stick"] == "0" and m["alive"] == "1" and m["a_one"] != "-" and float(m["a_one"]) >= 0.5:
        first.setdefault((m["coin"], m["sd"], m["t0"]), m)
told = list(first.values())
picked = [told[len(told) * k // 6] for k in (1, 3, 5)] if len(told) >= 3 else told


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


bad = 0
for e in picked:
    sym, sd, t0 = e["coin"], int(e["sd"]), int(e["t0"])
    up, bound = -sd, float(bounds[sym][0])
    end_row = ends[(sym, e["sd"], e["t0"])]
    ref = float(end_row["ref"])
    tape, rows = trades(sym, t0), mark_rows(sym)
    own = [(t, p) for t, p, bm in tape if bm == (sd > 0)]
    touch = int(e["touch_dec"]) - 4
    far, end = None, touch + 10_000
    for t, p in own:
        if touch <= t <= touch + 10_000:
            far = p if far is None or up * (p - far) > 0 else far
            if -up * (p / far - 1) >= 0.02:
                end = t - 1
                break
    stamps = [r[0] for r in rows]
    after = [i for i, t in enumerate(stamps) if t + 99 > touch + 4 and t + 99 <= touch + 10_000 and t - stamps[i - 1] <= 1500]
    i = after[int(e["k"]) - 1]
    (t_row, m1, i1), m0 = rows[i], rows[i - 1][1]
    now = t_row + 99
    held = abs(abs(m1 / m0 - 1) * 100 - 3) <= 0.001 and (m1 > m0) == (up > 0)
    gap = up * (i1 / m1 - 1) * 100
    size = min(gap, 3.0) if held and gap > 0 else None
    wall = m1 * (1 + up * bound)
    price = [p for t, p in own if t <= now][-1]
    stamp2, m2 = rows[i + 1][0], rows[i + 1][1]

    def past(line):
        got = [up * (p / line - 1) * 100 for t, p in own if stamp2 <= t <= stamp2 + 1000]
        return max(got) if got else float("-inf")

    mine = {"t_mom": now, "end": end, "alive": int(now <= end), "a_one": size, "left_ms": stamp2 - now, "came_one": up * (m2 / m1 - 1) * 100,
            "at_wall": up * (price / wall - 1) * 100,
            "at_known": None if size is None else up * (price / (wall * (1 + up * size / 100)) - 1) * 100,
            "past_next": past(m2 * (1 + up * bound)),
            "past_known": None if size is None else past(wall * (1 + up * size / 100)),
            "five": int(max(up * (p / ref - 1) * 100 for t, p in own if t0 <= t <= now) >= 5 - 1e-9)}
    print(f"{sym} sd {sd} t0 {t0} moment {e['k']}: row stamp {t_row}, mark {m0} -> {m1} -> {m2}, index {i1}, price {price}")
    for name, value in mine.items():
        theirs = e[name]
        if value is None:
            same = theirs == "-"
        else:
            same = theirs != "-" and (float(theirs) == value or abs(float(theirs) - value) <= 1e-5)
        bad += not same
        print(f"  {name}: reader {theirs}, hand {value} {'ok' if same else 'DIFFERS'}")
print(f"moments {len(picked)} of {len(told)} events with a known step of 0.5 %+, differences {bad}")


# the turn inside 1 ms: the exchange's own prints of three events, around the touch, in the order of their ids
early = {}
for m in moments:
    if int(m["end"]) - (int(m["touch_dec"]) - 4) <= 0:
        early.setdefault((m["coin"], m["sd"], m["t0"]), m)
early = list(early.values())
for e in [early[len(early) * k // 6] for k in (1, 3, 5)] if len(early) >= 3 else early:
    sym, sd, up = e["coin"], int(e["sd"]), -int(e["sd"])
    touch, end = int(e["touch_dec"]) - 4, int(e["end"])
    own = [(t, p) for t, p, bm in trades(sym, int(e["t0"])) if bm == (sd > 0) and touch <= t <= touch + 2]
    far, turned = None, None
    for t, p in own:
        far = p if far is None or up * (p - far) > 0 else far
        if -up * (p / far - 1) >= 0.02:
            turned = (t, p, far)
            break
    print(f"early turn {sym} sd {sd}: reader end {end - touch} ms from the touch; hand turn {None if turned is None else (turned[0] - touch, turned[1], turned[2])}; own prints of the 3 ms {len(own)}, "
          f"first {own[:3]}")
