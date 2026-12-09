#!/usr/bin/env python3
"""TK-956 data check (Fable re-review pass 2, FIX 1): how much does a never-repaired chain gap change the K ≥ 3 wall episodes?
2025 hours carry no provider snapshots, so after a chain gap the book stays wrong (phantom / missing levels) for the rest of the coin-day;
in 2026 a provider snapshot (sporadic: 0–3 per coin-day, not hourly) repairs it — measured on the stores: of the gap-bearing coin-days only
11 of 485 (pass-1 store, 2026) and 2 of 69 (setstore) have any gap repaired within 30 min; 0 in 2025. Here exactly those 2026 coin-days
(≥ 1 gap inside the day AND ≥ 1 gap repaired by a snapshot) are replayed twice by walls.process:
  normal   — the store as written (snapshot resets on);
  nosnap   — as 2025 would see it: every snapshot row (b_f = 1) dropped with its reset, missing-hour clears kept, every gap span unverified
             for 30 min only (the 2025 warm rule) instead of «until the next snapshot».
Compared: the approached episodes (walls.process records) by key (ask, c, t0) — exact and within ± 60 s at the same (ask, c); frames n.
Enter rows (b_f = 2, written at re-anchors from the full replay state) are kept: they slightly favour nosnap → the difference is a lower bound.

  python3 snapgap.py <store> <out.json> [n=10] [year=2026] [seed=956]
"""
import json
import os
import random
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pack  # noqa: E402
import walls  # noqa: E402

WARM = 30 * 60_000
DAY = 86_400_000
_read = pack.read


def read_nosnap(path):
    meta, c = _read(path)
    bf = c["b_f"]
    keep = bf != 1
    nb = len(bf)
    newi = np.concatenate([[0], np.cumsum(keep)])  # old row index -> new index
    rs_i, rs_t = c["rs_i"], c["rs_t"]
    snap_rs = np.array([i < nb and bf[i] == 1 for i in rs_i], bool)
    c = dict(c)
    for col in ("b_t", "b_k", "b_q", "b_bid", "b_f"):
        c[col] = c[col][keep]
    c["rs_i"] = newi[np.minimum(rs_i[~snap_rs], nb)]
    c["rs_t"] = rs_t[~snap_rs]
    meta = json.loads(json.dumps(meta))
    gaps = set(meta["cov"]["gaps"])
    meta["cov"]["unv"] = [[a, a + WARM] if a in gaps else [a, b] for a, b in meta["cov"]["unv"]]
    return meta, c


def run(path, nosnap):
    pack.read = read_nosnap if nosnap else _read
    try:
        s, rec = walls.process(path, None)
    finally:
        pack.read = _read
    return dict(frames=s["frames"], episodes=s["episodes"], approached=s["approached"], skipped_bad=s["skipped_bad"]), rec


def cmp(a, b):
    ka = {(r["ask"], r["c"], r["t0"]) for r in a}
    kb = {(r["ask"], r["c"], r["t0"]) for r in b}
    near = 0
    byc = {}
    for x in kb:
        byc.setdefault(x[:2], []).append(x[2])
    for x in ka - kb:
        if any(abs(t - x[2]) <= 60_000 for t in byc.get(x[:2], [])):
            near += 1
    return dict(normal=len(ka), nosnap=len(kb), common=len(ka & kb), normal_only=len(ka - kb), nosnap_only=len(kb - ka), normal_only_near60s=near)


def main(store, out, n=10, year="2026", seed=956):
    cands = []
    for m in map(json.loads, open(f"{store}/meta.jsonl")):
        if m.get("status", "ok") != "ok" or not m["day"].startswith(year):
            continue
        d0 = walls.ms(m["day"])
        g = [x for x in m["cov"]["gaps"] if d0 <= x < d0 + DAY]
        gs = set(m["cov"]["gaps"])
        rep = [a for a, b in m["cov"]["unv"] if a in gs and b - a < WARM]  # gaps a snapshot repaired within 30 min
        if g and rep and os.path.exists(f"{store}/{m['sym']}/{m['day']}.t956"):
            cands.append((m["sym"], m["day"], len(g)))
    random.Random(seed).shuffle(cands)
    res = []
    for sym, day, ng in sorted(cands[:n]):
        p = f"{store}/{sym}/{day}.t956"
        sa, ra = run(p, False)
        sb, rb = run(p, True)
        r = dict(sym=sym, day=day, gaps_in_day=ng, normal=sa, nosnap=sb, episodes=cmp(ra, rb))
        print(json.dumps(r), flush=True)
        res.append(r)
    tot = {k: sum(r["episodes"][k] for r in res) for k in res[0]["episodes"]} if res else {}
    print("total", json.dumps(tot), "of", len(cands), "gap-bearing", year, "coin-days")
    json.dump(dict(days=res, total=tot, pool=len(cands)), open(out, "w"), indent=1)


if __name__ == "__main__":
    a = sys.argv[1:]
    main(a[0], a[1], *(int(x) for x in a[2:3]), *a[3:4], *(int(x) for x in a[4:5]))
