#!/usr/bin/env python3
"""TK-1045 v2 pre-run count (critic FIX 5): how many far parts reach +kR under the REAL F-structure (`fp=50 fz=0 fza=-1 fzf=<x> fzs=<S> fzt=1440`), not on the raw path.

The far part is a lot of its own with the lot-0 fill. It ends at the first of: (a) the return exit — after the first print at or beyond the level (short: price <= level, `touched_ms`), the first print >= level x (1 + d)
(`rf 0.2 rs 0`; `fzf=0` = as the lot = d 0,2 %, `fzf=-1` = no return exit, `fzf=2000` = d 2 %) (pos.rs:1005, :1046; sim.rs:311-313; `rk` only moves the threshold after a take: the far part has none);
(b) its own stop, the first print >= fill x (1 + S); (c) the 24 h cap (`fzt=1440`). Reach +kR = the first print <= fill x (1 - k x 2,5 %) lies before (a) and (b) inside the 24 h window.
The level price is the `role=level` row of `short-setup.csv` of the base cell, joined on (window, sym, level, sig_ms) with the window-relative ms of the cell csvs.
Replication check: for base trades with kind rt, 0 takes, no lot 2 the replicated return time must equal the engine's exit_ms (|diff| <= 1 s): the share is printed.
Fire rule for the F-cells (written before the count): the structure reaches the +kR touch in >= 20 setups a year (x12/16) or the F-cells are blind and `fzf=-1` is added beside.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python reach_f.py <trades.csv> <out dir>      (one process, systemd-run; reads days <= 14.11.2026 only)
"""
import csv
import json
import os
import sys

import numpy as np

import ceiling as C
import ev_tape as T

RUN = "/data/tk1024/run"
BASE = "x_e25_cn"
H24 = 24 * 3_600_000
R_PCT = 2.5
K_GRID = (4, 6)
S_GRID = (2.5, 6.0)
RET = {"rt0.2": 0.002, "rt2.0": 0.02, "none": None}   # fzf = 0 | 2000 | -1
MONTHS = {"2025": 5.0, "2026": 11.0}


def load_w(w):
    """level price e8 by (sym, level, sig_ms); base rows (exit_ms, kind, takes) by the same key; lot2 flag by the same key."""
    lv, tr, lo = {}, {}, {}
    b = T.ms_of(T.WINDOWS[w][0])          # the cell csvs carry ms relative to the window start T0 (ev_tape.load_cell)
    d = f"{RUN}/{w}/{BASE}"
    for r in csv.DictReader(open(f"{d}/short-setup.csv")):
        if r["role"] == "level":
            lv[(r["sym"], r["level"], r["sig_ms"])] = int(r["px_e8"])
    for r in csv.DictReader(open(f"{d}/short-trades.csv")):
        tr[(r["sym"], r["level"], r["sig_ms"])] = (b + int(r["exit_ms"]), r["kind"], int(r["takes"]))
    for r in csv.DictReader(open(f"{d}/short-lots.csv")):
        lo[(r["sym"], r["level"], r["sig_ms"])] = int(r["lot2"])
    return lv, tr, lo


def first(pl, cond_thr, ge, i_from=0):
    """index of the first print at or after i_from with p >= thr (ge) or p <= thr (not ge); -1 when none."""
    seg = pl[i_from:]
    m = (seg >= cond_thr) if ge else (seg <= cond_thr)
    return i_from + int(np.argmax(m)) if m.any() else -1


