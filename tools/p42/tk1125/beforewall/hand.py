# Glue: TK-1125 H-537 step 0, ten fills of the main cell by hand: the order replayed beside the PUBLIC aggTrades zips (data.binance.vision, not our tick store) and the raw rows of the stream. A check of
# the reader; no table rests on it. usage: python3 -I hand.py <bw-rows.tsv> <mark dir> <exinfo.json>
import bisect, csv, datetime as dt, io, json, math, struct, sys, urllib.parse, urllib.request, zipfile

rows_path, mark_dir, exinfo = sys.argv[1:4]
bounds = json.load(open(exinfo))
fills = [r for r in csv.DictReader(open(rows_path, encoding="utf-8"), delimiter="\t") if r["wall"] == "true" and float(r["place_pct"]) == 1.5 and r["end"] == "filled"]
fills.sort(key=lambda r: (r["coin"], int(r["arm_ms"])))
step = len(fills) // 10


def tape(sym, t):
    day = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m-%d")
    q = urllib.parse.quote(sym)
    url = "https://data.binance.vision/data/futures/um/daily/aggTrades/%s/%s-aggTrades-%s.zip" % (q, q, day)
    raw = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=180).read()
    z = zipfile.ZipFile(io.BytesIO(raw))
    out = []
    for c in csv.reader(io.TextIOWrapper(z.open(z.namelist()[0]))):
        if c[0].isdigit():
            out.append((int(c[5]), int(round(float(c[1]) * 1e8))))
    return out


good = 0
for k in range(10):
    r = fills[k * step]
    sym, sd = r["coin"], int(r["sd"])
    arm, end, price = int(r["arm_ms"]), int(r["end_ms"]), int(r["price"])
    bound = float(bounds[sym][0])
    tp = tape(sym, arm)
    ts = [x[0] for x in tp]
    tick = 0
    for _, p in tp:
        tick = math.gcd(tick, p)
    raw = open("%s/%s.mk" % (mark_dir, sym), "rb").read()
    mk = [struct.unpack_from("<qqq", raw, i)[:2] for i in range(0, len(raw), 24)]
    mt = [x[0] for x in mk]

    def known(t):
        return mk[bisect.bisect_right(mt, t - 95) - 1]

    def order_price(mark):
        steps = mark * (1 - sd * bound) * (1 + sd * 0.015) / tick
        return (math.ceil(steps - 1e-6) if sd > 0 else math.floor(steps + 1e-6)) * tick

    def last_before(t):
        return tp[bisect.bisect_left(ts, t) - 1][1]

    i = bisect.bisect_left(ts, arm)
    ref = tp[bisect.bisect_right(ts, arm - 1000) - 1][1]
    moves = [ts[j] for j in range(i, bisect.bisect_right(ts, arm)) if -sd * (tp[j][1] / ref - 1) >= 0.01 - 1e-12]
    armed = bool(moves)
    # the order's price over its life
    active, at, msgs = None, None, [(arm + 4, order_price(known(arm)[1]))]
    n = bisect.bisect_right(mt, arm - 95)
    while n < len(mt) and mt[n] + 95 < end:
        msgs.append((mt[n] + 95 + 4, order_price(mk[n][1])))
        n += 1
    first_fill = None
    m = 0
    for t, p in tp[i:]:
        if t > end + 5:
            break
        while m < len(msgs) and msgs[m][0] < t:
            when, new = msgs[m]
            if not sd * (new - last_before(when)) >= 0:
                active = new
            m += 1
        if active is not None and sd * (active - p) > 0:
            first_fill = (t, p, active)
            break
    stamp, mark = known(end)
    wall = mark * (1 - sd * bound)
    stop = round(wall * (1 - sd * 0.005))
    ok = armed and first_fill == (end, int(r["fill_px"]), price) and stamp == int(r["row_stamp"]) and abs(stop - int(r["stop"])) <= 1 and known(arm)[1] == int(r["arm_mark"])
    good += ok
    what = None if first_fill is None else "+%d at %.8g" % (first_fill[0] - arm, first_fill[2] / 1e8)
    print("%s sd %+d armed %s.%03d fill +%d ms price %.8g print %.8g wall %.8g row %d ms old stop %.8g | replay: 1 %% move %s, first fill %s | %s" % (
        sym, sd, dt.datetime.fromtimestamp(arm / 1000, dt.timezone.utc).strftime("%m-%d %H:%M:%S"), arm % 1000, end - arm, price / 1e8, int(r["fill_px"]) / 1e8, wall / 1e8, end - stamp, stop / 1e8,
        armed, what, "SAME" if ok else "DIFFERS"))
print("same %d of 10" % good)
