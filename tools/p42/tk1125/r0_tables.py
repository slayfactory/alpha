#!/usr/bin/env python3
"""TK-1125 R0: markdown tables from the files of `r0_one_capital.py` (cells-all.csv, per-coin-one-capital.csv.gz, band-one-capital.csv).

Usage:  python r0_tables.py <out dir of r0_one_capital.py> <data/wick-only dir>      (seconds)
"""
import os
import sys
import numpy as np
import pandas as pd

OUT, ROOT = sys.argv[1], sys.argv[2]
c = pd.read_csv(os.path.join(OUT, "cells-all.csv"))
per = pd.read_csv(os.path.join(OUT, "per-coin-one-capital.csv.gz"))
bt = pd.read_csv(os.path.join(OUT, "band-one-capital.csv"), index_col=0)
b = pd.read_csv(os.path.join(ROOT, "e1-exit-grid/base-per-coin.csv")).set_index("coin")
NAMED = ["UAIUSDT", "SIRENUSDT", "QUSDT", "IRYSUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT"]
nr = c[c.ref != "(reference)"].copy()
nr["out"] = nr.outA.astype(int).astype(str) + " / " + nr.outB.astype(int).astype(str)
nr["out30"] = nr.outA30.astype(int).astype(str) + " / " + nr.outB30.astype(int).astype(str)
nr["out30_xU"] = nr.outA30_xU.astype(int).astype(str) + " / " + nr.outB30_xU.astype(int).astype(str)
nr["out30_x6"] = nr.outA30_x6.astype(int).astype(str) + " / " + nr.outB30_x6.astype(int).astype(str)
nr["udn"] = nr.up.astype(int).astype(str) + " / " + nr["eq"].astype(int).astype(str) + " / " + nr.dn.astype(int).astype(str)
nr["dd_ld"] = nr.ddlow.astype(int).astype(str) + " / " + nr.ddhigh.astype(int).astype(str)
nr["worstc"] = nr.worst.round(1).astype(str) + " " + nr.worst_coin.str.replace("USDT", "")
nr["ddc"] = nr.maxdd.round(1).astype(str) + " " + nr.maxdd_coin.str.replace("USDT", "")


def md(df, cols, heads=None, fmt=None):
    heads = heads or cols
    fmt = fmt or {}
    L = ["| " + " | ".join(heads) + " |", "|" + "---|" * len(cols)]
    for _, r in df.iterrows():
        cs = []
        for k in cols:
            v = r[k]
            if isinstance(v, (float, np.floating)):
                cs.append("" if np.isnan(v) else fmt.get(k, "{:.1f}").format(v))
            else:
                cs.append(str(v).replace("|", "·"))
        L.append("| " + " | ".join(cs) + " |")
    return "\n".join(L)


out = []
P = out.append
HEAD = ["cell", "trades", "above / equal / below ($ vs ref)", "outside band above / below, all coins", "same, >= 30-trade coins (17)", "same, UAI out (16)", "same, six out (11)",
        "dd lower / higher (coins)", "largest dd %", "largest dd % UAI out", "worst coin %", "ex-UAI money %", "ex-six money %", "differs"]
COLS = ["cell", "trades", "udn", "out", "out30", "out30_xU", "out30_x6", "dd_ld", "ddc", "maxdd_xU", "worstc", "money_xU_base", "money_x6_base", "differs"]
FM = {"money_xU_base": "{:.0f}", "money_x6_base": "{:.0f}", "maxdd_xU": "{:.1f}"}

