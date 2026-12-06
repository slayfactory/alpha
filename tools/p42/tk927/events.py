#!/usr/bin/env python3
"""TK-927: the events around which the order book is drawn (descriptive, no rule).

  python3 events.py <out.csv>

Events (P-42 is short-only: the level L is below the price, the side to break = bids below the mid):
  trade  — K5N engine trades 2025 + 2026 (the TK-906 join `/data/tk906/trades.csv`, cell c5n; 450 + 334 rows) + the paper bot's
           forward trades (`/data/tk855/bot/run/f190c`, T0 = P42_T0 of run-env.json) not already in the join; time = the signal
           (the entry is 4 ms later); outcome: win (pnl > 0) · loss (pnl <= 0, not a stop) · stop (kind == stop).
  touch  — non-break: a touch pivot of a traded level (`short-setup.csv` role touch, `extremum_ms` = the minute of the pivot's low,
           price came to L and went back up, the level held); one row per (coin, level price, minute); refined to the ms of the
           lowest trade inside that minute by `book.py` (ticks).
Columns: ev, src, w, sym, t_ms (abs UTC ms), L (level price), out (win / loss / stop / touch), pnl ($, engine net × 5, simple), kind, day.
"""
import csv
import datetime as dt
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
from causes import W25, W26  # noqa: E402

BOT = "/data/tk855/bot/run"


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def setup(d):
    """(sym, sig_ms) -> (level px e8, [touch extremum ms rel. T0, ...]) from short-setup.csv."""
    out = {}
    for r in csv.DictReader(open(f"{d}/short-setup.csv")):
        k = (r["sym"], int(r["sig_ms"]))
        x = out.setdefault(k, [None, []])
        if r["role"] == "level":
            x[0] = int(r["px_e8"])
        elif r["role"] == "touch":
            ext = [f for f in r["reason"].split(";") if f.startswith("extremum_ms=")]
            if ext:
                x[1].append((int(ext[0].split("=")[1]), int(r["px_e8"])))
    return out


def outcome(kind, pnl):
    return "stop" if kind == "stop" else "win" if pnl > 0 else "loss"


def main(out):
    join = {}
    for r in csv.DictReader(open("/data/tk906/trades.csv")):
        if r["cell"] == "c5n":
            join[(r["sym"], int(r["sig_abs"]))] = r
    rows, touches = [], {}
    seen = set()
    for year, wins, root in (("2025", W25, "/data/tk904/run"), ("2026", W26, "/data/tk903/gate")):
        for w, t0, _, _ in wins:
            base = ms(t0)
            d = f"{root}/fwd/c5n" if w == "fwd" else f"{root}/hist/{w}/c5n"
            st = setup(d)
            for r in csv.DictReader(open(f"{d}/short-trades.csv")):
                k = (r["sym"], base + int(r["sig_ms"]))
                j = join.get(k)
                if j is None or j["w"] != w:
                    continue  # outside the owned days (the join's filter)
                lv, tch = st[(r["sym"], int(r["sig_ms"]))]
                pnl = float(j["pnl"])
                rows.append(dict(ev="trade", src="engine", w=w, sym=k[0], t_ms=k[1], L=lv / 1e8, out=outcome(j["kind"], pnl), pnl=round(pnl, 4), kind=j["kind"], day=day_of(k[1])))
                seen.add(k)
                for e, px in tch:
                    touches.setdefault((k[0], px, base + e), (w, lv))
    n_join = len(rows)
    # the paper bot's forward trades (its own run dir; outcome by its net)
    t0 = ms(json.load(open(f"{BOT}/run-env.json"))["env"]["P42_T0"])
    d = f"{BOT}/f190c"
    st = setup(d)
    for r in csv.DictReader(open(f"{d}/short-trades.csv")):
        k = (r["sym"], t0 + int(r["sig_ms"]))
        if day_of(t0 + int(r["entry_ms"])) < "2026-11-25":
            continue  # bot owned days start 25.11
        lv, tch = st[(r["sym"], int(r["sig_ms"]))]
        if k not in seen:
            pnl = float(r["net"]) * 5
            rows.append(dict(ev="trade", src="bot", w="bot", sym=k[0], t_ms=k[1], L=lv / 1e8, out=outcome(r["kind"], pnl), pnl=round(pnl, 4), kind=r["kind"], day=day_of(k[1])))
            seen.add(k)
        for e, px in tch:
            touches.setdefault((k[0], px, t0 + e), ("bot", lv))
    for (sym, px, t), (w, lv) in sorted(touches.items()):
        rows.append(dict(ev="touch", src="engine" if w != "bot" else "bot", w=w, sym=sym, t_ms=t, L=px / 1e8, out="touch", pnl="", kind="touch", day=day_of(t)))
    with open(out, "w", newline="") as fo:
        wr = csv.DictWriter(fo, ["ev", "src", "w", "sym", "t_ms", "L", "out", "pnl", "kind", "day"])
        wr.writeheader()
        wr.writerows(rows)
    n_tr = sum(1 for r in rows if r["ev"] == "trade")
    print(f"trades {n_tr} (join {n_join}, bot extra {n_tr - n_join}), touches {len(rows) - n_tr}, coin-days {len({(r['sym'], r['day']) for r in rows})}")


if __name__ == "__main__":
    main(sys.argv[1])
