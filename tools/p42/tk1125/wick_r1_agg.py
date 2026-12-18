#!/usr/bin/env python3
"""TK-1125 R1 aggregation (srv, pandas): every cell of the event-clock runs on ONE capital per coin, the critic's «different» rule, the tape-shift / anchor tests, the best cell's table and its trades-app layer.
Owner: «все нужно в ПРОЦЕНТАХ!» · «а нужно чтобы он не денег добавил а идиотизма сократил»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §1.1 (one capital per coin) and §4 (the rule for «different», written before R1, verbatim in the README).
Capital of a coin = the coin's capital of the E1 base (`base-per-coin.csv`, the same for every cell and for the reference); a coin without a base row: the largest realised capital (max concurrent positions x 500 $) over all cells of the run (flag `cap_src`).
Reference = the E1 composed base on the 1-s grid (1 998 fills, 56 coins). Band of a coin = the P1a range of the net $ over the four grid phases / the coin's fixed capital (pp).
Usage: python wick_r1_agg.py <dir with run-grid.npz [run-fine.npz run-shift.npz]> <out dir> [ref dir]"""
import os
import sys
import json

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wick_e1_metrics import coin_metrics, COLS, POS

SIX = ["UAIUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT", "QUSDT", "SIRENUSDT"]
MULT = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0]
DEAD = 0.5                                                     # $ : |change of the net $| <= 0.5 is equal (as the E1 / E2 tables)
EXTRA = ("episodes", "capital_own", "cap_src", "nmsg_med", "nmsg_1s_med")


def load_run(path):
    z = np.load(path, allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    syms = z["syms"]
    F["sym"] = [str(syms[int(c)]) for c in F.coin]
    F["usd"] = F.net * POS / 1e4
    return F, np.array(z["W"]), [str(x) for x in z["cfgs"]], np.array(z["cells"]), [str(c) for c in z["wcols"]]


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


def coin_table(F, capfix, capsrc):
    """-> DataFrame indexed by coin: the percent metric set of the owner (all on the FIXED capital), then the counts, $ last."""
    rows = {}
    for sym, g in F.groupby("sym"):
        m = coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy(), g.mfe.to_numpy(), g.mae.to_numpy())
        cap = float(capfix[sym])
        f = m["capital"] / cap
        for k in ("net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct"):
            m[k] = m[k] * f
        m.update(capital_own=m["capital"], capital=cap, cap_src=capsrc[sym], episodes=episodes(g), nmsg_med=float(g.nmsg.median()), nmsg_1s_med=float(g.nmsg_1s.median()))
        rows[sym] = m
    return pd.DataFrame(rows).T


def fixed_capital(Fall, b):
    cap, src = {}, {}
    own = {}
    for (sym, k), g in Fall.groupby(["sym", "cfg"]):
        own[sym] = max(own.get(sym, 0.0), coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["capital"])
    for sym in set(own) | set(b.index):
        if sym in b.index:
            cap[sym], src[sym] = float(b.capital[sym]), "base"
        else:
            cap[sym], src[sym] = float(own.get(sym, POS)), "max over cells"
    return pd.Series(cap), pd.Series(src)


def band_table(ph_usd, capfix):
    """pp of the coin's fixed capital: (max - min over the four grid phases of the net $) / capital."""
    rng = (ph_usd.max(axis=1) - ph_usd.min(axis=1))
    return (rng / capfix.reindex(rng.index) * 100).reindex(capfix.index).fillna(0.0)


def verdict_rule(d, band, big, drop=None):
    """(outside above, outside below) over the coins `big` (>= 30 trades of the reference), `drop` coins left out."""
    idx = [c for c in d.index if big.get(c, False) and (drop is None or c not in drop)]
    x = d.reindex(idx)
    bb = band.reindex(idx)
    return int((x > bb).sum()), int((x < -bb).sum())


