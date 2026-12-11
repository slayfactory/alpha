#!/usr/bin/env python3
"""TK-997 count 4 (PS-1365 § 4): a resting bid wall within 10 bps under the level at OUR fill, on the stored TK-955 book windows (`/box/alpha/chft/tk955/win`, audited in TK-986).

  python3 p4_wall.py /data/tk991/tape75 /data/tk990/out/pop.jsonl /data/tk997/p4.json      (srv; tools/p42/tk955 on the path: TK955_CODE; pyarrow)

Coverage first (printed before any outcome is joined). Wall (primary): ONE bid level with price in [L (1 - 10 bps), L], price x qty >= 12 500 $, still resting 10 s earlier (same price holds >= 50 % of its quantity at ent - 10 s).
Alternative (E9 of PS-1347, beside): max bid notional between L and the best bid / median bid notional >= 5. Money: stored `pnl` is $ on a 2 500 $ position (stored pnl = 5 x book pnl), so % of the deposit = pnl / 25 (fixed after the TK-997 critic: it was / 5, every Σ % and pp a month 5 times too big). Book = the replayed window view (±1,5 % of the mid), messages with t < the entry ms. Usable = both moments after the verified replay start and outside every unverified span.
"""
import csv
import json
import math
import os
import sys
from collections import Counter, defaultdict

import numpy as np

sys.path.insert(0, os.environ.get("TK955_CODE", "/data/tk997/code/tk955"))
import window as WN  # noqa: E402

ROOT = "/box/alpha/chft/tk955/win"
DAYS = {"2025": 153.0, "2026": 317.0}
MON = 30.44
CLS = ("stop", "small", "win")
WALL_USD, BAND, AGE_MS = 12_500.0, 10e-4, 10_000


def wilson(k, n, z=1.96):
    if n == 0:
        return (float("nan"), float("nan"))
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return (c - h, c + h)


def binom_sf(k, n, p):
    return sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(k, n + 1))


def usable(m, t0, t1):
    c = m["cov"]
    w0 = int(m["w0"])
    if t0 < w0 + int(c.get("replay_start_rel_w0") or 0) or t1 > int(m["w1"]):
        return False
    for a, b in c.get("unverified_spans_rel_w0") or []:
        if w0 + a <= t1 and w0 + b >= t0:
            return False
    return True


def main(tape, pop, outp):
    metas = {}
    for ln in open(f"{tape}/meta.jsonl", encoding="utf-8"):
        m = json.loads(ln)
        metas[m["id"]] = m
    lvl = {}
    for ln in open(pop):
        r = json.loads(ln)
        lvl[f"{r['sym']}-{r['sig']}"] = r["L"] / 1e8
    wins = defaultdict(list)
    for ln in open(f"{ROOT}/meta.jsonl"):
        w = json.loads(ln)
        if w.get("status") == "ok":
            wins[w["sym"]].append(w)
    res = []
    for tid, m in metas.items():
        if m.get("n", 0) == 0:
            continue
        sym, ent = m["sym"], int(m["ent"])
        row = dict(id=tid, cl=m["cl"], day=m["day"], line=m.get("line"), pnl=float(m["pnl"]), cov="none", L=lvl.get(tid))
        cand = [w for w in wins.get(sym, []) if int(w["w0"]) <= ent <= int(w["w1"])]
        row["windows"] = len(cand)
        ok = [w for w in cand if usable(w, ent - AGE_MS, ent)]
        if cand and not ok:
            row["cov"] = "unverified"
        if ok and row["L"]:
            w = ok[0]
            try:
                W = WN.Window(ROOT, w)
                (_, bids0, _), (_, bids1, _) = W.book_at([ent - AGE_MS, ent])
            except Exception as e:      # noqa: BLE001
                row["cov"] = "error:" + type(e).__name__
                res.append(row)
                continue
            L = row["L"]
            lo = L * (1 - BAND)
            w1 = [p for p, q in bids1.items() if lo <= p <= L and p * q >= WALL_USD and bids0.get(p, 0.0) >= 0.5 * q]
            nots = np.array([p * q for p, q in bids1.items()]) if bids1 else np.array([])
            btw = [p * q for p, q in bids1.items() if p >= L]
            row.update(cov="ok", wall=bool(w1), wall_usd=max((p * bids1[p] for p in w1), default=0.0), alt=bool(len(nots) and btw and np.median(nots) > 0 and max(btw) / np.median(nots) >= 5.0), nbid=len(bids1))
        res.append(row)
        if len(res) % 100 == 0:
            print(len(res), Counter(r["cov"] for r in res), flush=True)
    json.dump(res, open(outp, "w"))
    cov = [r for r in res if r["cov"] == "ok"]
    print("COVERAGE (before outcomes): usable", len(cov), "of", len(res), "| stops", sum(r["cl"] == "stop" for r in cov), "of", sum(r["cl"] == "stop" for r in res), "|", Counter(r["cov"] for r in res))
    if len(cov) < 100:
        print("< 100 trades: STOP")
        return
    for nm in ("wall", "alt"):
        print(f"\n=== definition {nm} ===")
        base_stop = sum(r["cl"] == "stop" for r in cov) / len(cov) * 100
        print(f"covered base: {sum(r['cl'] == 'stop' for r in cov)} stops of {len(cov)} = {base_stop:.1f} of 100 (all 616: 6,8)")
        for y in ("all", "2025", "2026"):
            C = [r for r in cov if y == "all" or (r["day"] < "2026") == (y == "2025")]
            mo = (sum(DAYS.values()) if y == "all" else DAYS[y]) / MON
            bs = sum(r["cl"] == "stop" for r in C) / max(len(C), 1)
            for g, S in (("WALL", [r for r in C if r[nm]]), ("no wall", [r for r in C if not r[nm]])):
                n, ns = len(S), sum(r["cl"] == "stop" for r in S)
                lo, hi = wilson(ns, n)
                lines = " · ".join(f"{c} n {sum(r['cl'] == c for r in S)} Σ {sum(r['pnl'] / 25.0 for r in S if r['cl'] == c):+.2f} %" for c in CLS)
                pv = binom_sf(ns, n, bs) if g == "WALL" and n else float("nan")
                print(f"  {y} {g:7s}: n {n} | {lines} | stops of 100: {100 * ns / max(n, 1):.1f} (Wilson {100 * lo:.1f}…{100 * hi:.1f}) | binom P(≥ {ns} | base {100 * bs:.1f}) = {pv:.3f}")
            sw = sum(r["pnl"] / 25.0 for r in C if r[nm])
            print(f"  {y} lever: skip the wall trades = {-sw / mo:+.2f} pp a month (covered trades only); size up = {sw / mo:+.2f}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