# ---- A: capital
P("## A. The denominator: how many (cell, coin) pairs change capital against the base, per table\n")
tb = per[per.trades > 0].copy()
tb["cap_base"] = tb.coin.map(b.capital)
tb["diff"] = tb.cap_own != tb.cap_base
A = tb.groupby("table").agg(pairs=("diff", "size"), pairs_changed=("diff", "sum"), coins=("coin", "nunique")).reset_index()
A["coins_with_any_change"] = [int(tb[(tb.table == t) & tb["diff"]].coin.nunique()) for t in A.table]
A["share_pairs_%"] = 100 * A.pairs_changed / A.pairs
P(md(A, ["table", "pairs", "pairs_changed", "share_pairs_%", "coins", "coins_with_any_change"], ["table", "(cell, coin) pairs with trades", "pairs on another capital than the base", "share %", "coins", "coins that change capital in at least one cell"], {"share_pairs_%": "{:.0f}"}))
P("")
P(f"P1a phases: {int(bt.cap_phases_differ.sum())} of {len(bt)} coins change capital between the four phases (the critic: 42 of 57).\n")

# ---- B: band
P("## B. The P1a noise band on the base capital, the 17 coins with >= 30 base trades\n")
big = bt[bt.trades_base >= 30].copy()
big.insert(0, "coin", big.index.str.replace("USDT", ""))
P(md(big.sort_values("band_pp_one_cap", ascending=False), ["coin", "trades_base", "episodes_open_stack_base", "cap_base", "cap_phase_min", "cap_phase_max", "band_pp_file_own_cap", "band_pp_one_cap"],
     ["coin", "trades", "episodes (open stack)", "base capital $", "phase capital min $", "phase capital max $", "band pp as written (each phase on its own capital)", "band pp on the base capital"],
     {"trades_base": "{:.0f}", "episodes_open_stack_base": "{:.0f}", "cap_base": "{:.0f}", "cap_phase_min": "{:.0f}", "cap_phase_max": "{:.0f}", "band_pp_file_own_cap": "{:.2f}", "band_pp_one_cap": "{:.2f}"}))
P("")
P(f"Median band, 17 coins >= 30 trades: as written {big.band_pp_file_own_cap.median():.2f} pp, on the base capital {big.band_pp_one_cap.median():.2f} pp; all {len(bt)} coins: {bt.band_pp_file_own_cap.median():.2f} -> {bt.band_pp_one_cap.median():.2f} pp. "
  f"Coins whose band moves by more than 1 pp: {int(((bt.band_pp_file_own_cap - bt.band_pp_one_cap).abs() > 1).sum())} of {len(bt)}; by more than 20 %: {int(((bt.band_pp_file_own_cap - bt.band_pp_one_cap).abs() > 0.2 * bt.band_pp_file_own_cap).sum())}.\n")

# ---- C: families
P("## C. Exit families (E1, E2) on one capital: how many rules differ from the centre exit by the rule\n")
fam = nr[nr.table.isin(["E1 exits", "E2 exits"])].copy()
fam["pass90"] = fam.money_xU_base >= 90
rows = []
for (t, f), g in fam.groupby(["table", "family"], sort=False):
    ok = g[g.pass90]
    rows.append(dict(table=t, family=f, rules=len(g), below=(g.differs == "YES below").sum(), above=(g.differs == "YES above").sum(), none=g.differs.str.startswith("no").sum(),
                     dd_min=g.maxdd.min(), dd_med=g.maxdd.median(), dd_max=g.maxdd.max(), n90=len(ok), dd_min90=ok.maxdd.min() if len(ok) else np.nan, money_max=g.money_xU_base.max()))
F = pd.DataFrame(rows)
P(md(F, ["table", "family", "rules", "below", "above", "none", "dd_min", "dd_med", "dd_max", "n90", "dd_min90", "money_max"],
     ["table", "family (code)", "rules", "differ below", "differ above", "do not differ", "largest dd %: min", "median", "max", "rules with >= 90 % ex-UAI money", "their smallest largest dd %", "highest ex-UAI money %"],
     {"rules": "{:.0f}", "below": "{:.0f}", "above": "{:.0f}", "none": "{:.0f}", "n90": "{:.0f}", "money_max": "{:.0f}"}))
