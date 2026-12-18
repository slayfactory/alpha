#!/usr/bin/env python3
"""TK-1125 R3 aggregation (srv, pandas): every cell of the cap x re-entry run on ONE capital per coin (the E1 base capital), the critic's «different» rule against three references, the thesis table, the reconcile to E1 / R0, the four episodes.
Owner: «все нужно в ПРОЦЕНТАХ!» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §1.1 (one capital per coin) and §4 (the rule for «different», verbatim in the README).
Capital of a coin = the coin's capital of the E1 base (`base-per-coin.csv`), the same for every cell and for the references. Band of a coin = R0's band on that capital (`band-one-capital.csv`, column band_pp_one_cap, pp).
Rule for «different» (verbatim): «a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the >= 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest drawdown subject to >= 90 % of the ex-UAI money. Every cell looked at is counted.»
References: (1) the E1 composed base (1 998 fills, no gate, no cap, no re-entry); (2) the same gate's cell with no cap and no re-entry; (3) the same cell without re-entry. Money = the ex-UAI sum of net $ of a cell as a share of the E1 base's (the cost column of the trade-off, never a result).
Usage: python wick_r3_agg.py <dir with run-main.npz> <out dir> <E1 ref dir (base-per-coin.csv, fills-base.csv.gz, gates-per-coin.csv.gz)> <R0 band csv>"""
import os
import sys
import json

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wick_e1_metrics import coin_metrics, POS

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
SIX = ["UAIUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT", "QUSDT", "SIRENUSDT"]
DEAD = 0.5
EPIS = (("UAIUSDT", "2026-11-08", "UAI 08.11 (base: 10 fills, one stack)"), ("SIRENUSDT", "2026-10-16", "SIREN 16.10"), ("QUSDT", "2026-10-27", "Q 27.10"), ("IRYSUSDT", "2026-10-23", "IRYS 23.10"))
NAMED = ["UAIUSDT", "SIRENUSDT", "QUSDT", "IRYSUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT", "LYNUSDT", "PTBUSDT"]


def load_run(path):
    """Fills are cut by the UTC entry instant of the month (as E1): a window that starts before 14.10 00:00 UTC or ends after 14.11 may hold fills outside it; they stay in the engine state (ledger, cap) and leave the tables."""
    z = np.load(path, allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    syms = z["syms"]
    F["sym"] = [str(syms[int(c)]) for c in F.coin]
    F["usd"] = F.net * POS / 1e4
    ncut = int(((F.t_in < MS0) | (F.t_in >= MS1)).sum())
    cut_by_cell = F[(F.t_in < MS0) | (F.t_in >= MS1)].groupby("cfg").size().astype(int).to_dict()
    F = F[(F.t_in >= MS0) & (F.t_in < MS1)].copy()
    F.attrs["cut_outside_month"], F.attrs["cut_by_cell"] = ncut, cut_by_cell
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    return F, W, [str(x) for x in z["cfgs"]], np.array(z["cells"])


def episodes(g):
    """The open stack: fills of a coin whose [t_in, t_out] overlap (transitively) are one episode."""
    o = np.argsort(g.t_in.to_numpy(), kind="stable")
    ti, to = g.t_in.to_numpy()[o], g.t_out.to_numpy()[o]
    n, run = 0, -1.0
    for a, b in zip(ti, to):
        if a > run:
            n += 1
        run = max(run, b)
    return n


def coin_table(F, capfix):
    """-> DataFrame indexed by coin: the percent metric set of the owner (all on the FIXED capital), then the counts, $ last."""
    rows = {}
    for sym, g in F.groupby("sym"):
        m = coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy(), g.mfe.to_numpy(), g.mae.to_numpy())
        cap = float(capfix.get(sym, m["capital"]))
        f = m["capital"] / cap
        for k in ("net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct"):
            m[k] = m[k] * f
        m.update(capital_own=m["capital"], capital=cap, episodes=episodes(g), max_stack=int(g.nsame.max()) + 1, reentry_fills=int((g.nth > 0).sum()))
        rows[sym] = m
    return pd.DataFrame(rows).T


