#!/usr/bin/env python3
"""TK-996: the twin of every book number — the same exit by price alone (coordinator, TK-995 probe): of the stored 616 trades, those whose 1-s close reaches +x bps above the lot-1 entry price before the exit second;
«stops of 100 firings», recall on the 42 stops, by year. Also «open >= 300 s and >= 100 bps against». Reproduces the probe (17,5 / 23 / 31 / 37 of 100 at 30 / 50 / 75 / 100 bps; 56 of 100 at 300 s + 100 bps).

  python3 twin.py /data/tk985/s1b/a3L/tr-0.pkl        (srv, read-only)
"""
import collections
import pickle
import sys

import numpy as np


def path(x):
    k0 = int(x["ent"] // 1000 - x["b0"])
    k1 = min(int(x["ext"] // 1000 - x["b0"]), len(x["last"]) - 1)
    seg = np.asarray(x["last"][k0:k1 + 1], dtype=float)
    return (seg - x["ent_px"]) / x["ent_px"] * 1e4, k0, k1


def main(p):
    ds = pickle.load(open(p, "rb"))
    nst = {y: sum(1 for x in ds if x["cl"] == "stop" and x.get("period", x.get("part")) == y) for y in ("2025", "2026")}
    print("trades", len(ds), dict(collections.Counter(x["cl"] for x in ds)), "stops by year", nst)
    print("price alone (the twin): +x bps | reached n = w·s·st | stops of 100 | recall 25 / 26")
    for xb in (10, 20, 30, 50, 75, 100):
        r = collections.Counter(); ry = collections.Counter()
        for x in ds:
            pth, _, _ = path(x)
            pth = pth[:-1] if len(pth) > 1 else pth[:0]
            if len(pth) and (np.nan_to_num(pth, nan=-1e9) >= xb).any():
                r[x["cl"]] += 1
                if x["cl"] == "stop":
                    ry[x.get("period", x.get("part"))] += 1
        n = sum(r.values())
        print(f"+{xb:3d} bps | {n} = {r['win']}·{r['small']}·{r['stop']} | {100 * r['stop'] / n:.1f} | {r['stop']}/42 = {r['stop'] / 42:.2f} ({ry.get('2025', 0)}/{nst['2025']} · {ry.get('2026', 0)}/{nst['2026']})")
    r = collections.Counter(); ry = collections.Counter(); ny = collections.Counter()
    for x in ds:                                   # the state at age 300 s: still open and the 1-s close AT age 300 s is >= +100 bps above the entry price (probe: 36 = 10·6·20, 8 of 15 / 12 of 21)
        if (x["ext"] - x["ent"]) / 1000 <= 300:
            continue
        k0 = int(x["ent"] // 1000 - x["b0"])
        if (float(x["last"][k0 + 300]) - x["ent_px"]) / x["ent_px"] * 1e4 >= 100:
            r[x["cl"]] += 1
            ny[x["period"]] += 1
            if x["cl"] == "stop":
                ry[x["period"]] += 1
    n = sum(r.values())
    print(f"open at 300 s and >= 100 bps against at that moment: {n} = {r['win']}·{r['small']}·{r['stop']} | {100 * r['stop'] / n:.1f} of 100 | recall {r['stop']}/42 (2025 {ry['2025']} of {ny['2025']} · 2026 {ry['2026']} of {ny['2026']})")
    print("keys of a record:", sorted(ds[0].keys())[:30])


if __name__ == "__main__":
    main(sys.argv[1])