P("")

# ---- D: ranking
P("## D. All cells with >= 90 % of the base's ex-UAI money, ranked by the largest drawdown (the critic's rule), top 30\n")
rk = nr[nr.money_xU_base >= 90].sort_values("maxdd").head(30).copy()
rk.insert(0, "tbl", rk.table)
P(md(rk, ["tbl"] + COLS, ["table"] + HEAD, FM))
P("")
P(f"Cells with >= 90 % ex-UAI money: {int((nr.money_xU_base >= 90).sum())} of {len(nr)}; of them the largest dd below 30 %: {int(((nr.money_xU_base >= 90) & (nr.maxdd < 30)).sum())}; below 20 %: {int(((nr.money_xU_base >= 90) & (nr.maxdd < 20)).sum())}.\n")

# ---- E: the critic's exit rows and the centre-exit gates
P("## E. The critic's rows (his §1.2 and §1.3) on the band of one capital\n")
ex_names = [("E1 exits", x) for x in ["ttakeI4V", "take2V", "stop2d", "stop4d", "cut2d", "take0.5d", "tstop_a0_b0.25", "stop1d", "ttakeII_f0.75_k4V"]] + [("E2 exits", x) for x in ["nstop8N", "ntake2N", "ctrfrz30s", "takepct0.5", "nstop2N"]]
E = pd.concat([nr[(nr.table == t) & (nr.cell == x)] for t, x in ex_names])
P("Exits (centre exit is the reference; E2 rows from E2's own base, identical to E1's):\n")
P(md(E, ["tbl" if False else "table"] + COLS, ["table"] + HEAD, FM))
P("")
G = nr[(nr.table == "E1 gates") & (nr.cell.str.startswith("centre"))]
P("Entry gates and caps on the centre exit (reference: the base):\n")
P(md(G, COLS, HEAD, FM))
P("")

# ---- F: P1a, P1b, N2
P("## F. P1a, P1b, N2 on one capital\n")
for t in ["P1a step / phase", "P1b leg / floor", "N2 nonsense", "E1 latency"]:
    P(f"### {t}\n")
    g = nr[nr.table == t]
    cl = COLS + (["episodes_med_big"] if t in ("P1b leg / floor", "N2 nonsense") else [])
    hd = HEAD + (["episodes per coin (median, >= 30-trade coins)"] if t in ("P1b leg / floor", "N2 nonsense") else [])
    fm = dict(FM)
    fm["episodes_med_big"] = "{:.0f}"
    P(md(g, cl, hd, fm))
    P("")

# P1b spec 2.4 recount
P("### P1b against the band, in the format of spec §2.4 (inside / outside above / outside below; 56 base coins, and the 32 with >= 10 base trades)\n")
pb = per[per.table == "P1b leg / floor"].copy()
pb["t_base"] = pb.coin.map(b.trades)
rows = []
for cell, g in pb.groupby("cell", sort=False):
    if cell.startswith("W10 p15"):
        continue
    g10 = g[g.t_base >= 10]
    f = lambda x: f"{(x.outside == 'inside').sum()} / {(x.outside == 'above').sum()} / {(x.outside == 'below').sum()}"
    rows.append(dict(variant=cell, all56=f(g), big32=f(g10)))
P(md(pd.DataFrame(rows), ["variant", "all56", "big32"], ["variant", "56 coins: inside / above / below", "32 coins >= 10 base trades"]))
P("")

# ---- G: re-entry
P("### E1 re-entry (reference: the same exit rule without re-entry, E1 exits), centre-exit and stop4d / cut2d rows only\n")
g = nr[(nr.table == "E1 re-entry") & nr.cell.str.endswith(("| base", "| stop4d", "| cut2d"))]
P(md(g, COLS, HEAD, FM))
P("")

