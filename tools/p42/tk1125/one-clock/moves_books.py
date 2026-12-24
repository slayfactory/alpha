# Glue: TK-1125, how many trades of each run of the page show a best / worst move off by over 2 cents when it is counted from the fill print to
# the way-out print (`life_span` of the exporter) instead of the served one.
#   PYTHONPATH=<site code>/tk1125 /data/tk592/venv/bin/python moves_books.py <page dir> <run> ...
import datetime as dt
import json
import os
import sys

import numpy as np

from ev_tape import ROOT26, read_day_file
from wick_trades_export import life_span

DAY = 86_400_000
days = {}


def tape(coin, a, b):
    out = []
    for d in range(a // DAY, b // DAY + 1):
        if (coin, d) not in days:
            date = dt.datetime.fromtimestamp(d * DAY / 1000, dt.timezone.utc).strftime("%Y-%m-%d")
            days[coin, d] = read_day_file(f"{ROOT26}/{coin}/{coin}-{date}.tk", d)
            assert days[coin, d] is not None, (coin, date)
        out.append(days[coin, d])
    t, p, _q, buy = (np.concatenate([x[i] for x in out]) for i in range(4))
    return t, p, ~buy.astype(bool)


for run in sys.argv[2:]:
    j = json.load(open(f"{sys.argv[1]}/data/runs/{run}/trades/index.json", encoding="utf-8"))
    E = [dict(zip(j["episodes"]["cols"], r)) for r in j["episodes"]["rows"]]
    stake = {i: e["maxsz"] for e in E for i in e["fills"]}
    n = off = none = unlike = shown = 0
    for row in sorted(j["trades"], key=lambda r: (r[2], r[3])):
        x = dict(zip(j["cols"], row))
        sd, pin = (1 if x["lg"] else -1), x["entry_px"]
        pos = 500.0 if run.startswith("wk-macd") else stake[x["i"]]  # a macd run exports every fill at 500 $, an episode of it holds several
        n += 1
        if x["mfe"] is None:
            none += 1
            continue
        t, p, bm = tape(x["sym"], int(x["entry_ms"]), int(x["exit_ms"]))
        a, b = np.searchsorted(t, int(x["entry_ms"]), "left"), np.searchsorted(t, int(x["exit_ms"]), "right")
        t, p, bm = t[a:b], p[a:b], bm[a:b]
        whole = sd * (p / 1e8 - pin) / pin
        fees = (1.0 - x["be_px"] / pin) * pos
        unlike += abs(float(whole.max()) * pos - fees - x["mfe"]) > 0.02 or abs(float(whole.min()) * pos - fees - x["mae"]) > 0.02
        i, k = life_span(t, p, bm, sd, int(x["entry_ms"]), pin, int(x["exit_ms"]))
        move = sd * (p[i:k + 1] / 1e8 - pin) / pin
        mfe, mae = max(0.0, float(move.max())) * pos - fees, min(0.0, float(move.min())) * pos - fees
        d = max(abs(mfe - x["mfe"]), abs(mae - x["mae"]))
        off += d > 0.02
        if d > 0.02 and shown < int(os.environ.get("SHOW", "0")):
            shown += 1
            print(f"  {x['sym']} {'long' if sd > 0 else 'short'} {x['entry_ms']}..{x['exit_ms']} in {pin} out {x['exit_px']} pos {pos} fees {fees:.3f}: served {x['mfe']:.3f} {x['mae']:.3f}, whole ms {float(whole.max()) * pos - fees:.3f} {float(whole.min()) * pos - fees:.3f}, fill..out {mfe:.3f} {mae:.3f}")
        if "LIMIT" in os.environ and n >= int(os.environ["LIMIT"]):
            break
    print(f"{run}: trades {n}, off by over 2 cents {off}, served unlike the whole-ms count {unlike}, no move stored {none}", flush=True)
