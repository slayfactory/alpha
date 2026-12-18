#!/usr/bin/env python3
"""TK-1125 P5b: the two reading tables of `wick_p5b_agg.py`'s summary (stdlib only, runs anywhere).
Usage: [P5_FRONTIER_TAG=P5b] [P5_FRONTIER_NOTE=<why cells equal to ctrl-live are listed once>] python wick_p5b_frontier.py <p5b data dir with summary-phase-base-cell.csv> [out dir]
(P5c: `P5_FRONTIER_TAG=P5c` on the merged summary of P5b's 76 + P5c's 13 rows.)
Writes  frontier-8-base-phases.md  (per exit family: every R5 cell, the means over the 8 base-phases = 2 bases x 4 grid phases, sorted by the money kept)
        key-cells.md              (per base: the key cells with the four phases side by side).
All % are of the coin's one capital (the E1 base's); money is % of the same base without the exit (ctrl-live) and % of the same-phase ungated reference. Definitions: the docstring of `wick_p5b_agg.py`."""
import collections
import csv
import os
import statistics as st
import sys

FAMS = ("stop", "take", "trail stop", "trail take", "breakeven", "size cut", "together", "other")
KEY = [("ctrl-live", "no exit (the base)"), ("stk-stopcap2", "stop 2 % of the capital (P5's cell, the yardstick)"), ("stk-takepx1", "take 1 % in profit"), ("stk-takepx0.5", "take 0.5 % in profit"), ("stk-ts2-0.5", "trail stop: 0.5 % behind the best print once 2 % in profit"),
       ("stk-tti2", "trail take (i) 2 %"), ("stk-tti1", "trail take (i) 1 %"), ("stk-be2", "breakeven after 2 % in profit"), ("stk-cut2", "size cut: half of every open fill leaves at the 2nd rung of the stack"),
       ("tog-stopcap2+takepx2", "together: stop 2 % + take 2 %"), ("tog-stopcap2+takepx1", "together: stop 2 % + take 1 %"), ("tog-stopcap2+tti1", "together: stop 2 % + trail take 1 %")]


def fl(x):
    try:
        return float(x)
    except ValueError:
        return float("nan")


def bl(x):
    return x in ("True", "1", "1.0")


def f1(v):
    return "" if v != v else f"{v:.1f}"


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join("---" for _ in head) + "|"] + ["| " + " | ".join(r) + " |" for r in rows])


TAG = os.environ.get("P5_FRONTIER_TAG", "P5b")
NOTE = os.environ.get("P5_FRONTIER_NOTE", "the NATR and centre-memory cells: `wick_p5.py` gives the walker no NATR and no centre memory")


