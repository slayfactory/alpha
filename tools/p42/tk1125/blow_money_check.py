#!/usr/bin/env python3
# Glue: TK-1125 H-505, the second path for the $ of a blow: every k-th row of `blows.tsv` (20 rows with status ok) again from the raw daily
# aggTrades zips (the exchange's public files, fetched into <cache>: the local copies are emptied stubs), in exact decimals; prints both and their difference. Nothing rests on it but the check.
# usage: blow_money_check.py blows.tsv <cache dir> [how many]
import csv, datetime, io, os, sys, urllib.parse, urllib.request, zipfile
from decimal import Decimal

blows, cache = sys.argv[1], sys.argv[2]
URL = "https://data.binance.vision/data/futures/um/daily/aggTrades"
want = int(sys.argv[3]) if len(sys.argv) > 3 else 20
rows = [r for r in csv.DictReader(open(blows), delimiter="\t") if r["status"] == "ok"]
step = len(rows) // want
picked = rows[step // 2::step][:want]
print(f"rows ok {len(rows)}, every {step}-th from {step // 2}")


def day_of(ms):
    return datetime.datetime.fromtimestamp(ms / 1000, datetime.timezone.utc).strftime("%Y-%m-%d")


fetched = []  # files this run downloaded


def raw_file(sym, day):
    name = f"{sym}-aggTrades-{day}.zip"
    path = os.path.join(cache, name)
    if not os.path.exists(path):
        os.makedirs(cache, exist_ok=True)
        urllib.request.urlretrieve(f"{URL}/{urllib.parse.quote(sym)}/{urllib.parse.quote(name)}", path + ".part")
        os.replace(path + ".part", path)
        fetched.append(path)
    return path


def prints(sym, ms):
    with zipfile.ZipFile(raw_file(sym, day_of(ms))) as z:
        with z.open(z.namelist()[0]) as f:
            for line in io.TextIOWrapper(f):
                c = line.rstrip("\n").split(",")
                if c[0].isdigit():
                    yield int(c[5]), Decimal(c[1]), Decimal(c[2]), c[6].lower() == "true"


print("blow coin t0 own_usd raw_own other_usd raw_other own_prints raw_prints t_e raw_t_e verdict".replace(" ", "\t"))
bad = missing = 0
for r in picked:
    sym, t0, rise = r["coin"], int(r["t0"]), int(r["sd"]) < 0
    ext = Decimal(r["ext"])
    own = other = Decimal(0)
    n, t_e = 0, 0
    try:
        days = [t0 - 1000] + ([t0 + 120_000] if day_of(t0 + 120_000) != day_of(t0 - 1000) else [])
        for ms in days:
            for t, p, q, maker in prints(sym, ms):
                if t <= t0 - 1000 or t_e:
                    continue
                if maker != rise:
                    own += p * q
                    n += 1
                else:
                    other += p * q
                if (p >= ext) if rise else (p <= ext):
                    t_e = t
    except (OSError, zipfile.BadZipFile) as e:
        missing += 1
        print(r["blow"], sym, t0, "no raw file", e, sep="\t")
        continue
    finally:
        # only what this run fetched goes, once its blow is read (the disk is short)
        while fetched:
            os.remove(fetched.pop())
    d_own, d_other = abs(float(own) - float(r["own_usd"])), abs(float(other) - float(r["other_usd"]))
    # the reader cuts every print to a millionth of a dollar and writes cents
    ok = d_own <= 0.02 and d_other <= 0.02 and n == int(r["own_prints"]) and t_e == int(r["t_e"])
    bad += not ok
    print(r["blow"], sym, t0, r["own_usd"], f"{own:.2f}", r["other_usd"], f"{other:.2f}", r["own_prints"], n, r["t_e"], t_e,
          "same" if ok else "DIFFERS", sep="\t")
print(f"checked {len(picked) - missing}, no raw file {missing}, differ {bad}")
