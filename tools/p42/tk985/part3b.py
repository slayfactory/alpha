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
    # ---- MDE / undetermined (critic round 10 items 1, 5) ----
    P3 = json.load(open(f"{root2}/part3.json", encoding="utf-8"))
    o("\n## What the surface can and cannot tell (critic round 10 item 1): MDE = 2 × paired SE of Δ gross per trade, in month % at position = deposit\n")
    o("Δ month from gross = Δ gross bps ÷ 100 × first-come trades a month (owner N); MDE the same with 2 × SE. A cell whose owner-line gain is below its MDE is **undetermined**, "
      "not «equal» (a free exchange is not shown, only not excluded).\n")
    o("| cell | " + " | ".join(f"{bn} {p}: Δ owner month · Δ from gross · MDE · z" for bn, _ in P.BASES.values() for p in P.PER) + " |")
    o("|---|" + "---|" * 4)
    for s, m in (("2.5", "2"), ("10", "1"), ("4.0", "2"), ("10", "2"), ("1.5", "1"), ("1.5", "2"), ("2.0", "1"), ("2.0", "2"), ("1.0", "2")):
        cells = []
        for b, (bn, bcell) in P.BASES.items():
            for p in P.PER:
                k = f"{bn} {p}"
                c = P3[k]["cells"][P.name(b, s, m)]
                bo = P3[k]["base"]["o"]
                pr, N = c["paired"], bo["N"]
                z = pr["z_R"] if (s not in ("2.5", "10") and "z_R" in pr) else pr["z_bps"]
                cells.append(f"{L.f(c['o']['month'] - bo['month'])} · {L.f(pr['d_bps'] / 100 * N)} · {L.u(2 * pr['se_bps'] / 100 * N, 2)} · {L.f(z, 1)}")
        o(f"| s {s} m {m} | " + " | ".join(cells) + " |")
    o("\nz: stop-axis cells in R (s ≠ 2,5, ≠ 10), else bps. Δ from gross and MDE in bps of notional (for stop-axis cells the R unit is printed in part3.md).")
    # ---- tight stop × far take (critic item 2) ----
    o("\n## Tight stop × far take (s 1,0–2,0 × m 1–2; critic round 10 item 2) — the only region ≥ 2 SE above the base per R, and only in 2026\n")
    o("Per R = at equal risk per stop: needs position = deposit × 2,5 ÷ s (leverage 1,25× at s 2,0, 1,67× at s 1,5, 2,5× at s 1,0). Owner line at position = deposit and at risk-unit size; "
      "9 cells of the 72; 2026-only = a candidate for forward dates, not a setup.\n")
    o("| cell | lev. | " + " | ".join(f"{bn} {p}: z per R · month % deposit [risk-unit] · WR · R:R · stops n · DD risk-unit · worst trade risk-unit" for bn, _ in P.BASES.values() for p in P.PER) + " |")
    o("|---|---|" + "---|" * 4)
    for s in ("1.0", "1.5", "2.0"):
        for m in ("1", "1.5", "2"):
            cells = []
            sc = 2.5 / float(s)
            for b, (bn, bcell) in P.BASES.items():
                rr = P.load_all(root, P.name(b, s, m))
                for p in P.PER:
                    k = f"{bn} {p}"
                    c = P3[k]["cells"][P.name(b, s, m)]
                    ru = P.owner(rr, p, sc)
                    cells.append(f"{L.f(c['paired']['z_R'], 1)} · {L.f(c['o']['month'])} [{L.f(ru['month'])}] · {L.u(c['o']['wr'], 0)} · {L.u(c['o']['rr'], 2)} · "
                                 f"{L.u(c['o']['nt'], 1)} · −{L.u(ru['dd'], 1)} · {L.f(ru['worst'])}")
            o(f"| s {s} m {m} | {L.u(sc, 2)} | " + " | ".join(cells) + " |")
    o("\nBase for comparison (risk-unit = deposit): month % " + " / ".join(L.f(P3[f'{bn} {p}']['base']['o']['month']) for bn, _ in P.BASES.values() for p in P.PER)
      + ", DD −" + " / −".join(L.u(P3[f'{bn} {p}']['base']['o']['dd'], 1) for bn, _ in P.BASES.values() for p in P.PER) + " (K0N 2025 / K0N 2026 / K5N 2025 / K5N 2026).")
    # ---- no hard stop: ex-stop loss vs budget (critic item 3) ----
    o("\n## No hard stop (s 10 %): ex-stop loss per trade vs the amendment 6 budget (critic round 10 item 3)\n")
    o("Ex-stop loss = the average result (% of deposit, L1) of the base stop trades in the s 10 cell (matched setups); budget = the loss allowed per ex-stop trade for month T 3 / 4 / 5 "
      "with the other vessels unchanged.\n")
    o("| line · period | cell | base stops n | ex-stop avg % | budget T 3 / 4 / 5 | meets | ex-stop trades below −2,5 % (named) |")
    o("|---|---|---|---|---|---|---|")
    for b, (bn, bcell) in P.BASES.items():
        base = P.load_all(root, bcell)
        for p in P.PER:
            bs = [r for r in P.per(base, p) if r["cl"] == "stop"]
            bud = P.BUD[(b, p)]
            for m in ("1", "2"):
                pairs = P.match(bs, P.per(P.load_all(root, P.name(b, "10", m)), p))
                v = [c["pnl"] / 25 for _, c in pairs]
                a = float(np.mean(v)) if v else 0.0
                meets = [T for T, x in bud.items() if -a <= x]
                tail = sorted(((c["pnl"] / 25, c) for _, c in pairs if c["pnl"] / 25 < -2.5), key=lambda t: t[0])
                J.setdefault("exstop", {})[f"{bn} {p} m {m}"] = dict(n=len(pairs), avg=a, meets=meets)
                o(f"| {bn} {p} | s 10 m {m} | {len(bs)} ({len(pairs)} matched) | {L.f(a)} | {' / '.join(L.u(x, 2) for x in bud.values())} | "
                  f"{'T ' + ' / '.join(str(T) for T in meets) if meets else 'none'} | " + "; ".join(f"{c['day']} {c['sym']} {L.f(x)}" for x, c in tail) + " |")
    # ---- liquidation ----
    o("\n## What a 10 % stop means at leverage (short; isolated margin; Binance USDⓈ-M brackets)\n")
    o("Tier table used: the small-alt brackets FIGHTUSDT = POWERUSDT, Binance public endpoint snapshot 09.12.2026 (srv `/data/tk965/brackets-2026-12-09.json`, PS-1264): "
      "notional ≤ $5 000 MMR 2,5 % (amount $0, max 20×); $5–10 k 5 % ($125, 10×); $10–50 k 10 % ($625, 5×); $50–100 k 12,5 % ($1 875, 4×); $100–250 k 16,67 % ($6 045, 3×). "
      "Per-coin tables of the 539 coins not fetched; larger coins have wider tiers, so this is the tight case. Liquidation distance = 1 ÷ L − MMR + amount ÷ notional; "
      "fees and funding ignored; loss per stop = stop × L of the deposit.\n")
    TIERS = ((5_000, 2.5, 0), (10_000, 5.0, 125), (50_000, 10.0, 625), (100_000, 12.5, 1_875), (250_000, 16.67, 6_045))
    def liq(lv, n):
        for hi, mmr, amt in TIERS:
            if n <= hi:
                return 100 / lv - mmr + amt / n * 100
        return float("nan")
    o("| L | notional | liquidation at price move | loss at the 2,5 % stop, % of deposit | loss at the 10 % stop | buffer beyond the 10 % stop |")
    o("|---|---|---|---|---|---|")
    for lv, n in ((1, 2_500), (3, 5_000), (3, 10_000), (3, 37_500), (3, 50_000), (3, 100_000), (5, 5_000), (10, 5_000)):
        d = liq(lv, n)
        o(f"| {lv} | ${n:,} | +{L.u(d, 1)} % | −{L.u(2.5 * lv, 1)} | −{L.u(10 * lv, 1)} | "
          + (f"{L.u(d - 10, 1)} pp" if d > 10 else "NONE: liquidated first") + " |")
    o("\nAt L3 the buffer beyond the 10 % stop is 20,8 pp up to a $5 000 position, 19,6 pp at $10 000 and falls below 15 pp above ≈ $37 500 of notional "
      "(1 ÷ 3 − 10 % + $625 ÷ N < 25 % ⇔ N > $37 500, i.e. a deposit > ≈ $12 500 at L3) on this tier table.")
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
