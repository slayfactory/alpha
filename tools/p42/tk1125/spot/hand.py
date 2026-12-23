# Glue: TK-1125 H-535 step 6: the five cases of `spot-cases.tsv` beside the PUBLIC aggTrades zips (data.binance.vision, not our tick store) and the rows of the compact mark files. A look by hand; no
# table rests on it. usage: python3 -I hand.py <spot-cases.tsv> <lots.tsv> <mark dir> <constituents.json> <work dir>
import bisect, csv, datetime as dt, io, json, struct, sys, urllib.request, zipfile

cases, lots_path, mark_dir, cons_path, work = sys.argv[1:6]
KNOWN, FEES = 95, 0.00049
lots = list(csv.DictReader(open(lots_path), delimiter="\t"))
cons = json.load(open(cons_path))


def utc(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%m-%d %H:%M:%S.%f")[:-3]


def way(sd, a, b):
    return sd * (a - b) / a * 100


def tape(sym, t):
    day = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m-%d")
    url = "https://data.binance.vision/data/futures/um/daily/aggTrades/%s/%s-aggTrades-%s.zip" % (sym, sym, day)
    raw = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=120).read()
    z = zipfile.ZipFile(io.BytesIO(raw))
    out = []
    for c in csv.reader(io.TextIOWrapper(z.open(z.namelist()[0]))):
        if c[0].isdigit():
            out.append((int(c[5]), float(c[1]), c[6].lower() == "true"))
    return out


for case in csv.DictReader(open(cases), delimiter="\t"):
    sym, sd = case["sym"], int(case["sd"])
    t_blow, t_order, t_in, t_out = (int(case[k]) for k in ("t_blow", "t_order", "t_in", "t_out"))
    tp = tape(sym, t_blow)
    ts = [x[0] for x in tp]
    raw = open("%s/%s.mk" % (mark_dir, sym), "rb").read()
    rows = [struct.unpack_from("<qqq", raw, i) for i in range(0, len(raw), 24)]
    rt = [r[0] for r in rows]

    def price(t):
        i = bisect.bisect_right(ts, t) - 1
        return tp[i][1]

    def row(t):
        return rows[bisect.bisect_right(rt, t - KNOWN) - 1]

    def index(t):
        return row(t)[2] / 1e8

    at = cons.get(sym)
    at = at.get("constituents", []) if isinstance(at, dict) else (at or [])
    own = [float(c.get("weight") or 0) for c in at if "future" in str(c.get("exchange", "")).lower()]
    w = sum(own) if own else 0.4
    lot = [x for x in lots if x["coin"] == sym and int(x["t_in_ms"]) == t_in][0]
    p_in, p_out, stop, net = (float(lot[k]) for k in ("p_in", "p_out", "stop_px", "net_real"))
    print("=== %s sd %+d blow %s order +%d fill +%d out +%d ms" % (sym, sd, utc(t_blow), t_order - t_blow, t_in - t_blow, t_out - t_blow))
    for name, t in (("10s before", t_blow - 10000), ("before blow", t_blow - 1), ("blow", t_blow), ("send", t_order), ("fill", t_in), ("out", t_out), ("+2s", t_blow + 2000), ("+10s", t_blow + 10000)):
        r = row(t)
        print("  %-11s %s price %.8g | row stamp %s mark %.8g index %.8g" % (name, utc(t), price(t), utc(r[0]), r[1] / 1e8, r[2] / 1e8))
    for name, t, p in (("p_in", t_in, p_in), ("p_out", t_out, p_out)):
        near = [x for x in tp[bisect.bisect_left(ts, t - 2):bisect.bisect_right(ts, t + 2)] if abs(x[1] - p) <= p * 1e-6]
        print("  %s %.10g on the public tape within 2 ms: %d print(s)%s" % (name, p, len(near), ", buyer maker %s" % near[0][2] if near else ""))
    lo_hi = [x[1] for x in tp[bisect.bisect_left(ts, t_blow - 1000):bisect.bisect_right(ts, t_order)]]
    ref = price(t_blow - 1000)
    i_then, i0, f_then, f0 = index(t_blow - 10000), index(t_blow), price(t_blow - 10000), price(t_blow - 1)
    idx, fut = way(sd, i_then, i0), way(sd, f_then, f0)
    first = ((idx - w * fut) / (1 - w) - fut) / float(case["way_pct"])
    ext = min(lo_hi) if sd > 0 else max(lo_hi)
    print("  own weight %.2f | gap at send %.5f (reader %s) | first10_ex %.5f (reader %s)" % (w, way(sd, index(t_order), ext), case["gap_pct"], first, case["first10_ex"]))
    print("  way from the price 1 s before to the extreme known at the send: %.3f %% (reader %s, its reference is the signal's)" % (way(sd, ref, ext), case["way_pct"]))
    r = (sd * (p_out / p_in - 1) - FEES) / (abs(p_in - stop) / p_in + FEES)
    print("  R %.5f (reader %s; net_real of the lot %.6f, net again %.6f)" % (r, case["r_live"], net, sd * (p_out / p_in - 1) - FEES))