# ---- H: named coins
P("## H. The seven named coins, net % of the ONE capital (max drawdown %; trades), corrected spec §4.3 and §4.4\n")
sel = [("E1 exits", x) for x in ["base", "stop1d", "stop4d", "cut2d", "tstop_a0_b0.25", "ttakeI4V"]] + [("E2 exits", x) for x in ["ctrfrz30s", "takepct0.5", "nstop2N", "nstop8N"]] + \
      [("E1 gates", "centre (base) | " + x) for x in ["wick age <= 3 h", "wick age <= 6 h", "wick age <= 12 h", "approach share >= 0.2", "approach share >= 0.33", "approach share >= 0.5", "depth <= 10 V", "depth <= 15 V", "cap 1", "cap 2",
                                                       "pre sweep $ >= own earlier median", "no swing point of 4 h within 10 V beyond the entry"]]
rows = []
for t, x in sel:
    g = per[(per.table == t) & (per.cell == x)].set_index("coin")
    r = {"table": t, "cell": x}
    for k in NAMED:
        r[k.replace("USDT", "")] = f"{g.loc[k, 'net_pct']:.1f} ({g.loc[k, 'dd']:.1f}; {int(g.loc[k, 'trades'])})"
    rows.append(r)
P(md(pd.DataFrame(rows), ["table", "cell"] + [k.replace("USDT", "") for k in NAMED]))
P("")


# ---- L: how many coins change their inside / above / below label between the spec's method (each cell on its OWN capital, band as written) and one capital
P("## L. The thesis check: coins whose label (inside / outside above / outside below) changes between the spec's method and one capital\n")
P("Spec's method: net % of the cell on its OWN capital minus net % of the reference on ITS own capital, against the band as written in `noise-band.csv` (each phase on its own capital). One capital: base capital for both, band on the base capital.\n")
band0 = bt.band_pp_file_own_cap.reindex(b.index)
per["own_pct"] = 100 * per.net_usd / per.cap_own
own = {k: g.set_index("coin").own_pct for k, g in per.groupby(["table", "cell"])}
REFX = {}
for _, r in nr.iterrows():
    ref = r.ref
    rt_, rc = (ref.split(": ", 1) if (": " in ref and ref.split(": ", 1)[0].startswith("E1 exits")) else (r.table, ref))
    d_own = own[(r.table, r.cell)] - own[(rt_, rc)]
    spec = np.where(d_own > band0, "above", np.where(d_own < -band0, "below", "inside"))
    new = per[(per.table == r.table) & (per.cell == r.cell)].set_index("coin").outside.reindex(b.index).values
    REFX[(r.table, r.cell)] = (int((spec != new).sum()), int((spec == "above").sum()), int((spec == "below").sum()))
nr["relabel"] = [REFX[(t, c_)][0] for t, c_ in zip(nr.table, nr.cell)]
nr["specA"] = [REFX[(t, c_)][1] for t, c_ in zip(nr.table, nr.cell)]
nr["specB"] = [REFX[(t, c_)][2] for t, c_ in zip(nr.table, nr.cell)]
L = nr.groupby("table").agg(cells=("cell", "size"), cells_ge3=("relabel", lambda s: int((s >= 3).sum())), med=("relabel", "median"), mx=("relabel", "max")).reset_index()
P(md(L, ["table", "cells", "cells_ge3", "med", "mx"], ["table", "cells", "cells where >= 3 coins change label", "median coins relabelled", "max"], {"cells": "{:.0f}", "cells_ge3": "{:.0f}", "med": "{:.0f}", "mx": "{:.0f}"}))
P("")
P("Named rows (outside the band above / below, all coins): spec's method -> one capital\n")
nm = [("E2 exits", "ctrfrz30s"), ("E1 gates", "centre (base) | cap 1"), ("E1 gates", "centre (base) | cap 2"), ("E1 gates", "centre (base) | depth <= 10 V"), ("E1 exits", "stop4d"), ("E1 exits", "cut2d"),
      ("P1b leg / floor", "W3"), ("P1b leg / floor", "W60"), ("P1b leg / floor", "q50"), ("P1b leg / floor", "nofloor"), ("P1a step / phase", "step250-scaled"), ("P1a step / phase", "step2000-scaled")]
