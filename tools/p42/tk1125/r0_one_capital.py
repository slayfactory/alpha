#!/usr/bin/env python3
"""TK-1125 R0: the E1 / E2 / P1a / P1b / N2 tables on ONE capital per coin (no engine, stored csv only).

Capital of a coin = the base's capital (E1 `base-per-coin.csv`: most positions open at one instant across windows x 500 $), the SAME for every
variant of every table. A stored per-coin row of capital C_own is rescaled exactly (net %, gross %, drawdown % are linear in 1 / capital;
Sharpe, best / worst trade, losses in a row, win rate, MFE / MAE do not depend on it). The P1a noise band is recomputed on that capital:
band % = (max - min of the coin's net $ over the four phases) / base capital. Coins outside the base's 56 (15 in P1b, 1 in P1a) have no base
capital: they are left out of every % and count and shown as `extra_*` columns ($ and trades only).

Rule for «different», the turbo-critic's (record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` section 4, written before R1), verbatim:
  «a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the >= 30-trade coins one way
  than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest
  drawdown subject to >= 90 % of the ex-UAI money. Every cell looked at is counted. The headline count stays over all coins, with the
  >= 30-trade count beside it and the episode count per coin.»
Reading of «the direction holds» (mine, fixed here before the numbers were looked at): the sign of (outside above - outside below) over the
>= 30-trade coins is the same and non-zero after UAI is removed, and after the six heaviest are removed. The six heaviest = the critic's list
(AGT, AIN, BULLA, UAI, Q, SIREN); by |net $| of the base LYN stands in for Q (sensitivity column `differs_alt6`).

Usage:  python r0_one_capital.py <data/wick-only dir> <out dir>      (seconds; python >= 3.9, pandas)
"""
import os
import sys
import numpy as np
import pandas as pd

ROOT, OUT = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)
UAI = "UAIUSDT"
HEAVY6 = ["AGTUSDT", "AINUSDT", "BULLAUSDT", "UAIUSDT", "QUSDT", "SIRENUSDT"]
HEAVY6_ALT = ["UAIUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT", "SIRENUSDT", "LYNUSDT"]
NAMED = ["UAIUSDT", "SIRENUSDT", "QUSDT", "IRYSUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT"]
DEAD = 0.5                      # $: |delta| <= 0.5 $ is «equal» (E1 README)
LO, HI = 1791936000000, 1794614400000   # month 14.10 00:00 - 14.11 00:00 UTC (entries)
STD = ["trades", "cap", "net_usd", "net_pct", "gp", "gl", "dd", "sharpe", "best", "worst", "maxloss", "win", "mfe_med", "mfe_worst", "mae_med", "mae_worst"]


def rd(p, **k):
    return pd.read_csv(os.path.join(ROOT, p), **k)


b = rd("e1-exit-grid/base-per-coin.csv").set_index("coin")
COINS = list(b.index)
NC = len(COINS)
CAP = b.capital.astype(float)
CAPV = CAP.to_numpy()
BIG = (b.trades >= 30).to_numpy()
K_ALL = np.ones(NC, bool)
K_U = np.array([c != UAI for c in COINS])
K_6 = np.array([c not in HEAVY6 for c in COINS])
K_A6 = np.array([c not in HEAVY6_ALT for c in COINS])


# ---------------------------------------------------------------- tables to one schema
def std(df, coin, cell, m, family=None, table=""):
    d = pd.DataFrame({"coin": df[coin].values, "cell": df[cell].astype(str).values})
    for k in STD:
        d[k] = df[m[k]].values
    d["family"] = df[family].fillna("").astype(str).values if family else ""
    d["table"] = table
    return d


