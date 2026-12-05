#!/usr/bin/env python3
"""TK-863 phase 3: the candidate feature table (`breakout tick --ftab`) from a signals-only dump of the base (P42_SIGSX + P42_SIGSX_ONLY).

  python3 ftab.py <short-sigsx.csv> <cache dir with <SYM>.b42> <out.csv>        (srv, venv python with numpy)

One row per candidate (sym, sig_ms — the engine's key). Features are the ones of `dissect.py`, recomputed from the candidate's own level members, causal (candles closed before the signal minute):
  natr30       mean true range of the last 14 closed 30m candles / close, % (the NATR30 of the critic, N2) — NOT the engine's `natr_min` unit
  n_mem        members of the level version at the signal (N3 cascade cap)
  gap1_min     minutes from the extremum of the first member pivot to the next one (H1 / C6)
  span_min     minutes from the first to the last member extremum (N6 / C7)
  age_first_min, age_last_min   signal minute − extremum minute of the first / last member
  natr_eng_pct the engine's own NATR of minute t−1 (`natr_e8`, unit of the liveness filter and of the take ladder; the first take is t_low=1 of this)
  room7_pct, room7_take   (L − lowest 30m low of the last 7 d) / L, % and in first takes (= room7_pct / natr_eng_pct)  (N5)
  room7x_pct, room7x_take   the same with the members' 30m bars (±2 bars) left out of the 7 d floor: an OLDER low below the support (negative = no older low below L)  (N5x)
  n4_*         the true higher-timeframe level (N4, `dissect.n4_features`)
The member extremum minute = the first minute of the member's 30m bar whose low equals the member price (validated 436/436 against the engine's own `touch` rows, `gate_ftab`).
"""
import csv
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dissect as D  # noqa: E402

COLS = ["natr30", "n_mem", "gap1_min", "span_min", "age_first_min", "age_last_min", "natr_eng_pct", "room7_pct", "room7_take", "room7x_pct", "room7x_take",
        "n4_4h_t2", "n4_4h_t5", "n4_4h_t10", "n4_1d_t2", "n4_1d_t5", "n4_1d_t10", "n4_any_t2", "n4_any_t5", "n4_any_t10"]


def member_minutes(b, mem):
    """[(extremum minute, price)] sorted by time; mem = [(bar, px_e8)] in 30m bars of the grid."""
    out = []
    for bar, px in mem:
        m0 = bar * 30
        seg = b.l[m0:m0 + 30]
        p = px / D.E8
        if len(seg) < 30 or not np.any(np.isfinite(seg)):
            return None
        hit = np.where(np.abs(seg - p) <= 1e-9 * max(p, 1) + 1e-12)[0]
        out.append((m0 + int(hit[0] if len(hit) else int(np.nanargmin(seg))), p))
    out.sort()
    return out


def row_features(b, L, mem_raw, sig_min, natr_e8):
    f = {c: np.nan for c in COLS}
    mm = member_minutes(b, mem_raw)
    if not mm:
        return f
    ts = [t for t, _ in mm]
    f["n_mem"] = len(ts)
    f["gap1_min"] = ts[1] - ts[0] if len(ts) > 1 else np.nan
    f["span_min"] = ts[-1] - ts[0]
    f["age_first_min"] = sig_min - ts[0]
    f["age_last_min"] = sig_min - ts[-1]
    f["natr30"] = D.natr(b, 30, sig_min)
    f["natr_eng_pct"] = natr_e8 / D.E8 * 100 if natr_e8 > 0 else np.nan
    j1 = sig_min // 30
    j0 = j1 - 7 * 48
    if j0 >= 0:
        _, _, lo, _ = b.candles(30, j0, j1)
        if len(lo) and np.any(np.isfinite(lo)):
            f["room7_pct"] = (L - np.nanmin(lo)) / L * 100
            if f["natr_eng_pct"] and np.isfinite(f["natr_eng_pct"]):
                f["room7_take"] = f["room7_pct"] / f["natr_eng_pct"]
            keep = np.ones(len(lo), bool)
            for t, _ in mm:
                c = t // 30 - j0
                keep[max(c - 2, 0):max(c + 3, 0)] = False
            lx = lo[keep]
            if len(lx) and np.any(np.isfinite(lx)):
                f["room7x_pct"] = (L - np.nanmin(lx)) / L * 100
                if f["natr_eng_pct"] and np.isfinite(f["natr_eng_pct"]):
                    f["room7x_take"] = f["room7x_pct"] / f["natr_eng_pct"]
    f.update({k: v for k, v in D.n4_features(b, L, ts[0], sig_min).items() if k in f})
    return f


def main(dump, cache, out):
    rows = list(csv.DictReader(open(dump)))
    by = {}
    for r in rows:
        by.setdefault(r["sym"], []).append(r)
    n = 0
    with open(out, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["sym", "sig_ms"] + COLS)
        for sym in sorted(by):
            path = f"{cache}/{sym}.b42"
            if not os.path.exists(path):
                continue
            b = D.Bars.get(path)
            for r in by[sym]:
                mem_raw = [(int(x.split(":")[0]), int(x.split(":")[1])) for x in r["members"].split("|") if x]
                f = row_features(b, int(r["level_px_e8"]) / D.E8, mem_raw, int(r["sig_ms"]) // 60000, int(r["natr_e8"]))
                w.writerow([sym, r["sig_ms"]] + ["" if (isinstance(f[c], float) and np.isnan(f[c])) else (f"{f[c]:.6g}" if isinstance(f[c], float) else f[c]) for c in COLS])
                n += 1
    sys.stderr.write(f"ftab: {len(rows)} candidates, {n} rows -> {out}\n")


if __name__ == "__main__":
    main(*sys.argv[1:4])
