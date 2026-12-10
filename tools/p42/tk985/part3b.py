"""TK-985 Part 3 tail: owner-line read of the wide-stop / far-take cells (L1 and L3, vessels, months, tail, liquidation) + arm 1 (cancel).

  PYTHONUTF8=1 python tools/p42/tk985/part3b.py data/tk985/p3 data/tk985 kb/task/TK-985/data/part3b.md data/tk985/part3b.json

Rows: data/tk985/p3/rows-<cell>.csv (dump3.py). A1: stored base rows + data/tk985/lot2-<base>.csv (dump2.py, net2 = lot 2's own net $ at half size).
Owner lines: first-come, position = deposit × L (L1 / L3: every trade's $ × L), simple month % (compounded beside), DD / worst month on compounded equity.
"""
import csv
import json
import sys

import numpy as np

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402
import part3 as P  # noqa: E402

CELLS = (("base s 2,5 m 1", "2.5", "1"), ("far take only s 2,5 m 2", "2.5", "2"), ("no hard stop only s 10 m 1", "10", "1"),
         ("s 4 m 2", "4.0", "2"), ("grid winner s 10 m 2", "10", "2"))
LEV = (1, 3)
MMR = (0.5, 2.5)   # Binance USDT-M maintenance margin rate range of the lowest notional tier (%), used for the liquidation distance


def line(o):
    return (f"{L.f(o['month'])} ({L.f(o['comp'])}) | {L.u(o['nt'], 2)} · −{L.u(o['at'], 2)} | {L.u(o['ns'], 1)} · −{L.u(o['as'], 3)} | "
            f"{L.u(o['nw'], 1)} · +{L.u(o['aw'], 3)} | {L.u(o['wr'], 1)} | {L.u(o['rr'], 2)} | {o['neg']} / {o['nmo']} | {L.f(o['worst'])} | "
            f"{L.f(min(o['months']))} | −{L.u(o['dd'], 1)} | {L.u(o['gap'], 0)} | {o['ss']} / {o['mm']} | {L.u(o['sharpe'], 2)}")


HDR = ("| cell | L | month % (compounded) | stops n · % | small n · % | wins n · % | WR % | R:R | months < 0 | worst trade % | worst month % | max DD % | "
       "days to a new high | max stops / minuses in a row | Sharpe |")


def a1_rows(base_rows, lot2_csv):
    """arm 1: the trade = lot 2 at full size (2 × net2) if lot 2 filled, else no trade; class stop if lot 2 stopped."""
    l2 = {}
    for r in csv.DictReader(open(lot2_csv, encoding="utf-8")):
        l2[(r["sym"], int(r["ent"]))] = r
    out, miss = [], 0
    for r in base_rows:
        if not r["fc"]:
            continue
        x = l2.get((r["sym"], r["ent"]))
        if x is None:
            miss += 1
            continue
        if x["l2ev"] != "fill":
            continue
        pnl = 2 * float(x["net2"])
        cl = "stop" if x["kind2"] == "stop" else ("win" if pnl > 0 else "small")
        out.append(dict(r, pnl=pnl, cl=cl, kind=x["kind2"]))
    return out, miss


