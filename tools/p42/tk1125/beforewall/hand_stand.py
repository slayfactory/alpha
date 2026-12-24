# Glue: TK-1125 H-537 second page, step 0: five fills the 2 500 $ budget keeps and five it loses (place 1.5 %), by hand. Distances are redone from the PUBLIC aggTrades zips (not our tick store) and the raw rows
# of the mark stream; the open lots and the budget's sum are added up again. A check of the reader; no table rests on it. usage: python3 -I hand_stand.py <w-fills.tsv> <w-top.tsv> <lots.tsv> <mark dir> <exinfo.json>
import bisect, csv, datetime as dt, io, json, struct, sys, urllib.parse, urllib.request, zipfile

fills_path, top_path, lots_path, mark_dir, exinfo = sys.argv[1:6]
bounds = json.load(open(exinfo))
table = lambda p: list(csv.DictReader(open(p, encoding="utf-8"), delimiter="\t"))
fills = [r for r in table(fills_path) if r["place_pct"] == "1.5"]
top = [r for r in table(top_path) if r["place_pct"] == "1.5"]
lots = {(r["coin"], int(r["t_in"])): r for r in table(lots_path) if r["wall"] == "true" and r["place_pct"] == "1.5" and r["rule"] == "main"}
tapes, marks = {}, {}


def day_tape(sym, day):
    if (sym, day) not in tapes:
        q = urllib.parse.quote(sym)
        url = "https://data.binance.vision/data/futures/um/daily/aggTrades/%s/%s-aggTrades-%s.zip" % (q, q, day)
        raw = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=180).read()
        z = zipfile.ZipFile(io.BytesIO(raw))
        tapes[(sym, day)] = [(int(c[5]), int(round(float(c[1]) * 1e8))) for c in csv.reader(io.TextIOWrapper(z.open(z.namelist()[0]))) if c[0].isdigit()]
    return tapes[(sym, day)]


def distance(sym, sd, t):
    d = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc)
    tp = day_tape(sym, d.strftime("%Y-%m-%d"))
    n = bisect.bisect_right([x[0] for x in tp], t)
    px = tp[n - 1][1] if n else day_tape(sym, (d - dt.timedelta(days=1)).strftime("%Y-%m-%d"))[-1][1]
    if sym not in marks:
        raw = open("%s/%s.mk" % (mark_dir, sym), "rb").read()
        marks[sym] = [struct.unpack_from("<qqq", raw, i)[:2] for i in range(0, len(raw), 24)]
    mk = marks[sym]
    k = bisect.bisect_right([x[0] for x in mk], t - 95) - 1
    if k < 0 or t - mk[k][0] > 3095:
        return None
    wall = mk[k][1] * (1 - sd * float(bounds[sym][0]))
    return sd * (px - wall) / wall * 100


def size_of(sd):
    dist = 0.02 / (1 + sd * 0.015)
    return min(5 / (dist + 0.00049), 500)


def local(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone(dt.timedelta(hours=4))).strftime("%d.%m %H:%M:%S") + ".%03d" % (t % 1000)


kept = [r for r in fills if r["kept_2500"] == "1"]
lost = [r for r in fills if r["kept_2500"] == "0"]
picked = [kept[k * (len(kept) // 5)] for k in range(5)] + ([lost[k * (len(lost) // 5)] for k in range(5)] if len(lost) >= 5 else lost)
good = 0
for r in picked:
    sym, sd, t = r["coin"], int(r["sd"]), int(r["t"])
    at = t - 4
    open_usd = sum(float(lots[(x["coin"], int(x["t"]))]["size"]) for x in kept if int(x["t"]) <= at < int(lots[(x["coin"], int(x["t"]))]["t_out"]))
    mine = distance(sym, sd, at)
    ahead = [x for x in top if x["fill_coin"] == sym and x["t"] == r["t"]]
    rank = int(r["rank"])
    above = [x for x in ahead if int(x["rank"]) < rank]
    used = open_usd + sum(size_of(int(x["sd"])) for x in above) + float(r["size"])
    verdict = "1" if rank <= 31 and used <= 2500 else "0"
    checked = [x for x in above if x["dist_pct"]][:3]
    hand = [(x["coin"], distance(x["coin"], int(x["sd"]), at), float(x["dist_pct"])) for x in checked]
    same = verdict == r["kept_2500"] and (mine is None) == (r["dist_pct"] == "") and (mine is None or abs(mine - float(r["dist_pct"])) < 1e-3) and all(h is not None and abs(h - d) < 1e-3 for _, h, d in hand)
    good += same
    print("%s | %s %s %s | resting %s, rank %d | to the wall %s %% (row %s) | open lots %.0f $, with the %d nearer and ours %.0f $ of 2500 | %s (row %s) | nearer: %s | %s" % (
        local(t), sym, "buy" if sd > 0 else "sell", "KEPT" if r["kept_2500"] == "1" else "LOST", r["resting"], rank, "none" if mine is None else "%.3f" % mine, r["dist_pct"] or "none", open_usd, len(above), used,
        "kept" if verdict == "1" else "lost", "kept" if r["kept_2500"] == "1" else "lost", ", ".join("%s %.3f/%.3f" % (c, h if h is not None else float("nan"), d) for c, h, d in hand) or "-", "SAME" if same else "DIFFERS"))
print("same %d of %d (times GMT+4)" % (good, len(picked)))
