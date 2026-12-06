#!/usr/bin/env python3
"""TK-905 step 3–4: the pre-registered premium / funding cells on the trade files of the 4 TK-903 bases (K0 / K0N / K5 / K5N), rows in the TK-903 matrix format.

  python3 cells.py <gate root> <feat.csv> <cells.json> <out.md> [--dump <dir>]      (srv, venv python with numpy)

cells.json = [{"id": "P1", "name": "…", "skip": <cond> | null, "up": <cond> | null, "dn": <cond> | null}], cond = [feature, "lt" | "ge", threshold] | [feature, "band", lo, hi] (lo ≤ v < hi);
skip = drop the trade (fu = 1: the level closes, p = 3 never binds → the engine equals the drop, proven on one cell by the engine run);
up / dn = size ×1,5 / ×0,5; a lever cell is budget-neutral: every size × 1 / mean size over the A1 trades of that base. NaN feature → no flag.
Thresholds are fixed numbers in cells.json (from the K5N A1 quintiles of desc.py, PS-prereg) and are the same for all 4 bases.
--dump <dir>: per base and cell the kept trade keys (sym, entry_ms abs, size) for the engine proof.
"""
import csv
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk903"))
ARGV = sys.argv[:]
sys.argv = [ARGV[0]]
import matrix as M  # noqa: E402

sys.argv = ARGV
FEATS = ("p0", "p15", "p60", "f8")


def hit(r, c):
    if not c:
        return False
    v = r[c[0]]
    if v != v:
        return False
    if c[1] == "band":  # lo ≤ v < hi
        return c[2] <= v < c[3]
    return v < c[2] if c[1] == "lt" else v >= c[2]


def apply(base, cell):
    kept = [r for r in base if not hit(r, cell.get("skip"))]
    if not (cell.get("up") or cell.get("dn")):
        return [dict(r, fac=1.0) for r in kept], 1.0
    size = lambda r: 1.5 if hit(r, cell.get("up")) else 0.5 if hit(r, cell.get("dn")) else 1.0  # noqa: E731
    c = 1.0 / np.mean([size(r) for r in kept if r["h2"] == "A1"])
    return [dict(r, pnl=r["pnl"] * size(r) * c, fac=size(r) * c) for r in kept], c


def hyper_p(k, n, K, N):
    """P(X ≥ k), X ~ Hypergeom(N trades, K stops, n cut)."""
    import math
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / math.comb(N, n)


def perm(base, cell, draws=10000, seed=905):
    """Lever excess over random sizing: the same numbers of ×1,5 / ×0,5 flags shuffled within each half (budget factor recomputed); P(random ΔΣ ≥ cell ΔΣ) per half."""
    rng = np.random.default_rng(seed)
    out = {}
    for h in ("A1", "A2"):
        rs = [r for r in base if r["h2"] == h]
        pnl = np.array([r["pnl"] for r in rs])
        sz = np.array([1.5 if hit(r, cell.get("up")) else 0.5 if hit(r, cell.get("dn")) else 1.0 for r in rs])
        a1 = [r for r in base if r["h2"] == "A1"]
        c = 1.0 / np.mean([1.5 if hit(r, cell.get("up")) else 0.5 if hit(r, cell.get("dn")) else 1.0 for r in a1])
        obs = float((pnl * sz * c).sum() - pnl.sum())
        rnd = np.array([(pnl * rng.permutation(sz) * c).sum() - pnl.sum() for _ in range(draws)])
        out[h] = (obs, float(rnd.mean()), float((rnd >= obs).mean()))
    return out


def main():
    root, fp, cp, out = ARGV[1:5]
    dump = ARGV[ARGV.index("--dump") + 1] if "--dump" in ARGV else None
    feat = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(fp))}
    cells = json.load(open(cp))
    o = ["## TK-905 premium / funding cells on the fixed data (TK-903 gate root, 4 bases)\n", M.HEAD]
    notes, miss = [], 0
    for b, cell0, desc in M.BASES:
        base = M.load(root, cell0)
        for r in base:
            f = feat.get((r["sym"], r["ent"]))
            miss += f is None
            for k in FEATS:
                r[k] = float(f[k]) if f and f[k] != "" else float("nan")
        o.append(M.line(f"{b} ({desc})", "none", base, base))
        for c in cells:
            rows, k = apply(base, c)
            o.append(M.line(f"{b} ({desc})", f"{c['id']} {c['name']}", rows, base))
            cut = [r for r in base if hit(r, c.get("skip"))]
            ns = [r for r in base if r["kind"] == "stop"]
            if cut:
                notes.append(f"- {b} {c['id']}: cut {len(cut)} of {len(base)} trades ({len(cut) / len(base) * 100:.0f} %), stops cut {sum(r['kind'] == 'stop' for r in cut)} of {len(ns)} "
                             f"({sum(r['kind'] == 'stop' for r in cut) / max(len(ns), 1) * 100:.0f} %), stops Σ {sum(r['pnl'] for r in cut if r['kind'] == 'stop'):+.1f} $, "
                             f"non-stop removed {sum(r['kind'] != 'stop' for r in cut)} · Σ {sum(r['pnl'] for r in cut if r['kind'] != 'stop'):+.1f} $; "
                             f"A1 / A2 cut {sum(r['h2'] == 'A1' for r in cut)} / {sum(r['h2'] == 'A2' for r in cut)}")
            if cut and b == "K5N":
                notes.append(f"  - stop enrichment K5N {c['id']}: P(≥ {sum(r['kind'] == 'stop' for r in cut)} stops cut | random cut of {len(cut)}) = "
                             f"{hyper_p(sum(r['kind'] == 'stop' for r in cut), len(cut), len(ns), len(base)):.3f}")
            if (c.get("up") or c.get("dn")) and b == "K5N" and not c.get("skip"):
                pr = perm(base, c)
                notes.append(f"  - random sizing K5N {c['id']}: " + " · ".join(f"{h} ΔΣ {v[0]:+.1f} vs random mean {v[1]:+.1f}, P {v[2]:.3f}" for h, v in pr.items()))
            if c.get("up") or c.get("dn"):
                notes.append(f"- {b} {c['id']}: ×1,5 {sum(hit(r, c.get('up')) for r in rows)} trades, ×0,5 {sum(hit(r, c.get('dn')) for r in rows)} trades, budget factor {k:.4f}")
            if dump:
                os.makedirs(dump, exist_ok=True)
                with open(f"{dump}/{b}-{c['id']}.csv", "w", newline="") as f:
                    w = csv.writer(f)
                    w.writerow(["w", "sym", "sig_ms", "entry_ms", "fac"])
                    for r in rows:
                        w.writerow([r["key"][0], r["sym"], r["key"][2], r["ent"], f"{r['fac']:.6f}"])
    o.append(f"\nTrades without a feature row: {miss} (over all bases).\n")
    o += notes
    open(out, "w").write("\n".join(o) + "\n")
    print("\n".join(o))


if __name__ == "__main__":
    main()