def load_all():
    T = {}
    e1 = rd("e1-exit-grid/exit-grid-per-coin.csv.gz")
    m = dict(trades="trades", cap="capital", net_usd="net_usd", net_pct="net_pct", gp="gross_profit_pct", gl="gross_loss_pct", dd="max_dd_pct", sharpe="sharpe",
             best="best_pct", worst="worst_pct", maxloss="max_losses_row", win="win_pct", mfe_med="mfe_med_pct", mfe_worst="mfe_min_pct", mae_med="mae_med_pct", mae_worst="mae_worst_pct")
    T["E1 exits"] = std(e1, "coin", "rule", m, "family", "E1 exits")
    e2 = rd("e2-exit-grid/exit-grid-per-coin.csv.gz")
    T["E2 exits"] = std(e2, "coin", "rule", m, "family", "E2 exits")
    g = rd("e1-exit-grid/gates-per-coin.csv.gz")
    g["cell"] = g["exit"] + " | " + g["gate"]
    g["family"] = g["exit"]
    T["E1 gates"] = std(g, "coin", "cell", m, "family", "E1 gates")
    r = rd("e1-exit-grid/reentry-per-coin.csv.gz")
    r["cell"] = r["reading"].str[:1] + " | " + r["rule"]
    r["family"] = r["reading"].str[:1]
    T["E1 re-entry"] = std(r, "coin", "cell", m, "family", "E1 re-entry")
    la = rd("e1-exit-grid/latency-per-coin.csv.gz")
    la["cell"] = la["exit"] + " | " + la["lat_ms"].astype(str) + " ms"
    la["family"] = la["exit"]
    T["E1 latency"] = std(la, "coin", "cell", m, "family", "E1 latency")
    p1 = rd("p1a-phase-step/metrics-by-coin-variant.csv")
    mp = dict(trades="trades", cap="capital_usd", net_usd="net_usd", net_pct="net_pct", gp="gross_profit_pct", gl="gross_loss_pct", dd="max_dd_pct", sharpe="sharpe_daily",
              best="best_trade_pct", worst="worst_trade_pct", maxloss="max_losses_in_row", win="win_rate_pct", mfe_med="mfe_med_pct", mfe_worst="mfe_worst_pct", mae_med="mae_med_pct", mae_worst="mae_worst_pct")
    T["P1a step / phase"] = std(p1, "coin", "variant", mp, None, "P1a step / phase")
    p2 = rd("p1b-leg-floor/per-coin-variants.csv")
    mb = dict(trades="trades", cap="capital", net_usd="usd", net_pct="net_pct", gp="gp_pct", gl="gl_pct", dd="dd_pct", sharpe="sharpe", best="best_pct", worst="worst_pct",
              maxloss="max_loss_run", win="win_pct", mfe_med="mfe_med", mfe_worst="mfe_worst", mae_med="mae_med", mae_worst="mae_worst")
    T["P1b leg / floor"] = std(p2, "sym", "variant", mb, "axis", "P1b leg / floor")
    n2 = rd("n2-nonsense/risk-month.csv")
    mn = dict(trades="fills", cap="capital", net_usd="usd", net_pct="net_pct", gp="gp_pct", gl="gl_pct", dd="dd_pct", sharpe="sharpe", best="best_pct", worst="worst_pct",
              maxloss="max_loss_run", win="win_pct", mfe_med="mfe_med", mfe_worst="mfe_min", mae_med="mae_med", mae_worst="mae_min")
    T["N2 nonsense"] = std(n2, "sym", "variant", mn, None, "N2 nonsense")
    return T, n2


NREF = {}


def ref_of(table, cell):
    """(table, cell) of the reference, or None when the cell is itself a reference."""
    if table in ("E1 exits", "E2 exits"):
        return None if cell == "base" else (table, "base")
    if table == "E1 gates":
        ex, gt = cell.split(" | ", 1)
        return None if gt == "none" else (table, ex + " | none")
    if table == "E1 re-entry":                      # the effect of re-entry: the same exit rule without it (E1 exits)
        return ("E1 exits", cell.split(" | ", 1)[1])
    if table == "E1 latency":
        ex, lat = cell.split(" | ", 1)
        return None if lat == "4 ms" else (table, ex + " | 4 ms")
    if table == "P1a step / phase":
        return None if cell == "step1000-phase+0" else (table, "step1000-phase+0")
    if table == "P1b leg / floor":
        return None if cell.startswith("W10 p15") else (table, "W10 p15 (base)")
    if table == "N2 nonsense":
        return None if NREF.get(cell) is None else (table, NREF[cell])
    raise KeyError(table)


def root_of(table):
    return {"E1 exits": ("E1 exits", "base"), "E2 exits": ("E2 exits", "base"), "E1 gates": ("E1 gates", "centre (base) | none"), "E1 re-entry": ("E1 exits", "base"),
            "E1 latency": ("E1 latency", "base | 4 ms"), "P1a step / phase": ("P1a step / phase", "step1000-phase+0"),
            "P1b leg / floor": ("P1b leg / floor", "W10 p15 (base)"), "N2 nonsense": ("N2 nonsense", "h6c")}[table]