rows = []
for t, x in nm:
    r = nr[(nr.table == t) & (nr.cell == x)].iloc[0]
    rows.append(dict(cell=f"{t}: {x}", spec=f"{int(r.specA)} / {int(r.specB)}", one=f"{int(r.outA)} / {int(r.outB)}", relabel=int(r.relabel)))
P(md(pd.DataFrame(rows), ["cell", "spec", "one", "relabel"], ["cell", "spec's method", "one capital", "coins relabelled"], {"relabel": "{:.0f}"}))
P("")

# ---- I: reproduction of the critic's recount with HIS band (as written in the file), as a check of this script
P("## I. Check: the critic's recount reproduced (his band = the file's, own capitals; his columns: outside above / below (>= 30-trade coins), largest dd %, worst coin %, ex-UAI money %)\n")
CR = {  # critic record section 1.2 / 1.3: (outside A, B, A30, B30, largest dd, worst coin, ex-UAI money)
    ("E1 exits", "ttakeI4V"): (2, 4, 1, 1, 17.6, -17.6, 67), ("E1 exits", "stop2d"): (1, 2, 1, 1, 33.8, -31.4, 73), ("E1 exits", "stop4d"): (0, 1, 0, 1, 47.1, -44.7, 82),
    ("E1 exits", "cut2d"): (0, 1, 0, 1, 43.7, -41.3, 86), ("E1 exits", "take0.5d"): (4, 1, 0, 0, 51.8, -49.4, 86), ("E1 exits", "tstop_a0_b0.25"): (7, 27, 3, 8, 11.4, -10.4, -19),
    ("E1 exits", "take2V"): (3, 3, 1, 0, 19.2, -17.1, 68),
    ("E2 exits", "nstop8N"): (1, 3, 1, 2, 18.2, -16.2, 75), ("E2 exits", "ntake2N"): (4, 3, 1, 1, 20.4, -14.1, 69),
    ("E1 gates", "centre (base) | approach share >= 0.2"): (3, 2, 3, 0, 16.9, -16.9, 122), ("E1 gates", "centre (base) | approach share >= 0.33"): (3, 9, 3, 2, 13.7, -13.7, 95),
    ("E1 gates", "centre (base) | depth <= 15 V"): (1, 1, 1, 0, 20.7, -18.7, 104), ("E1 gates", "centre (base) | depth <= 10 V"): (1, 3, 1, 0, 20.7, -18.4, 95),
    ("E1 gates", "centre (base) | cap 2"): (2, 10, 2, 3, 14.8, -13.0, 57), ("E1 gates", "centre (base) | cap 1"): (2, 13, 2, 5, 7.6, -6.4, 33),
    ("E1 gates", "centre (base) | wick age <= 3 h"): (4, 19, 4, 6, 8.0, -2.8, 31), ("E1 gates", "centre (base) | wick age <= 6 h"): (5, 18, 4, 5, 7.6, -3.4, 67)}
rows = []
for (t, x), v in CR.items():
    r = nr[(nr.table == t) & (nr.cell == x)].iloc[0]
    mine = (int(r.outA_oldband), int(r.outB_oldband), int(r.outA30_oldband), int(r.outB30_oldband), round(r.maxdd, 1), round(r.worst, 1), round(r.money_xU_base))
    ok = all(abs(a - b_) <= (0.15 if i in (4, 5) else (1.5 if i == 6 else 0)) for i, (a, b_) in enumerate(zip(mine, v)))
    rows.append(dict(cell=f"{t}: {x}", critic="{} / {} ({} / {}); {}; {}; {}".format(*v), mine="{} / {} ({} / {}); {}; {}; {}".format(*mine), same="yes" if ok else "differs"))