def max_same_side(g):
    """The most same-side positions open at one instant (an exit at the instant of an entry is closed first) over the coin's fills."""
    best = 0
    for s in (1.0, -1.0):
        x = g[g.sd == s]
        if len(x) == 0:
            continue
        ev = np.concatenate([np.column_stack([x.t_in.to_numpy(), np.ones(len(x))]), np.column_stack([x.t_out.to_numpy(), -np.ones(len(x))])])
        o = np.lexsort((ev[:, 1], ev[:, 0]))
        best = max(best, int(np.cumsum(ev[o, 1]).max()))
    return best


def diff_vs(tab, ref, band, capidx, big):
    """(outside above, outside below) over all coins and over the >= 30-trade coins; the direction without UAI and without the six; the label of the critic's rule."""
    d = tab.reindex(capidx).net_pct.astype(float).fillna(0.0) - ref.reindex(capidx).net_pct.astype(float).fillna(0.0)
    s = {"out_above": int((d > band).sum()), "out_below": int((d < -band).sum())}

    def cnt(drop):
        idx = [c for c in capidx if big.get(c, False) and c not in drop]
        x, bb = d.reindex(idx), band.reindex(idx)
        return int((x > bb).sum()), int((x < -bb).sum())

    a30, b30 = cnt(set())
    a_u, b_u = cnt({"UAIUSDT"})
    a_6, b_6 = cnt(set(SIX))
    diff = a30 - b30
    sgn = lambda v: (v > 0) - (v < 0)
    holds = sgn(diff) != 0 and sgn(a_u - b_u) == sgn(diff) and sgn(a_6 - b_6) == sgn(diff)
    s.update(out_above_30=a30, out_below_30=b30, diff30=diff, diff30_exUAI=a_u - b_u, diff30_ex6=a_6 - b_6)
    s["different"] = ("better" if diff > 0 else "worse") if abs(diff) >= 3 and holds else ("not different" if abs(diff) < 3 else "not different (direction fails ex-UAI / ex-six)")
    return s


def core(name, tab, capidx, base_tab, base_exuai, base_ex6, Wc):
    t = tab.reindex(capidx)
    npct = t.net_pct.astype(float).fillna(0.0)
    usd = t.net_usd.astype(float).fillna(0.0)
    dd = t.max_dd_pct.astype(float).fillna(0.0)
    bdd = base_tab.max_dd_pct.astype(float).reindex(capidx).fillna(0.0)
    busd = base_tab.net_usd.astype(float).reindex(capidx).fillna(0.0)
    s = dict(cell=name, trades=int(t.trades.fillna(0).sum()), coins=int((t.trades.fillna(0) > 0).sum()))
    s["exUAI_pct_of_base"] = 100 * usd.drop("UAIUSDT").sum() / base_exuai
    s["ex6_pct_of_base"] = 100 * usd.drop(SIX).sum() / base_ex6
    s["largest_dd_pct"] = float(dd.max())
    s["largest_dd_coin"] = dd.idxmax()
    d6 = dd.drop("UAIUSDT")
    s["largest_dd_exUAI_pct"] = float(d6.max())
    s["largest_dd_exUAI_coin"] = d6.idxmax()
    s["n_dd_over_20"] = int((dd > 20.0).sum())
    s["worst_coin_pct"] = float(npct.min())
    s["worst_coin"] = npct.idxmin()
    s["UAI_pct"] = float(npct["UAIUSDT"])
    s["AGT_pct"] = float(npct["AGTUSDT"])
    s["coins_net_pos"] = int((usd > DEAD).sum())
    s["coins_net_neg"] = int((usd < -DEAD).sum())
    s["coins_above_usd"] = int(((usd - busd) > DEAD).sum())
    s["coins_below_usd"] = int(((usd - busd) < -DEAD).sum())
    s["dd_lower_coins"] = int((dd < bdd - 0.5).sum())
    s["dd_higher_coins"] = int((dd > bdd + 0.5).sum())
    s["max_stack"] = int(t.max_stack.astype(float).max()) if "max_stack" in t else 0
    s["reentry_fills"] = int(t.reentry_fills.astype(float).fillna(0).sum()) if "reentry_fills" in t else 0
    for k in ("rej_target", "rej_gate", "rej_price", "rej_cap"):
        s[k] = int(Wc[k].sum()) if Wc is not None else 0
    return s