def main(d, out):
    rows = list(csv.DictReader(open(f"{d}/summary-phase-base-cell.csv", encoding="utf-8")))
    by = collections.defaultdict(list)
    for r in rows:
        by[r["stack_cell"]].append(r)
    ctrl = {(r["phase_ms"], r["base"]): r for r in by["ctrl-live"]}
    same = sorted(c for c, g in by.items() if c != "ctrl-live" and all(all(r[k] == ctrl[(r["phase_ms"], r["base"])][k] for k in ("mtm_max", "dd_max", "money_exUAI_usd")) for r in g))
    fam = {c: g[0]["family"] for c, g in by.items()}
    with open(f"{out}/frontier-8-base-phases.md", "w", encoding="utf-8") as f:
        f.write(f"# TK-1125 {TAG}: every cell of R5 per exit family, the means over the 8 base-phases (W10s10 and R0's gate cell x grid phases +0 / +250 / +500 / +750 ms), sorted by the money kept\n\n"
                "% of the coin's one capital. «MTM dd» = the largest drawdown of the worst coin at 1-s marks (mean / worst of the 8); «real dd» = the largest realised drawdown; «ten worst» = the ten worst episodes ex-UAI, loss pp; «eps < -2 %» = episodes worse than -2 % ex-UAI;\n"
                "«money» = ex-UAI money in % of the same base without the exit (mean, min - max) and in % of the same-phase ungated reference (mean). «cuts» = the base-phases (of 8) where the MTM dd is below the base's; «dom» = the base-phases where the cell cuts the MTM dd at least as far AND keeps at least as much money\n"
                "as the stack stop at 2 % (weak / strict, strict adds the ten worst); «selective» = below the money-matched random refusal's p5 on episodes < -2 % or the ten worst (of 8); «lower» = below the critic's §1.2 null's p5 (of 8); «money < p5» = the money below that null's p5 (of 8).\n"
                f"Cells equal to `ctrl-live` at every base-phase ({', '.join(same) if same else 'none'}; {NOTE}) are listed once.\n\n")
        for fm in ("together", "stop", "take", "trail stop", "trail take", "breakeven", "size cut", "other"):
            cells = sorted((c for c in by if fam[c] == fm), key=lambda c: -st.mean(fl(r["money_vs_ctrl_pct"]) for r in by[c]))
            body = []
            for c in cells:
                g = by[c]
                m = lambda k: st.mean(fl(r[k]) for r in g)
                mv = [fl(r["money_vs_ctrl_pct"]) for r in g]
                body.append([c, f1(m("mtm_max")), f1(max(fl(r["mtm_max"]) for r in g)), f1(m("dd_max")), f1(m("worst10_loss_pp_exUAI")), f1(m("eps_lt2_exUAI")), f"{f1(st.mean(mv))} ({f1(min(mv))} - {f1(max(mv))})", f1(m("money_pct_ref_same_phase")),
                             str(sum(bl(r["cuts_mtm"]) for r in g)), f"{sum(bl(r['dom_weak']) for r in g)} / {sum(bl(r['dom_strict']) for r in g)}", str(sum(bl(r["selective"]) for r in g)), str(sum(bl(r["lower"]) for r in g)), str(sum(bl(r["money_below_p5"]) for r in g))])
            f.write(f"## {fm}\n\n" + table(["cell", "MTM dd % mean", "MTM dd % worst", "real dd % mean", "ten worst pp mean", "eps < -2 % mean", "money % of the base without the exit, mean (min - max)", "money % of the reference, mean", "cuts (of 8)", "dom weak / strict (of 8)", "selective (of 8)",
                                                  "«lower» (of 8)", "money < p5 (of 8)"], body) + "\n\n")
    with open(f"{out}/key-cells.md", "w", encoding="utf-8") as f:
        f.write(f"# TK-1125 {TAG}: the key cells per base, the four grid phases +0 / +250 / +500 / +750 ms side by side (% of the coin's one capital)\n\n")
        for b, bn in (("W10s10", "W10s10 (W10 / p15 / share >= 0.33 on 10 / 60 s as a per-second mask)"), ("r0", "R0's gate cell (the gate on the fill)")):
            body = []
            for c, label in KEY:
                g = sorted((r for r in by[c] if r["base"] == b), key=lambda r: int(r["phase_ms"]))
                s = lambda k, fmt=f1: " / ".join(fmt(fl(r[k])) for r in g)
                body.append([f"`{c}` {label}", s("mtm_max"), s("dd_max"), s("worst10_loss_pp_exUAI"), s("eps_lt2_exUAI", lambda v: str(int(v))), s("money_vs_ctrl_pct"), s("money_pct_ref_same_phase"), s("m_w10_p5"), f"{sum(bl(r['dom_weak']) for r in g)} / {sum(bl(r['dom_strict']) for r in g)}", str(sum(bl(r["selective"]) for r in g))])
            f.write(f"## {bn}\n\n" + table(["cell", "largest MTM dd % (1-s marks)", "largest dd % realised", "ten worst episodes ex-UAI, loss pp", "episodes < -2 % ex-UAI", "money % of the same base without the exit", "money % of the same-phase reference", "money-matched null p5 of the ten worst, pp",
                                           "dominates the stack stop weak / strict (of 4)", "selective (of 4)"], body) + "\n\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else sys.argv[1])
