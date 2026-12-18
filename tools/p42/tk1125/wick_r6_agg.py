#!/usr/bin/env python3
"""TK-1125 R6 aggregation (srv, pandas): every selector cell on ONE capital per coin, the critic's «different» rule against the E1 composed base, the coins in both lists / new / dropped, the control, the A5 and A3 splits of the new fills.
Owner: «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» · «все нужно в ПРОЦЕНТАХ!»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §1.1 (one capital per coin) and §4 (the rule for «different», verbatim in the README).
Capital of a coin = the coin's capital of the E1 base (`base-per-coin.csv`) for every coin the base trades; a coin new to the list gets the capital of its OWN run in the first cell (the first file), the same for every later cell. Band of a coin = R0's band on that capital (`band-one-capital.csv`, band_pp_one_cap, pp); a new coin has none (the band needs the four phase runs).
Rule for «different» (verbatim): «a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the >= 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest drawdown subject to >= 90 % of the ex-UAI money. Every cell looked at is counted.»
Reference = the E1 composed base (1 998 fills, 56 coins traded). Two readings, both counted: (all) the base's coins, a coin the cell never trades = 0 on its capital (the selector dropped it); (both) only the coins traded in both lists.
Usage: python wick_r6_agg.py <dir with run-c*.npz> <out dir> <E1 ref dir (base-per-coin.csv, fills-base.csv.gz)> <R0 band csv> <control run-ctrl.npz> <R3 run-main.npz> [<events.npz>]"""
import os
import sys
import glob
import json

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wick_e1_metrics import coin_metrics, POS
import wick_r3_agg as ra