def md_table(df, cols, fmt):
    lines = ["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)]
    for _, r in df.iterrows():
        lines.append("| " + " | ".join(fmt.get(c, lambda v: str(v))(r[c]) for c in cols) + " |")
    return "\n".join(lines)


def f1(v):
    return "" if v != v else f"{v:.1f}"


def f2(v):
    return "" if v != v else f"{v:.2f}"


def f0(v):
    return "" if v != v else f"{v:.0f}"


def cap_keep(t_in, t_out, sd, cap):
    """E1's flag (`wick_e1_agg.cap_keep`): sequential cap over a coin's fills in entry order, across windows; a fill is refused when `cap` same-side accepted positions are open at its entry ms."""
    keep = np.ones(len(t_in), bool)
    openp = []
    for i in np.argsort(t_in, kind="stable"):
        openp = [(te, s) for te, s in openp if te > t_in[i]]
        if sum(1 for te, s in openp if s == sd[i]) >= cap:
            keep[i] = False
        else:
            openp.append((t_out[i], sd[i]))
    return keep


def reconcile(Fk, cells, bf, refd, capfix, outd):
    """The checks of the engine against E1 / R0: the control cell = the 1 998 fills; the gate cell against R0's flag; the cap-drop cell against E1's cap flag; the re-entry cell against E1's reading (a)."""
    L = []
    nm = {n: i for i, n in enumerate(cells)}

    # 1. control
    x = Fk(nm["nogate-capnone-reoff"])
    a = {(r.sym, int(r.t_in), int(r.rung), int(r.sd)): r.net for r in x.itertuples()}
    b = {(r.coin, int(r.t_in), int(r.rung), int(r.side)): r.net_bps for r in bf.itertuples()}
    only_a, only_b = set(a) - set(b), set(b) - set(a)
    dmax = max([abs(a[k] - b[k]) for k in set(a) & set(b)] + [0.0])
    L.append(f"control cell (no gate, no cap, no re-entry) vs E1 `fills-base.csv.gz`: {len(a)} fills here, {len(b)} there, only here {len(only_a)}, only there {len(only_b)}, max |net bps difference| {dmax:.4f}")
    ctrl_ok = len(only_a) == 0 and len(only_b) == 0 and dmax < 1e-2
    # 2. gate vs R0 flag
    gname = [n for n in cells if n.startswith("gate") and n.endswith("-capnone-reoff")]
    if gname:
        x = Fk(nm[gname[0]])
        g = pd.read_csv(f"{refd}/gates-per-coin.csv.gz")
        g = g[(g.exit == "centre (base)") & (g.gate == "approach share >= 0.33")].set_index("coin")
        pc = x.groupby("sym").size().reindex(g.index).fillna(0).astype(int)
        diffc = (pc - g.trades.astype(int)).abs()
        L.append(f"gate cell {gname[0]} vs E1 flag `approach share >= 0.33` (centre exit): {len(x)} fills here, {int(g.trades.sum())} there; coins with the same count {int((diffc == 0).sum())} of {len(g)}; coins differing {int((diffc > 0).sum())} (the gate is inside the engine here, so a gated fill leaves no one-price blocker in the ledger)")
    # 3. cap-drop cell vs E1 cap flag
    for cname in ("nogate-cap4-reoff-capdrop", "nogate-cap2-reoff-capdrop", "nogate-cap6-reoff-capdrop"):
        if cname not in nm:
            continue
        cp = int(cname.split("-cap")[1].split("-")[0])
        x = Fk(nm[cname])
        kept = 0
        for c, gg in bf.groupby("coin"):
            kept += int(cap_keep(gg.t_in.to_numpy(float), gg.t_out.to_numpy(float), gg.side.to_numpy(float), cp).sum())
        L.append(f"cap {cp} dropped cell {cname}: {len(x)} fills here; E1's cap flag on the 1 998 base fills keeps {kept}")
    # 4. re-entry vs E1 reading (a)
    if "nogate-capnone-reon" in nm:
        x = Fk(nm["nogate-capnone-reon"])
        re_ = x[x.nth > 0]
        L.append(f"re-entry (a) cell nogate-capnone-reon: {len(x)} fills = {len(x) - len(re_)} first fills + {len(re_)} re-entry fills on {re_.sym.nunique()} coins (E1's chain model without the one-price ledger and the cap: 715 re-entry fills on 27 coins; the K1 file: 2 717 = 1 998 + 719)")
    open(f"{outd}/reconcile.txt", "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L), flush=True)
    return ctrl_ok, L


def stack_check(F, cells, outd):
    """Invariant: under a cap of k, no coin ever has more than k same-side positions open at one instant (any cell)."""
    L = []
    ok = True
    for i, nme in enumerate(cells):
        x = F[F.cfg == i]
        mx = 0
        for sym, g in x.groupby("sym"):
            mx = max(mx, max_same_side(g))
        cp = 0
        if "-cap" in nme and "capnone" not in nme:
            cp = int(nme.split("-cap")[1].split("-")[0])
        bad = cp > 0 and mx > cp
        ok = ok and not bad
        L.append(f"{nme}: max same-side positions open at one instant over the coins {mx}" + (f" (cap {cp}{' VIOLATED' if bad else ' held'})" if cp else ""))
    open(f"{outd}/stack-check.txt", "w", encoding="utf-8").write("\n".join(L) + "\n")
    return ok


def main(rund, outd, refd, bandf):
    os.makedirs(outd, exist_ok=True)
    F, W, cells, cl = load_run(f"{rund}/run-main.npz")
    b = pd.read_csv(f"{refd}/base-per-coin.csv").set_index("coin")
    bf = pd.read_csv(f"{refd}/fills-base.csv.gz")
    capfix = b.capital.astype(float).to_dict()
    for sym in set(F.sym) - set(capfix):
        capfix[sym] = float(coin_metrics(F[F.sym == sym].t_in.to_numpy(), F[F.sym == sym].t_out.to_numpy(), F[F.sym == sym].net.to_numpy())["capital"])
        print("coin outside the base:", sym, capfix[sym], flush=True)
    capidx = list(b.index)
    capser = pd.Series(capfix)
    bd = pd.read_csv(bandf).set_index("coin")
    band = bd.band_pp_one_cap.astype(float).reindex(capidx).fillna(0.0)
    big = (b.trades >= 30).reindex(capidx).fillna(False).to_dict()
    base_tab = b.copy()
    base_exuai = float(b.net_usd.drop("UAIUSDT").sum())
    base_ex6 = float(b.net_usd.drop(SIX).sum())
    Fk = lambda i: F[F.cfg == i]
    ctrl_ok, rec = reconcile(Fk, cells, bf, refd, capfix, outd)
    stack_ok = stack_check(F, cells, outd)
    print("stack check:", stack_ok, flush=True)
    tabs = {nme: coin_table(Fk(i), capfix) for i, nme in enumerate(cells)}
    Wd = W[W.cfg >= 0]
    sums = []
    base_row = core("E1 BASE (reference)", base_tab, capidx, base_tab, base_exuai, base_ex6, None)
    base_row.update(trades=int(b.trades.sum()), coins=int((b.trades > 0).sum()), max_stack=np.nan, reentry_fills=0)
    sums.append(base_row)
    gate_of = lambda n: n.split("-")[0]
    for i, nme in enumerate(cells):
        s = core(nme, tabs[nme], capidx, base_tab, base_exuai, base_ex6, Wd[Wd.cfg == i])
        gate, capp, re_, drop = nme.split("-")[0], nme.split("-")[1], nme.split("-")[2], nme.endswith("-capdrop")
        s.update(gate=gate, cap=capp, reentry=re_, cap_mode="dropped" if drop else ("re-armed" if capp != "capnone" else ""))
        for pre, ref in (("vs_base", base_tab),):
            for k, v in diff_vs(tabs[nme], ref, band, capidx, big).items():
                s[f"{pre}_{k}"] = v
        neutral = f"{gate}-capnone-reoff"
        if neutral in tabs and neutral != nme:
            for k, v in diff_vs(tabs[nme], tabs[neutral], band, capidx, big).items():
                s[f"vs_gate_neutral_{k}"] = v
        if re_ == "reon":
            noreo = nme.replace("-reon", "-reoff")
            if noreo in tabs:
                for k, v in diff_vs(tabs[nme], tabs[noreo], band, capidx, big).items():
                    s[f"vs_no_reentry_{k}"] = v
        sums.append(s)
    S = pd.DataFrame(sums)
    S.to_csv(f"{outd}/cells-summary.csv", index=False)
    cols = ["cell", "trades", "coins", "reentry_fills", "max_stack", "exUAI_pct_of_base", "ex6_pct_of_base", "largest_dd_pct", "largest_dd_coin", "largest_dd_exUAI_pct", "n_dd_over_20", "worst_coin_pct", "UAI_pct", "AGT_pct", "coins_net_pos", "coins_net_neg",
            "vs_base_out_above", "vs_base_out_below", "vs_base_out_above_30", "vs_base_out_below_30", "vs_base_different", "vs_gate_neutral_out_above_30", "vs_gate_neutral_out_below_30", "vs_gate_neutral_different", "vs_no_reentry_different", "rej_gate", "rej_price", "rej_cap"]
    fm = {"largest_dd_exUAI_pct": f1, "exUAI_pct_of_base": f0, "ex6_pct_of_base": f0, "largest_dd_pct": f1, "worst_coin_pct": f1, "UAI_pct": f1, "AGT_pct": f1, "max_stack": f0}
    open(f"{outd}/cells-summary.md", "w", encoding="utf-8").write("# R3 — every cell on one capital per coin (the E1 base capital); % of the coin's capital, $ only inside the ex-UAI share\n\n" + md_table(S[cols], cols, fm) + "\n")
    # the ranking of the critic's rule: the largest drawdown subject to >= 90 % of the ex-UAI money (no fallback: a cell under 90 % is shown, not ranked)
    C = S[S.cell != base_row["cell"]].copy()
    okc = C[C.exUAI_pct_of_base >= 90.0].sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
    allc = C.sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
    rk = ["cell", "largest_dd_pct", "largest_dd_coin", "exUAI_pct_of_base", "ex6_pct_of_base", "trades", "reentry_fills", "max_stack", "n_dd_over_20", "UAI_pct", "worst_coin_pct", "vs_base_different", "vs_gate_neutral_different"]
    open(f"{outd}/ranking.md", "w", encoding="utf-8").write("# R3 ranked by the largest drawdown, cells with >= 90 % of the ex-UAI money\n\n" + md_table(okc, rk, fm) + "\n\n# all cells by the largest drawdown (money shown; under 90 % is not ranked)\n\n" + md_table(allc, rk, fm) + "\n")
    best = str(okc.cell.iloc[0]) if len(okc) else ""
    json.dump(dict(best=best, cells_looked_at=int(len(C)), cells_passing_90=int(len(okc)), ranking=list(okc.cell), control_ok=bool(ctrl_ok), stack_ok=bool(stack_ok)), open(f"{outd}/best.json", "w"), indent=1)
    print("best cell by the rule:", best, "| passing 90 %:", len(okc), "of", len(C), flush=True)
    thesis(S, outd)
    # per-coin outputs: every cell (csv), and the key cells as md in the owner's metric set (% first, $ last)
    allrows = []
    for nme, tab in tabs.items():
        x = tab.reindex(capidx).dropna(subset=["trades"]).copy()
        x.insert(0, "cell", nme)
        allrows.append(x)
    pd.concat(allrows).to_csv(f"{outd}/per-coin-all-cells.csv.gz", index_label="coin")
    keys = [c for c in ("nogate-capnone-reoff", "gate0.33-capnone-reoff", "nogate-capnone-reon", "gate0.33-capnone-reon", "nogate-cap4-reoff", "nogate-cap4-reon", "gate0.33-cap4-reoff", "gate0.33-cap4-reon", best) if c in tabs]
    keys = list(dict.fromkeys(keys))
    out_cols = ["trades", "episodes", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct", "max_stack", "capital", "capital_own", "net_usd"]
    num = {c: f2 for c in out_cols}
    num.update({c: f0 for c in ("trades", "episodes", "capital", "capital_own", "max_losses_row", "max_stack", "net_usd")})
    md = ["# R3 per coin, key cells — % of the coin's fixed capital (the E1 base capital), $ last. Coins with at least one fill in the cell; the 9 named coins first, then every coin."]
    for nme in keys:
        t = tabs[nme].reindex(capidx)
        t = t[t.trades.notna()]
        order = [c for c in NAMED if c in t.index] + [c for c in t.index if c not in NAMED]
        tt = t.loc[order, out_cols].reset_index().rename(columns={"index": "coin"})
        md.append(f"\n## {nme}\n\n" + md_table(tt, ["coin"] + out_cols, num))
    open(f"{outd}/per-coin-key-cells.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    four_episodes(F, cells, keys, bf, capfix, outd)
    lines = []
    for i, nme in enumerate(cells):
        w = W[W.cfg == i]
        lines.append(f"{nme}: windows {len(w)}, fills {int(w.n_fills.sum())}, refused: target guard {int(w.rej_target.sum())}, gate {int(w.rej_gate.sum())}, one price {int(w.rej_price.sum())}, cap {int(w.rej_cap.sum())}")
    lines.append(f"fills outside the month by entry instant (kept in the engine state, left out of every table): {F.attrs.get('cut_outside_month')} over all cells; by cell index {F.attrs.get('cut_by_cell')}")
    lines.append("windows every cell skips (cfg -1): " + str(W[W.cfg < 0].status.value_counts().sort_index().astype(int).to_dict()))
    open(f"{outd}/windows-status.txt", "w").write("\n".join(lines) + "\n")
    return best


def thesis(S, outd):
    """The thesis table: per gate, the neutral cell, the best cap alone, the re-entry alone, the best joint cell (cap x re-entry), each at >= 90 % of the ex-UAI money where the cell has to pass it."""
    rows = []
    for gate in ("nogate", "gate0.33"):
        x = S[S.cell.str.startswith(gate + "-") & (S.cap_mode != "dropped")]
        ok = lambda d: d[d.exUAI_pct_of_base >= 90.0].sort_values("largest_dd_pct")
        neu = x[x.cell == f"{gate}-capnone-reoff"]
        capa = ok(x[(x.cap != "capnone") & (x.reentry == "reoff")])
        rea = x[x.cell == f"{gate}-capnone-reon"]
        joi = ok(x[(x.cap != "capnone") & (x.reentry == "reon")])
        for lab, d in (("neutral (no cap, no re-entry)", neu), ("best cap alone (>= 90 %)", capa.head(1)), ("re-entry alone", rea), ("best joint (>= 90 %)", joi.head(1))):
            if len(d):
                r = d.iloc[0]
                rows.append(dict(gate=gate, role=lab, cell=r.cell, largest_dd_pct=r.largest_dd_pct, largest_dd_coin=r.largest_dd_coin, exUAI_pct_of_base=r.exUAI_pct_of_base, UAI_pct=r.UAI_pct, trades=r.trades, reentry_fills=r.reentry_fills))
            else:
                rows.append(dict(gate=gate, role=lab, cell="none passes 90 %", largest_dd_pct=np.nan, largest_dd_coin="", exUAI_pct_of_base=np.nan, UAI_pct=np.nan, trades=np.nan, reentry_fills=np.nan))
    T = pd.DataFrame(rows)
    T.to_csv(f"{outd}/thesis.csv", index=False)
    cols = ["gate", "role", "cell", "largest_dd_pct", "largest_dd_coin", "exUAI_pct_of_base", "UAI_pct", "trades", "reentry_fills"]
    open(f"{outd}/thesis.md", "w", encoding="utf-8").write("# R3 thesis table — the largest drawdown at >= 90 % of the ex-UAI money: cap alone, re-entry alone, joint\n\n" + md_table(T, cols, {"largest_dd_pct": f1, "exUAI_pct_of_base": f0, "UAI_pct": f1, "trades": f0, "reentry_fills": f0}) + "\n")
    print(T.to_string(), flush=True)


def four_episodes(F, cells, keys, bf, capfix, outd):
    y = bf.copy()
    y["usd"] = y.net_bps * POS / 1e4
    y["day"] = pd.to_datetime(y.t_in, unit="ms").dt.strftime("%Y-%m-%d")
    lines = ["# R3 the four episodes of the record — fills and net % of the coin's fixed capital (by coin and UTC entry date)", "", "| episode | E1 base fills | E1 base net % |" + "".join(f" {k} fills | {k} net % |" for k in keys), "|---|---|---|" + "---|---|" * len(keys)]
    xs = {}
    for k in keys:
        x = F[F.cfg == cells.index(k)].copy()
        x["day"] = pd.to_datetime(x.t_in, unit="ms").dt.strftime("%Y-%m-%d")
        xs[k] = x
    for coin, day, name in EPIS:
        a = y[(y.coin == coin) & (y.day == day)]
        cap = capfix.get(coin, np.nan)
        row = f"| {name} | {len(a)} | {100 * a.usd.sum() / cap:.1f} |"
        for k in keys:
            c = xs[k][(xs[k].sym == coin) & (xs[k].day == day)]
            row += f" {len(c)} | {100 * c.usd.sum() / cap:.1f} |"
        lines.append(row)
    open(f"{outd}/four-episodes.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:5])