def main(trades_csv, out):
    os.makedirs(out, exist_ok=True)
    rows = list(csv.DictReader(open(trades_csv)))
    wcache = {}
    res = []
    val = dict(n=0, ok=0, bad=[])
    for k, r in enumerate(rows):
        w = r["w"]
        if w not in wcache:
            wcache[w] = load_w(w)
        lv, tr, lo = wcache[w]
        key = (r["sym"], r["level"], str(int(r["sig"]) - T.ms_of(T.WINDOWS[w][0])))
        lp = lv.get(key)
        a, e = int(r["ent"]), int(r["e8"])
        rec = dict(k=k, per=r["period"], sym=r["sym"], mo=r["mo"], lp=lp, e8=e, full=int(r["h24_full"]))
        if lp is None:
            rec["nolevel"] = 1
            res.append(rec)
            continue
        st = C.STORES[r["period"]]
        tt, pp, _v, _b, okd = st.span(r["sym"], a, a + H24)
        i0 = int(np.searchsorted(tt, a, "left"))
        tl, pl = tt[i0:], pp[i0:]
        rec["entry_above_level"] = int(e > lp)
        if len(pl) == 0:
            res.append(rec)
            continue
        touch_i = 0 if e <= lp else first(pl, lp, False)
        rec["touched"] = int(touch_i >= 0)
        ret = {}
        for name, d in RET.items():
            if d is None or touch_i < 0:
                ret[name] = -1
            else:
                ret[name] = first(pl, lp * (1 + d), True, touch_i)
        stop = {S: first(pl, e * (1 + S / 100), True) for S in S_GRID}
        hit = {kk: first(pl, e * (1 - kk * R_PCT / 100), False) for kk in K_GRID}
        INF = 1 << 60
        for name in RET:
            for S in S_GRID:
                for kk in K_GRID:
                    h = hit[kk]
                    end = min(ret[name] if ret[name] >= 0 else INF, stop[S] if stop[S] >= 0 else INF)
                    rec[f"{name}_S{S}_k{kk}"] = int(h >= 0 and h < end)
        # which of the end events comes first at the +6R-less level: share of far parts ended by the return before any +4R
        rec["ret_first_ms"] = int(tl[ret["rt0.2"]] - a) if ret["rt0.2"] >= 0 else None
        # replication of the engine's base return exit
        bx = tr.get(key)
        if bx and bx[1] == "rt" and bx[2] == 0 and lo.get(key, 1) == 0 and ret["rt0.2"] >= 0:
            val["n"] += 1
            dt = abs(int(tl[ret["rt0.2"]]) - bx[0])
            if dt <= 1000:
                val["ok"] += 1
            elif len(val["bad"]) < 8:
                val["bad"].append((r["w"], r["sym"], r["sig"], int(tl[ret["rt0.2"]]) - bx[0]))
        res.append(rec)
    json.dump(dict(res=res, val=val), open(os.path.join(out, "reach_f_raw.json"), "w"), default=str)
    report(res, val, out)


def report(res, val, out):
    P_ = []
    P = P_.append
    full = [x for x in res if x.get("full") and "touched" in x]
    P("# TK-1045 v2 pre-run count: far-part reach under the real F-structure (return exit at level + d, own stop S, 24 h cap)\n")
    P(f"Descriptive count on stored rows (seen data, no lever P&L). {len(res)} base trades; complete 24 h windows with a joined level price: {len(full)}; "
      f"setups without a level row: {sum(1 for x in res if x.get('nolevel'))}. Entry above the level (short entered on the approach): {sum(x['entry_above_level'] for x in full)} of {len(full)}; the level was touched inside 24 h: {sum(x['touched'] for x in full)}.\n")
    P(f"Replication of the engine's base return exit (kind rt, 0 takes, no lot 2; replicated first print >= level x 1,002 after the touch vs the engine exit_ms, |diff| <= 1 s): {val['ok']} of {val['n']}. Mismatches (w, sym, sig, ms diff): {val['bad']}.\n")
    P("Rows: structure (return depth d of the far part; `none` = fzf -1) x far stop S x k. Reach = the +kR print (fill x (1 - k x 2,5 %)) comes before the return exit and before the stop, inside 24 h. "
      "Per year = (n 2025 + n 2026) x 12 / 16 months (TK-1024 reader 5 + 11).\n")
    P("| structure | S % | k (+kR) | reach n | 2025 · 2026 | per year (x12/16) | share of complete windows % |")
    P("|---|---|---|---|---|---|---|")
    for name in RET:
        for S in S_GRID:
            for kk in K_GRID:
                key = f"{name}_S{S}_k{kk}"
                y = {p: sum(x[key] for x in full if x["per"] == p) for p in ("2025", "2026")}
                n = y["2025"] + y["2026"]
                P(f"| {name} (fzf {'0' if name == 'rt0.2' else ('2000' if name == 'rt2.0' else '-1')}) | {S} | {kk} ({kk * R_PCT:.1f} %) | {n} | {y['2025']} · {y['2026']} | {n * 12 / 16:.1f} | {100 * n / max(1, len(full)):.1f} |")
    rf = [x["ret_first_ms"] for x in full if x.get("ret_first_ms") is not None]
    P(f"\nReturn exit (d 0,2 %) after the touch: fires inside 24 h in {len(rf)} of {len(full)} windows; median time from the fill {np.median(rf) / 1000 if rf else float('nan'):.0f} s, share within 120 s {100 * np.mean([t <= 120_000 for t in rf]) if rf else float('nan'):.0f} %.\n")
    open(os.path.join(out, "reach_f.md"), "w").write("\n".join(P_) + "\n")
    print("\n".join(P_))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