def summarize(name, tab, base_tab, band, capfix, big, base_exuai, base_ex6):
    c = capfix.index
    t = tab.reindex(c)
    npct = t.net_pct.astype(float).fillna(0.0)
    usd = t.net_usd.astype(float).fillna(0.0)
    bnp = base_tab.net_pct.astype(float).reindex(c).fillna(0.0)
    busd = base_tab.net_usd.astype(float).reindex(c).fillna(0.0)
    d = npct - bnp
    dd = t.max_dd_pct.astype(float).fillna(0.0)
    bdd = base_tab.max_dd_pct.astype(float).reindex(c).fillna(0.0)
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
    s["coins_above_usd"] = int(((usd - busd) > DEAD).sum())
    s["coins_below_usd"] = int(((usd - busd) < -DEAD).sum())
    s["coins_net_pos"] = int((usd > DEAD).sum())
    s["coins_net_neg"] = int((usd < -DEAD).sum())
    s["out_above"] = int((d > band).sum())
    s["out_below"] = int((d < -band).sum())
    a30, b30 = verdict_rule(d, band, big)
    s["out_above_30"], s["out_below_30"] = a30, b30
    s["dd_lower_coins"] = int((dd < bdd - 0.5).sum())
    s["dd_higher_coins"] = int((dd > bdd + 0.5).sum())
    diff = a30 - b30
    a_u, b_u = verdict_rule(d, band, big, {"UAIUSDT"})
    a_6, b_6 = verdict_rule(d, band, big, set(SIX))
    sgn = lambda v: (v > 0) - (v < 0)
    holds = sgn(diff) != 0 and sgn(a_u - b_u) == sgn(diff) and sgn(a_6 - b_6) == sgn(diff)
    s["diff30"], s["diff30_exUAI"], s["diff30_ex6"] = diff, a_u - b_u, a_6 - b_6
    s["different"] = ("better" if diff > 0 else "worse") if abs(diff) >= 3 and holds else ("not different" if abs(diff) < 3 else "not different (direction fails ex-UAI / ex-six)")
    for k in ("nmsg_med", "nmsg_1s_med"):
        s[k] = float(t[k].dropna().astype(float).median()) if k in t.columns and t[k].notna().any() else np.nan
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


