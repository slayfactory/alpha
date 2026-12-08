"""TK-965 interim table of a running RL run (critic-allowed peek): per seed + seed mean, RL next to PLACEBO, immortal stream up to the
common clock: $ to date, trades, win rate, deaths, stops n·$, forced (liquidation / death) n·$, small losses n·$, max losses in a row,
fills by kind n·$; HOLD over the same window. Read-only. Usage: tk965_interim.py <out_dir> <stream_dir> --seeds 966,967,968,969
"""
import argparse
import glob
import os
import sys
from datetime import datetime, timezone

import numpy as np
import pyarrow.parquet as pq

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from tk965_rl_report import build_trades, read_cols, read_fills, streak  # noqa: E402

KINDS = ["market", "limit", "stop", "take", "liquidation", "death", "funding"]


def utc(ns):
    return datetime.fromtimestamp(ns / 1e9, timezone.utc).strftime("%d.%m %H:%M")


def arm(path, clock):
    F = read_fills(os.path.join(path, "stream_fills.csv"))
    keep = [i for i, t in enumerate(F["t"]) if t <= clock]
    G = {k: (np.asarray(v)[keep] if hasattr(v, "__len__") and len(v) == len(F["t"]) else v) for k, v in F.items()}
    trades, _ = build_trades(G)
    closed = [t for t in trades if t["kinds"][-1] != "open"]
    pn = np.array([t["pnl"] for t in closed]) if closed else np.zeros(0)
    cls = [t["cls"] for t in closed]

    def part(c):
        s = [t["pnl"] for t in closed if t["cls"] == c]
        return len(s), float(sum(s))

    by_kind = {k: (int((G["kind"] == k).sum()), float(G["pnl"][G["kind"] == k].sum())) for k in KINDS}
    ls = read_cols(os.path.join(path, "live_stats.csv"))
    j = int(np.searchsorted(ls["t_ns"], clock, side="right")) - 1
    return {
        "usd": float(pn.sum()), "marked": float(ls["stream_marked"][j]) if j >= 0 else float("nan"),
        "deaths": int(ls["stream_deaths"][j]) if j >= 0 else 0,
        "n": len(closed), "wr": 100.0 * (pn > 0).mean() if len(pn) else float("nan"),
        "win": part("win"), "stop": part("stop"), "forced": part("forced"), "small": part("small"),
        "max_loss_row": streak([p <= 0 for p in pn]), "max_stop_row": streak([c == "stop" for c in cls]),
        "kinds": by_kind,
    }


def last_trade_px(stream, t):
    hour = datetime.fromtimestamp(t / 1e9, timezone.utc).strftime("%Y-%m-%d-%H")
    for f in sorted(glob.glob(os.path.join(stream, "*.parquet"))):
        if os.path.basename(f)[:13] > hour:
            break
        last = f
    for f in [last]:
        tb = pq.read_table(f, columns=["ex_ns", "kind", "px_e8", "qty_e8"]).to_pandas()
        tb = tb[(tb.kind == 2) & (tb.px_e8 > 0) & (tb.qty_e8 > 0) & (tb.ex_ns <= t)]
        if len(tb):
            return float(tb.px_e8.iloc[-1])
    return float("nan")


def first_trade_px(stream, t):
    hour = datetime.fromtimestamp(t / 1e9, timezone.utc).strftime("%Y-%m-%d-%H")
    tb = pq.read_table(os.path.join(stream, hour + ".parquet"), columns=["ex_ns", "kind", "px_e8", "qty_e8"]).to_pandas()
    tb = tb[(tb.kind == 2) & (tb.px_e8 > 0) & (tb.qty_e8 > 0) & (tb.ex_ns >= t)]
    return float(tb.px_e8.iloc[0])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("stream")
    ap.add_argument("--seeds", default="966,967,968,969")
    ap.add_argument("--w0", default="2026-11-28T22:00")
    a = ap.parse_args()
    seeds = [int(s) for s in a.seeds.split(",")]
    clocks = []
    for pre in ("rl", "pl"):
        for s in seeds:
            ls = read_cols(os.path.join(a.out, f"{pre}_{s}", "live_stats.csv"))
            clocks.append(int(ls["t_ns"][-1]))
    clock = min(clocks)
    w0 = int(datetime.strptime(a.w0, "%Y-%m-%dT%H:%M").replace(tzinfo=timezone.utc).timestamp() * 1e9)
    R = {(pre, s): arm(os.path.join(a.out, f"{pre}_{s}"), clock) for pre in ("rl", "pl") for s in seeds}
    p0, p1 = first_trade_px(a.stream, w0), last_trade_px(a.stream, clock)
    hold = 1500.0 * (p1 / p0 - 1.0) - 2 * 1500.0 * 3.15e-4
    print(f"INTERIM, NOT A VERDICT. Immortal stream W start {utc(w0)} -> {utc(clock)} UTC (common clock of all arms); seed 965 excluded (void).")
    print(f"HOLD same window: 1 unit $1,500 long, price {p0/1e8:.5f} -> {p1/1e8:.5f}, ${hold:+,.0f} (no death rule, fees in)")
    hdr = ["arm", "$ closed", "marked eq", "trades", "WR %", "deaths", "wins n·$", "stops n·$", "forced n·$", "small n·$", "max loss row", "max stop row"]
    print(" | ".join(hdr))

    def row(name, m):
        f = lambda x: f"{x[0]}·{x[1]:+,.0f}"
        return [name, f"{m['usd']:+,.0f}", f"{m['marked']:+,.0f}", str(m["n"]), f"{m['wr']:.1f}", str(m["deaths"]), f(m["win"]), f(m["stop"]),
                f(m["forced"]), f(m["small"]), str(m["max_loss_row"]), str(m["max_stop_row"])]

    for pre in ("rl", "pl"):
        for s in seeds:
            print(" | ".join(row(f"{pre}_{s}", R[(pre, s)])))
        ms = [R[(pre, s)] for s in seeds]
        mean = {k: float(np.mean([m[k] for m in ms])) for k in ("usd", "marked", "n", "wr", "deaths", "max_loss_row", "max_stop_row")}
        for k in ("win", "stop", "forced", "small"):
            mean[k] = (float(np.mean([m[k][0] for m in ms])), float(np.mean([m[k][1] for m in ms])))
        print(" | ".join([f"{pre} MEAN", f"{mean['usd']:+,.0f}", f"{mean['marked']:+,.0f}", f"{mean['n']:.0f}", f"{mean['wr']:.1f}",
                          f"{mean['deaths']:.1f}"] + [f"{mean[k][0]:.0f}·{mean[k][1]:+,.0f}" for k in ("win", "stop", "forced", "small")]
                         + [f"{mean['max_loss_row']:.1f}", f"{mean['max_stop_row']:.1f}"]))
    print("fills by kind n·$ (sum of fill pnl, seed mean): ")
    for pre in ("rl", "pl"):
        ms = [R[(pre, s)]["kinds"] for s in seeds]
        print(pre, " ".join(f"{k} {np.mean([m[k][0] for m in ms]):.0f}·{np.mean([m[k][1] for m in ms]):+,.0f}" for k in KINDS))


if __name__ == "__main__":
    main()
