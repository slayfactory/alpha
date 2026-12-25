# Glue: TK-1125, the best / worst move of every trade of the page's runs counted from the fill print to the way-out print (`life_span` of the
# exporter): how many served rows are off by over 2 cents, and the index with `mfe` / `mae` counted so, nothing else of it touched.
#   PYTHONPATH=<site code>/tk1125 /data/tk592/venv/bin/python moves_books.py <page dir> <run> ... [--out <stage dir>]
# --out: <stage>/<run>/trades/index.json = the served index with the new `mfe` / `mae` and a new `v`; the served file is not written.
import datetime as dt
import json
import os
import sys
import time

import numpy as np

from wick_trades_export import life_span

DAY = 86_400_000
MOVES = ("mfe", "mae")
days = {}


def dump(j):
    """The exporter's own JSON text."""
    return json.dumps(j, ensure_ascii=False, separators=(",", ":")).encode()


def patched(j, moves, v):
    """-> the index `j` with the `mfe` / `mae` of `moves` = {trade id: (mfe, mae)} and the version `v`; `j` is not changed."""
    cols = j["cols"]
    rows = [list(r) for r in j["trades"]]
    for r in rows:
        for name, value in zip(MOVES, moves.get(r[cols.index("i")], ())):
            r[cols.index(name)] = value
    return dict(j, trades=rows, v=v)


def only_moves(old, new):
    """Whether the bytes of the index `new` are those of `old` once `mfe`, `mae` and `v` are put back."""
    a, b = json.loads(old), json.loads(new)
    at = a["cols"].index("i")
    was = {r[at]: tuple(r[a["cols"].index(name)] for name in MOVES) for r in a["trades"]}
    return dump(patched(b, was, a["v"])) == old


def tape(coin, a, b):
    """-> (t, price 1e-8, taker sell) of the prints of [a, b] ms."""
    from ev_tape import ROOT26, read_day_file

    out = []
    for d in range(a // DAY, b // DAY + 1):
        if (coin, d) not in days:
            date = dt.datetime.fromtimestamp(d * DAY / 1000, dt.timezone.utc).strftime("%Y-%m-%d")
            days[coin, d] = read_day_file(f"{ROOT26}/{coin}/{coin}-{date}.tk", d)
            assert days[coin, d] is not None, (coin, date)
        out.append(days[coin, d])
    t, p, _q, buy = (np.concatenate([x[i] for x in out]) for i in range(4))
    i, j = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "right")
    return t[i:j], p[i:j], ~buy[i:j].astype(bool)


def count(run, j):
    """-> ({trade id: (mfe, mae)} of the rows whose moves change, rows off by over 2 cents, rows whose served value is not the whole-ms one)."""
    E = [dict(zip(j["episodes"]["cols"], r)) for r in j["episodes"]["rows"]]
    stake = {i: e["maxsz"] for e in E for i in e["fills"]}
    moves, off, unlike = {}, 0, 0
    for row in sorted(j["trades"], key=lambda r: (r[2], r[3])):
        x = dict(zip(j["cols"], row))
        if x["mfe"] is None:
            continue
        sd, pin = (1 if x["lg"] else -1), x["entry_px"]
        pos = 500.0 if run.startswith("wk-macd") else stake[x["i"]]  # a macd run exports every fill at 500 $, an episode of it holds several
        t, p, bm = tape(x["sym"], int(x["entry_ms"]), int(x["exit_ms"]))
        fees = (1.0 - x["be_px"] / pin) * pos
        whole = sd * (p / 1e8 - pin) / pin
        unlike += abs(float(whole.max()) * pos - fees - x["mfe"]) > 0.02 or abs(float(whole.min()) * pos - fees - x["mae"]) > 0.02
        i, k = life_span(t, p, bm, sd, int(x["entry_ms"]), pin, int(x["exit_ms"]))
        move = whole[i:k + 1]
        # the served value moves by the change of the extreme alone: a row whose extreme is the trade's own keeps its bytes (the index rounds the size)
        db = (max(0.0, float(move.max())) - float(whole.max())) * pos
        dw = (min(0.0, float(move.min())) - float(whole.min())) * pos
        off += max(abs(db), abs(dw)) > 0.02
        if db or dw:
            moves[x["i"]] = (round(x["mfe"] + db, 6), round(x["mae"] + dw, 6))
    return moves, off, unlike


def main(argv):
    out = None
    if "--out" in argv:
        at = argv.index("--out")
        out, argv = argv[at + 1], argv[:at] + argv[at + 2:]
    page = argv[0]
    for run in argv[1:]:
        with open(f"{page}/data/runs/{run}/trades/index.json", "rb") as f:
            old = f.read()
        j = json.loads(old)
        moves, off, unlike = count(run, j)
        print(f"{run}: trades {len(j['trades'])}, off by over 2 cents {off}, served unlike the whole-ms count {unlike}, rows with a new move {len(moves)}", flush=True)
        if out is None:
            continue
        assert dump(j) == old, f"{run}: the served index is not the exporter's own text"
        assert unlike == 0, f"{run}: the served moves are not the whole-ms ones, the fees or the size are read wrong"
        new = dump(patched(j, moves, int(time.time())))
        assert only_moves(old, new), run
        os.makedirs(f"{out}/{run}/trades", exist_ok=True)
        with open(f"{out}/{run}/trades/index.json", "wb") as f:
            f.write(new)


if __name__ == "__main__":
    main(sys.argv[1:])
