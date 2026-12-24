# Glue: TK-1125 H-537 step 4 of the page, ten lots of the main cell by hand, the five largest losses among them: entry, stop and exit replayed beside the PUBLIC aggTrades zips (data.binance.vision, not our
# tick store) and the raw rows of the mark stream. A check of the reader; no table rests on it. The MACD bar's close is taken from the reader (the engine's own function); everything around it is redone.
# usage: python3 -I hand_exits.py <lots.tsv> <mark dir> <exinfo.json>
import bisect, csv, datetime as dt, io, json, struct, sys, urllib.parse, urllib.request, zipfile

lots_path, mark_dir, exinfo = sys.argv[1:4]
bounds = json.load(open(exinfo))
lots = [r for r in csv.DictReader(open(lots_path, encoding="utf-8"), delimiter="\t") if r["wall"] == "true" and r["place_pct"] == "1.5" and r["rule"] == "main"]
worst = sorted(lots, key=lambda r: float(r["r"]))[:5]
rest = sorted((r for r in lots if r not in worst), key=lambda r: (r["coin"], int(r["t_in"])))
picked = worst + [rest[k * (len(rest) // 5)] for k in range(5)]
tapes = {}


def day_tape(sym, day):
    if (sym, day) not in tapes:
        q = urllib.parse.quote(sym)
        url = "https://data.binance.vision/data/futures/um/daily/aggTrades/%s/%s-aggTrades-%s.zip" % (q, q, day)
        raw = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=180).read()
        z = zipfile.ZipFile(io.BytesIO(raw))
        tapes[(sym, day)] = [(int(c[5]), int(round(float(c[1]) * 1e8)), c[6].lower() == "true") for c in csv.reader(io.TextIOWrapper(z.open(z.namelist()[0]))) if c[0].isdigit()]
    return tapes[(sym, day)]


def local(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone(dt.timedelta(hours=4))).strftime("%d.%m %H:%M:%S") + ".%03d" % (t % 1000)


good = 0
for n, r in enumerate(picked):
    sym, sd = r["coin"], int(r["sd"])
    t_in, t_out, price, out_px = int(r["t_in"]), int(r["t_out"]), int(r["price"]), int(r["out_px"])
    days = sorted({dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m-%d") for t in (t_in, t_out)})
    tp = [x for d in days for x in day_tape(sym, d)]
    ts = [x[0] for x in tp]
    raw = open("%s/%s.mk" % (mark_dir, sym), "rb").read()
    mk = [struct.unpack_from("<qqq", raw, i)[:2] for i in range(0, len(raw), 24)]
    stamp, mark = mk[bisect.bisect_right([x[0] for x in mk], t_in - 95) - 1]
    wall = mark * (1 - sd * float(bounds[sym][0]))
    stop = round(wall * (1 - sd * 0.005))
    k = next(i for i in range(bisect.bisect_left(ts, t_in), len(tp)) if ts[i] == t_in and sd * (price - tp[i][1]) > 0)
    touch = next((tp[i][0] for i in range(k, len(tp)) if sd * (stop - tp[i][1]) >= 0), None)
    t_dec = int(r["t_dec"])
    how_ok = touch == t_dec if r["how"] == "stop" else touch is None or touch > t_dec
    arrive = max(t_dec, t_in + 4) + 4
    x = next(p for p in tp[k:] if p[0] >= arrive and p[2] == (sd > 0))
    net = sd * (x[1] - price) / price - 0.00049
    rr = net / (abs(price - stop) / price + 0.00049)
    ok = abs(stop - int(r["stop"])) <= 1 and how_ok and (x[0], x[1]) == (t_out, out_px) and abs(rr - float(r["r"])) < 2e-3
    good += ok
    print("%s | %s %s | in %s at %.8g | stop %.8g | %s decided %+d ms | out %s at %.8g | R %+.2f, $ %+.2f | by hand: R %+.2f, stop touched %s | %s" % (
        "loss %d" % (n + 1) if n < 5 else "lot %d" % (n + 1), sym, "buy" if sd > 0 else "sell", local(t_in), price / 1e8, stop / 1e8, r["how"], t_dec - t_in, local(t_out), out_px / 1e8,
        float(r["r"]), float(r["usd"]), rr, "never" if touch is None else "%+d ms" % (touch - t_in), "SAME" if ok else "DIFFERS"))
print("same %d of 10 (times GMT+4)" % good)