def main(rund, outd, refd="/data/tk1125/r1-ref"):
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
    # one table of all cells of the cell runs (shift / anchor cells are the tests, not cells looked at for the ranking)
    cells, seen = [], set()
    for tag, (F, W, names, cl, wc) in runs.items():
        for i, nm in enumerate(names):
            if cl[i][2] == 0 and cl[i][3] == 0 and nm not in seen:                 # the control cell of the shift run repeats a cell of the grid: counted once
                seen.add(nm)
                cells.append((tag, i, nm, F[F.cfg == i]))
    Fall = pd.concat([x[3].assign(cfg=x[2]) for x in cells]) if cells else pd.DataFrame()
    capfix, capsrc = fixed_capital(Fall, b)
    band = band_table(ph, capfix)
    # the reference table: the E1 base on the fixed capital (reconcile: the per-coin csv of E1 equals the recount from the fills)
    bf["sym"] = bf.coin
    bt_rows = {}
    for sym, g in bf.groupby("sym"):
        mm = coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net_bps.to_numpy())
        bt_rows[sym] = mm
    brec = pd.DataFrame(bt_rows).T
    rec_ok = bool(np.allclose(brec.reindex(b.index).net_pct.astype(float), b.net_pct, atol=0.01) and np.allclose(brec.reindex(b.index).capital.astype(float), b.capital))
    print("reference recount equals base-per-coin.csv:", rec_ok, flush=True)
    base_tab = b.copy()
    base_tab["net_usd"] = b.net_usd
    big = (b.trades >= 30).reindex(capfix.index).fillna(False).to_dict()
    base_exuai = float(b.net_usd.drop("UAIUSDT").sum())
    base_ex6 = float(b.net_usd.drop(SIX).sum())
    sums, tabs = [], {}
    base_row = summarize("BASE (1-s grid, E1)", base_tab, base_tab, band, capfix, big, base_exuai, base_ex6)
    base_row.update(trades=int(b.trades.sum()), coins=int((b.trades > 0).sum()), different="reference")
    sums.append(base_row)
    for tag, i, nm, Fk in cells:
        tab = coin_table(Fk, capfix, capsrc)
        tabs[nm] = tab
        sums.append(summarize(nm, tab, base_tab, band, capfix, big, base_exuai, base_ex6))
    S = pd.DataFrame(sums)
    S.to_csv(f"{outd}/cells-summary.csv", index=False)
    cols = ["cell", "trades", "coins", "exUAI_pct_of_base", "ex6_pct_of_base", "largest_dd_pct", "largest_dd_coin", "largest_dd_exUAI_pct", "largest_dd_exUAI_coin", "n_dd_over_20", "worst_coin_pct", "UAI_pct", "AGT_pct", "coins_net_pos", "coins_net_neg", "out_above", "out_below", "out_above_30", "out_below_30", "dd_lower_coins", "dd_higher_coins", "different", "nmsg_med", "nmsg_1s_med"]
    fm = {"largest_dd_exUAI_pct": f1, "exUAI_pct_of_base": f0, "ex6_pct_of_base": f0, "largest_dd_pct": f1, "worst_coin_pct": f1, "UAI_pct": f1, "AGT_pct": f1, "nmsg_med": f0, "nmsg_1s_med": f0}
    open(f"{outd}/cells-summary.md", "w", encoding="utf-8").write("# R1 — every cell on one capital per coin (the E1 base capital); % of the coin's capital, $ only inside the ex-UAI share\n\n" + md_table(S, cols, fm) + "\n")
    # ranking by the critic's rule: the largest drawdown subject to >= 90 % of the ex-UAI money
    C = S[S.cell != base_row["cell"]].copy()
    okc = C[C.exUAI_pct_of_base >= 90.0].sort_values(["largest_dd_pct", "exUAI_pct_of_base"], ascending=[True, False])
    rank_note = "ranked by the largest drawdown among cells with >= 90 % of the ex-UAI money"
    if len(okc) == 0:
        okc = C.sort_values(["exUAI_pct_of_base"], ascending=False)
        rank_note = "NO cell keeps >= 90 % of the ex-UAI money: ranked by the ex-UAI money (a fallback written after the look)"
    best = str(okc.cell.iloc[0])
    print("best cell:", best, "|", rank_note, flush=True)
    json.dump(dict(best=best, rank_note=rank_note, cells_looked_at=int(len(C)), ranking=list(okc.cell)), open(f"{outd}/best.json", "w"), indent=1)
    # per-coin table of the best cell and of the base (the owner's percent set, $ last)
    t = tabs[best].reindex(capfix.index)
    t["base_net_pct"] = b.net_pct.reindex(capfix.index)
    t["band_pp"] = band
    d = t.net_pct.astype(float).fillna(0.0) - t.base_net_pct.fillna(0.0)
    t["vs_base"] = np.where(d > band, "above", np.where(d < -band, "below", "inside"))
    t = t[t.trades.notna()]
    out_cols = ["trades", "episodes", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct", "capital", "capital_own", "cap_src", "base_net_pct", "band_pp", "vs_base", "nmsg_med", "nmsg_1s_med", "net_usd"]
    t[out_cols].to_csv(f"{outd}/best-cell-per-coin.csv", index_label="coin")
    tt = t[out_cols].reset_index().rename(columns={"index": "coin"})
    num = {c: f2 for c in out_cols if c not in ("trades", "episodes", "capital", "capital_own", "cap_src", "vs_base", "max_losses_row", "nmsg_med", "nmsg_1s_med", "net_usd")}
    num.update({"trades": f0, "episodes": f0, "capital": f0, "capital_own": f0, "max_losses_row": f0, "nmsg_med": f0, "nmsg_1s_med": f0, "net_usd": f0})
    open(f"{outd}/best-cell-per-coin.md", "w", encoding="utf-8").write(f"# R1 best cell {best} — per coin, % of the fixed capital, $ last\n\n" + md_table(tt, ["coin"] + out_cols, num) + "\n")
    allrows = []
    for nm, tab in tabs.items():
        x = tab.reindex(capfix.index).dropna(subset=["trades"]).copy()
        x.insert(0, "cell", nm)
        allrows.append(x)
    pd.concat(allrows).to_csv(f"{outd}/per-coin-all-cells.csv.gz", index_label="coin")
    # the shift / anchor tests
    four_episodes(runs, best, bf, capfix, outd)
    shift_test(runs, best, b, ph, capfix, band, big, outd)
    # windows status counts per cell (the same windows as the base?)
    lines = []
    for tag, (F, W, names, cl, wc) in runs.items():
        Wd = pd.DataFrame(W, columns=wc)
        for i, nm in enumerate(names):
            w = Wd[Wd.cfg == i]
            lines.append(f"{nm}: windows {len(w)}, status " + str(w.status.value_counts().sort_index().astype(int).to_dict()) + f", placements {int(w.n_place.sum())}, rejected one-price {int(w.n_rej_price.sum())}, target guard {int(w.n_rej_target.sum())}")
    open(f"{outd}/windows-status.txt", "w").write("\n".join(lines) + "\n")
    write_layer(runs, best, outd)
    return best


EPIS = (("UAIUSDT", "2026-11-08", "UAI 08.11 (base: 10 fills, one stack)"), ("SIRENUSDT", "2026-10-16", "SIREN 16.10"), ("QUSDT", "2026-10-27", "Q 27.10"), ("IRYSUSDT", "2026-10-23", "IRYS 23.10"))


def four_episodes(runs, best, bf, capfix, outd):
    """The four episodes of the record, by coin and UTC entry date: fills and net % of the fixed capital, base and best cell."""
    for tag, (F, W, names, cl, wc) in runs.items():
        if best in names:
            x = F[F.cfg == names.index(best)].copy()
            break
    else:
        return
    x["day"] = pd.to_datetime(x.t_in, unit="ms").dt.strftime("%Y-%m-%d")
    y = bf.copy()
    y["usd"] = y.net_bps * POS / 1e4
    y["day"] = pd.to_datetime(y.t_in, unit="ms").dt.strftime("%Y-%m-%d")
    lines = [f"# R1 the four episodes of the record — base vs {best} (by coin and UTC entry date; net % of the coin's fixed capital)", "", "| episode | base fills | base net % | cell fills | cell net % |", "|---|---|---|---|---|"]
    for coin, day, name in EPIS:
        a = y[(y.coin == coin) & (y.day == day)]
        c = x[(x.sym == coin) & (x.day == day)]
        cap = capfix.get(coin, np.nan)
        lines.append(f"| {name} | {len(a)} | {100 * a.usd.sum() / cap:.1f} | {len(c)} | {100 * c.usd.sum() / cap:.1f} |")
    open(f"{outd}/four-episodes.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines), flush=True)


def shift_test(runs, best, b, ph, capfix, band, big, outd):
    """The tape-shift test (every print + 0 / 250 / 500 / 750 ms, the same fills?) and the anchor test (the first decision of every window not before D + 0 / 250 / 500 / 750 ms) of the best cell."""
    if "shift" not in runs:
        return
    F, W, names, cl, wc = runs["shift"]
    res = []
    byk = {}
    for i, nm in enumerate(names):
        byk[(int(cl[i][2]), int(cl[i][3]))] = (i, F[F.cfg == i])
    ref = byk[(0, 0)][1].sort_values(["sym", "D", "t_in", "sd", "rung"]).reset_index(drop=True)
    lines = [f"# R1 tape-shift and anchor tests — cell {best}", "", f"base phase band (P1a, the four grid phases) on the fixed capital: median {band.reindex(b.index).median():.2f} pp over {len(b)} coins; ≥ 30 trades: median {band[[c for c in b.index if b.trades[c] >= 30]].median():.2f} pp.", ""]
    for kind, key in (("tape shift (every print time + shift)", lambda s, a: (s, 0)), ("anchor (first decision of a window >= D + anchor)", lambda s, a: (0, a))):
        keys = sorted(k for k in byk if (k[0] > 0 and k[1] == 0 or k == (0, 0)) ) if kind.startswith("tape") else sorted(k for k in byk if (k[0] == 0))
        usd = {}
        same = {}
        for k in keys:
            x = byk[k][1].sort_values(["sym", "D", "t_in", "sd", "rung"]).reset_index(drop=True)
            usd[k] = x.groupby("sym").usd.sum()
            same[k] = len(x) == len(ref) and all(np.array_equal(x[c].to_numpy(), ref[c].to_numpy()) for c in ("t_in", "t_out", "p_in", "p_out", "net", "sd", "rung"))
        U = pd.DataFrame(usd).fillna(0.0)
        rng = (U.max(axis=1) - U.min(axis=1))
        bandk = (rng / capfix.reindex(U.index) * 100)
        bigc = [c for c in U.index if big.get(c, False)]
        lines.append(f"## {kind}")
        lines.append("")
        lines.append("| setting (shift ms, anchor ms) | fills | identical to the unshifted cell (every fill, every column) | coins |")
        lines.append("|---|---|---|---|")
        for k in keys:
            x = byk[k][1]
            lines.append(f"| {k} | {len(x)} | {same[k]} | {x.sym.nunique()} |")
        lines.append("")
        lines.append(f"band over the settings (max − min of the coin's net over the settings / the coin's fixed capital): median **{bandk.median():.3f} pp** over {len(bandk)} coins, max {bandk.max():.3f} pp; coins with ≥ 30 trades in the base: median {bandk.reindex(bigc).median():.3f} pp (n = {len(bigc)}), max {bandk.reindex(bigc).max():.3f}; coins with a non-zero band: {int((bandk > 1e-9).sum())}.")
        lines.append("")
        bandk.to_csv(f"{outd}/band-{'shift' if kind.startswith('tape') else 'anchor'}.csv", header=["band_pp"], index_label="coin")
    open(f"{outd}/shift-test.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines), flush=True)


def write_layer(runs, best, outd):
    """The trades-app layer r1 = the fills of the best cell in the vocabulary of `wick_page_runs.run_fills` (setting 4, vid 0)."""
    for tag, (F, W, names, cl, wc) in runs.items():
        if best in names:
            x = F[F.cfg == names.index(best)].copy()
            break
    else:
        return
    x = x.sort_values(["coin", "t_in"], kind="stable")
    rows = pd.DataFrame(dict(coin=x.coin.astype(int), D=x.D.astype(np.int64), setting=4, vid=0, sd=x.sd.astype(int), rung=x.rung.astype(int), d_sig=[MULT[int(r)] for r in x.rung], mult=[MULT[int(r)] for r in x.rung],
                             t_in=x.t_in.astype(np.int64), p_in=x.p_in, t_out=x.t_out.astype(np.int64), p_out=x.p_out, how=x.how.astype(int), net=x.net, level=x.level, centre=x.centre, usd=x.usd, sym=x.sym, k=0, pos=POS))
    os.makedirs(f"{outd}/layer-run", exist_ok=True)
    rows.to_csv(f"{outd}/layer-run/fills.csv.gz", index=False, float_format="%.17g")
    per = rows.groupby("sym").usd.sum()
    pd.DataFrame(dict(coin=per.index, r1_usd=[repr(float(v)) for v in per.values])).to_csv(f"{outd}/layer-run/per-coin-last-2-months.csv", index=False)
    print("r1 layer fills", len(rows), "coins", len(per), "usd", round(float(rows.usd.sum()), 2), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
