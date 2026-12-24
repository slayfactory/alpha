# Glue: TK-1125, five trades of the page (grid 0, 1x fixed) beside the raw tick store: the one whose $ moved most against the old book (cell 1504,
# the news of a fill at once) and four at random (seed 1125). Prints what the tape holds at each step; decides nothing.
#   PYTHONPATH=<site code>/tk1125 /data/tk592/venv/bin/python hand.py
import datetime as dt
import json
import random

import numpy as np
import pandas as pd

from ev_tape import ROOT26, read_day_file

P, N = "/data/pages/ml/data/runs/wk-step", "/data/tk1125/one-clock/out/f1"
OLD = "/data/tk1125/lev2/out-site/f1"
BAN = 4   # ms: the news of the fill, and each order's flight
DAY = 86_400_000
K = ["coin", "sd", "t_in_ms"]


def lots(d):
    x = pd.read_csv(f"{d}/lots.tsv", sep="\t", float_precision="round_trip", na_values=["-"])
    return x[x["phase"] == 0].set_index(K)


def tape(coin, a, b):
    out = []
    for d in range(a // DAY, b // DAY + 1):
        date = dt.datetime.fromtimestamp(d * DAY / 1000, dt.timezone.utc).strftime("%Y-%m-%d")
        r = read_day_file(f"{ROOT26}/{coin}/{coin}-{date}.tk", d)
        assert r is not None, (coin, date)
        out.append(r)
    t, p, q, buy = (np.concatenate([x[i] for x in out]) for i in range(4))
    return t, p / 1e8, q, buy.astype(bool)


def gmt4(ms):
    return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%d.%m %H:%M:%S.%f")[:-3]


new, old = lots(N), lots(OLD)
assert set(new.index) == set(old.index)
moved = (new["usd_real"] - old.loc[new.index, "usd_real"])
top = moved.abs().idxmax()
pick = [top] + random.Random(1125).sample(sorted(k for k in new.index if k != top), 4)
j = json.load(open(f"{P}/trades/index.json", encoding="utf-8"))
T = {(t["sym"], 1 if t["lg"] else -1, int(t["entry_ms"])): t for t in (dict(zip(j["cols"], r)) for r in j["trades"])}
F1 = {r[0]: dict(zip(j["pairs"]["cols"], r)) for r in j["pairs"]["rows"]["f1"]}
print(f"{len(new)} lots on both books; {int((moved.abs() > 1e-9).sum())} with another $, sum of the changes {moved.sum():.2f} $")
for n, k in enumerate(pick):
    coin, sd, t_in = k
    x, o, pg = new.loc[k], old.loc[k], T[k]
    f = F1[pg["i"]]
    line = json.load(open(f"{P}/trades/{pg['i']}.json", encoding="utf-8"))["line"]
    assert (int(line["arrive"]), float(line["px"])) == (int(x["t_arrive_ms"]), float(x["order_px"])), "the trade file is not this lot"
    sd, t_in, t_out = int(sd), int(t_in), int(x["t_out_ms"])
    t, p, q, buy = tape(coin, int(line["sent"]) - 1000, max(t_out, int(o["t_out_ms"])) + 1000)
    pin, px, arrive = float(x["p_in"]), float(line["px"]), int(line["arrive"])
    after = np.flatnonzero(t > arrive)   # a print of the arrival's own ms is not after it
    at = next((i for i in after if sd * (p[i] - px) <= px * 1e-12), None)
    thru = next((i for i in after if sd * (p[i] - px) < -px * 1e-12), None)
    print(f"\n#{n + 1} {coin} {'long' if sd > 0 else 'short'} (page trade {pg['i']}){' - largest change' if k == top else ''}")
    print(f"  open: sent {gmt4(int(line['sent']))} GMT+4, on the exchange +{arrive - int(line['sent'])} ms, limit {px:.10g}")
    print(f"  fill: {gmt4(t_in)} at {pin:.10g}; tape after the arrival's ms: first print at the limit {'+%d ms %.10g' % (t[at] - arrive, p[at]) if at is not None else None}, first through {'+%d ms %.10g' % (t[thru] - arrive, p[thru]) if thru is not None else None}; page fill +{t_in - arrive} ms")
    side = buy if sd < 0 else ~buy   # the aggressor our exit shares: a long sells, a short buys
    if int(x["how"]) == 4:
        stop = float(x["stop_px"])
        g = next(i for i in range(len(t)) if t[i] >= t_in and sd * (p[i] - stop) <= stop * 1e-12)
        sent = max(int(t[g]), t_in + BAN)
        e = next(i for i in range(len(t)) if t[i] >= sent + BAN and side[i])
        print(f"  stop {stop:.10g}: first print beyond it +{t[g] - t_in} ms after the fill ({p[g]:.10g}), stop sent +{sent - t_in} ms, first own-side print from +{sent + BAN - t_in} ms is +{t[e] - t_in} ms {p[e]:.10g}; page exit +{t_out - t_in} ms")
    else:
        print(f"  colour exit (MACD): exit +{(t_out - t_in) / 1000:.3f} s after the fill")
    ms = (t == t_out)
    near = np.flatnonzero((t <= t_out) & side)
    print(f"  tape in the exit ms: {int(ms.sum())} prints {p[ms].min():.10g}..{p[ms].max():.10g}; last own-side print {p[near[-1]]:.10g}" if ms.any() else f"  tape in the exit ms: none; last own-side print {p[near[-1]]:.10g}")
    gross = sd * (f["exit_px"] - pin) / pin * f["size"]
    print(f"  price: page {f['exit_px']:.10g} (the book, our side), engine {float(x['p_out_model']):.10g}; size {f['size']:.2f} $; $ {f['pnl']:.4f} = gross {gross:.4f} - fees {(gross - f['pnl']) / f['size'] * 1e4:.2f} bps")
    print(f"  old book: exit +{int(o['t_out_ms']) - t_in} ms at {float(o['p_out']):.10g}, {float(o['usd_real']):.4f} $; change {float(moved.loc[k]):.4f} $")