def onecap(sub):
    """One cell -> frame over the 56 base coins on the base capital; extras = coins outside the base (trades, net $, count)."""
    s = sub.set_index("coin")
    x = s.reindex(COINS)
    f = (x["cap"] / CAP).where(x["cap"].notna(), 1.0)
    d = pd.DataFrame(index=COINS)
    d["trades"] = x["trades"].fillna(0).astype(int)
    d["cap_own"] = x["cap"].fillna(CAP)
    d["net_usd"] = x["net_usd"].fillna(0.0)
    d["net_pct"] = 100 * d["net_usd"] / CAP
    d["gp"] = (x["gp"] * f).fillna(0.0)
    d["gl"] = (x["gl"] * f).fillna(0.0)
    d["dd"] = (x["dd"] * f).fillna(0.0)
    for k in ("sharpe", "best", "worst", "maxloss", "win", "mfe_med", "mfe_worst", "mae_med", "mae_worst"):
        d[k] = x[k]
    ex = s.loc[~s.index.isin(COINS)]
    return d, int(ex["trades"].sum()), float(ex["net_usd"].sum()), int(ex.index.nunique())


# ---------------------------------------------------------------- the band on one capital
def band_table():
    m = rd("p1a-phase-step/metrics-by-coin-variant.csv")
    ph = m[m.variant.str.startswith("step1000-phase")]
    usd = ph.pivot(index="coin", columns="variant", values="net_usd").fillna(0.0)
    capp = ph.pivot(index="coin", columns="variant", values="capital_usd")
    nb = rd("p1a-phase-step/noise-band.csv").set_index("coin")
    out = pd.DataFrame(index=nb.index)
    out["trades_base"] = b.trades.reindex(out.index)
    out["cap_base"] = CAP.reindex(out.index)
    out["cap_phase_min"] = capp.min(axis=1).reindex(out.index)
    out["cap_phase_max"] = capp.max(axis=1).reindex(out.index)
    out["cap_phases_differ"] = (capp.nunique(axis=1) > 1).reindex(out.index)
    out["band_usd"] = (usd.max(axis=1) - usd.min(axis=1)).reindex(out.index)
    out["band_usd_file"] = nb.band_usd
    out["band_pp_file_own_cap"] = nb.band_pp
    out["band_pp_one_cap"] = 100 * out.band_usd / out.cap_base
    return out


BAND_T = band_table()
BAND1 = BAND_T.band_pp_one_cap.reindex(COINS).to_numpy()       # pp on the one capital
BAND0 = BAND_T.band_pp_file_own_cap.reindex(COINS).to_numpy()  # as written in the file - only for the comparison with the critic's table


# ---------------------------------------------------------------- one cell against its reference
def stats(c, r, band, big, keep):
    dd_ = (c["net_usd"] - r["net_usd"])[keep]
    dpp = (c["net_pct"] - r["net_pct"])[keep]
    bd, bg = band[keep], big[keep]
    A, B = dpp > bd, dpp < -bd
    ddusd_c, ddusd_r = (c["dd"] * CAPV / 100)[keep], (r["dd"] * CAPV / 100)[keep]
    ix = np.flatnonzero(keep)
    return dict(up=int((dd_ > DEAD).sum()), eq=int((np.abs(dd_) <= DEAD).sum()), dn=int((dd_ < -DEAD).sum()),
                outA=int(A.sum()), outB=int(B.sum()), outA30=int((A & bg).sum()), outB30=int((B & bg).sum()),
                ddlow=int((ddusd_c < ddusd_r - DEAD).sum()), ddhigh=int((ddusd_c > ddusd_r + DEAD).sum()),
                maxdd=float(c["dd"][keep].max()), maxdd_coin=COINS[ix[int(np.argmax(c["dd"][keep]))]],
                worst=float(c["net_pct"][keep].min()), worst_coin=COINS[ix[int(np.argmin(c["net_pct"][keep]))]],
                neg=int((c["net_usd"][keep] < -DEAD).sum()), pos=int((c["net_usd"][keep] > DEAD).sum()))


def money(c, r, keep):
    den = r["net_usd"][keep].sum()
    return float(100 * c["net_usd"][keep].sum() / den) if den > 1e-9 else np.nan