R = pd.DataFrame(rows)
P(md(R, ["cell", "critic", "mine", "same"], ["cell", "critic's record", "this script, his band", "same"]))
P("")
P(f"{(R.same == 'yes').sum()} of {len(R)} rows reproduced; the one that differs (approach share >= 0.33, ex-UAI money 91 % against 95 %) is a flag the critic recounted himself from the fills (1 363 kept fills against E1's file 1 357).\n")

# ---- J: the base per coin, the executor's result-table columns, with episodes and the band on this capital
bb = b.copy()
ep = pd.read_csv(os.path.join(OUT, "episodes-per-coin.csv"))
epb = ep[ep.table == "E1 / E2 / P1a base"].set_index("coin")
bb["episodes"] = epb.episodes_open_stack.reindex(bb.index)
bb["episodes60"] = epb.episodes_chain60.reindex(bb.index)
bb["band"] = bt.band_pp_one_cap.reindex(bb.index)
bb["coin_s"] = bb.index.str.replace("USDT", "")
bb["mfe"] = bb.mfe_med_pct.map("{:.2f}".format) + " / " + bb.mfe_min_pct.map("{:.2f}".format)
bb["mae"] = bb.mae_med_pct.map("{:.2f}".format) + " / " + bb.mae_worst_pct.map("{:.2f}".format)
bb = bb.sort_values("net_pct", ascending=False)
with open(os.path.join(OUT, "base-per-coin-one-capital.md"), "w", encoding="utf-8") as fh:
    fh.write("# The composed base per coin on its one capital (E1 base = E2 base = P1a phase +0 = P1b W10 p15), 56 coins\n\n")
    fh.write("Capital = most positions open at one instant x 500 $. Episodes = open stacks (a fill starts a new episode when no earlier fill of the coin is still open); in brackets the 60-s entry chains. "
             "Sharpe = mean / std of 31 daily returns, not annualised. MFE / MAE = median / worst, % of the entry price. Band = the P1a noise band on this capital, pp. $ last.\n\n")
    fh.write(md(bb, ["coin_s", "trades", "episodes", "episodes60", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe", "mae", "band", "capital", "net_usd"],
                ["coin", "trades", "episodes (open stack)", "episodes (60-s chain)", "net %", "gross profit %", "gross loss %", "max dd %", "Sharpe", "best trade %", "worst trade %", "max losses in a row", "win %", "MFE % med / worst", "MAE % med / worst", "band pp", "capital $", "net $"],
                {"trades": "{:.0f}", "episodes": "{:.0f}", "episodes60": "{:.0f}", "net_pct": "{:.2f}", "gross_profit_pct": "{:.2f}", "gross_loss_pct": "{:.2f}", "max_dd_pct": "{:.2f}", "sharpe": "{:.2f}", "best_pct": "{:.2f}",
                 "worst_pct": "{:.2f}", "max_losses_row": "{:.0f}", "win_pct": "{:.1f}", "band": "{:.2f}", "capital": "{:.0f}", "net_usd": "{:.0f}"}))
    fh.write("\n")

# ---- K: capital changes per coin and table (csv)
cc = per[per.trades > 0].copy()
cc["cap_base"] = cc.coin.map(b.capital)
cc = cc.groupby(["table", "coin"]).agg(cells=("cell", "size"), cells_other_capital=("cap_own", lambda s: int((s != cc.loc[s.index, "cap_base"]).sum())), cap_base=("cap_base", "first"),
                                       cap_min=("cap_own", "min"), cap_max=("cap_own", "max")).reset_index()
cc.to_csv(os.path.join(OUT, "capital-changes.csv"), index=False)

open(os.path.join(OUT, "tables.md"), "w", encoding="utf-8").write("\n".join(out))
print("tables.md", sum(len(x) for x in out))
