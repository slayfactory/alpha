#!/usr/bin/env python3
"""TK-1125 R5 tables: every exit cell of `wick_r5.py` on ONE capital per coin (the E1 base's capital, as R0 / R2 / R3), % of the coin's capital, $ last.
The critic's rule for «different» is `wick_r3_agg.diff_vs` verbatim (outside the band on at least 3 more of the >= 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed); cells are ranked by the largest drawdown subject to
>= 90 % of the ex-UAI money (100 % = the E1 base's 2 836 $, as R2 / R3); every cell looked at is counted.
Usage: python wick_r5_agg.py <run npz> <out dir> <E1 dir with base-per-coin.csv> <band csv> <R2 fills csv.gz (the gated base, for the reconcile)>"""
import os
import sys
import json

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wick_e1_metrics import coin_metrics, POS
from wick_r3_agg import SIX, DEAD, EPIS, NAMED, episodes, diff_vs, core, md_table, f0, f1, f2, max_same_side

MS0 = 1_791_936_000_000
MS1 = 1_794_614_400_000
HOW = {0: "centre (maker)", 1: "taker at the arrival print", 3: "end of tape", 7: "take", 8: "stop % capital", 9: "stop %", 10: "trailing take (i)", 12: "trailing stop", 13: "breakeven", 15: "average-price exit", 16: "far target", 17: "stop NATR"}
STACK_HOWS = (7, 8, 9, 10, 12, 13, 15, 16, 17)


def load_run(path):
    z = np.load(path, allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    syms = z["syms"]
    F["sym"] = [str(syms[int(c)]) for c in F.coin]
    F["usd"] = F.net * POS / 1e4
    ncut = int(((F.t_in < MS0) | (F.t_in >= MS1)).sum())
    F = F[(F.t_in >= MS0) & (F.t_in < MS1)].copy()
    meta = dict(cells=[str(x) for x in z["cfgs"]], fams=[str(x) for x in z["fams"]], kinds=[str(x) for x in z["kinds"]], ours=[bool(x) for x in z["ours"]], notes=[str(x) for x in z["notes"]])
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    return F, W, meta, ncut


def coin_table(F, capfix):
    rows = {}
    for sym, g in F.groupby("sym"):
        m = coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy(), g.mfe.to_numpy(), g.mae.to_numpy())
        cap = float(capfix.get(sym, m["capital"]))
        f = m["capital"] / cap
        for k in ("net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct"):
            m[k] = m[k] * f
        m.update(capital_own=m["capital"], capital=cap, episodes=episodes(g), max_stack=max_same_side(g))
        rows[sym] = m
    return pd.DataFrame(rows).T


def one_price_and_carry(Fk):
    """Under THIS cell's exits: dup = fills whose entry price equals the entry price of an earlier same-side fill of the coin still open at the entry ms (the engine would have refused them: one order per price);
    carry = fills with an earlier same-side fill of ANOTHER window still open at the entry ms (a stack across windows; the walker keeps stacks inside a window)."""
    dup = carry = 0
    for sym, g in Fk.groupby("sym"):
        g = g.sort_values(["t_in", "ie"], kind="stable")
        ti, to, sd, pi, D = g.t_in.to_numpy(), g.t_out.to_numpy(), g.sd.to_numpy(), g.p_in.to_numpy(), g.D.to_numpy()
        for i in range(len(g)):
            m = (np.arange(len(g)) < i) & (sd == sd[i]) & (to > ti[i])
            if m.any():
                if (np.abs(pi[m] - pi[i]) < 1e-9 * pi[i]).any():
                    dup += 1
                if (D[m] != D[i]).any():
                    carry += 1
    return dup, carry



def post_stop_mask(Fk):
    """Fills that enter AFTER a stack stop closed an earlier fill of the same coin, side and window (the ladder is not switched off after a stop): the boolean mask over Fk."""
    stop = Fk[Fk.how.isin([8, 9, 17])]
    if stop.empty:
        return np.zeros(len(Fk), bool)
    first = stop.groupby(["coin", "D", "sd"]).t_out.min()
    tfirst = np.array([first.get(k, np.inf) for k in zip(Fk.coin, Fk.D, Fk.sd)])
    return Fk.t_in.to_numpy() > tfirst