def main():
    root, root2, out_md, out_js = sys.argv[1:5]
    W, J = [], {}
    o = W.append
    o("### Part 3 tail — owner-line read of the wide stop / far take (PS-1332 §3 s 10 extra read, PS-1335 item 3) and arm 1 (cancel, PS-1341 §1)\n")
    o("Cells tried in the grid: 72 (36 per base); «s 10 m 2» is the best owner-line month of the 72 on seen data in all 4 line-periods — a grid winner, not a setup. "
      "Decision unit (PS-1333 item 8): gross per matched setup vs base, s 10 m 2: z +1,1 / +0,9 / +1,1 / +1,4 (K0N 2025 / K0N 2026 / K5N 2025 / K5N 2026), "
      "none ≥ 2 SE. L3 = every trade's $ × 3 (position = 3 × deposit), compounded; no capacity / liquidity check at 3× size.\n")
    for b, (bn, bcell) in P.BASES.items():
        for p in P.PER:
            key = f"{bn} {p}"
            J[key] = {}
            o(f"\n## {key}\n")
            o(HDR)
            o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
            rows = {}
            for lab, s, m in CELLS:
                c = P.name(b, s, m)
                rows[lab] = P.load_all(root, c)
                for lv in LEV:
                    ob = P.owner(rows[lab], p, float(lv))
                    J[key][f"{lab} L{lv}"] = {k: v for k, v in ob.items() if k not in ("req",)}
                    o(f"| {lab} | {lv} | " + line(ob) + " |")
            o("\nBy month, % at L1 (compounded within the month):\n")
            o("| month | " + " | ".join(lab for lab, _, _ in CELLS) + " |")
            o("|---|" + "---|" * len(CELLS))
            mos = J[key][f"{CELLS[0][0]} L1"]["mos"]
            for i, mo in enumerate(mos):
                o(f"| {mo} | " + " | ".join(L.f(J[key][f'{lab} L1']['months'][i]) for lab, _, _ in CELLS) + " |")
            # the tail of the grid winner: every trade worse than −2,5 % of deposit at L1
            w = sorted([r for r in P.per(rows["grid winner s 10 m 2"], p) if r["fc"] and r["pnl"] / 25 < -2.5], key=lambda r: r["pnl"])
            o(f"\nGrid winner s 10 m 2, trades below −2,5 % of deposit at L1 ({len(w)}): "
              + "; ".join(f"{r['day']} {r['sym']} {r['kind']} {L.f(r['pnl'] / 25)} % (L3 {L.f(3 * r['pnl'] / 25)} %)" for r in w) + ".")
            J[key]["tail"] = [dict(day=r["day"], sym=r["sym"], kind=r["kind"], pct=r["pnl"] / 25) for r in w]
    # ---- liquidation ----
    o("\n## What a 10 % stop means at leverage (short; isolated margin = deposit; liquidation when the loss reaches margin − maintenance)\n")
    o(f"Liquidation distance ≈ 1 ÷ L − MMR of the price (MMR {L.u(MMR[0], 1)}–{L.u(MMR[1], 1)} % — lowest notional tier; fees and funding ignored). "
      "Loss per stop = stop distance × L of the deposit (+ fees × L).\n")
    o("| L | liquidation at price move | loss at the 2,5 % stop, % of deposit | loss at the 10 % stop | stop fires before liquidation? |")
    o("|---|---|---|---|---|")
    for lv in (1, 2, 3, 5, 10):
        lo, hi = 100 / lv - MMR[1], 100 / lv - MMR[0]
        o(f"| {lv} | +{L.u(lo, 1)}…+{L.u(hi, 1)} % | −{L.u(2.5 * lv, 1)} | −{L.u(10 * lv, 1)} | {'yes, buffer ' + L.u(lo - 10, 1) + '…' + L.u(hi - 10, 1) + ' pp' if lo > 10 else 'NO: liquidated first'} |")
    # ---- arm 1 ----
    o("\n## Arm 1 — cancel (never hold lot 1 alone: enter only at the lot-2 trigger; the trade = lot 2 at full size = 2 × net2; trades without a lot-2 fill = 0)\n")
    o("Approximation (PS-1341 §1, budget line only): stored TK-960 rows (first-come of the base kept; slots freed by cancelled trades are not refilled; lot 2's own exits at 2× size). "
      "L1, position = deposit.\n")
    o(HDR)
    o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for b, (bn, bcell) in P.BASES.items():
        base = P.load_all(root, bcell)
        a1, miss = a1_rows(base, f"{root2}/lot2-{bcell}.csv")
        for p in P.PER:
            key = f"{bn} {p}"
            for lab, rr in ((f"{bn} {p} base", base), (f"{bn} {p} A1 cancel", a1)):
                ob = P.owner(rr, p)
                J[key][lab] = {k: v for k, v in ob.items() if k not in ("req",)}
                o(f"| {lab} | 1 | " + line(ob) + " |")
        J[bn + " A1 missing lot2 rows"] = miss
    o("\nBy month, % at L1 — base → A1:\n")
    o("| month | K0N base | K0N A1 | K5N base | K5N A1 |")
    o("|---|---|---|---|---|")
    for p in P.PER:
        kc, kk = f"K0N + e {p}", f"K5N + e {p}"
        mos = J[kc][f"{kc} base"]["mos"]
        for i, mo in enumerate(mos):
            o(f"| {mo} | {L.f(J[kc][kc + ' base']['months'][i])} | {L.f(J[kc][kc + ' A1 cancel']['months'][i])} | "
              f"{L.f(J[kk][kk + ' base']['months'][i])} | {L.f(J[kk][kk + ' A1 cancel']['months'][i])} |")
    o(f"\nMissing lot-2 rows (base first-come trades without a lot2 record): K0N {J['K0N + e A1 missing lot2 rows']}, K5N {J['K5N + e A1 missing lot2 rows']}.")
    json.dump(J, open(out_js, "w", encoding="utf-8"), indent=1, default=float)
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
