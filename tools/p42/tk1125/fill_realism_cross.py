"""TK-1125 fill realism: the independent recount of the Rust pass (`alpha-wickentry retune fill-real`) on >= 20 lots, a second way.

Second way = the raw Binance USD-M aggTrades of the lots' days (data.binance.vision daily zips, downloaded fresh: the srv copies under /data/aggtrades are hollow),
summed here in plain Python, and ours recounted from fills.tsv (not from the Rust output). Compared with lots.tsv of the Rust pass, every window of the entry and the exit.
The rules (the module doc of src/wickentry/fillreal.rs): market $ = price x quantity of the prints in the window whose aggressor could trade against our order and whose price is ours or better;
ours $ = our fills of the same book, coin, side and role in the window at our price or deeper; windows ms [t, t+1), fill [t, t+1 s), 1m [t-30 s, t+30 s), 5m [t-150 s, t+150 s).
Also recounted (the critic's F1 - F2, F4): the class of the print that filled every event (the prints of its millisecond that can have filled it - a resting order: at its price or through it; a taker exit: at exactly its price - `valid` = an aggressor that could trade against our order, `other` = only the other aggressor, `none`),
and the fillable share of each lot by its maker fills (min over the entry and a maker exit of min(1, market / ours), windows fill and 1m) against `fp_in`, `fp_out`, `share_maker_fill`, `share_maker_1m` of lots.tsv.
Selection (fixed before the comparison): LYNUSDT the max-win and the max-loss lot of every book, AKEUSDT the same in books stop and off, 10 more lots of other coins (seed 1125), every lot with read = 1 and no end-of-tape exit (how 3).
"""

import argparse
import csv
import io
import os
import random
import sys
import urllib.request
import zipfile
from datetime import datetime, timezone

WIN = [("ms", 0, 1), ("fill", 0, 1000), ("1m", -30000, 30000), ("5m", -150000, 150000)]
BOOKS = {"0": "off", "1001": "stop", "26": "c2", "52": "c4"}
URL = "https://data.binance.vision/data/futures/um/daily/aggTrades/{s}/{s}-aggTrades-{d}.zip"
DAY = 86_400_000


def exit_role(how):
    return None if how == 21 else (how in (0, 33))


def pe8(p):
    return int(round(float(p) * 1e8))