def judge(s_all, s_u, s_6):
    d = s_all["outA30"] - s_all["outB30"]
    if abs(d) < 3:
        return "no: < 3"
    sg = np.sign(d)
    hu = np.sign(s_u["outA30"] - s_u["outB30"]) == sg
    h6 = np.sign(s_6["outA30"] - s_6["outB30"]) == sg
    if hu and h6:
        return "YES " + ("above" if sg > 0 else "below")
    return "no: " + ("UAI out flips" if not hu else "") + (" / " if (not hu and not h6) else "") + ("six out flip" if not h6 else "")


def arr(d):
    return {k: d[k].to_numpy(dtype=float) for k in ("net_usd", "net_pct", "dd")}


def run():
    T, n2raw = load_all()
    for v, bs in n2raw.groupby("variant", sort=False).base.first().items():
        NREF[v] = None if (v == "h6c" or pd.isna(bs)) else bs
    FR = {}          # (table, cell) -> (frame on one capital, extra trades, extra $, extra coins, family)
    for tname, df in T.items():
        fam = df.groupby("cell", sort=False).family.first()
        for cell, sub in df.groupby("cell", sort=False):
            FR[(tname, cell)] = onecap(sub) + (fam[cell],)
    A = {k: arr(v[0]) for k, v in FR.items()}
    rows, perc = [], []
    for (tname, cell), (cur, extr, extu, nex, fam) in FR.items():
        rk = ref_of(tname, cell)
        rt = root_of(tname)
        big = BIG
        if tname == "N2 nonsense":
            big = (FR[("N2 nonsense", "h6c")][0].trades.to_numpy() >= 30)
        row = dict(table=tname, cell=cell, family=fam, ref="(reference)" if rk is None else (rk[1] if rk[0] == tname else rk[0] + ": " + rk[1]), trades=int(cur.trades.sum()),
                   coins_traded=int((cur.trades > 0).sum()), extra_coins=nex, extra_trades=extr, extra_net_usd=round(extu, 1), coins_big=int(big.sum()))
        c = A[(tname, cell)]
        if rk is None:
            s = stats(c, c, BAND1, big, K_ALL)
            row.update(maxdd=s["maxdd"], maxdd_coin=s["maxdd_coin"], worst=s["worst"], worst_coin=s["worst_coin"], neg=s["neg"], pos=s["pos"])
            ref_c = c
        else:
            ref_c, root_c = A[rk], A[rt]
            s_all, s_u, s_6, s_a6 = (stats(c, ref_c, BAND1, big, k) for k in (K_ALL, K_U, K_6, K_A6))
            s0 = stats(c, ref_c, BAND0, big, K_ALL)   # the band as written in the file: only to compare with the critic's table
            row.update(up=s_all["up"], eq=s_all["eq"], dn=s_all["dn"], outA=s_all["outA"], outB=s_all["outB"], outA30=s_all["outA30"], outB30=s_all["outB30"],
                       outA_xU=s_u["outA"], outB_xU=s_u["outB"], outA30_xU=s_u["outA30"], outB30_xU=s_u["outB30"],
                       outA_x6=s_6["outA"], outB_x6=s_6["outB"], outA30_x6=s_6["outA30"], outB30_x6=s_6["outB30"],
                       ddlow=s_all["ddlow"], ddhigh=s_all["ddhigh"],
                       maxdd=s_all["maxdd"], maxdd_coin=s_all["maxdd_coin"], maxdd_xU=s_u["maxdd"], maxdd_x6=s_6["maxdd"],
                       worst=s_all["worst"], worst_coin=s_all["worst_coin"], neg=s_all["neg"], pos=s_all["pos"],
                       money_xU_ref=money(c, ref_c, K_U), money_x6_ref=money(c, ref_c, K_6), money_xU_base=money(c, root_c, K_U), money_x6_base=money(c, root_c, K_6),
                       differs=judge(s_all, s_u, s_6), differs_alt6=judge(s_all, s_u, s_a6),
                       outA_oldband=s0["outA"], outB_oldband=s0["outB"], outA30_oldband=s0["outA30"], outB30_oldband=s0["outB30"])
        row["worst_trade_pct"] = float(cur.worst.min())
        rows.append(row)
        pc = cur.copy()
        pc.index.name = "coin"
        pc = pc.reset_index()
        pc.insert(0, "cell", cell)
        pc.insert(0, "table", tname)
        pc["band_pp"] = BAND1
        pc["d_net_pp_vs_ref"] = c["net_pct"] - ref_c["net_pct"]
        pc["outside"] = np.where(pc.d_net_pp_vs_ref > pc.band_pp, "above", np.where(pc.d_net_pp_vs_ref < -pc.band_pp, "below", "inside"))
        perc.append(pc)
    return pd.DataFrame(rows), pd.concat(perc, ignore_index=True), FR


