# Glue: TK-1125, the page's МПУ / МПП of every trade of a run against the lot's own moves, the trade's costs taken out; off = over 2 cents.
# Exit 3 when any trade is off.
#   /data/tk592/venv/bin/python moves_check.py <index.json> <fills.tsv | lots.tsv> [cell, 3404]
#   PYTHONPATH=<site code>/tk1125 /data/tk592/venv/bin/python moves_check.py <index.json> tape
# A table: `mfe_bps` / `mae_bps` as the engine / `book stop-news` wrote them (the cell's rows of grid 0). `tape`: counted here from the raw tick
# store, apart from the exporter's `life_span`: for the macd runs, whose engine columns start 4 ms after the fill (the arrival of the exit order),
# not at the fill print.
# An index with `pairs` is checked in each of its countings; one without is the single counting of its trade rows, at the table's `size_usd`;
# with none, at the $ of the fill's own episode, else 500 (a macd run's fill).
import datetime as dt
import json
import sys
from collections import namedtuple

import pandas as pd

Own = namedtuple("Own", "t_out_ms mfe_bps mae_bps")
j = json.load(open(sys.argv[1], encoding="utf-8"))
T = {r[0]: dict(zip(j["cols"], r)) for r in j["trades"]}
key = lambda t: (t["sym"], t["lg"], int(t["entry_ms"]), round(t["entry_px"], 10))


def from_tape():
    from ev_tape import ROOT26, read_day_file

    days, out = {}, {}

    def day(coin, d):
        if (coin, d) not in days:
            date = dt.datetime.fromtimestamp(d * 86_400, dt.timezone.utc).strftime("%Y-%m-%d")
            days[coin, d] = read_day_file(f"{ROOT26}/{coin}/{coin}-{date}.tk", d)
            assert days[coin, d] is not None, (coin, date)
        return days[coin, d]

    for t in sorted(T.values(), key=lambda x: (x["sym"], x["entry_ms"])):
        coin, sd, pin, a, b = t["sym"], 1 if t["lg"] else -1, t["entry_px"], int(t["entry_ms"]), int(t["exit_ms"])
        prints = []  # (ms, price, on the side that fills the entry and closes the position: a taker sell for a long)
        for d in range(a // 86_400_000, b // 86_400_000 + 1):
            ms, price, _q, buy = day(coin, d)
            lo, hi = ms.searchsorted(a, "left"), ms.searchsorted(b, "right")
            prints += zip(ms[lo:hi].tolist(), (price[lo:hi] / 1e8).tolist(), [bool(x) == (sd < 0) for x in buy[lo:hi]])
        entry = [n for n, x in enumerate(prints) if x[0] == a]
        beyond = [n for n in entry if sd * (pin - prints[n][1]) > pin * 1e-12]
        first = ([n for n in beyond if prints[n][2]] + beyond + entry)[0]
        leave = [n for n, x in enumerate(prints) if x[0] == b and n >= first]
        last = ([n for n in leave if prints[n][2]] + leave[-1:])[0]
        bps = [sd * (x[1] - pin) / pin * 1e4 for x in prints[first:last + 1]]
        out[key(t)] = Own(b, max(0.0, max(bps)), min(0.0, min(bps)))
    return out


if sys.argv[2] == "tape":
    own = from_tape()
else:
    F = pd.read_csv(sys.argv[2], sep="\t", float_precision="round_trip", na_values=["-"]).query(f"cell == {int((sys.argv[3:] or [3404])[0])} and phase == 0")
    own = {(r.coin, 1 if r.sd > 0 else 0, int(r.t_in_ms), round(r.p_in, 10)): r for r in F.itertuples()}
    assert len(own) == len(F), "two lots of a coin, side, ms and price"
if "pairs" in j:
    counts = {k: [dict(zip(j["pairs"]["cols"], r)) for r in rows] for k, rows in j["pairs"]["rows"].items()}
else:
    E = [dict(zip(j["episodes"]["cols"], r)) for r in j["episodes"]["rows"]]
    alone = {e["fills"][0]: e["maxsz"] for e in E if len(e["fills"]) == 1}  # an episode of one fill holds that fill's $
    size = lambda t: getattr(own[key(t)], "size_usd", alone.get(t["i"], 500.0))
    counts = {"page": [dict(i=i, size=size(t), pnl=t["pnl"], exit_px=t["exit_px"], mfe=t["mfe"], mae=t["mae"]) for i, t in T.items()]}
bad = 0
for k, rows in counts.items():
    n = off = best = worst = late = 0
    for x in rows:
        t = T[x["i"]]
        r = own[key(t)]
        sd = 1 if t["lg"] else -1
        fees = sd * (x["exit_px"] - t["entry_px"]) / t["entry_px"] * x["size"] - x["pnl"]
        db = abs(x["mfe"] - (r.mfe_bps * x["size"] / 1e4 - fees))
        dw = abs(x["mae"] - (r.mae_bps * x["size"] / 1e4 - fees))
        n += 1
        best += db > 0.02
        worst += dw > 0.02
        off += db > 0.02 or dw > 0.02
        late += int(t["exit_ms"]) != int(r.t_out_ms)
    bad += off
    print(f"{k}: trades {n}, off the lot's own moves by over 2 cents {off} (best {best}, worst {worst}), exit time unlike the lot's {late}")
sys.exit(3 if bad else 0)
