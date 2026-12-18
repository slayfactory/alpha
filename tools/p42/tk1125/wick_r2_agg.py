#!/usr/bin/env python3
"""TK-1125 R2 aggregation (srv, pandas): the joint grid W x floor in % x slide gate on two clocks as FLAGS on the fills of the unfiltered passes, the 3 best cells per clock as RUNS (the floor and the gate inside the engine), every cell on ONE capital per coin,
the critic's «different» rule, the ranking, the percent tables.
Owner: «почему 10 секунд? что за магические числа?» · «почему 15 процентиль?» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §1.1 and §4 (the rule for «different», verbatim in the README).
A FLAG cell (W, floor f %, gate g) = the fills of the pass (clock, W, no floor, no gate) with depth >= f % of the centre and the gate true; a refused fill is dropped, nothing re-armed, the one-price ledger is not re-run. A RUN cell = the engine with the floor and the gate inside.
Capital of a coin = the coin's capital of the E1 base (`base-per-coin.csv`); a coin without a base row: the largest realised capital over the unfiltered passes and runs (`cap_src`). Reference = the E1 composed base on the 1-s grid (1 998 fills, 56 coins);
on the event clock also R1's best cell (tau 5 s / H 8 s, W 10 s, p15 floor) re-run here. Band of a coin = the P1a range of the net $ over the four grid phases / the coin's fixed capital (pp).
Usage: python wick_r2_agg.py flags|final <dir with run-*.npz> <out dir> [ref dir]"""
import os
import sys
import json

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wick_e1_metrics import coin_metrics, POS, MS0, MS1
from wick_r1_agg import coin_table, summarize, band_table, md_table, f0, f1, f2, SIX, DEAD

FLOORS = (None, 1.0, 2.0, 3.0)                                   # % of the price
GATES = [("none",), ("d", 10.0), ("d", 15.0)] + [("a", th, q) for q in range(3) for th in (0.2, 0.33)]
SHN = ("5/30", "10/60", "20/120")
SHCOL = ("sh_5_30", "sh_10_60", "sh_20_120")
WS = (10, 20, 30, 60)


def gname(g):
    return "none" if g[0] == "none" else (f"d{g[1]:g}" if g[0] == "d" else f"a{g[1]:g}@{SHN[g[2]]}")


def fname(f):
    return "none" if f is None else f"f{f:g}"


def spec_of(name):
    """'grid W20 f1 a0.2@10/60' -> '20:1:a0.2@1' (the cell spec of `wick_r2.py`)."""
    cl, W, f, g = name.split(" ")
    if g.startswith("a"):
        th, win = g[1:].split("@")
        g = f"a{th}@{SHN.index(win)}"
    return f"{W[1:]}:{'none' if f == 'none' else f[1:]}:{g}"