def main(runp, outd, e1d, bandf, r2fills):
    os.makedirs(outd, exist_ok=True)
    F, W, meta, ncut = load_run(runp)
    cells = meta["cells"]
    b = pd.read_csv(f"{e1d}/base-per-coin.csv").set_index("coin")
    capfix = b.capital.astype(float).to_dict()
    for sym in set(F.sym) - set(capfix):
        g = F[(F.sym == sym) & (F.cfg == 0)]
        capfix[sym] = float(coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["capital"])
        print("coin outside the E1 base:", sym, capfix[sym], flush=True)
    capidx = list(b.index)
    bd = pd.read_csv(bandf).set_index("coin")
    band = bd.band_pp_one_cap.astype(float).reindex(capidx).fillna(0.0)
    big = (b.trades >= 30).reindex(capidx).fillna(False).to_dict()
    base_exuai = float(b.net_usd.drop("UAIUSDT").sum())
    base_ex6 = float(b.net_usd.drop(SIX).sum())
    # reconcile of the control cell with R2's fills (the gated base, 1 472 fills)
    ctrl = cells.index("ctrl-live")
    Fc = F[F.cfg == ctrl]
    r2 = pd.read_csv(r2fills)
    rec = []
    kc = Fc.assign(key=Fc.sym + "|" + Fc.t_in.astype(np.int64).astype(str) + "|" + Fc.rung.astype(int).astype(str) + "|" + Fc.sd.astype(int).astype(str)).set_index("key")
    k2 = r2.assign(key=r2.sym + "|" + r2.t_in.astype(np.int64).astype(str) + "|" + r2.rung.astype(int).astype(str) + "|" + r2.sd.astype(int).astype(str)).set_index("key")
    both = kc.index.intersection(k2.index)
    dn = float((kc.loc[both, "net"] - k2.loc[both, "net"]).abs().max()) if len(both) else np.nan
    dt = int((kc.loc[both, "t_out"] != k2.loc[both, "t_out"]).sum()) if len(both) else -1
    rec.append(f"control cell ctrl-live: {len(Fc)} fills in the month, R2 file {len(r2)} fills, matched by (coin, entry ms, rung, side) {len(both)}, only here {len(kc.index.difference(k2.index))}, only in R2 {len(k2.index.difference(kc.index))}; max |net - R2 net| {dn:.6f} bps, exit time differs on {dt} fills")
    rec.append(f"control vs the engine's own base exit (net0 / t_out0 / how0 stored per fill): max |net - net0| {float((Fc.net - Fc.net0).abs().max()):.9f}, exit time equal {float((Fc.t_out == Fc.t_out0).mean()) * 100:.2f} %, how equal {float((Fc.how == Fc.how0).mean()) * 100:.2f} %")
    mem20 = F[F.cfg == cells.index("stk-mem20")]
    rec.append(f"control stk-mem20 (centre memory 20 s = the base gain 0.05): max |net - ctrl-live net| {float((mem20.net.to_numpy() - Fc.net.to_numpy()).__abs__().max()):.9f} bps")
    rec.append(f"fills outside the month by entry instant (left out of every table): {ncut} over all cells")
    tabs = {nme: coin_table(F[F.cfg == i], capfix) for i, nme in enumerate(cells)}
    base_tab = b.copy()
    gb = tabs["ctrl-live"]
    gb_exuai = float(gb.net_usd.astype(float).drop("UAIUSDT").sum())
    sums = []
    base_row = core("E1 BASE (reference)", base_tab, capidx, base_tab, base_exuai, base_ex6, None)
    base_row.update(trades=int(b.trades.sum()), coins=int((b.trades > 0).sum()))
    gate_row = core("ctrl-live", gb, capidx, base_tab, base_exuai, base_ex6, None)
    print("ctrl-live:", gate_row["trades"], "fills,", gate_row["coins"], "coins, largest dd", round(gate_row["largest_dd_pct"], 2), gate_row["largest_dd_coin"], "ex-UAI money", round(gate_row["exUAI_pct_of_base"], 1), flush=True)
    howc = []
    blk = []
    for i, nme in enumerate(cells):
        Fk = F[F.cfg == i]
        s = core(nme, tabs[nme], capidx, base_tab, base_exuai, base_ex6, None)
        s["fam"], s["kind"], s["ours"] = meta["fams"][i], meta["kinds"][i], meta["ours"][i]
        s["exUAI_pct_of_gated"] = 100 * float(tabs[nme].net_usd.astype(float).reindex(capidx).fillna(0.0).drop("UAIUSDT").sum()) / gb_exuai
        dd = tabs[nme].max_dd_pct.astype(float).reindex(capidx).fillna(0.0)
        gdd = gb.max_dd_pct.astype(float).reindex(capidx).fillna(0.0)
        s["dd_lower_than_gated_coins"] = int((dd < gdd - 0.5).sum())
        s["dd_higher_than_gated_coins"] = int((dd > gdd + 0.5).sum())
        for pre, ref in (("vs_e1", base_tab), ("vs_gated", gb)):
            for k, v in diff_vs(tabs[nme], ref, band, capidx, big).items():
                s[f"{pre}_{k}"] = v
        pm = post_stop_mask(Fk)
        s["post_stop_fills"], s["post_stop_usd"] = int(pm.sum()), float(Fk.usd.to_numpy()[pm].sum())
        if pm.any():
            tb = coin_table(Fk[~pm], capfix)
            sb = core(nme + "-blk", tb, capidx, base_tab, base_exuai, base_ex6, None)
            sb["fam"], sb["kind"], sb["ours"] = meta["fams"][i], "flag", True
            sb["dropped_fills"] = int(pm.sum())
            for k, v in diff_vs(tb, gb, band, capidx, big).items():
                sb[f"vs_gated_{k}"] = v
            blk.append(sb)
        dup, carry = one_price_and_carry(Fk)
        s["one_price_refusals"], s["carry_overlap_fills"] = dup, carry
        hc = Fk.how.astype(int).value_counts().to_dict()
        s["n_stack_exit_fills"] = int(sum(v for k, v in hc.items() if k in STACK_HOWS))
        s["n_end_of_tape"] = int(hc.get(3, 0))
        s["n_cut_fills"] = int((Fk.cut > 0).sum())
        howc.append(dict(cell=nme, **{HOW.get(k, f"how {k}"): int(v) for k, v in sorted(hc.items())}))
        sums.append(s)
    S = pd.DataFrame(sums)
    S.to_csv(f"{outd}/cells-summary.csv", index=False)
    pd.DataFrame(howc).fillna(0).to_csv(f"{outd}/how-counts.csv", index=False)
    if blk:
        B = pd.DataFrame(blk)
        B.to_csv(f"{outd}/side-off-flag-cells.csv", index=False)
        bc = ["cell", "fam", "dropped_fills", "trades", "exUAI_pct_of_base", "largest_dd_pct", "largest_dd_coin", "n_dd_over_20", "UAI_pct", "worst_coin_pct", "vs_gated_out_above_30", "vs_gated_out_below_30", "vs_gated_different"]
        open(f"{outd}/side-off-flag-cells.md", "w", encoding="utf-8").write("# R5 side-off FLAG cells: a cell with a stack stop, the later same-side fills of that window dropped (a flag model: the dropped fills are gone and nothing re-armed; the walker's runs do NOT switch the ladder off after a stop)\n\n" + md_table(B[bc], bc, {"largest_dd_pct": f1, "exUAI_pct_of_base": f0, "worst_coin_pct": f1, "UAI_pct": f1}) + "\n")
    cols = ["cell", "fam", "ours", "trades", "coins", "max_stack", "exUAI_pct_of_base", "exUAI_pct_of_gated", "ex6_pct_of_base", "largest_dd_pct", "largest_dd_coin", "largest_dd_exUAI_pct", "n_dd_over_20", "worst_coin_pct", "UAI_pct", "dd_lower_than_gated_coins", "dd_higher_than_gated_coins",
            "vs_gated_out_above", "vs_gated_out_below", "vs_gated_out_above_30", "vs_gated_out_below_30", "vs_gated_different", "vs_e1_different", "n_stack_exit_fills", "n_end_of_tape", "post_stop_fills", "one_price_refusals", "carry_overlap_fills"]
    fm = {"largest_dd_exUAI_pct": f1, "exUAI_pct_of_base": f0, "exUAI_pct_of_gated": f0, "ex6_pct_of_base": f0, "largest_dd_pct": f1, "worst_coin_pct": f1, "UAI_pct": f1, "max_stack": f0}
    open(f"{outd}/cells-summary.md", "w", encoding="utf-8").write("# R5 — every cell on one capital per coin (the E1 base capital); % of the coin's capital; the ex-UAI shares are pooled $ used as the cost column of the trade-off only\n\n" + md_table(S[cols], cols, fm) + "\n")
    rows = S.copy()
    okc = rows[(rows.exUAI_pct_of_base >= 90.0) & (rows.cell != "ctrl-live")].sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
    allc = rows.sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
    rk = ["cell", "fam", "ours", "largest_dd_pct", "largest_dd_coin", "exUAI_pct_of_base", "exUAI_pct_of_gated", "ex6_pct_of_base", "trades", "n_dd_over_20", "UAI_pct", "worst_coin_pct", "vs_gated_out_above_30", "vs_gated_out_below_30", "vs_gated_different", "vs_e1_different"]
    open(f"{outd}/ranking.md", "w", encoding="utf-8").write("# R5 ranked by the largest drawdown, cells with >= 90 % of the ex-UAI money (100 % = the E1 base)\n\n" + md_table(okc, rk, fm) + "\n\n# all cells by the largest drawdown (money shown; under 90 % is not ranked)\n\n" + md_table(allc, rk, fm) + "\n")
    # the best of every family by the rule
    fb = []
    for fam, g in rows[rows.cell != "ctrl-live"].groupby("fam"):
        gg = g[g.exUAI_pct_of_base >= 90.0].sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
        pick = gg.iloc[0] if len(gg) else g.sort_values("largest_dd_pct").iloc[0]
        fb.append(dict(fam=fam, cells=len(g), passing_90=len(gg), best=pick.cell, passes=len(gg) > 0, largest_dd_pct=pick.largest_dd_pct, largest_dd_coin=pick.largest_dd_coin, exUAI_pct_of_base=pick.exUAI_pct_of_base, vs_gated_different=pick.vs_gated_different))
    FB = pd.DataFrame(fb).sort_values("largest_dd_pct")
    open(f"{outd}/family-best.md", "w", encoding="utf-8").write("# R5 best cell of each family by the rule (a family with no cell at >= 90 % shows its lowest drawdown, passes = False)\n\n" + md_table(FB, list(FB.columns), {"largest_dd_pct": f1, "exUAI_pct_of_base": f0}) + "\n")
    best = str(okc.cell.iloc[0]) if len(okc) else ""
    thesis_bar = float(gate_row["largest_dd_pct"])
    better = okc[okc.largest_dd_pct < thesis_bar]
    json.dump(dict(best=best, cells_looked_at=int(len(rows) - 1), cells_passing_90=int(len(okc)), gated_largest_dd=thesis_bar, passing_below_gated=list(better.cell), different_vs_gated=list(rows[rows.vs_gated_different.isin(["better", "worse"])].cell), ranking=list(okc.cell)), open(f"{outd}/best.json", "w"), indent=1)
    th = [f"# R5 thesis — exits per stack cut the largest drawdown below the gated {thesis_bar:.1f} % ({gate_row['largest_dd_coin']}) at >= 90 % of the ex-UAI money", "",
          f"- cells looked at: {len(rows) - 1} (the control cell excluded; {int((rows.kind == 'stack').sum()) - 1} per-stack, {int((rows.kind == 'fill').sum())} per-fill references)",
          f"- cells with >= 90 % of the ex-UAI money: {len(okc)}; of them below the gated {thesis_bar:.1f} %: {len(better)}",
          f"- the lowest largest drawdown at >= 90 % money: {best or 'none'} {'' if not best else f'{okc.largest_dd_pct.iloc[0]:.1f} % ({okc.largest_dd_coin.iloc[0]}) at {okc.exUAI_pct_of_base.iloc[0]:.0f} %'}",
          f"- cells «different» from the gated base by the critic's rule: {list(rows[rows.vs_gated_different.isin(['better', 'worse'])].cell)}"]
    open(f"{outd}/thesis.md", "w", encoding="utf-8").write("\n".join(th) + "\n")
    # per-coin tables: every cell (csv), the key cells (md, the owner's metric set, % first, $ last)
    allrows = []
    for nme, tab in tabs.items():
        x = tab.reindex(capidx).dropna(subset=["trades"]).copy()
        x.insert(0, "cell", nme)
        allrows.append(x)
    pd.concat(allrows).to_csv(f"{outd}/per-coin-all-cells.csv.gz", index_label="coin")
    keys = ["ctrl-live"] + [x for x in ([best] + [r.best for r in FB.head(6).itertuples()]) if x]
    keys = list(dict.fromkeys(keys))
    out_cols = ["trades", "episodes", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct", "max_stack", "capital", "capital_own", "net_usd"]
    num = {c: f2 for c in out_cols}
    num.update({c: f0 for c in ("trades", "episodes", "capital", "capital_own", "max_losses_row", "max_stack", "net_usd")})
    md = ["# R5 per coin, key cells — % of the coin's fixed capital (the E1 base capital), $ last. Coins with at least one fill in the cell; the 9 named coins first, then every coin."]
    for nme in keys:
        t = tabs[nme].reindex(capidx)
        t = t[t.trades.notna()]
        order = [c for c in NAMED if c in t.index] + [c for c in t.index if c not in NAMED]
        tt = t.loc[order, out_cols].reset_index().rename(columns={"index": "coin"})
        md.append(f"\n## {nme}\n\n" + md_table(tt, ["coin"] + out_cols, num))
    open(f"{outd}/per-coin-key-cells.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    # the base stack structure (the control cell): depth of the same-side stack at every entry (open under the centre exit)
    sdist = Fc.nsame.astype(int).add(1).clip(upper=10).value_counts().sort_index()
    st = ["# R5 the gated base's stacks (control cell, same-side fills open at the entry of each fill, within the window)", "", "| stack depth at the entry | fills | % of fills |", "|---|---|---|"]
    for d, c in sdist.items():
        st.append(f"| {d}{'+' if d == 10 else ''} | {c} | {100 * c / len(Fc):.1f} |")
    big_coins = Fc.groupby("sym").nsame.max().astype(int).add(1).sort_values(ascending=False)
    st += ["", "Largest stack per coin (top 12): " + ", ".join(f"{k} {v}" for k, v in big_coins.head(12).items())]
    open(f"{outd}/base-stacks.md", "w", encoding="utf-8").write("\n".join(st) + "\n")
    # the four episodes of the record
    y = Fc.copy()
    y["day"] = pd.to_datetime(y.t_in, unit="ms").dt.strftime("%Y-%m-%d")
    lines = ["# R5 the four episodes — fills and net % of the coin's fixed capital (by coin and UTC entry date)", "", "| episode | " + " | ".join(f"{k} fills | {k} net %" for k in keys) + " |", "|---|" + "---|---|" * len(keys)]
    xs = {}
    for k in keys:
        x = F[F.cfg == cells.index(k)].copy()
        x["day"] = pd.to_datetime(x.t_in, unit="ms").dt.strftime("%Y-%m-%d")
        xs[k] = x
    for coin, day, name in EPIS:
        cap = capfix.get(coin, np.nan)
        row = f"| {name} |"
        for k in keys:
            c = xs[k][(xs[k].sym == coin) & (xs[k].day == day)]
            row += f" {len(c)} | {100 * c.usd.sum() / cap:.1f} |"
        lines.append(row)
    open(f"{outd}/four-episodes.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
    w = W[W.status == 0]
    rec.append(f"windows {len(W)}, ran {len(w)}, fills {int(w.n_cand.sum())}, refused: target guard {int(w.rej_target.sum())}, one price (engine, base exit) {int(w.rej_price.sum())}; fills without NATR {int(w.n_nonat.sum())}")
    rec.append(f"cells: {len(cells)} ({sum(k == 'stack' for k in meta['kinds'])} stack incl. the control, {sum(k == 'fill' for k in meta['kinds'])} per-fill references)")
    open(f"{outd}/reconcile.txt", "w").write("\n".join(rec) + "\n")
    print("\n".join(rec), flush=True)
    print("best cell by the rule:", best, "| passing 90 %:", len(okc), "of", len(rows) - 1, "| below the gated:", len(better), flush=True)
    return best


if __name__ == "__main__":
    main(*sys.argv[1:6])
