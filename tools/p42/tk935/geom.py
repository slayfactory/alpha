#!/usr/bin/env python3
"""TK-935: the engine geometry of every K5N trade (cell c5n) — entry fill E, the stop placed at entry, the first take, the level L.

  python3 geom.py <out.csv>

Trades and orders: the same run dirs as TK-906 `causes.py` (2025 /data/tk904/run/hist/<w>/c5n, 2026 /data/tk903/gate/{hist/<w>,fwd}/c5n),
owned entry days only. Key = (sym, signal abs ms) = the TK-927 / TK-930 event key `t_in`.
"""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
from causes import W25, W26, ms, day_of  # noqa: E402

S_PM = 2500  # ExitCfg s_pm of c5n: the hard stop = E · (1 + 2,5 %) (checked on the runs with orders)


def main(out):
    rows = {}
    for year, wins, root in (("2025", W25, "/data/tk904/run"), ("2026", W26, "/data/tk903/gate")):
        for w, t0, lo, hi in wins:
            base = ms(t0)
            d = f"{root}/fwd/c5n" if w == "fwd" else f"{root}/hist/{w}/c5n"
            lvl = {(r["sym"], int(r["sig_ms"])): int(r["px_e8"]) for r in csv.DictReader(open(f"{d}/short-setup.csv")) if r["role"] == "level"}
            od = {}
            for r in (csv.DictReader(open(f"{d}/short-orders.csv")) if os.path.exists(f"{d}/short-orders.csv") else []):
                k = (r["sym"], int(r["sig_ms"]))
                x = od.setdefault(k, {})
                if r["role"] == "e1" and r["event"] == "fill":
                    x["E"] = int(r["px_e8"]) / 1e8
                elif r["role"] == "stop" and r["event"] == "place" and "stop" not in x:
                    x["stop"] = int(r["px_e8"]) / 1e8
                elif r["role"] == "take1" and r["event"] == "place" and "take" not in x:
                    x["take"] = int(r["px_e8"]) / 1e8
                elif r["event"] == "fill" and r["role"] in ("stop", "rt") or r["role"].startswith("take") and r["event"] == "fill":
                    x["exit_ms"] = base + int(r["ms"])
                    x["exit_px"] = int(r["px_e8"]) / 1e8
            for r in csv.DictReader(open(f"{d}/short-trades.csv")):
                ent = base + int(r["entry_ms"])
                if not (lo <= day_of(ent) <= hi):
                    continue
                k = (r["sym"], int(r["sig_ms"]))
                x = od.get(k, {})
                e = int(r["entry_px_e8"]) / 1e8
                rows[(r["sym"], base + k[1])] = dict(sym=r["sym"], t_in=base + k[1], L=lvl[k] / 1e8 if k in lvl else "", E=x.get("E", e),
                                                      stop=x.get("stop", e * (1 + S_PM / 1e5)), take=x.get("take", ""), orders=int(bool(x)), exit_ms=base + int(r["exit_ms"]), exit_px=x.get("exit_px", ""), kind=r["kind"])
    # runs without short-orders.csv (2026): the first take at the median take1 / E of the runs that kept orders
    ratio = sorted(r["take"] / r["E"] for r in rows.values() if r["take"] != "")
    med = ratio[len(ratio) // 2]
    for r in rows.values():
        if r["take"] == "":
            r["take"] = r["E"] * med
    print(f"take1 / E median {med:.5f} over {len(ratio)} trades with orders")
    with open(out, "w", newline="") as fo:
        w = csv.DictWriter(fo, ["sym", "t_in", "L", "E", "stop", "take", "orders", "exit_ms", "exit_px", "kind"])
        w.writeheader()
        w.writerows(rows.values())
    print(f"{len(rows)} trades")


if __name__ == "__main__":
    main(sys.argv[1])
