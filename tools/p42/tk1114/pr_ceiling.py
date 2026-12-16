#!/usr/bin/env python3
"""TK-1114 part P: the counted ceiling of the rules on past trades (record `docs/research/reviews/tk1112-turbo-critic-next-2026-12-15.md` §1b, «a count on the stored engine lists, no engine»).

usage: pr_ceiling.py <tables root> <xref root> <cell> [--entry x_e25_cn] [--out <file>]

Reads the engine's stored per-trade file of a cell for every window (`<xref root>/<window>/<entry id>/xref-<cell>.csv`), takes the owned trades, runs the first-come pass (sorted by (entry, coin), a
candidate enters when the last counted trade has exited) and counts, on the trades it counts, how many ENTER (their signal falls) within 60 / 120 / 240 minutes after the exit of the latest counted
minus (net below 0, any kind) and of the latest counted stop, on any coin and on the same coin; and how many follow N = 1, 2, 3 losses in a row. Only counts — the reach of a rule at first order on
the base list, an upper bound for what `ln` / `cd` can act on at that setting (a skip frees the place, so the list after the first skip is another list, and a rule can touch a trade this count
does not hold). No money is printed: the count orders the work and cuts nothing."""
import csv
import datetime as dt
import glob
import json
import os
import sys

UTC = dt.timezone.utc
DAY0, LAST, HI = dt.date(2025, 8, 1), dt.date(2026, 11, 13), dt.date(2026, 12, 10)


def day_of(ms):
    return dt.datetime.fromtimestamp(ms / 1000, UTC).date()


def bucket(ms):
    d = day_of(ms)
    if d < DAY0 or d > HI:
        return None
    return 16 if d > LAST else (d.year - 2025) * 12 + d.month - 8


def main():
    a = sys.argv[1:]
    entry = "x_e25_cn"
    out_path = None
    if "--entry" in a:
        i = a.index("--entry")
        entry = a[i + 1]
        del a[i : i + 2]
    if "--out" in a:
        i = a.index("--out")
        out_path = a[i + 1]
        del a[i : i + 2]
    tables, xref, cell = a[:3]
    wins = []
    for d in glob.glob(os.path.join(tables, "*", entry, "xtable.json")):
        j = json.load(open(d, encoding="utf-8"))
        wins.append((j["own_lo"], j["window"], j["t0_epoch_ms"], j["own_hi"], j.get("syms") or []))
    wins.sort()
    trades = []
    for lo, w, t0, hi, syms in wins:
        idx = {s: i for i, s in enumerate(syms)}
        p = os.path.join(xref, w, entry, f"xref-{cell}.csv")
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p, newline="", encoding="utf-8")):
            ent = t0 + int(r["entry_ms"])
            if not (lo <= day_of(ent).isoformat() <= hi):
                continue
            b = bucket(ent)
            if b is None:
                continue
            trades.append(dict(w=w, sym=r["sym"], si=idx.get(r["sym"], 0), sig=t0 + int(r["sig_ms"]), ent=ent, ext=t0 + int(r["exit_ms"]), stop=r["kind"] == "stop", loss=float(r["net"]) < 0.0, b=b))
    # one first-come pass over all windows in the order of their first owned day (the grid's order)
    by_w = {}
    for t in trades:
        by_w.setdefault(t["w"], []).append(t)
    counted = []
    busy = None
    for lo, w, *_ in wins:
        for t in sorted(by_w.get(w, []), key=lambda x: (x["ent"], x["si"])):
            if busy is None or t["ent"] >= busy:
                busy = t["ext"]
                counted.append(t)
    n16 = sum(1 for t in counted if t["b"] < 16)
    lines = [f"cell {cell}: {len(counted)} counted trades over {len(wins)} windows, {n16} in the 16 monthly buckets, {len(counted) - n16} in the 17th (the base row of TK-1108: 615 / 528 and +21 / +17)"]
    kinds = [("minus, any coin", False, False), ("minus, same coin", False, True), ("stop, any coin", True, False), ("stop, same coin", True, True)]
    for label, only_stop, same in kinds:
        row = []
        for wmin in (60, 120, 240):
            n = n16c = 0
            for i, t in enumerate(counted):
                # the latest counted trade of the kind that had exited by the signal
                for j in range(i - 1, -1, -1):
                    p = counted[j]
                    if p["ext"] > t["sig"]:
                        continue
                    if same and p["sym"] != t["sym"]:
                        continue
                    if (p["stop"] if only_stop else p["loss"]):
                        if t["sig"] - p["ext"] < wmin * 60_000:
                            n += 1
                            n16c += t["b"] < 16
                        break
            row.append(f"{wmin} min: {n16c} of {n16} ({n} of {len(counted)})")
        lines.append(f"enter after the exit of the latest {label}: " + "; ".join(row))
    for N in (1, 2, 3):
        n = n16c = 0
        for i, t in enumerate(counted):
            series = 0
            for j in range(i - 1, -1, -1):
                p = counted[j]
                if p["ext"] > t["sig"]:
                    continue
                if not p["loss"]:
                    break
                series += 1
            if series >= N:
                n += 1
                n16c += t["b"] < 16
        lines.append(f"enter with {N} or more losses in a row behind them (ln = {N}, before the first skip): {n16c} of {n16} ({n} of {len(counted)})")
    text = "\n".join(lines)
    print(text)
    if out_path:
        open(out_path, "w", encoding="utf-8").write(text + "\n")


if __name__ == "__main__":
    main()
