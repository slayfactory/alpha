#!/usr/bin/env python3
"""TK-1053 pre-run count (descriptive, STORED cells of TK-1045, no engine run): what the one-place slot does to a held far part, and what a far part that does NOT hold the place would give.

The engine runs every setup alone; the reader (`ev_tape.load_cell`) applies the one-place rule afterwards: a trade is taken when its entry is at or after the exit of the previous taken trade (first-come, `fc`).
A far part held for hours therefore blocks the only place for every later setup of every coin (TK-1045 F-cells: 349-364 trades against 615).
  Reading A (one place, as TK-1045): fc by the cell's own exit times.
  Reading B (the far part does not hold the place): the place is released at the BASE trade's exit (same key in the base cell) — the same 615 first-come trades as the base, taken from the F-cell's rows (their net = main part + far part);
  setups the base took and the cell has no row for (the engine's own coin-busy while a far part was open) are counted as displaced with their base net.
B is a model of an accounting (a parallel sleeve), not a ledger number: total exposure exceeds 100 % of the deposit while far parts are open; the concurrency of the far parts is printed beside.
Money: net x 5 as the reader, rescaled so that the base reading A reproduces the card (+3,15 pp a month pooled over 16 months) - the scale factor and the F3n check (card +7,83) are printed.
  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python disp53.py [out dir]
"""
import os
import sys

import numpy as np

import ev_tape as T

WINS = "y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc".split()
BASE_ROOT, BASE = "/data/tk1024/run", "x_e25_cn"
CELL_ROOT = "/data/tk1045/run/h383/run"
CELLS = ("f0n", "f1n", "f2n", "f3n")
MONTHS = {"2025": 5.0, "2026": 11.0}
LAST_DAY = "2026-11-13"


def load(root, cell):
    return [r for r in T.load_cell(root, cell, windows=WINS) if r["day"] <= LAST_DAY]


def key(r):
    return (r["w"], r["sym"], r["level"], r["sig"])


def first_come(rows, slot_end):
    """rows sorted by entry; slot_end(r) = the exit that releases the place. Returns the taken rows."""
    out, busy = [], -1
    for r in sorted(rows, key=lambda r: (r["ent"], r["sym"])):
        if r["ent"] >= busy:
            out.append(r)
            busy = slot_end(r)
    return out


def agg(rows, f):
    by = {"2025": [], "2026": []}
    mo = {}
    for r in rows:
        by[r["period"]].append(r["pnl"] * f)
        mo[r["mo"]] = mo.get(r["mo"], 0.0) + r["pnl"] * f
    return {p: sum(v) / MONTHS[p] for p, v in by.items()}, sum(sum(v) for v in by.values()) / 16.0, mo, {p: len(v) for p, v in by.items()}