def date_of(ms):
    return datetime.fromtimestamp(ms // 1000, tz=timezone.utc).strftime("%Y-%m-%d")


def day_prints(raw, sym, d):
    path = os.path.join(raw, f"{sym}-aggTrades-{d}.zip")
    if not os.path.exists(path):
        urllib.request.urlretrieve(URL.format(s=sym, d=d), path + ".part")
        os.replace(path + ".part", path)
    out = []
    with zipfile.ZipFile(path) as z:
        with z.open(z.namelist()[0]) as f:
            for row in csv.reader(io.TextIOWrapper(f)):
                if not row or not row[0].isdigit():
                    continue
                t = int(row[5])
                if t > 10**14:  # microseconds
                    t //= 1000
                out.append((t, pe8(row[1]), float(row[1]) * float(row[2]), row[6].strip().lower() == "true"))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--lots", required=True)
    ap.add_argument("--fills", required=True)
    ap.add_argument("--raw", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--out2", required=True, help="the class of the fill prints and the fillable shares: py against rust")
    ap.add_argument("--lot-usd", type=float, default=500.0)
    a = ap.parse_args()

    # the fills (ours), by book
    fills = []
    with open(a.fills) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if r["cell"] in BOOKS:
                r["book"] = BOOKS[r["cell"]]
                fills.append(r)
    evs = []
    for i, r in enumerate(fills):
        buy = int(r["sd"]) > 0
        evs.append(dict(lot=i, exit=False, t=int(r["t_in_ms"]), pe8=pe8(r["p_in"]), buy=buy, maker=True, usd=a.lot_usd, book=r["book"], coin=r["coin"]))
        role = exit_role(int(r["how"]))
        if role is not None:
            usd = a.lot_usd * float(r["p_out"]) / float(r["p_in"])
            evs.append(dict(lot=i, exit=True, t=int(r["t_out_ms"]), pe8=pe8(r["p_out"]), buy=not buy, maker=role, usd=usd, book=r["book"], coin=r["coin"]))

    # the Rust rows, keyed by the lot
    rust = {}
    with open(a.lots) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            rust[(r["book"], r["job"], r["coin"], r["pos"], r["lot"], r["t_in_ms"], r["t_out_ms"])] = r

    def key(r):
        return (r["book"], r["job"], r["coin"], r["pos"], r["lot"], r["t_in_ms"], r["t_out_ms"])

    ok = [i for i, r in enumerate(fills) if rust.get(key(r), {}).get("read") == "1" and r["how"] != "3"]
    pick = []
    for coin, books in (("LYNUSDT", ["off", "stop", "c2", "c4"]), ("AKEUSDT", ["stop", "off"])):
        for b in books:
            mine = [i for i in ok if fills[i]["coin"] == coin and fills[i]["book"] == b]
            if mine:
                pick.append(max(mine, key=lambda i: float(fills[i]["net_usd"])))
                pick.append(min(mine, key=lambda i: float(fills[i]["net_usd"])))
    rest = [i for i in ok if fills[i]["coin"] not in ("LYNUSDT", "AKEUSDT")]
    random.Random(1125).shuffle(rest)
    pick += rest[:10]
    pick = list(dict.fromkeys(pick))

    cache = {}

    def prints(sym, a_ms, b_ms):
        res = []
        for d in range(a_ms // DAY, (b_ms - 1) // DAY + 1):
            ds = date_of(d * DAY)
            if (sym, ds) not in cache:
                cache[(sym, ds)] = day_prints(a.raw, sym, ds)
            res.extend(p for p in cache[(sym, ds)] if a_ms <= p[0] < b_ms)
        return res

    def matches(e, p8, bm):
        side = bm == (e["buy"] == e["maker"])
        price = p8 <= e["pe8"] if e["buy"] else p8 >= e["pe8"]
        return side and price

    def fill_class(e, pr):
        # the prints of the fill's ms that can have filled it: a resting order - at its price or through it; a taker exit - at exactly its price
        def at_price(p8):
            if not e["maker"]:
                return p8 == e["pe8"]
            return p8 <= e["pe8"] if e["buy"] else p8 >= e["pe8"]

        here = [(p8, bm) for t, p8, u, bm in pr if t == e["t"] and at_price(p8)]
        if not here:
            return "none"
        return "valid" if any(matches(e, p8, bm) for p8, bm in here) else "other"

    rows, rows2, worst, bad2 = [], [], 0.0, 0
    for i in pick:
        r = fills[i]
        rr = rust[key(r)]
        cover = {}
        for e in [x for x in evs if x["lot"] == i]:
            side = "out" if e["exit"] else "in"
            pr = prints(r["coin"], e["t"] - 150000, e["t"] + 150000)
            cls = fill_class(e, pr)
            rows2.append([r["book"], r["coin"], r["job"], r["pos"], r["lot"], r["net_usd"], f"fp_{side}", cls, rr[f"fp_{side}"]])
            bad2 += cls != rr[f"fp_{side}"]
            for w, lo, hi in WIN:
                mkt = sum(u for t, p8, u, bm in pr if e["t"] + lo <= t < e["t"] + hi and matches(e, p8, bm))
                ours = sum(
                    g["usd"]
                    for g in evs
                    if g["book"] == e["book"] and g["coin"] == e["coin"] and g["buy"] == e["buy"] and g["maker"] == e["maker"]
                    and e["t"] + lo <= g["t"] < e["t"] + hi and (g["pe8"] <= e["pe8"] if e["buy"] else g["pe8"] >= e["pe8"])
                )
                if e["maker"] and w in ("fill", "1m"):
                    cover[w] = min(cover.get(w, 1.0), 1.0 if ours <= mkt else (mkt / ours))
                rm, ro = float(rr[f"mkt_{side}_{w}"]), float(rr[f"ours_{side}_{w}"])
                dm = abs(mkt - rm) / max(1.0, abs(rm))
                do = abs(ours - ro) / max(1.0, abs(ro))
                worst = max(worst, dm, do)
                rows.append([r["book"], r["coin"], r["job"], r["pos"], r["lot"], r["net_usd"], side, w, f"{ours:.6f}", f"{ro:.6f}", f"{mkt:.6f}", f"{rm:.6f}", f"{max(dm, do):.3e}"])
        for w in ("fill", "1m"):
            sp, sr = cover.get(w, 1.0), float(rr[f"share_maker_{w}"])
            rows2.append([r["book"], r["coin"], r["job"], r["pos"], r["lot"], r["net_usd"], f"share_maker_{w}", f"{sp:.9f}", f"{sr:.9f}"])
            bad2 += abs(sp - sr) > 1e-6
    with open(a.out2, "w") as f:
        f.write("book\tcoin\tjob\tpos\tlot\tnet_usd\titem\tpy\trust\n")
        for x in rows2:
            f.write("\t".join(map(str, x)) + "\n")
    with open(a.out, "w") as f:
        f.write("book\tcoin\tjob\tpos\tlot\tnet_usd\tside\twin\tours_py\tours_rust\tmkt_py\tmkt_rust\trel_diff\n")
        for x in rows:
            f.write("\t".join(map(str, x)) + "\n")
    print(f"crosscheck: {len(pick)} lots, {len(rows)} window values, worst relative difference {worst:.3e} (column rel_diff of crosscheck.tsv: its maximum), coin-days {len(cache)}")
    print(f"crosscheck2: {len(rows2)} values (the class of the fill prints, the fillable shares), {bad2} differ")
    sys.exit(0 if worst <= 1e-6 and bad2 == 0 else 3)


if __name__ == "__main__":
    main()
