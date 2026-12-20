#!/usr/bin/env python3
"""TK-1125 retune: a SYNTHETIC account book in the exact format of `book-schema.md` (v1), for the end-to-end run of `alpha-wick retune-report`.

Nothing here is a number of the run: the daily net $ are random draws (seeded), the other columns are derived from them or drawn. It exists to prove that the reducer
reads the driver's columns by name and survives a full-width book. Glue only; the reducer is Rust (`src/wickwalk/retune*.rs`).

  python tools/p42/tk1125/retune/synth_book.py --axes axes.tsv --out DIR [--parts 8] [--seed 7]

writes three stage directories (`s1/`, `s1b/`, `s2/`) each with `cells.tsv` + `book.tsv` and prints the `alpha-wick retune-report` command line.
`axes.tsv` is the run executor's table of the 20 axes (read, never copied).
"""
import argparse
import math
import os
import random

BLOCKS = [("2026-10", 31), ("2026-11", 30), ("2026-12", 18)]
D0 = 10000.0
BOOK_COLS = (
    "cell part block days n_pos n_fills coins net net_pct30 dd dd_pct n_win usd_win n_loss usd_loss avg_win avg_loss rr wr best worst loss_run sharpe "
    "perehai perehai_open recov recov_open best_coin no_best no_top3 best_day no_best_day peak_open mean_open p99_open p99_inmkt inmkt net_per_k "
    "net_bps_fill max_lots max_lots_coin n_end end_net n_netted netted_net n_ov fp_in fp_all daily"
).split()
COINS = ["BTCUSDT", "ETHUSDT", "SOLUSDT", "DOGEUSDT", "XRPUSDT", "ADAUSDT"]


def read_axes(path):
    axes, levels = [], {}
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line or line.startswith("#"):
            continue
        parts = line.split("\t")
        if parts[0] in ("seed_entry", "seed_filter", "n_entry", "n_filter", "phases_stage1", "axis"):
            continue
        axes.append(parts[0])
        levels[parts[0]] = parts[2].split(",")
    return axes, levels


def f(x, nd=4):
    return "nan" if x is None or (isinstance(x, float) and math.isnan(x)) else f"{x:.{nd}f}"


def perehai(daily):
    cum = high = 0.0
    at, best = -1, 0
    for i, d in enumerate(daily):
        cum += d
        if cum > high:
            best = max(best, i - at)
            high, at = cum, i
    tail = len(daily) - 1 - at
    return max(best, tail), int(tail > best)


def recovery(daily):
    cum = high = deepest = 0.0
    trough, high_at = -1, 0.0
    for i, d in enumerate(daily):
        cum += d
        high = max(high, cum)
        if high - cum > deepest:
            deepest, trough, high_at = high - cum, i, high
    if trough < 0:
        return 0, 0
    cum = 0.0
    for i, d in enumerate(daily):
        cum += d
        if i > trough and cum > high_at:
            return i - trough, 0
    return len(daily) - 1 - trough, 1


