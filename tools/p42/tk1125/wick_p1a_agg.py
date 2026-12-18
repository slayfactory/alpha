#!/usr/bin/env python3
"""TK-1125 P1a: tables of the phase and step runs (per coin, month 14.10-13.11.2026 by the UTC entry date as every K8 / N1 / E1 table; times shown GMT+4), the noise band, the in / out marks, the two owner episodes under every variant, the reconcile.
Owner: «по калману и шагу сказать нечего кроме того что не великоват ли шаг» · «от секунды до секунды это что значит? почему не по ивентам?» · «причем тут 9 месяцев если я говорил вообще про один?»
Reads <run dir>/run-step{250,500,1000,2000}.npz (`wick_p1a.py run`), writes into <out dir>: metrics-by-coin-variant.csv, noise-band.csv, band-marks.csv, trades-by-variant.csv, episodes.csv, reconcile.csv, tables.md, tables-by-variant.md.
Band: per coin, max - min of the net % over the four phases +0 / +250 / +500 / +750 ms of the 1-s grid. A variant is INSIDE the band when |net % of the variant - net % of the base (step 1000, phase +0)| <= the band of the coin; IN RANGE when its net % lies between the lowest and the highest phase.
A variant with no trade has net % 0 (no position, no result). Usage: python wick_p1a_agg.py <run dir> <out dir> [<K1 fills.csv.gz for the reconcile>]"""
import glob
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p1a_metrics as pm

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
TZ4 = 4 * 3600 * 1000
BASE = "step1000-phase+0"
PHASES = ["step1000-phase+0", "step1000-phase+250", "step1000-phase+500", "step1000-phase+750"]
STEPS = ["step250-scaled", "step500-scaled", "step2000-scaled", "step250-unscaled", "step500-unscaled", "step2000-unscaled"]
REFS = ["ref-one-price-reentry", "ref-h6c-all-machines4"]
ORDER = PHASES + STEPS + REFS
EPIS = {"IRYS 23.10 23:10": ("IRYSUSDT", "2026-10-23 23:00:00", "2026-10-23 23:30:00"), "UAI 08.11 05:20": ("UAIUSDT", "2026-11-08 05:15:00", "2026-11-08 05:45:00")}
MCOLS = ("trades", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe_daily", "best_trade_pct", "worst_trade_pct", "max_losses_in_row", "win_rate_pct", "mfe_med_pct", "mfe_worst_pct", "mae_med_pct", "mae_worst_pct", "net_usd")
HEAD = ("trades", "net %", "gross profit %", "gross loss %", "max DD %", "Sharpe", "best trade %", "worst trade %", "max losses in a row", "win rate %", "MFE med %", "MFE worst %", "MAE med %", "MAE worst %", "$")


def ms4(s):
    return float(pd.Timestamp(s, tz="UTC").value // 10**6) - TZ4          # a GMT+4 wall time -> epoch ms


def hm4(ms):
    return pd.to_datetime(ms + TZ4, unit="ms").strftime("%d.%m %H:%M:%S")


def fx(v, d=2, sign=False):
    if v is None or (isinstance(v, float) and v != v):
        return "–"
    return f"{v:+.{d}f}" if sign else f"{v:.{d}f}"


def load(outd):
    Fs, V = [], {}
    for f in sorted(glob.glob(f"{outd}/run-step*.npz")):
        z = np.load(f, allow_pickle=False)
        cfgs = [str(x) for x in z["cfgs"]]
        F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
        F["variant"] = [cfgs[int(k)] for k in F["cfg"]]
        F["sym"] = [str(z["syms"][int(c)]) for c in F["coin"]]
        Fs.append(F)
        for i, name in enumerate(cfgs):
            V[name] = dict(step=int(z["step"][0]), phase=int(z["phases"][i]), scaled=bool(z["scaled"][i]), kind=str(z["kinds"][i]), kg=float(z["kg"][i]))
    F = pd.concat(Fs, ignore_index=True)
    return F[(F["t_in"] >= MS0) & (F["t_in"] < MS1)].reset_index(drop=True), V


def metrics_table(F, V):
    rows = []
    for name in ORDER:
        if name not in V:
            continue
        G = F[F["variant"] == name]
        for sym, g in G.groupby("sym"):
            mfe, mae = g["mfe"].to_numpy(), g["mae"].to_numpy()
            if V[name]["kind"] == "rec":
                mfe, mae = np.full(len(g), np.nan), np.full(len(g), np.nan)             # machines4 does not log MFE / MAE
            m = pm.coin_metrics(g["t_in"].to_numpy(), g["t_out"].to_numpy(), g["net"].to_numpy(), mfe, mae, MS0)
            if V[name]["kind"] == "rec":
                m.update(mfe_med_pct=np.nan, mfe_worst_pct=np.nan, mae_med_pct=np.nan, mae_worst_pct=np.nan)
            rows.append(dict(variant=name, coin=sym, **m))
    return pd.DataFrame(rows)


def band_tables(M):
    """-> (noise band per coin, marks of every variant per coin)."""
    def piv(col):
        return M.pivot(index="coin", columns="variant", values=col)
    net, trd, usd, cap = piv("net_pct"), piv("trades"), piv("net_usd"), piv("capital_usd")
    coins = sorted(set(M[M["variant"].isin(PHASES) & (M["trades"] > 0)]["coin"]))
    nb = pd.DataFrame(index=coins)
    for ph in PHASES:
        k = ph.split("phase")[1]
        nb[f"trades_{k}"] = trd.reindex(coins)[ph].fillna(0).astype(int)
    for ph in PHASES:
        k = ph.split("phase")[1]
        nb[f"net_pct_{k}"] = net.reindex(coins)[ph].fillna(0.0)
    P = nb[[f"net_pct_{ph.split('phase')[1]}" for ph in PHASES]]
    nb["net_pct_min"], nb["net_pct_max"], nb["net_pct_mean"] = P.min(axis=1), P.max(axis=1), P.mean(axis=1)
    nb["band_pp"] = nb["net_pct_max"] - nb["net_pct_min"]
    U = pd.DataFrame({ph: usd.reindex(coins)[ph].fillna(0.0) for ph in PHASES})
    nb["band_usd"] = U.max(axis=1) - U.min(axis=1)
    nb["capital_usd_max"] = pd.DataFrame({ph: cap.reindex(coins)[ph].fillna(0.0) for ph in PHASES}).max(axis=1)
    nb["phases_with_trades"] = (nb[[c for c in nb.columns if c.startswith("trades_")]] > 0).sum(axis=1)
    nb.index.name = "coin"
    marks = []
    for name in ORDER:
        if name not in net.columns:
            continue
        for sym in coins:
            v = float(net.at[sym, name]) if sym in net.index and net.at[sym, name] == net.at[sym, name] else 0.0
            base = nb.at[sym, "net_pct_+0"]
            diff = v - base
            inside = abs(diff) <= nb.at[sym, "band_pp"] + 1e-12
            marks.append(dict(variant=name, coin=sym, trades=int(trd.at[sym, name]) if sym in trd.index and trd.at[sym, name] == trd.at[sym, name] else 0, net_pct=v, base_net_pct=base, diff_pp=diff, band_pp=nb.at[sym, "band_pp"],
                              inside_band=bool(inside), in_phase_range=bool(nb.at[sym, "net_pct_min"] - 1e-12 <= v <= nb.at[sym, "net_pct_max"] + 1e-12)))
    loo = []
    for sym in coins:
        for k in ("+250", "+500", "+750"):
            others = [nb.at[sym, f"net_pct_{j}"] for j in ("+0", "+250", "+500", "+750") if j != k]
            band = max(others) - min(others)
            diff = nb.at[sym, f"net_pct_{k}"] - nb.at[sym, "net_pct_+0"]
            loo.append(dict(coin=sym, phase=k, trades_base=int(nb.at[sym, "trades_+0"]), diff_pp=diff, band_loo_pp=band, inside=bool(abs(diff) <= band + 1e-12)))
    return nb, pd.DataFrame(marks), pd.DataFrame(loo)


def mc_null(n=400_000, seed=1125):
    """MODEL: the share of draws inside the band when a variant is just one more draw of the same noise: |X5 - X1| <= max - min of X1..X4 for iid normals (the band is made of 4 draws, the variant of a fifth)."""
    x = np.random.default_rng(seed).standard_normal((n, 5))
    return float((np.abs(x[:, 4] - x[:, 0]) <= x[:, :4].max(axis=1) - x[:, :4].min(axis=1)).mean())


def episodes(F, V):
    rows = []
    for name in ORDER:
        if name not in V:
            continue
        for lab, (sym, a, b) in EPIS.items():
            lo, hi = ms4(a), ms4(b)
            g = F[(F["variant"] == name) & (F["sym"] == sym) & (F["t_in"] >= lo) & (F["t_in"] < hi)]
            n = len(g)
            usd = g["net"].to_numpy() / 1e4 * pm.POS
            cap = pm.max_concurrent(g["t_in"].to_numpy(), g["t_out"].to_numpy()) * pm.POS
            rows.append(dict(variant=name, episode=lab, fills=n, net_pct=100 * usd.sum() / cap if n else np.nan, worst_trade_pct=float(g["net"].min()) / 100 if n else np.nan, best_trade_pct=float(g["net"].max()) / 100 if n else np.nan,
                             capital_usd=cap, net_usd=float(usd.sum()), first_exit=hm4(g["t_out"].min()) if n else "", last_exit=hm4(g["t_out"].max()) if n else ""))
    return pd.DataFrame(rows)


def reconcile(F, k1path):
    """The reference machines4 fills (h6c-all of K1) against the stored K1 fills of the month: per coin counts and the fills that differ."""
    R = F[F["variant"] == "ref-h6c-all-machines4"].copy()
    K = pd.read_csv(k1path)
    K = K[(K["t_in"] >= MS0) & (K["t_in"] < MS1)].copy()
    K["sym"] = K["coin"]
    key = ["sym", "D", "sd", "rung", "t_in"]
    for d in (R, K):
        for c in ("D", "sd", "rung", "t_in", "t_out"):
            d[c] = d[c].round(0).astype("int64") if c != "sd" else d[c].astype(int)
    m = R.merge(K[key + ["p_in", "t_out", "net"]], on=key, how="outer", suffixes=("_p", "_k"), indicator=True)
    both = m[m["_merge"] == "both"]
    same = ((both["p_in_p"] - both["p_in_k"]).abs() < 1e-9) & (both["t_out_p"] == both["t_out_k"]) & ((both["net_p"] - both["net_k"]).abs() < 1e-6)
    per = []
    for sym, g in m.groupby("sym"):
        b = g[g["_merge"] == "both"]
        s2 = ((b["p_in_p"] - b["p_in_k"]).abs() < 1e-9) & (b["t_out_p"] == b["t_out_k"]) & ((b["net_p"] - b["net_k"]).abs() < 1e-6)
        per.append(dict(coin=sym, fills_p1a=int((g["_merge"] != "right_only").sum()), fills_k1=int((g["_merge"] != "left_only").sum()), both=len(b), identical=int(s2.sum()), only_p1a=int((g["_merge"] == "left_only").sum()), only_k1=int((g["_merge"] == "right_only").sum())))
    return pd.DataFrame(per), dict(p1a=len(R), k1=len(K), both=len(both), identical=int(same.sum()), only_p1a=int((m["_merge"] == "left_only").sum()), only_k1=int((m["_merge"] == "right_only").sum()))


def md_table(rows, head):
    out = ["| " + " | ".join(head) + " |", "|" + "|".join("---" for _ in head) + "|"]
    out += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    return "\n".join(out)


def write_tables(M, nb, marks, E, V, outd, rec, loo):
    L = []
    # 1. the noise band per coin
    rows = []
    for sym, r in nb.sort_values("band_pp", ascending=False).iterrows():
        rows.append([sym] + [int(r[f"trades_{k}"]) for k in ("+0", "+250", "+500", "+750")] + [fx(r[f"net_pct_{k}"], 2, True) for k in ("+0", "+250", "+500", "+750")] + [fx(r["band_pp"]), fx(r["band_usd"], 0), int(r["capital_usd_max"])])
    L.append("## 1. The noise band per coin: the four phases of the 1-s grid\n\nTrades and net % of the capital (max concurrent × 500 $ of that run) per phase; band = max − min of net %, in percentage points; band $ = max − min of net $ (the last two columns are the $ of the band and the capital).\n")
    L.append(md_table(rows, ["coin", "trades +0", "+250", "+500", "+750", "net % +0", "+250", "+500", "+750", "band pp", "band $", "capital $"]))
    # 2. the summary of every variant against the band
    rows = []
    trd0 = M[M["variant"] == BASE].set_index("coin")["trades"]
    big = set(trd0[trd0 >= 30].index) & set(nb[nb["band_pp"] > 0].index)
    for name in ORDER:
        if name not in V:
            continue
        mk = marks[marks["variant"] == name]
        g = M[M["variant"] == name]
        mk2 = mk[mk["coin"].isin(big)]
        t0 = trd0.reindex(g["coin"]).fillna(0).to_numpy()
        ratio = g["trades"].to_numpy()[t0 >= 10] / t0[t0 >= 10] if (t0 >= 10).any() else np.array([])
        rows.append([name, f"{V[name]['kg']:.4f}" if V[name]["kind"] != "rec" else "–", int((g["trades"] > 0).sum()), int(g["trades"].sum()), int(mk["inside_band"].sum()), int((~mk["inside_band"]).sum()),
                     int(mk2["inside_band"].sum()), int((~mk2["inside_band"]).sum()), int((mk["diff_pp"] > 1e-12).sum()), int((mk["diff_pp"] < -1e-12).sum()), fx(float(np.median(ratio)), 2) if len(ratio) else "–"])
    lb = loo[loo["coin"].isin(big)]
    rows.append(["phase leave-one-out (null: a phase against the band of the other three; coin × phase cases)", "0.0500", "–", "–", int(loo["inside"].sum()), int((~loo["inside"]).sum()), int(lb["inside"].sum()), int((~lb["inside"]).sum()), int((loo["diff_pp"] > 1e-12).sum()), int((loo["diff_pp"] < -1e-12).sum()), "–"])
    nul = mc_null()
    L.append(f"\n## 2. Every variant against the band (counts of coins; the base is step 1000 / phase +0)\n\nCoins = the {len(nb)} coins that traded in at least one phase; «big» = {len(big)} coins with ≥ 30 base trades and band > 0. Inside = |net % − base net %| ≤ the coin's band (the three other phases are inside by construction: the band is their range). "
             f"The leave-one-out row is the null measured on this data: how often a phase that is only a shift of the grid falls inside the band made of the other three phases ({int(loo['inside'].sum())} of {len(loo)} cases = {100 * loo['inside'].mean():.0f} %; the same on the big coins {int(lb['inside'].sum())} of {len(lb)} = {100 * lb['inside'].mean():.0f} %). "
             f"MODEL: one more draw of iid noise falls inside the range of four draws in {100 * nul:.0f} % of the cases. Net % above / below the base: coin counts. Last column: the median of trades / base trades over the coins with ≥ 10 base trades. Trades total is a count, not money.\n")
    L.append(md_table(rows, ["variant", "gain a step", "coins with trades", "trades (count)", "inside", "outside", "inside (big)", "outside (big)", "net % above base", "below", "median trades / base"]))
    # 3. per coin, the step variants with marks
    rows = []
    for sym, r in nb.sort_values("band_pp", ascending=False).iterrows():
        cells = [sym, fx(r["band_pp"]), fx(r["net_pct_+0"], 2, True)]
        for name in STEPS:
            mk = marks[(marks["variant"] == name) & (marks["coin"] == sym)]
            if len(mk) == 0:
                cells.append("–")
                continue
            m = mk.iloc[0]
            cells.append(f"{fx(m['net_pct'], 2, True)} {'in' if m['inside_band'] else '**out**'} ({int(m['trades'])})")
        rows.append(cells)
    L.append("\n## 3. Net % per coin under every step variant, in / out of the band (trades in brackets)\n")
    L.append(md_table(rows, ["coin", "band pp", "base net %"] + STEPS))
    # 4. the episodes
    rows = []
    for name in ORDER:
        if name not in V:
            continue
        cells = [name]
        for lab in EPIS:
            e = E[(E["variant"] == name) & (E["episode"] == lab)].iloc[0]
            cells += [int(e["fills"]), fx(e["net_pct"], 2, True), fx(e["worst_trade_pct"], 2, True), fx(e["net_usd"], 0, True)]
        rows.append(cells)
    L.append("\n## 4. The two owner episodes under every variant (entries 05:15–05:45 / 23:00–23:30 GMT+4; net % of the episode's own capital)\n")
    L.append(md_table(rows, ["variant", "IRYS 23.10 23:10 fills", "net %", "worst trade %", "$", "UAI 08.11 05:20 fills", "net %", "worst trade %", "$"]))
    # 5. reconcile
    if rec is not None:
        L.append("\n## 5. Reconcile: the reference machines4 fills of this run against the 2 717 fills of h6c-all (K1) of the month\n")
        L.append(f"P1a reference fills {rec['p1a']}, K1 fills {rec['k1']}, matched on (coin, window, side, rung, entry time) {rec['both']}, identical in price, exit time and net {rec['identical']}, only here {rec['only_p1a']}, only in K1 {rec['only_k1']}.")
    open(f"{outd}/tables.md", "w", encoding="utf-8").write("\n".join(L) + "\n")


def write_by_variant(M, marks, V, outd):
    L = ["# Every variant, every coin: the full metric set (% except the counts; capital = the coin's max concurrent positions × 500 $ across windows; `$` last; band = in / out of the noise band, ref = a phase or a reference)\n"]
    for name in ORDER:
        if name not in V:
            continue
        g = M[M["variant"] == name].sort_values("coin")
        mk = marks[marks["variant"] == name].set_index("coin")
        rows = []
        for _, r in g.iterrows():
            band = "ref" if name in PHASES or name in REFS or r["coin"] not in mk.index else ("in" if mk.at[r["coin"], "inside_band"] else "**out**")
            rows.append([r["coin"], band] + [int(r[c]) if c in ("trades", "max_losses_in_row") and r[c] == r[c] else fx(float(r[c]), 0 if c == "net_usd" else 2, c in ("net_pct", "net_usd")) for c in MCOLS])
        L.append(f"\n## {name}\n")
        L.append(md_table(rows, ["coin", "band"] + list(HEAD)))
    open(f"{outd}/tables-by-variant.md", "w", encoding="utf-8").write("\n".join(L) + "\n")


def main(argv):
    rund, outd = argv[0], argv[1]
    os.makedirs(outd, exist_ok=True)
    F, V = load(rund)
    M = metrics_table(F, V)
    nb, marks, loo = band_tables(M)
    E = episodes(F, V)
    rec = None
    if len(argv) > 2:
        per, rec = reconcile(F, argv[2])
        per.to_csv(f"{outd}/reconcile.csv", index=False)
    M.to_csv(f"{outd}/metrics-by-coin-variant.csv", index=False, float_format="%.6g")
    nb.to_csv(f"{outd}/noise-band.csv", float_format="%.6g")
    marks.to_csv(f"{outd}/band-marks.csv", index=False, float_format="%.6g")
    E.to_csv(f"{outd}/episodes.csv", index=False, float_format="%.6g")
    M.pivot(index="coin", columns="variant", values="trades").reindex(columns=[c for c in ORDER if c in V]).fillna(0).astype(int).to_csv(f"{outd}/trades-by-variant.csv")
    loo.to_csv(f"{outd}/band-leave-one-out.csv", index=False, float_format="%.6g")
    write_tables(M, nb, marks, E, V, outd, rec, loo)
    write_by_variant(M, marks, V, outd)
    print(f"fills in the month {len(F)}, variants {sorted(V)}, coins in the band table {len(nb)}, reconcile {rec}")


if __name__ == "__main__":
    main(sys.argv[1:])