def load_run(path):
    z = np.load(path, allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F = F[(F.t_in >= MS0) & (F.t_in < MS1)].reset_index(drop=True)             # the month by the entry instant, as E1 (the windows that overlap it also hold entries before / after)
    syms = z["syms"]
    F["sym"] = [str(syms[int(c)]) for c in F.coin]
    F["usd"] = F.net * POS / 1e4
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    return F, W, [str(x) for x in z["cfgs"]], str(z["clock"][0])


def mask_of(F, f, g):
    m = np.ones(len(F), bool)
    if f is not None:
        m &= (F.depth_pct >= f - 1e-12).to_numpy()
    if g[0] == "d":
        m &= (F.depth_v <= g[1] + 1e-12).to_numpy()
    elif g[0] == "a":
        m &= (F[SHCOL[g[2]]] >= g[1] - 1e-12).to_numpy()
    return m


def cell_extra(Fk, nord=None):
    """fills and the order load of a cell: fills, rung orders per fill (the grid: rung-seconds, an upper bound; the event clock: rung orders placed), exit amendments per fill (event clock only)."""
    d = dict(fills=len(Fk))
    d["orders"] = nord if nord is not None else np.nan
    d["orders_per_fill"] = (nord / len(Fk)) if (nord is not None and len(Fk)) else np.nan
    return d


def main(mode, rund, outd, refd="/data/tk1125/r1-ref"):
    os.makedirs(outd, exist_ok=True)
    b = pd.read_csv(f"{refd}/base-per-coin.csv").set_index("coin")
    bf = pd.read_csv(f"{refd}/fills-base.csv.gz")
    m = pd.read_csv(f"{refd}/metrics-by-coin-variant.csv")
    ph = m[m.variant.str.startswith("step1000-phase")].pivot(index="coin", columns="variant", values="net_usd").fillna(0.0)
    runs = {}
    for fn in sorted(os.listdir(rund)):
        if fn.startswith("run-") and fn.endswith(".npz"):
            runs[fn[4:-4]] = load_run(f"{rund}/{fn}")
    print("runs", {k: (len(v[0]), len(v[2])) for k, v in runs.items()}, flush=True)
    # pass fills: tag -> {cell name: fills}
    cells = {}
    for tag, (F, W, names, clock) in runs.items():
        for i, nm in enumerate(names):
            cells[(clock, tag, nm)] = (F[F.cfg == i], W[W.cfg == i])
    unf = {(cl, nm): v for (cl, tag, nm), v in cells.items() if tag.endswith("flags")}                      # the unfiltered passes of the flags runs
    # fixed capital: the base's; a coin without a base row: the largest over the unfiltered passes and the runs
    own = {}
    for (cl, tag, nm), (Fk, Wk) in cells.items():
        for sym, g in Fk.groupby("sym"):
            own[sym] = max(own.get(sym, 0.0), coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["capital"])
    allc = sorted(set(own) | set(b.index))
    capfix = pd.Series({s: float(b.capital[s]) if s in b.index else float(own.get(s, POS)) for s in allc})
    capsrc = pd.Series({s: "base" if s in b.index else "max over passes" for s in allc})
    band = band_table(ph, capfix)
    big = (b.trades >= 30).reindex(capfix.index).fillna(False).to_dict()
    base_tab = b.copy()
    base_exuai = float(b.net_usd.drop("UAIUSDT").sum())
    base_ex6 = float(b.net_usd.drop(SIX).sum())
    lines = []
    # --- the two references re-run and reconciled
    rec = {}
    for cl in ("grid", "event"):
        key = [k for k in unf if k[0] == cl and k[1].startswith("W10-p15-none")]
        rec[cl] = unf[key[0]][0] if key else None
    if rec["grid"] is not None:
        x = rec["grid"].sort_values(["sym", "t_in", "sd", "rung"]).reset_index(drop=True)
        y = bf.rename(columns={"coin": "sym"}).sort_values(["sym", "t_in", "sd"]).reset_index(drop=True) if "sd" in bf.columns else bf.rename(columns={"coin": "sym"}).sort_values(["sym", "t_in"]).reset_index(drop=True)
        same_n = len(x) == len(y)
        eq = same_n and np.allclose(x.t_in.to_numpy(), y.t_in.to_numpy()) and np.allclose(x.net.to_numpy(), y.net_bps.to_numpy(), atol=6e-4)
        lines.append(f"grid reference W10 / p15 / no gate re-run: {len(x)} fills against the E1 base {len(y)}; every fill equal (entry time, net bps): {bool(eq)}")
    if rec["event"] is not None:
        lines.append(f"event reference tau 5 s / H 8 s, W10 / p15 / no gate re-run: {len(rec['event'])} fills (R1 best cell: 8 532)")
    for ln in lines:
        print(ln, flush=True)
    sums, tabs = [], {}
    base_row = summarize("BASE (1-s grid, E1)", base_tab, base_tab, band, capfix, big, base_exuai, base_ex6)
    base_row.update(trades=int(b.trades.sum()), coins=int((b.trades > 0).sum()), different="reference", clock="grid", kind="reference", W=10, floor="p15", gate="none")
    sums.append(base_row)
    ref_tabs = {}

    def add(name, Fk, clock, kind, W, floor, gate, nord=None, ref_tab=None):
        tab = coin_table(Fk, capfix, capsrc) if len(Fk) else pd.DataFrame(columns=["trades", "net_pct", "net_usd", "max_dd_pct"])
        if len(Fk) == 0:
            tab = pd.DataFrame({"trades": 0, "net_pct": 0.0, "net_usd": 0.0, "max_dd_pct": 0.0, "nmsg_med": np.nan, "nmsg_1s_med": np.nan}, index=capfix.index)
        s = summarize(name, tab, base_tab, band, capfix, big, base_exuai, base_ex6)
        s.update(clock=clock, kind=kind, W=W, floor=floor, gate=gate)
        s.update(cell_extra(Fk, nord))
        s["orders_per_fill"] = s["orders_per_fill"]
        if ref_tab is not None:
            s2 = summarize(name, tab, ref_tab, band, capfix, big, float(ref_tab.net_usd.drop("UAIUSDT").sum()), float(ref_tab.net_usd.drop(SIX).sum()))
            s["different_vs_clock_ref"] = s2["different"]
            s["diff30_vs_clock_ref"] = s2["diff30"]
            s["out_above_30_vs_clock_ref"], s["out_below_30_vs_clock_ref"] = s2["out_above_30"], s2["out_below_30"]
            s["exUAI_pct_of_clock_ref"] = s2["exUAI_pct_of_base"]
        tabs[name] = tab
        sums.append(s)
        return tab

    # event reference table (R1 best cell re-run here) for the «different vs the clock's own reference» column
    if rec["event"] is not None:
        ref_tabs["event"] = coin_table(rec["event"], capfix, capsrc).reindex(capfix.index).fillna({"net_usd": 0.0, "net_pct": 0.0, "max_dd_pct": 0.0})
    # --- the flag cells: the floor in % is INSIDE the engine (one pass per clock x W x floor), the gate is a flag on the fills of the pass
    for cl in ("grid", "event"):
        for W in WS:
            for f in FLOORS:
                key = [k for k in unf if k[0] == cl and k[1] == f"W{W}-{'none' if f is None else 'f%g' % f}-none"]
                if not key:
                    continue
                Fw, Ww = unf[key[0]]
                nord = int(Ww.n_orders.sum())
                for g in GATES:
                    mk = mask_of(Fw, None, g)
                    name = f"{cl} W{W} {fname(f)} {gname(g)}"
                    add(name, Fw[mk], cl, "flag", W, fname(f), gname(g), nord if g[0] == "none" else None, ref_tabs.get(cl))
                if f is not None:                                            # the floor as a FLAG on the pass without a floor (the first look of this task): the gap to the engine
                    kn = [k for k in unf if k[0] == cl and k[1] == f"W{W}-none-none"]
                    if kn:
                        add(f"{cl} W{W} {fname(f)} none [floor as a flag]", unf[kn[0]][0][mask_of(unf[kn[0]][0], f, ("none",))], cl, "floorflag", W, fname(f), "none", None, ref_tabs.get(cl))
    # the passes themselves: the grid reconcile (p15) and the event reference
    for (cl, nm), (Fk, Wk) in unf.items():
        if nm.startswith("W10-p15-none"):
            add(f"{cl} W10 p15 none (reference re-run)", Fk, cl, "reference", 10, "p15", "none", int(Wk.n_orders.sum()), ref_tabs.get(cl))
    # --- the runs (the floor and the gate inside the engine)
    for (cl, tag, nm), (Fk, Wk) in cells.items():
        if not tag.endswith("flags"):
            add(f"{cl} RUN {nm}", Fk, cl, "run", int(nm.split("-")[0][1:]), nm.split("-")[1], nm.split("-")[2], int(Wk.n_orders.sum()), ref_tabs.get(cl))
    S = pd.DataFrame(sums)
    S["fills_pct_of_base"] = 100.0 * S.trades / base_row["trades"]
    S.to_csv(f"{outd}/cells-summary-{mode}.csv", index=False)
    C = S[S.kind.isin(["flag", "run"])].copy()
    ok = C[C.exUAI_pct_of_base >= 90.0].sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
    rank = {}
    for cl in ("grid", "event"):
        o = ok[(ok.clock == cl) & (ok.kind == "flag")] if mode == "flags" else ok[ok.clock == cl]
        rank[cl] = list(o.cell)
    todo = {cl: [spec_of(x) for x in rank[cl][:3]] for cl in ("grid", "event")} if mode == "flags" else {}
    json.dump(dict(mode=mode, cells_ranked=int(len(C)), bar_cells=int(len(ok)), rank_grid=rank["grid"][:20], rank_event=rank["event"][:20], runs_to_do=todo, notes=lines), open(f"{outd}/ranking-{mode}.json", "w"), indent=1)
    cols = ["cell", "kind", "trades", "fills_pct_of_base", "coins", "exUAI_pct_of_base", "ex6_pct_of_base", "largest_dd_pct", "largest_dd_coin", "largest_dd_exUAI_pct", "largest_dd_exUAI_coin", "worst_coin_pct", "UAI_pct", "AGT_pct", "coins_net_pos", "coins_net_neg",
            "out_above", "out_below", "out_above_30", "out_below_30", "dd_lower_coins", "dd_higher_coins", "different", "different_vs_clock_ref", "orders_per_fill", "nmsg_med", "nmsg_1s_med"]
    cols = [c for c in cols if c in S.columns]
    fm = {"largest_dd_exUAI_pct": f1, "exUAI_pct_of_base": f0, "ex6_pct_of_base": f0, "largest_dd_pct": f1, "worst_coin_pct": f1, "UAI_pct": f1, "AGT_pct": f1, "nmsg_med": f0, "nmsg_1s_med": f0, "fills_pct_of_base": f0, "orders_per_fill": f1}
    open(f"{outd}/cells-summary-{mode}.md", "w", encoding="utf-8").write("# R2 — every cell on one capital per coin; % of the coin's capital, $ only inside the ex-UAI share\n\n" + md_table(S, cols, fm) + "\n")
    allrows = []
    for nm, tab in tabs.items():
        x = tab.reindex(capfix.index).dropna(subset=["trades"]).copy()
        x = x[x.trades > 0]
        x.insert(0, "cell", nm)
        allrows.append(x)
    pd.concat(allrows).to_csv(f"{outd}/per-coin-all-cells-{mode}.csv.gz", index_label="coin")
    # --- noise band of the grid clock (P1a, the four phases, on the fixed capital)
    bandb = band.reindex(b.index)
    bigc = [c for c in b.index if b.trades[c] >= 30]
    nb = f"noise band, grid clock (P1a range of the net over the four phases / the fixed capital): median {bandb.median():.2f} pp over {len(bandb)} coins; coins with >= 30 trades: median {bandb[bigc].median():.2f} pp (n = {len(bigc)}), min {bandb[bigc].min():.2f}, max {bandb[bigc].max():.2f}"
    print(nb, flush=True)
    bandb.to_csv(f"{outd}/band-grid-one-capital.csv", header=["band_pp"], index_label="coin")
    open(f"{outd}/notes-{mode}.txt", "w", encoding="utf-8").write("\n".join(lines + [nb]) + "\n")
    # --- the ranking table to the log
    show = ["cell", "trades", "exUAI_pct_of_base", "largest_dd_pct", "largest_dd_coin", "largest_dd_exUAI_pct", "out_above_30", "out_below_30", "different"]
    for cl in ("grid", "event"):
        o = ok[ok.clock == cl].head(12)
        print(f"--- {cl}: top 12 of {int((ok.clock == cl).sum())} cells with >= 90 % of the ex-UAI money (of {int((C.clock == cl).sum())})", flush=True)
        print(o[show].to_string(index=False), flush=True)
    if mode == "final":
        marginals(S, outd)
        floorflag_table(S, outd)
        final_outputs(S, tabs, cells, b, bf, capfix, band, outd)
    return S, capfix, capsrc, band, tabs


def floorflag_table(S, outd):
    """The floor as a FLAG on the pass without a floor against the floor INSIDE the engine (gate none), per clock, W and floor: fills, ex-UAI money share, largest drawdown, coins outside the band above / below (>= 30 trades)."""
    lines = ["# R2 — the floor in % as a FLAG on the pass without a floor, against the floor INSIDE the engine (gate none)", "", "| clock | W s | floor % | fills flag / engine | ex-UAI money % flag / engine | largest dd % flag / engine | outside band >= 30 tr. flag / engine |", "|---|---|---|---|---|---|---|"]
    for cl in ("grid", "event"):
        for W in WS:
            for f in FLOORS[1:]:
                a = S[S.cell == f"{cl} W{W} {fname(f)} none [floor as a flag]"]
                e = S[S.cell == f"{cl} W{W} {fname(f)} none"]
                if len(a) and len(e):
                    a, e = a.iloc[0], e.iloc[0]
                    lines.append(f"| {cl} | {W} | {f:g} | {int(a.trades)} / {int(e.trades)} | {a.exUAI_pct_of_base:.0f} / {e.exUAI_pct_of_base:.0f} | {a.largest_dd_pct:.1f} / {e.largest_dd_pct:.1f} | {int(a.out_above_30)} / {int(a.out_below_30)} / {int(e.out_above_30)} / {int(e.out_below_30)} |")
    open(f"{outd}/floor-flag-vs-engine.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")


def marginals(S, outd):
    """What drives the tail and the money: per clock, per axis value, over the 144 ranked flag cells (the other two axes free): the number of cells, the cells with >= 90 % of the ex-UAI money, and the min / median / max of the largest drawdown among them."""
    Fl = S[S.kind == "flag"].copy()
    lines = ["# R2 marginals over the ranked flag cells (144 per clock; the other axes free). dd = the largest coin drawdown % of its fixed capital; money = the ex-UAI share of the base's, a pooled cost column", ""]
    for cl in ("grid", "event"):
        X = Fl[Fl.clock == cl]
        for axis, label in (("W", "leg window W, s"), ("floor", "floor in % of the price"), ("gate", "gate")):
            lines += [f"## {cl} — by {label}", "", "| value | cells | cells with money >= 90 % | largest dd %: min / median / max (all) | largest dd %: min / median / max (money >= 90 %) | fills: min / median / max | coins outside band above / below, >= 30 trades: median |", "|---|---|---|---|---|---|---|"]
            for v, g in X.groupby(axis, sort=False):
                ok = g[g.exUAI_pct_of_base >= 90.0]
                f = lambda d: "n/a" if len(d) == 0 else f"{d.min():.1f} / {d.median():.1f} / {d.max():.1f}"
                lines.append(f"| {v} | {len(g)} | {len(ok)} | {f(g.largest_dd_pct)} | {f(ok.largest_dd_pct)} | {int(g.trades.min())} / {int(g.trades.median())} / {int(g.trades.max())} | {g.out_above_30.median():.0f} / {g.out_below_30.median():.0f} |")
            lines.append("")
    open(f"{outd}/marginals.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
    K = S.groupby(["clock", "kind"]).size()
    open(f"{outd}/cell-counts.txt", "w").write(K.to_string() + "\n")
    print(K.to_string(), flush=True)


MULT = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0]
EPIS = (("UAIUSDT", "2026-11-08", "UAI 08.11 (base: 10 fills, one stack)"), ("SIRENUSDT", "2026-10-16", "SIREN 16.10"), ("QUSDT", "2026-10-27", "Q 27.10"), ("IRYSUSDT", "2026-10-23", "IRYS 23.10"))


def final_outputs(S, tabs, cells, b, bf, capfix, band, outd):
    """The best RUN cell by the written rule (the largest drawdown among the runs that keep >= 90 % of the ex-UAI money; none -> the ex-UAI money, a fallback written after the look): per-coin table, four episodes, flag-vs-run, windows status, the layer."""
    R = S[S.kind == "run"].copy()
    okr = R[R.exUAI_pct_of_base >= 90.0].sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
    note = "ranked by the largest drawdown among the runs with >= 90 % of the ex-UAI money"
    if len(okr) == 0:
        okr = R.sort_values("exUAI_pct_of_base", ascending=False)
        note = "NO run keeps >= 90 % of the ex-UAI money: ranked by the ex-UAI money (a fallback written after the look)"
    best = str(okr.cell.iloc[0])
    print("best run:", best, "|", note, flush=True)
    # flag against run
    rows = []
    for _, r in R.iterrows():
        nm = r.cell.replace(" RUN ", " ")
        cl, cellname = r.cell.split(" RUN ")
        W, fl, g = cellname.split("-")
        fk = S[S.cell == f"{cl} {W} {fl} {g}"]
        if len(fk):
            f = fk.iloc[0]
            rows.append(dict(cell=r.cell, fills_flag=int(f.trades), fills_run=int(r.trades), exUAI_flag=f.exUAI_pct_of_base, exUAI_run=r.exUAI_pct_of_base, dd_flag=f.largest_dd_pct, dd_run=r.largest_dd_pct, out30_flag=f"{int(f.out_above_30)} / {int(f.out_below_30)}", out30_run=f"{int(r.out_above_30)} / {int(r.out_below_30)}",
                             different_flag=f.different, different_run=r.different))
    if rows:
        D = pd.DataFrame(rows)
        D.to_csv(f"{outd}/flag-vs-run.csv", index=False)
        open(f"{outd}/flag-vs-run.md", "w", encoding="utf-8").write("# R2 — the gate as a FLAG on the fills of the pass (a refused fill dropped, nothing re-armed) against the same cell as a RUN (the gate inside the engine)\n\n" + md_table(D, list(D.columns), {c: f0 for c in ("exUAI_flag", "exUAI_run")} | {c: f1 for c in ("dd_flag", "dd_run")}) + "\n")
    # per-coin table of the best run (the owner's percent set, $ last)
    t = tabs[best].reindex(capfix.index)
    t["base_net_pct"] = b.net_pct.reindex(capfix.index)
    t["band_pp"] = band
    d = t.net_pct.astype(float).fillna(0.0) - t.base_net_pct.fillna(0.0)
    t["vs_base"] = np.where(d > band, "above", np.where(d < -band, "below", "inside"))
    t = t[t.trades.notna() & (t.trades > 0)]
    out_cols = ["trades", "episodes", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct", "capital", "capital_own", "cap_src", "base_net_pct", "band_pp", "vs_base", "nmsg_med", "net_usd"]
    t[out_cols].to_csv(f"{outd}/best-cell-per-coin.csv", index_label="coin")
    tt = t[out_cols].reset_index().rename(columns={"index": "coin"})
    num = {c: f2 for c in out_cols if c not in ("trades", "episodes", "capital", "capital_own", "cap_src", "vs_base", "max_losses_row", "nmsg_med", "net_usd")}
    num.update({"trades": f0, "episodes": f0, "capital": f0, "capital_own": f0, "max_losses_row": f0, "nmsg_med": f0, "net_usd": f0})
    open(f"{outd}/best-cell-per-coin.md", "w", encoding="utf-8").write(f"# R2 best run {best} — per coin, % of the fixed capital, $ last\n\n" + md_table(tt, ["coin"] + out_cols, num) + "\n")
    # windows status
    lines = []
    for (cl, tag, nm), (Fk, Wk) in cells.items():
        lines.append(f"{cl} {tag} {nm}: windows {len(Wk)}, status " + str(Wk.status.value_counts().sort_index().astype(int).to_dict()) + f", rung orders {int(Wk.n_orders.sum())}, rejected one-price {int(Wk.n_rej_price.sum())}, target guard {int(Wk.n_rej_target.sum())}")
    open(f"{outd}/windows-status.txt", "w").write("\n".join(lines) + "\n")
    # the four episodes: base fills against the best run
    cl_, nm_ = best.split(" RUN ")
    x = [Fk for (cl, tag, nm), (Fk, Wk) in cells.items() if cl == cl_ and nm == nm_][0].copy()
    x["day"] = pd.to_datetime(x.t_in, unit="ms").dt.strftime("%Y-%m-%d")
    y = bf.copy()
    y["usd"] = y.net_bps * POS / 1e4
    y["day"] = pd.to_datetime(y.t_in, unit="ms").dt.strftime("%Y-%m-%d")
    el = [f"# R2 the four episodes of the record — base vs {best} (by coin and UTC entry date; net % of the coin's fixed capital)", "", "| episode | base fills | base net % | cell fills | cell net % |", "|---|---|---|---|---|"]
    for coin, day, name in EPIS:
        a = y[(y.coin == coin) & (y.day == day)]
        c = x[(x.sym == coin) & (x.day == day)]
        cap = capfix.get(coin, np.nan)
        el.append(f"| {name} | {len(a)} | {100 * a.usd.sum() / cap:.1f} | {len(c)} | {100 * c.usd.sum() / cap:.1f} |")
    open(f"{outd}/four-episodes.md", "w", encoding="utf-8").write("\n".join(el) + "\n")
    print("\n".join(el), flush=True)
    # the layer
    x = x.sort_values(["coin", "t_in"], kind="stable")
    rows = pd.DataFrame(dict(coin=x.coin.astype(int), D=x.D.astype(np.int64), setting=4, vid=0, sd=x.sd.astype(int), rung=x.rung.astype(int), d_sig=[MULT[int(r)] for r in x.rung], mult=[MULT[int(r)] for r in x.rung],
                             t_in=x.t_in.astype(np.int64), p_in=x.p_in, t_out=x.t_out.astype(np.int64), p_out=x.p_out, how=x.how.astype(int), net=x.net, level=x.level, centre=x.centre, usd=x.usd, sym=x.sym, k=0, pos=POS))
    os.makedirs(f"{outd}/layer-run", exist_ok=True)
    rows.to_csv(f"{outd}/layer-run/fills.csv.gz", index=False, float_format="%.17g")
    per = rows.groupby("sym").usd.sum()
    pd.DataFrame(dict(coin=per.index, r2_usd=[repr(float(v)) for v in per.values])).to_csv(f"{outd}/layer-run/per-coin-last-2-months.csv", index=False)
    json.dump(dict(best=best, note=note, ranking=list(okr.cell)), open(f"{outd}/best.json", "w"), indent=1)
    print("r2 layer fills", len(rows), "coins", len(per), "usd", round(float(rows.usd.sum()), 2), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