def episodes_from_fills():
    """Open-stack episodes (a fill opens a new episode when no earlier fill of the coin is still open) and 60-s entry chains; base, P1b, N2."""
    def ep(df, keys):
        out = []
        for k, g in df.sort_values("t_in").groupby(keys, sort=False):
            t_in, t_out = g.t_in.values, g.t_out.values
            runmax = np.maximum.accumulate(t_out)
            new = np.r_[True, t_in[1:] > runmax[:-1]]
            chain = np.r_[True, np.diff(t_in) > 60000]
            out.append((*(k if isinstance(k, tuple) else (k,)), len(g), int(new.sum()), int(chain.sum())))
        return pd.DataFrame(out, columns=[*keys, "trades", "episodes_open_stack", "episodes_chain60"])
    f = rd("e1-exit-grid/fills-base.csv.gz")
    base = ep(f, ["coin"])
    base.insert(0, "cell", "base")
    base.insert(0, "table", "E1 / E2 / P1a base")
    p = rd("p1b-leg-floor/fills.csv.gz", usecols=["sym", "variant", "t_in", "t_out"])
    p = p[(p.t_in >= LO) & (p.t_in < HI)].rename(columns={"sym": "coin"})
    pb = ep(p, ["variant", "coin"]).rename(columns={"variant": "cell"})
    pb.insert(0, "table", "P1b leg / floor")
    n = rd("n2-nonsense/fills.csv.gz", usecols=["sym", "variant", "t_in", "t_out"])
    n = n[(n.t_in >= LO) & (n.t_in < HI)].rename(columns={"sym": "coin"})
    nb_ = ep(n, ["variant", "coin"]).rename(columns={"variant": "cell"})
    nb_.insert(0, "table", "N2 nonsense")
    return pd.concat([base, pb, nb_], ignore_index=True)


def md(df, cols=None, fmt=None, heads=None):
    cols = cols or list(df.columns)
    heads = heads or cols
    fmt = fmt or {}
    lines = ["| " + " | ".join(heads) + " |", "|" + "---|" * len(cols)]
    for _, r in df.iterrows():
        cells = []
        for c in cols:
            v = r[c]
            if isinstance(v, (float, np.floating)):
                cells.append("" if np.isnan(v) else (fmt.get(c, "{:.1f}")).format(v))
            else:
                cells.append(str(v))
        lines.append("| " + " | ".join(cells) + " |")
    return "\n".join(lines)


if __name__ == "__main__":
    cells, per, FR = run()
    ep = episodes_from_fills()
    epb = ep[ep.table == "E1 / E2 / P1a base"].set_index("coin")
    BAND_T["episodes_open_stack_base"] = epb.episodes_open_stack.reindex(BAND_T.index)
    BAND_T["episodes_chain60_base"] = epb.episodes_chain60.reindex(BAND_T.index)
    epm = {k: g.set_index("coin") for k, g in ep[ep.table != "E1 / E2 / P1a base"].groupby(["table", "cell"])}
    em, es = [], []
    for _, r in cells.iterrows():
        g = epm.get((r.table, r.cell))
        if g is None:
            em.append(np.nan)
            es.append(np.nan)
            continue
        bg = [c for c, f in zip(COINS, BIG) if f] if r.table != "N2 nonsense" else list(epm[("N2 nonsense", "h6c")].index[epm[("N2 nonsense", "h6c")].trades >= 30])
        v = g.episodes_open_stack.reindex(bg).fillna(0)
        em.append(float(v.median()))
        es.append(float(v.sum()))
    cells["episodes_med_big"], cells["episodes_sum_big"] = em, es
    cells.to_csv(os.path.join(OUT, "cells-all.csv"), index=False, float_format="%.4g")
    per.to_csv(os.path.join(OUT, "per-coin-one-capital.csv.gz"), index=False, float_format="%.5g")
    ep.to_csv(os.path.join(OUT, "episodes-per-coin.csv"), index=False)
    BAND_T.round(3).to_csv(os.path.join(OUT, "band-one-capital.csv"))
    print("cells", len(cells), cells.groupby("table").size().to_dict())