MS0, MS1 = ra.MS0, ra.MS1
SIX = ra.SIX
NAMED = ra.NAMED
f0, f1, f2, md_table = ra.f0, ra.f1, ra.f2, ra.md_table
MCOLS = ["trades", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct", "capital", "net_usd"]
HEADS = {"trades": "trades", "net_pct": "net %", "gross_profit_pct": "gross profit %", "gross_loss_pct": "gross loss %", "max_dd_pct": "max dd %", "sharpe": "Sharpe", "best_pct": "best trade %", "worst_pct": "worst trade %",
         "max_losses_row": "max losses in a row", "win_pct": "win %", "mfe_med_pct": "MFE med %", "mfe_min_pct": "MFE worst %", "mae_med_pct": "MAE med %", "mae_worst_pct": "MAE worst %", "capital": "capital $", "net_usd": "net $"}
FMT = {c: f2 for c in MCOLS}
FMT.update({c: f0 for c in ("trades", "max_losses_row", "capital", "net_usd")})


def load_runs(rund):
    """-> {cell name: (F, W)} over every run-c*.npz of the dir (the month cut by the entry instant, as R3 / E1)."""
    cells = {}
    for p in sorted(glob.glob(f"{rund}/run-c[0-9]*.npz")):
        F, W, names, cl = ra.load_run(p)
        for i, nm in enumerate(names):
            cells[nm] = (F[F.cfg == i].copy(), W[W.cfg == i].copy(), p)
    return cells


def sel_md(df, title):
    t = df.copy()
    t.insert(0, "coin", t.index)
    cols = ["coin", "row"] + MCOLS
    return f"\n### {title}\n\n" + md_table(t.rename(columns=HEADS), [HEADS.get(c, c) for c in cols], {HEADS[c]: v for c, v in FMT.items()}) + "\n"


def table_rows(base, tab, coins, label_b, label_r):
    """Rows of one coin group: the base row and the cell row of each coin (the base row only for a dropped group, the cell row only for a new group)."""
    out = []
    for c in coins:
        if label_b and c in base.index:
            r = base.loc[c, MCOLS].astype(float).to_dict()
            r.update(coin=c, row=label_b)
            out.append(r)
        if label_r and c in tab.index and tab.loc[c, "trades"] > 0:
            r = tab.loc[c, MCOLS].astype(float).to_dict()
            r.update(coin=c, row=label_r)
            out.append(r)
    d = pd.DataFrame(out)
    return d.set_index("coin") if len(d) else d


def main(rund, outd, refd, bandf, ctrl_npz, r3_npz, events=None):
    os.makedirs(outd, exist_ok=True)
    cells = load_runs(rund)
    names = list(cells)
    b = pd.read_csv(f"{refd}/base-per-coin.csv").set_index("coin")
    bf = pd.read_csv(f"{refd}/fills-base.csv.gz")
    bd = pd.read_csv(bandf).set_index("coin")
    capfix = b.capital.astype(float).to_dict()
    first = cells[names[0]][0]
    for sym, g in first.groupby("sym"):
        if sym not in capfix:
            capfix[sym] = float(coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["capital"])
    for nm in names[1:]:
        for sym, g in cells[nm][0].groupby("sym"):
            if sym not in capfix:
                capfix[sym] = float(coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["capital"])
    capidx = list(b.index)
    band = bd.band_pp_one_cap.astype(float).reindex(capidx).fillna(0.0)
    big = (b.trades >= 30).reindex(capidx).fillna(False).to_dict()
    B = set(b.index[b.trades > 0])
    base_exuai = float(b.net_usd.drop("UAIUSDT").sum())
    base_ex6 = float(b.net_usd.drop(SIX).sum())
    base_row = ra.core("E1 BASE (reference)", b, capidx, b, base_exuai, base_ex6, None)
    base_row.update(trades=int(b.trades.sum()), coins=int((b.trades > 0).sum()), max_stack=np.nan, reentry_fills=0)
    # control: the old selector through this code vs R3 cell 0 and vs E1 fills-base
    L = []
    zc = np.load(ctrl_npz, allow_pickle=True)
    Fc = pd.DataFrame(zc["F"], columns=[str(c) for c in zc["fcols"]])
    Fc["sym"] = [str(zc["syms"][int(c)]) for c in Fc.coin]
    Wc_ctrl = pd.DataFrame(zc["W"], columns=[str(c) for c in zc["wcols"]])
    z3 = np.load(r3_npz, allow_pickle=True)
    F3 = pd.DataFrame(z3["F"], columns=[str(c) for c in z3["fcols"]])
    F3 = F3[F3.cfg == 0].copy()
    F3["sym"] = [str(z3["syms"][int(c)]) for c in F3.coin]
    ka = {(r.sym, int(r.t_in), int(r.rung), int(r.sd)): r.net for r in Fc.itertuples()}
    kb = {(r.sym, int(r.t_in), int(r.rung), int(r.sd)): r.net for r in F3.itertuples()}
    dm = max([abs(ka[k] - kb[k]) for k in set(ka) & set(kb)] + [0.0])
    L.append(f"CONTROL (R6_MODE=old: the old selector, A3 + A5, on the stored windows, through `wick_r6.py`) vs `wick_r3.py` cell nogate-capnone-reoff over the whole run (incl. fills outside the month): {len(ka)} fills here, {len(kb)} there, only here {len(set(ka) - set(kb))}, only there {len(set(kb) - set(ka))}, max |net bps difference| {dm:.6f}")
    Fm = Fc[(Fc.t_in >= MS0) & (Fc.t_in < MS1)]
    kbase = {(r.coin, int(r.t_in), int(r.rung), int(r.side)): r.net_bps for r in bf.itertuples()}
    km = {(r.sym, int(r.t_in), int(r.rung), int(r.sd)): r.net for r in Fm.itertuples()}
    dm2 = max([abs(km[k] - kbase[k]) for k in set(km) & set(kbase)] + [0.0])
    L.append(f"CONTROL cut to the month vs E1 `fills-base.csv.gz`: {len(km)} fills here, {len(kbase)} there, only here {len(set(km) - set(kbase))}, only there {len(set(kbase) - set(km))}, max |net bps difference| {dm2:.6f}")
    ctrl_ok = len(set(ka) ^ set(kb)) == 0 and dm < 1e-6
    old_sel = set(str(zc["syms"][int(c)]) for c in Wc_ctrl[Wc_ctrl.status == 0].coin.unique())
    # cells
    tabs, sums, lists = {}, [], []
    for nm in names:
        F, W, _ = cells[nm]
        tab = ra.coin_table(F, capfix)
        tabs[nm] = tab
        R = set(tab.index[tab.trades > 0])
        both, new, drop = B & R, R - B, B - R
        Wr = W[W.status == 0]
        sel_syms = set(str(np.load(cells[nm][2], allow_pickle=True)["syms"][int(c)]) for c in Wr.coin.unique())
        s = ra.core(nm, tab, capidx, b, base_exuai, base_ex6, W)
        s.update(coins_traded=len(R), coins_both=len(both), coins_new=len(new), coins_dropped=len(drop), selector_coins_with_armed_seconds=len(sel_syms), selector_coins_old=len(old_sel),
                 selector_coins_both=len(sel_syms & old_sel), selector_coins_new=len(sel_syms - old_sel), selector_coins_dropped=len(old_sel - sel_syms),
                 windows_total=int(len(W)), windows_ran=int((W.status == 0).sum()), windows_tape_missing=int((W.status == 1).sum()), windows_tape_short=int((W.status == 2).sum()), windows_no_armed_second=int((W.status == 5).sum()),
                 windows_decoded_from_tick_store=int((W.fallback > 0).sum()), fills_all=len(F))
        new_t = tab.reindex(sorted(new))
        s.update(new_trades=int(new_t.trades.sum()), new_net_pos=int((new_t.net_usd > ra.DEAD).sum()), new_net_neg=int((new_t.net_usd < -ra.DEAD).sum()), new_ge30=int((new_t.trades >= 30).sum()),
                 new_max_dd_pct=float(new_t.max_dd_pct.max()) if len(new_t) else np.nan, new_max_dd_coin=new_t.max_dd_pct.astype(float).idxmax() if len(new_t) else "", new_net_usd=float(new_t.net_usd.sum()),
                 dropped_base_trades=int(b.reindex(sorted(drop)).trades.sum()), dropped_base_net_usd=float(b.reindex(sorted(drop)).net_usd.sum()))
        for tag, idx in (("all", capidx), ("both", [c for c in capidx if c in both])):
            for k, v in ra.diff_vs(tab, b, band.reindex(idx), idx, big).items():
                s[f"vs_base_{tag}_{k}"] = v
        s["new_coins_no_band"] = len(new)
        sums.append(s)
        for c in sorted(R | B | sel_syms | old_sel):
            lists.append(dict(cell=nm, coin=c, e1_selector=c in old_sel, cell_selector=c in sel_syms, e1_traded=c in B, cell_traded=c in R, group="both" if c in both else ("new" if c in new else ("dropped" if c in drop else "neither traded")), capital=capfix.get(c, np.nan)))
    # the coins the rule counts (>= 30 base trades): base vs cell, the change in pp against the coin's band
    bigc = [c for c in capidx if big.get(c, False)]
    gl = ["# R6 — the coins the «different» rule counts (>= 30 trades in the E1 base): net % on the coin's capital, the change in pp against the band (R0, pp), the call; max drawdown %, trades\n"]
    for nm in names:
        t = tabs[nm].reindex(bigc)
        rows_ = []
        for c in bigc:
            e, r_ = float(b.loc[c, "net_pct"]), float(t.loc[c, "net_pct"]) if pd.notna(t.loc[c, "net_pct"]) else 0.0
            d_ = r_ - e
            bn = float(band.loc[c])
            rows_.append(dict(coin=c, base_trades=int(b.loc[c, "trades"]), cell_trades=int(t.loc[c, "trades"]) if pd.notna(t.loc[c, "trades"]) else 0, e1_net_pct=e, cell_net_pct=r_, change_pp=d_, band_pp=bn,
                              call="above" if d_ > bn else ("below" if d_ < -bn else "inside"), e1_max_dd_pct=float(b.loc[c, "max_dd_pct"]), cell_max_dd_pct=float(t.loc[c, "max_dd_pct"]) if pd.notna(t.loc[c, "max_dd_pct"]) else 0.0, capital=capfix[c]))
        g = pd.DataFrame(rows_)
        g.insert(0, "cell", nm)
        gl.append(f"\n## {nm}\n\n" + md_table(g, list(g.columns), {k: f2 for k in g.columns if k.endswith("pct") or k.endswith("_pp")}) + "\n")
        g.to_csv(f"{outd}/ge30-coins-{nm}.csv", index=False)
    open(f"{outd}/ge30-coins.md", "w", encoding="utf-8").write("\n".join(gl))
    S = pd.DataFrame([base_row] + sums)
    S.to_csv(f"{outd}/cells-summary.csv", index=False)
    pd.DataFrame(lists).to_csv(f"{outd}/coin-lists.csv", index=False)
    cols = ["cell", "trades", "coins", "coins_both", "coins_new", "coins_dropped", "selector_coins_with_armed_seconds", "selector_coins_both", "selector_coins_new", "selector_coins_dropped", "windows_total", "windows_ran", "windows_decoded_from_tick_store",
            "largest_dd_pct", "largest_dd_coin", "new_max_dd_pct", "new_max_dd_coin", "new_net_pos", "new_net_neg", "new_ge30", "coins_net_pos", "coins_net_neg", "exUAI_pct_of_base"]
    open(f"{outd}/cells-summary.md", "w", encoding="utf-8").write("# R6 — every cell on one capital per coin; % of the coin's capital, $ only in the cost column\n\n" + md_table(S[cols], cols, {"largest_dd_pct": f1, "new_max_dd_pct": f1, "exUAI_pct_of_base": f0}) + "\n")
    dcols = ["cell", "vs_base_all_out_above", "vs_base_all_out_below", "vs_base_all_out_above_30", "vs_base_all_out_below_30", "vs_base_all_diff30", "vs_base_all_diff30_exUAI", "vs_base_all_diff30_ex6", "vs_base_all_different",
             "vs_base_both_out_above", "vs_base_both_out_below", "vs_base_both_out_above_30", "vs_base_both_out_below_30", "vs_base_both_diff30", "vs_base_both_diff30_exUAI", "vs_base_both_diff30_ex6", "vs_base_both_different", "new_coins_no_band"]
    open(f"{outd}/different-rule.md", "w", encoding="utf-8").write("# R6 — the critic's «different» rule against the E1 composed base (one capital per coin; band = R0's)\n\n" + md_table(S[S.cell != base_row["cell"]][dcols], dcols, {}) + "\n")
    # per coin tables, three groups per cell
    NAMEDFIRST = lambda idx: [c for c in NAMED if c in idx] + sorted(c for c in idx if c not in NAMED)
    md = ["# R6 per coin — % of the coin's own fixed capital (E1 base capital for a coin the base trades, the coin's own run in the first cell for a new coin), $ last. Every coin with at least one fill in the cell or in the E1 base.\n"]
    allrows = []
    for nm in names:
        tab = tabs[nm]
        R = set(tab.index[tab.trades > 0])
        both, new, drop = B & R, R - B, B - R
        md.append(f"\n## {nm}\n")
        md.append(sel_md(table_rows(b, tab, NAMEDFIRST(both), "E1 base", nm), f"{nm}: coins traded in BOTH lists ({len(both)}) — E1 base row above the cell row"))
        md.append(sel_md(table_rows(b, tab, sorted(new, key=lambda c: -float(tab.loc[c, "net_pct"])), None, nm), f"{nm}: coins NEW to the list, traded only here ({len(new)}) — by net % descending"))
        md.append(sel_md(table_rows(b, tab, sorted(drop), "E1 base", None), f"{nm}: coins DROPPED (in the E1 base, no fill here) ({len(drop)})"))
        x = tab[tab.trades > 0].copy()
        x.insert(0, "cell", nm)
        x["group"] = ["both" if c in both else "new" for c in x.index]
        allrows.append(x)
    open(f"{outd}/per-coin-tables.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    pd.concat(allrows).to_csv(f"{outd}/per-coin-all-cells.csv.gz", index_label="coin")
    # window classes (A5): known wicks at the window start, own floor or pooled
    cls_rows = []
    for nm in names:
        F, W, _ = cells[nm]
        W = W[W.status == 0][["coin", "D", "nk", "fl_src"]]
        z = np.load(cells[nm][2], allow_pickle=True)
        key = F.merge(W, on=["coin", "D"], how="left")
        key["cls"] = np.where(key.nk >= 5, "nk>=5 (E1's A5 class)", np.where(key.fl_src == 1, "2<=nk<5 own floor", "pooled floor (<2 depths)"))
        for cl, g in key.groupby("cls"):
            per = ra.coin_table(g, capfix).net_pct.astype(float)
            cls_rows.append(dict(cell=nm, cls=cl, windows=int(((W.nk >= 5) if cl.startswith("nk>=5") else ((W.nk < 5) & (W.fl_src == 1)) if cl.startswith("2<=") else (W.fl_src == 0)).sum()), fills=len(g), coins=int(g.sym.nunique()),
                                 coins_net_pos=int((per > 0).sum()), coins_net_neg=int((per < 0).sum()), median_coin_net_pct=float(per.median())))
    pd.DataFrame(cls_rows).to_csv(f"{outd}/window-classes.csv", index=False)
    open(f"{outd}/window-classes.md", "w", encoding="utf-8").write("# R6 — the fills by the A5 class of their window (known wicks at the window start); per-coin net % on the coin's capital, the median is over coins with a fill in the class\n\n" + md_table(pd.DataFrame(cls_rows), list(pd.DataFrame(cls_rows).columns), {"median_coin_net_pct": f2}) + "\n")
    # the old arm (A3) as a flag on the new fills: a fill is «armed» when the coin had >= 1 known catalogue wick in the 24 h before its entry (setups events, known at the close of the wick's minute)
    if events:
        import setups
        df = setups.load_events(events)
        df = df[df["tx_ms"].notna()]
        tkm = {s: np.sort(((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000)) for s, g in df.groupby("sym")}
        arows, acs = [], []
        for nm in names:
            F = cells[nm][0].copy()
            arm = np.zeros(len(F), bool)
            for sym, idx in F.groupby("sym").indices.items():
                tk = tkm.get(sym, np.zeros(0, np.int64))
                ti = F.t_in.to_numpy()[idx]
                arm[idx] = (np.searchsorted(tk, ti, side="right") - np.searchsorted(tk, ti - 86_400_000, side="right")) >= 1
            F["armed"] = arm
            for flag, g in F.groupby("armed"):
                per = ra.coin_table(g, capfix).net_pct.astype(float)
                arows.append(dict(cell=nm, armed_24h_after_a_wick=bool(flag), fills=len(g), coins=int(g.sym.nunique()), coins_net_pos=int((per > 0).sum()), coins_net_neg=int((per < 0).sum()), median_coin_net_pct=float(per.median())))
            # per coin (the coins the rule counts + the nine named): the net % of the coin's capital from its armed fills and from its fills the old arm would not have allowed
            rows_c = []
            for c in sorted(set(bigc) | set(NAMED)):
                g = F[F.sym == c]
                r_ = dict(cell=nm, coin=c, capital=capfix.get(c, np.nan))
                for flag, lab in ((True, "armed"), (False, "unarmed")):
                    x = g[g.armed == flag]
                    if len(x):
                        t_ = ra.coin_table(x, capfix).loc[c]
                        r_.update({f"{lab}_trades": int(t_.trades), f"{lab}_net_pct": float(t_.net_pct), f"{lab}_max_dd_pct": float(t_.max_dd_pct)})
                    else:
                        r_.update({f"{lab}_trades": 0, f"{lab}_net_pct": 0.0, f"{lab}_max_dd_pct": 0.0})
                rows_c.append(r_)
            acs.append(pd.DataFrame(rows_c))
        A = pd.DataFrame(arows)
        AC = pd.concat(acs)
        AC.to_csv(f"{outd}/armed-split-coins.csv", index=False)
        open(f"{outd}/armed-split-coins.md", "w", encoding="utf-8").write("# R6 — per coin (the >= 30-trade coins and the nine named): net % and trades of the coin's fills split by the old A3 arm as a flag (each part on the coin's FIXED capital, so the two parts do not add to a standalone run: a part's drawdown is its own)\n\n" + md_table(AC, list(AC.columns), {c: f2 for c in AC.columns if c.endswith("_pct")}) + "\n")
        A.to_csv(f"{outd}/armed-split.csv", index=False)
        open(f"{outd}/armed-split.md", "w", encoding="utf-8").write("# R6 — the fills split by the old A3 arm as a FLAG (≥ 1 known catalogue wick of the coin in the 24 h before the entry); a flag on the new fills, nothing re-run\n\n" + md_table(A, list(A.columns), {"median_coin_net_pct": f2}) + "\n")
    # overlap with the base fills
    first_nm = names[0]
    F1 = cells[first_nm][0]
    k6 = {(r.sym, int(r.t_in), int(r.rung), int(r.sd)) for r in F1.itertuples()}
    kB = set(kbase)
    inB_coins = {k for k in k6 if k[0] in B}
    L.append(f"{first_nm}: fills {len(k6)} in the month; same fill as the E1 base (coin, entry ms, rung, side) {len(k6 & kB)} of the base's {len(kB)}; only in the base {len(kB - k6)}; only here {len(k6 - kB)} (of which on coins the base trades {len(inB_coins - kB)}, on new coins {len(k6) - len(inB_coins)})")
    # why a base fill is not in the cell: its rung was already filled earlier in the same window (rung once per window), no window of the coin holds it, or another reason
    W1 = cells[first_nm][1]
    W1 = W1[W1.status == 0]
    Fall = cells[first_nm][0]
    zsy = np.load(cells[first_nm][2], allow_pickle=True)["syms"]
    W1 = W1.assign(sym=[str(zsy[int(c)]) for c in W1.coin])
    wby = {s_: g[["D", "wend"]].to_numpy() for s_, g in W1.groupby("sym")}
    usedk = {(r.sym, float(r.D), int(r.rung), int(r.sd)): int(r.t_in) for r in Fall.itertuples()}
    why = {"rung already filled earlier in the same window": 0, "no window of the coin holds the entry": 0, "other": 0}
    rows_only = []
    for (sym, t_in, rung, sd) in sorted(kB - k6):
        wd = wby.get(sym)
        hit = None
        if wd is not None:
            m = (wd[:, 0] <= t_in) & (t_in <= wd[:, 1])
            if m.any():
                hit = float(wd[m][0, 0])
        if hit is None:
            why["no window of the coin holds the entry"] += 1
        elif usedk.get((sym, hit, rung, sd), 1 << 62) < t_in:
            why["rung already filled earlier in the same window"] += 1
        else:
            why["other"] += 1
            rows_only.append((sym, t_in, rung, sd))
    L.append(f"the {len(kB - k6)} base fills not in {first_nm}: " + "; ".join(f"{k} {v}" for k, v in why.items()))
    pd.DataFrame(rows_only, columns=["coin", "t_in", "rung", "side"]).to_csv(f"{outd}/base-fills-missing-other.csv", index=False)
    L.append(f"selector coins: E1 {len(old_sel)}; cell {first_nm} {int(S[S.cell == first_nm].selector_coins_with_armed_seconds.iloc[0])}; both {int(S[S.cell == first_nm].selector_coins_both.iloc[0])}")
    open(f"{outd}/reconcile.txt", "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L), flush=True)
    pd.concat([cells[nm][0].assign(cell=nm) for nm in names]).to_csv(f"{outd}/fills-all-cells.csv.gz", index=False)
    pd.concat([cells[nm][1].assign(cell=nm, sym=[str(np.load(cells[nm][2], allow_pickle=True)["syms"][int(c)]) for c in cells[nm][1].coin]) for nm in names]).to_csv(f"{outd}/windows-all-cells.csv.gz", index=False)
    st = []
    for nm in names:
        F, W, p = cells[nm]
        st.append(f"{nm}: windows {len(W)}, ran {int((W.status == 0).sum())}, tape missing {int((W.status == 1).sum())}, tape short {int((W.status == 2).sum())}, no armed second {int((W.status == 5).sum())}, decoded from the tick store {int((W.fallback > 0).sum())}, fills in the month {len(F)}, refused: target guard {int(W.rej_target.sum())}, one price {int(W.rej_price.sum())}")
    open(f"{outd}/windows-status.txt", "w").write("\n".join(st) + "\n")
    # the ranking of the rule (largest drawdown subject to >= 90 % of the ex-UAI money; a cell under 90 % is shown, not ranked)
    C = S[S.cell != base_row["cell"]].copy()
    okc = C[C.exUAI_pct_of_base >= 90.0].sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
    json.dump(dict(cells_looked_at=int(len(C)), cells_passing_90=int(len(okc)), ranking=list(okc.cell), control_ok=bool(ctrl_ok)), open(f"{outd}/best.json", "w"), indent=1)
    print(C[["cell", "trades", "coins_both", "coins_new", "coins_dropped", "largest_dd_pct", "exUAI_pct_of_base", "vs_base_all_different", "vs_base_both_different"]].to_string(), flush=True)
    return S


if __name__ == "__main__":
    main(*sys.argv[1:8])
