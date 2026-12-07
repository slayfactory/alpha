#!/usr/bin/env python3
"""TK-933 books summary (PS-1204): python3 books_report.py <books.csv> <out.md>

Gate B: the replayed spot BBO at t_w − 5 s contains the last spot trade (± 1 bp) — the warm spot book is aligned.
Counts wall hit / emptiness / neither by window (PRE / XT) × line; bid share of both books at t_w − 5 s by line; the stop and wall-hit rows.
"""
import collections
import csv
import datetime as dt
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..", "tk911")))
sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..", "tk908")))
sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..")))
import tick as TK  # noqa: E402


def fl(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return float("nan")


def main(inp, out):
    rows = list(csv.DictReader(open(inp)))
    L = []
    P = L.append
    ok = [r for r in rows if r.get("status") == "ok"]
    # gate B
    g = n = 0
    for r in ok:
        x = TK.Tape("spot", r["spot"]).span(int(r["t_w"]) - 3_600_000, int(r["t_w"]) - 5000)
        bb, ba = fl(r.get("s_w_pre_best_bid")), fl(r.get("s_w_pre_best_ask"))
        if x is None or not len(x[0]) or bb != bb or ba != ba:
            continue
        px = float(x[1][-1]) / 1e8
        n += 1
        g += bb * (1 - 1e-4) <= px <= ba * (1 + 1e-4)
    P("## TK-933 books (PS-1204) — spot + futures full L2 at the spot tick закол (t_w = the lowest spot trade of the episode)")
    P("")
    P(f"Events {len(rows)}, with all book hours {len(ok)}. **Gate B:** spot replay BBO at t_w − 5 s contains the last spot trade (± 1 bp) in {g} / {n}.")
    P("Wall hit = a spot bid wall (≥ 3 × the band mean and ≥ 10 % of the 1 % band) at t_w − 5 s priced in [wick low − 5 bp, L_s]; emptiness = no bid wall and bid share < 0,4.")
    P("")
    P("| window · line | n | wall hit | emptiness | neither | spot bid share t_w − 5 s (values) | futures bid share > 0,5 |")
    P("|---|---|---|---|---|---|---|")
    by = collections.defaultdict(list)
    for r in ok:
        by[(r["kind"], r["line"])].append(r)
        by[("all", r["line"])].append(r)
    for w in ("PRE", "XT", "all"):
        for ln in ("stop", "minus", "win"):
            h = by[(w, ln)]
            if not h:
                continue
            wh = sum(r["wall_hit"] == "1" for r in h)
            em = sum(r["empty"] == "1" for r in h)
            sh = sorted(fl(r["s_w_pre_imb"]) for r in h if fl(r["s_w_pre_imb"]) == fl(r["s_w_pre_imb"]))
            fb = sum(fl(r["f_w_pre_imb"]) > 0.5 for r in h)
            shs = ", ".join(f"{v:.2f}" for v in sh) if len(sh) <= 8 else f"{len(sh)} values, share < 0,4: {sum(v < 0.4 for v in sh)}, > 0,6: {sum(v > 0.6 for v in sh)}"
            P(f"| {w} · {ln} | {len(h)} | {wh} | {em} | {len(h) - wh - em} | {shs} | {fb} / {len(h)} |")
    P("")
    P("### Rows: every big stop, every wall hit, every emptiness (UTC)")
    P("")
    P("| window | coin | signal | t_w (UTC) | line | $ | wick low vs L_s bp | wall bp · $ | spot bid share | futures bid share | status |")
    P("|---|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted(ok, key=lambda r: r["sig_utc"]):
        if not (r["line"] == "stop" or r["wall_hit"] == "1" or r["empty"] == "1"):
            continue
        tw = dt.datetime.fromtimestamp(int(r["t_w"]) / 1000, dt.timezone.utc).strftime("%Y-%m-%d %H:%M:%S.%f")[:-3]
        lo = (fl(r["wick_low"]) / fl(r["Ls"]) - 1) * 1e4
        tag = "wall" if r["wall_hit"] == "1" else "empty" if r["empty"] == "1" else "neither"
        P(f"| {r['kind']} | {r['sym']} | {r['sig_utc']} | {tw} | {r['line']} | {fl(r['usd']):+.1f} | {lo:+.1f} | "
          f"{r['wall_hit_px_bp'] or '–'} · {r['wall_hit_usd'] or '–'} | {fl(r['s_w_pre_imb']):.2f} | {fl(r['f_w_pre_imb']):.2f} | {tag} |")
    miss = [r for r in rows if r.get("status") != "ok"]
    if miss:
        P("")
        P("Not ok: " + "; ".join(f"{r['kind']} {r['sym']} {r['sig_utc']} {r.get('status')}" for r in miss))
    open(out, "w").write("\n".join(L) + "\n")
    print("books report ok", len(rows), "gate", g, n)


if __name__ == "__main__":
    main(*sys.argv[1:])
