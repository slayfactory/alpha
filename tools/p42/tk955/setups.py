#!/usr/bin/env python3
"""TK-955: every K5N setup 2025-06-28 (CryptoHFTData start) … now -> one row with an outcome-independent window.

  python3 setups.py <out.csv> [now_ms]

Rows (one per setup; key = (sym, anchor)):
  trade   K5N engine trades (TK-927 roots: 2025 `/data/tk904/run/hist/<w>/c5n`, 2026 `/data/tk903/gate/hist/<w>/c5n`, fwd
          `/data/tk903/gate/fwd/c5n`), owned days = entry day in the window's [lo, hi] (TK-906 W25 / W26, as TK-927); anchor = signal.
  nofill  signals the engine rejected at entry (`short-entryrej.csv`: zone / beyond / stale …), owned by the signal day; anchor =
          signal; L unknown (the engine writes no level for them) -> empty, the extractor centres the band on the signal price.
  touch   held touches of traded levels (TK-927 events.csv `ev=touch`, engine + bot); anchor = the pivot minute start (t_ms).
  bot     paper-bot forward trades (`/data/tk855/bot/run/f190c`, entry day >= 2026-11-25, not already an engine trade) + its rejected
          entries (`nofill`, src bot). Read only.
Window: w0 = anchor − 3 min, w1 = max(trade exit (base exit; TK-943 touch-fill exit when the setup has one), anchor + 60 min).
The ends depend on the outcome only through a trade exit later than anchor + 60 min (the brief: «до max(выход, сигнал + 60 мин)»).
Setups whose w1 is later than now − 2 h are skipped (CHFT hour files are published with a delay) and counted.
"""
import csv
import datetime as dt
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
from causes import W25, W26  # noqa: E402

START = "2025-06-28"
PRE, POST = 3 * 60_000, 60 * 60_000
BOT = "/data/tk855/bot/run"
JOIN943 = "/data/tk943/out/join.csv"
EV927 = "/data/tk927/out/events.csv"
COLS = ["ev", "src", "w", "sym", "anchor", "L", "out", "kind", "pnl", "exit", "w0", "w1", "day"]


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def levels(d):
    p = f"{d}/short-setup.csv"
    return {(r["sym"], int(r["sig_ms"])): int(r["px_e8"]) for r in csv.DictReader(open(p)) if r["role"] == "level"} if os.path.exists(p) else {}


def outcome(kind, net):
    return "stop" if kind == "stop" else "win" if net > 0 else "loss"


def window(anchor, exit_ms=None):
    return anchor - PRE, max(anchor + POST, exit_ms or 0)


def runs():
    for wins, root in ((W25, "/data/tk904/run/hist"), (W26, "/data/tk903/gate/hist")):
        for w, t0, lo, hi in wins:
            d = "/data/tk903/gate/fwd/c5n" if w == "fwd" else f"{root}/{w}/c5n"
            if hi >= START:
                yield w, ms(t0), lo, hi, d


def main(out, now=None):
    now = int(now) if now else int(dt.datetime.now(dt.timezone.utc).timestamp() * 1000)
    tfx = {}
    for r in csv.DictReader(open(JOIN943)):  # the TK-943 touch-fill exit (a second, hypothetical trade at L) widens the window
        if r["t_exit"]:
            tfx[(r["sym"], int(r["t"]))] = int(r["t_exit"])
    rows, seen = [], set()

    def add(ev, src, w, sym, anchor, L, out_, kind, pnl, exit_ms):
        k = (sym, anchor)
        if k in seen or day_of(anchor) < START:
            return
        seen.add(k)
        w0, w1 = window(anchor, max(exit_ms or 0, tfx.get(k, 0)) or None)
        rows.append(dict(ev=ev, src=src, w=w, sym=sym, anchor=anchor, L=L, out=out_, kind=kind, pnl=pnl, exit=exit_ms or "", w0=w0, w1=w1,
                         day=day_of(anchor)))

    for w, base, lo, hi, d in runs():
        lv = levels(d)
        for r in csv.DictReader(open(f"{d}/short-trades.csv")):
            day = day_of(base + int(r["entry_ms"]))
            if not (lo <= day <= hi) or (w == "fwd" and day > "2026-12-03" and r["kind"] == "forced"):
                continue
            net = float(r["net"]) * 5
            add("trade", "engine", w, r["sym"], base + int(r["sig_ms"]), lv[(r["sym"], int(r["sig_ms"]))] / 1e8, outcome(r["kind"], net), r["kind"],
                round(net, 4), base + int(r["exit_ms"]))
    for w, base, lo, hi, d in runs():
        for r in csv.DictReader(open(f"{d}/short-entryrej.csv")):
            t = base + int(r["sig_ms"])
            if lo <= day_of(t) <= hi:
                add("nofill", "engine", w, r["sym"], t, "", "nofill", r["why"], "", None)
    bt0 = ms(json.load(open(f"{BOT}/run-env.json"))["env"]["P42_T0"])
    bd = f"{BOT}/f190c"
    blv = levels(bd)
    for r in csv.DictReader(open(f"{bd}/short-trades.csv")):
        if day_of(bt0 + int(r["entry_ms"])) < "2026-11-25":
            continue
        net = float(r["net"]) * 5
        add("trade", "bot", "bot", r["sym"], bt0 + int(r["sig_ms"]), blv[(r["sym"], int(r["sig_ms"]))] / 1e8, outcome(r["kind"], net), r["kind"],
            round(net, 4), bt0 + int(r["exit_ms"]))
    for r in csv.DictReader(open(f"{bd}/short-entryrej.csv")):
        t = bt0 + int(r["sig_ms"])
        if day_of(t) >= "2026-11-25":
            add("nofill", "bot", "bot", r["sym"], t, "", "nofill", r["why"], "", None)
    for r in csv.DictReader(open(EV927)):
        if r["ev"] == "touch":
            add("touch", r["src"], r["w"], r["sym"], int(r["t_ms"]), float(r["L"]), "touch", "touch", "", None)
    late = [r for r in rows if r["w1"] > now - 2 * 3_600_000]
    rows = sorted((r for r in rows if r["w1"] <= now - 2 * 3_600_000), key=lambda r: (r["sym"], r["anchor"]))
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, COLS)
        wr.writeheader()
        wr.writerows(rows)
    c = {}
    for r in rows:
        c[(r["ev"], r["src"], r["out"])] = c.get((r["ev"], r["src"], r["out"]), 0) + 1
    print(f"setups {len(rows)} (skipped, window not yet published: {len(late)}); " + ", ".join(f"{'/'.join(k)} {v}" for k, v in sorted(c.items())))
    print(f"windows > 60 min after anchor: {sum(1 for r in rows if r['w1'] > r['anchor'] + POST)}; longest {max((r['w1'] - r['anchor']) / 60_000 for r in rows):.1f} min")


if __name__ == "__main__":
    main(*sys.argv[1:])