def block_row(rng, cell, part, block, days, mu_day, fp_in):
    daily = [round(rng.gauss(mu_day, abs(mu_day) * 2.5 + 6.0), 4) for _ in range(days)]
    net = round(sum(daily), 4)
    n_pos = rng.randint(95, 210) * days // 30
    n_win = int(n_pos * rng.uniform(0.45, 0.7))
    n_loss = n_pos - n_win
    usd_loss = -abs(rng.uniform(1.2, 2.5) * (abs(net) + 150.0))
    usd_win = round(net - usd_loss, 4)
    usd_loss = round(usd_loss, 4)
    avg_win, avg_loss = usd_win / max(n_win, 1), usd_loss / max(n_loss, 1)
    mean = sum(daily) / days
    sd = math.sqrt(sum((x - mean) ** 2 for x in daily) / (days - 1)) if days > 1 else 0.0
    sharpe = mean / sd * math.sqrt(365) if sd > 0 else float("nan")
    ph, ph_open = perehai(daily)
    rc, rc_open = recovery(daily)
    dd = abs(min(0.0, min(daily))) + rng.uniform(40, 400)
    mean_open = rng.uniform(900, 4200)
    peak = min(9000.0, mean_open * rng.uniform(1.6, 3.0))
    fills = n_pos * 2
    n_end = int(fills * rng.uniform(0, 0.03))
    n_netted = int(fills * rng.uniform(0, 0.04))
    best_coin_net = abs(net) * rng.uniform(0.15, 0.4)
    top3 = best_coin_net * rng.uniform(1.6, 2.2)
    best_day = max(daily)
    row = {
        "cell": cell, "part": part, "block": block, "days": days, "n_pos": n_pos, "n_fills": fills, "coins": rng.randint(8, 40),
        "net": net, "net_pct30": 100 * net * 30 / days / D0, "dd": dd, "dd_pct": 100 * dd / D0,
        "n_win": n_win, "usd_win": usd_win, "n_loss": n_loss, "usd_loss": usd_loss, "avg_win": avg_win, "avg_loss": avg_loss,
        "rr": avg_win / -avg_loss if avg_loss < 0 else float("nan"), "wr": 100 * n_win / n_pos,
        "best": rng.uniform(20, 90), "worst": -rng.uniform(30, 160), "loss_run": rng.randint(4, 14), "sharpe": sharpe,
        "perehai": ph, "perehai_open": ph_open, "recov": rc, "recov_open": rc_open,
        "best_coin": rng.choice(COINS), "no_best": net - best_coin_net, "no_top3": net - top3, "best_day": best_day, "no_best_day": net - best_day,
        "peak_open": peak, "mean_open": mean_open, "p99_open": mean_open * rng.uniform(1.4, 2.4), "p99_inmkt": mean_open * rng.uniform(1.2, 2.0),
        "inmkt": rng.uniform(0.35, 0.8), "net_per_k": net / (mean_open / 1000), "net_bps_fill": 1e4 * net / (500 * fills),
        "max_lots": rng.randint(1, 8), "max_lots_coin": rng.choice(COINS), "n_end": n_end, "end_net": rng.uniform(-30, 30),
        "n_netted": n_netted, "netted_net": rng.uniform(-30, 30), "n_ov": int(fills * rng.uniform(0, 0.015)),
        "fp_in": fp_in, "fp_all": f"{rng.getrandbits(64):016x}", "daily": ",".join(f"{x:.4f}" for x in daily),
    }
    return "\t".join(
        row[c] if isinstance(row[c], str) else (f(row[c], 6) if isinstance(row[c], float) else str(row[c])) for c in BOOK_COLS
    )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--axes", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--parts", type=int, default=8)
    ap.add_argument("--seed", type=int, default=7)
    a = ap.parse_args()
    rng = random.Random(a.seed)
    axes, levels = read_axes(a.axes)
    parts = [str(125 * i) for i in range(a.parts)]
    phases = ",".join(parts)
    cols = ["cell", "group", "base", "canon", "ep", "fpt"] + [p + ax for ax in axes for p in ("L_", "V_")]

    def cell_line(cid, group, base, canon, ep, fpt, lv, vals):
        out = [str(cid), group, base, canon, str(ep), str(fpt)]
        for ax in axes:
            out += [str(lv.get(ax, -1)), vals.get(ax, "")]
        return "\t".join(out)

    def base_of(kind, k):
        return ("r3:0.33:2:1:1" if kind == "r3" else "r2:10:p15:a0.33@1") + f";np=1;kg={levels['K1'][k]}"

    stages = {"s1": [], "s1b": [], "s2": []}
    books = {"s1": [], "s1b": [], "s2": []}

    def emit(stage, cid, mu):
        # the same fill-set fingerprint for every part of a cell, a different one per block
        for blk, days in BLOCKS:
            fp = f"{rng.getrandbits(64):016x}"
            for p in parts:
                books[stage].append(block_row(rng, cid, p, blk, days, mu * rng.uniform(0.8, 1.2), fp))

    # stage 1: three controls and 3 entry points x 4 filter points
    centre_lv = {}
    for i, (kind, mu) in enumerate([("r3", 9.0), ("r2", 8.0), ("r2", 11.0)]):
        cid = 900 + i
        lv = {"B0": 0 if kind == "r3" else 1}
        stages["s1"].append(cell_line(cid, "ctrl", base_of(kind, 2), f"ctrl{i}", -1, -1, lv, {"B0": kind}))
        emit("s1", cid, mu)
    for ep in range(3):
        for fpt in range(4):
            cid = ep * 4 + fpt
            kind = "r3" if ep == 0 else "r2"
            lv = {"B0": 0 if kind == "r3" else 1}
            for ax in axes:
                if ax == "B0":
                    continue
                if kind == "r3" and ax in ("E1", "E2", "E4"):
                    lv[ax] = -1
                else:
                    lv[ax] = (ep * 3 + fpt * 2 + len(ax)) % len(levels[ax])
            vals = {ax: levels[ax][v] for ax, v in lv.items() if v >= 0 and ax != "B0"}
            vals["B0"] = kind
            stages["s1"].append(cell_line(cid, "s1", base_of(kind, lv["K1"]), f"s1-{cid}", ep, fpt, lv, vals))
            centre_lv[cid] = (kind, lv)
            emit("s1", cid, 3.0 + 2.0 * ep + fpt)
    # stage 1b: profiles of the centre cell 5 (R2) over three axes, the other levels
    kind, clv = centre_lv[5]
    pid = 0
    for ax in ("E7", "E9", "K3"):
        for L in range(len(levels[ax])):
            if L == clv[ax]:
                continue
            lv = dict(clv)
            lv[ax] = L
            vals = {x: levels[x][v] for x, v in lv.items() if v >= 0 and x != "B0"}
            vals["B0"] = kind
            stages["s1b"].append(cell_line(pid, "prof:s1:5", base_of(kind, lv["K1"]), f"prof-{pid}", -1, -1, lv, vals))
            emit("s1b", pid, 6.0)
            pid += 1
    # stage 2: region A of the centre cell 5, three axes (E7, E9, K1) on 5 fine points each (the level index stays that of the nearest stage-1 level)
    fine = {"E7": [7, 8, 9, 10, 11], "E9": [10, 12, 14, 16, 18], "K1": [0.03, 0.04, 0.05, 0.06, 0.07]}
    cid = 0
    for i in range(5):
        for j in range(5):
            for k in range(5):
                lv = dict(clv)
                vals = {x: levels[x][v] for x, v in lv.items() if v >= 0 and x != "B0"}
                vals["B0"] = kind
                vals["E7"], vals["E9"], vals["K1"] = str(fine["E7"][i]), str(fine["E9"][j]), str(fine["K1"][k])
                stages["s2"].append(cell_line(cid, "s2:A", base_of(kind, lv["K1"]), f"s2-{cid}", -1, -1, lv, vals))
                emit("s2", cid, 6.5 - abs(i - 2) - abs(j - 2) * 0.5 + k * 0.3)
                cid += 1
    cmds = []
    for st in ("s1", "s1b", "s2"):
        d = os.path.join(a.out, st)
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "cells.tsv"), "w", encoding="utf-8") as fh:
            fh.write("\t".join(cols) + "\n" + "\n".join(stages[st]) + "\n")
        with open(os.path.join(d, "book.tsv"), "w", encoding="utf-8") as fh:
            fh.write(f"# d0={int(D0)} blocks={','.join(b for b, _ in BLOCKS)} phases={phases} stage={st}\n")
            fh.write("\t".join(BOOK_COLS) + "\n" + "\n".join(books[st]) + "\n")
        cmds.append(d)
    n_rows = sum(len(v) for v in books.values())
    print(f"cells {sum(len(v) for v in stages.values())}, book rows {n_rows} ({a.parts} parts x 3 blocks)")
    print(
        "alpha-wick retune-report --cells " + ",".join(d + "/cells.tsv" for d in cmds) + " --book " + ",".join(d + "/book.tsv" for d in cmds)
        + " --live s1:900,s1:901 --tune 2026-10-01..2026-12-18 --d0 10000 --out " + os.path.join(a.out, "report")
    )


if __name__ == "__main__":
    main()