def main(out):
    os.makedirs(out, exist_ok=True)
    P_ = []
    P = P_.append
    base_rows = load(BASE_ROOT, BASE)
    bkey = {key(r): r for r in base_rows}
    base_fc = [r for r in base_rows if r["fc"]]
    f = 3.15 * 16 / sum(r["pnl"] for r in base_fc) if base_fc else 1.0
    P("# TK-1053 pre-run count: the one-place slot against a far part that does not hold the place (stored TK-1045 cells, 14 windows, seen data, entries <= 13.11.2026)\n")
    P(f"Base first-come trades {len(base_fc)} (card: 615); scale factor net x 5 -> pp of the $500 deposit a month = {f:.4f} (fixed so that base reading A = +3,15 pp a month pooled over 16 months; the F3n reading A is the check: card +7,83).\n")
    P("Reading A = TK-1045 (one place, own exits). Reading B = the place is released at the base exit (parallel far part; a MODEL of an accounting). `lost` = base first-come setups the cell has no row for (coin busy inside the engine while a far part was open).\n")
    P("| cell | reading | n 2025 · 2026 | pp a month 2025 / 2026 / pooled | Δ vs base pooled | lost n (base net pp a month of them) | far parts open at once: max / p99 / mean | monthly Sharpe | worst month | months >= 0 of 16 |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    mon_all = {}
    sets = {}

    def row(name, rd, rows, lost_n="-", conc="-"):
        ya, pooled, mo, n = agg(rows, f)
        ms = np.array([mo.get(m, 0.0) for m in sorted(set(r["mo"] for r in base_rows))])
        sh = ms.mean() / ms.std(ddof=1) * np.sqrt(12) if ms.std() > 0 else float("nan")
        P(f"| {name} | {rd} | {n['2025']} · {n['2026']} | {ya['2025']:+.2f} / {ya['2026']:+.2f} / {pooled:+.2f} | {pooled - 3.15:+.2f} | {lost_n} | {conc} | {sh:.2f} | {ms.min():+.1f} | {int((ms >= 0).sum())} |")
        mon_all[(name, rd)] = (sorted(set(r["mo"] for r in base_rows)), ms)

    row("base", "A", base_fc)
    for c in CELLS:
        cr = load(CELL_ROOT, c)
        a = [r for r in cr if r["fc"]]
        row(c, "A", a)

        def slot_end(r, _b=bkey):
            b = _b.get(key(r))
            return b["ext"] if b else r["ext"]
        bset = first_come(cr, slot_end)
        ckey = {key(r) for r in cr}
        lost = [r for r in base_fc if key(r) not in ckey]
        lost_pp = sum(r["pnl"] for r in lost) * f / 16.0
        # concurrency of the far parts among the B trades: intervals [ent, ext of the cell row]
        ev = []
        for r in bset:
            ev.append((r["ent"], 1))
            ev.append((r["ext"], -1))
        ev.sort()
        cur, mx, area, last, hist = 0, 0, 0.0, ev[0][0], {}
        for t, d in ev:
            hist[cur] = hist.get(cur, 0.0) + (t - last)
            last = t
            cur += d
            mx = max(mx, cur)
        tot = sum(hist.values())
        mean = sum(k * v for k, v in hist.items()) / tot
        cum, p99 = 0.0, 0
        for k in sorted(hist):
            cum += hist[k]
            if cum / tot >= 0.99:
                p99 = k
                break
        row(c, "B", bset, f"{len(lost)} ({lost_pp:+.2f})", f"{mx} / {p99} / {mean:.2f}")
        sets[c] = (a, bset)
    # Share model (exact for the money of one trade: net_i(s) = base_i + s/50 x (cell50_i - base_i) because the main part keeps the base's exit decisions and the far part's net is linear in its notional;
    # the first-come set (reading A: the far part's life) and the rows lost to the engine's coin-busy do not depend on the share).
    P("\nShare model from the stored fp 50 cells (pp a month; months = entry months; Sharpe = monthly mean / sample std x sqrt 12; DD = peak to trough of the cumulated monthly P&L, a monthly proxy: the base's own on this basis is printed):\n")
    P("| cell | reading | fp | Δ 2025 | Δ 2026 | Δ pooled | pp a month pooled | monthly Sharpe | worst month | months >= 0 of 16 | months above base | monthly DD proxy pp |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|")
    base_all = {key(r): r["pnl"] for r in base_rows}
    mlist = sorted(set(r["mo"] for r in base_rows))
    bm = {m: 0.0 for m in mlist}
    for r in base_fc:
        bm[r["mo"]] += r["pnl"] * f
    b0 = np.array([bm[m] for m in mlist])
    cs0 = np.cumsum(b0)
    P(f"| base | A | 0 | 0 | 0 | 0 | {b0.sum() / 16:+.2f} | {b0.mean() / b0.std(ddof=1) * np.sqrt(12):.2f} | {b0.min():+.1f} | {int((b0 >= 0).sum())} | - | {float((np.maximum.accumulate(np.r_[0, cs0])[1:] - cs0).max()):.1f} |")
    dispn = {}
    for c in CELLS:
        a, bset = sets[c]
        aset = {key(r) for r in a}
        for rd in ("A", "B"):
            rows_ = a if rd == "A" else bset
            for fp in (5, 10, 20, 33, 50):
                w = fp / 50.0
                mm = {m: 0.0 for m in mlist}
                for r in rows_:
                    mm[r["mo"]] += (base_all.get(key(r), 0.0) + w * (r["pnl"] - base_all.get(key(r), 0.0))) * f
                x = np.array([mm[m] for m in mlist])
                yr = {"2025": 0.0, "2026": 0.0}
                for m, v in zip(mlist, x - b0):
                    yr["2025" if m < "2026" else "2026"] += v
                cs = np.cumsum(x)
                dd = float((np.maximum.accumulate(np.r_[0, cs])[1:] - cs).max())
                P(f"| {c} | {rd} | {fp} | {yr['2025'] / 5:+.2f} | {yr['2026'] / 11:+.2f} | {(x - b0).sum() / 16:+.2f} | {x.sum() / 16:+.2f} | {x.mean() / x.std(ddof=1) * np.sqrt(12):.2f} | {x.min():+.1f} | {int((x >= 0).sum())} | {int((x > b0).sum())} | {dd:.1f} |")
        disp = [r for r in base_fc if key(r) not in aset]
        dispn[c] = (len(disp), sum(r["pnl"] for r in disp) * f / 16.0)
    P("\nBase net of the setups the one-place rule displaces (reading A, share-independent), pp a month (n): " + "; ".join(f"{c} {v[1]:+.2f} ({v[0]})" for c, v in dispn.items()) + ".")
    open(os.path.join(out, "disp.md"), "w").write("\n".join(P_) + "\n")
    print("\n".join(P_))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "/data/tk1053/prerun")
