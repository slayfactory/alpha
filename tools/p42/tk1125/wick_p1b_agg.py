#!/usr/bin/env python3
"""TK-1125 P1b: tables of the leg-window and floor sweep. Per coin, per variant, month 14.10 .. 13.11.2026 (entries in [14.10 00:00, 14.11 00:00) UTC, the bounds of N1 / N2 / K1 / P1a; times shown in GMT+4), never pooled; pandas + numpy; run on srv.
Owner: «десятый объём самый большой размах понятно. почему 10 секунд? что за магические числа?» · «нижняя граница. почему 15 процентиль? почему именно 15 и вообще процентиль?» · «причем тут 9 месяцев если я говорил вообще про один?»
Columns (owner 18.12, `.claude/agents/executor.md` «Result tables»), all in % except counts; capital = the coin's max concurrent positions x 500 $, counted across windows (`wick_h9_risk.max_open` over the coin's whole month):
  trades · net % · gross profit % / gross loss % · max drawdown % (the running realised $ in the order of exit) · Sharpe (daily: mean / std of the 31 daily returns of the coin's equity, a day = a UTC calendar day of the exit,
  days without a trade = 0, not annualised; the days are the month's 31 UTC days, the bounds of the month) · best / worst trade % (of one 500-$ position) · max losses in a row · win rate % · MFE % / MAE % (median, worst; before fees, of the entry price) · $ last.
  python wick_p1b_agg.py <run dir> <kb out dir> [<K1 run.npz for the reconcile | ->] [<P1a noise-band.csv>]"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h9_risk as rk
import wick_n1_classes as nc
import wick_p1b as p1

TZ4 = p1.TZ4
LO, HI = float(p1.MS0), float(p1.MS1)
NDAYS = 31
POS = rk.POS
AXIS = {v[1]: v[2] for v in p1.VAR}
ORDER = [v[1] for v in p1.VAR]
WIN_AX = ["W3", "W5", "W10 p15 (base)", "W20", "W30", "W60"]
Q_AX = ["q0", "q5", "W10 p15 (base)", "q30", "q50"]
V_AX = ["1V", "2V", "4V", "nofloor"]
BASE = "W10 p15 (base)"
REC = "h6c as K1 (re-entry, doubles)"
KEY = ("UAIUSDT", "AGTUSDT", "IRYSUSDT", "IDOLUSDT", "CYBERUSDT", "THEUSDT")
CHURN = ("IDOLUSDT", "CYBERUSDT", "THEUSDT")
EPIS = {"UAI": ("UAIUSDT", "2026-11-08 05:15:00", "2026-11-08 05:45:00", "UAI 08.11 05:20"), "IRYS": ("IRYSUSDT", "2026-10-23 23:00:00", "2026-10-23 23:30:00", "IRYS 23.10 23:10")}


def ms4(s):
    """a GMT+4 wall time -> epoch ms."""
    return float(pd.Timestamp(s, tz="UTC").value // 10**6) - TZ4


def hm4(ms, frac=False):
    return pd.to_datetime(ms + TZ4, unit="ms").strftime("%d.%m %H:%M:%S" + (".%f" if frac else ""))[:-3 if frac else None]


def load(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F["sym"] = [str(z["syms"][int(c)]) for c in F["coin"]]
    F["usd"] = F["net"] * rk.BPS_USD
    names = {400 + int(v): str(n) for v, n in zip(z["vids"], z["names"])}
    F["variant"] = F["setting"].astype(int).map(names)
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    W["sym"] = [str(z["syms"][int(c)]) for c in W["coin"]]
    W["name"] = W["variant"].map({int(v): str(n) for v, n in zip(z["vids"], z["names"])})
    return F, W


def month(F):
    return F[(F.t_in >= LO) & (F.t_in < HI)]


def coin_metrics(g):
    """one coin, one variant, the month's fills -> the metric row (see the module docstring)."""
    n = len(g)
    if n == 0:
        return dict(trades=0)
    t_in, t_out, net = g["t_in"].to_numpy(float), g["t_out"].to_numpy(float), g["net"].to_numpy(float)
    usd = net * rk.BPS_USD
    mo = rk.max_open(t_in, t_out)
    cap = mo * POS
    o = np.argsort(t_out, kind="stable")
    cum = np.cumsum(usd[o])
    peak = np.maximum.accumulate(np.concatenate([[0.0], cum]))[1:]
    dd = max(float((peak - cum).max()), 0.0)
    run = best = 0
    for v in net[o]:
        run = run + 1 if v < 0 else 0
        best = max(best, run)
    day = np.clip(np.floor((t_out - LO) / 86_400_000.0), 0, NDAYS - 1).astype(int)       # a trade that exits after the month's last day is booked on it
    daily = np.bincount(day, weights=usd, minlength=NDAYS) / cap
    sd = daily.std(ddof=1)
    mfe, mae = g["mfe"].to_numpy(float) / 100.0, g["mae"].to_numpy(float) / 100.0
    return dict(trades=n, max_open=mo, capital=cap, net_pct=float(usd.sum() / cap * 100), gp_pct=float(usd[usd > 0].sum() / cap * 100), gl_pct=float(usd[usd < 0].sum() / cap * 100), dd_pct=dd / cap * 100,
                sharpe=float(daily.mean() / sd) if sd > 0 else np.nan, sharpe_ann=float(daily.mean() / sd * np.sqrt(365)) if sd > 0 else np.nan, best_pct=float(net.max() / 100.0), worst_pct=float(net.min() / 100.0),
                max_loss_run=best, win_pct=float((net > 0).mean() * 100), mfe_med=float(np.median(mfe)), mfe_worst=float(mfe.min()), mae_med=float(np.median(mae)), mae_worst=float(mae.min()), usd=float(usd.sum()))


def metrics(F):
    G = month(F)
    rows = []
    for v, gv in G.groupby("variant"):
        for sym, g in gv.groupby("sym"):
            r = coin_metrics(g)
            r.update(sym=sym, variant=v, axis=AXIS[v])
            rows.append(r)
    R = pd.DataFrame(rows)
    R["variant"] = pd.Categorical(R["variant"], ORDER, ordered=True)
    return R.sort_values(["sym", "variant"]).reset_index(drop=True)


def full_grid(R):
    """every (coin with a fill in some variant) x (variant): a missing row = 0 trades."""
    coins = sorted(R.sym.unique())
    idx = pd.MultiIndex.from_product([coins, ORDER], names=["sym", "variant"])
    X = R.set_index(["sym", "variant"]).reindex(idx).reset_index()
    X["trades"] = X["trades"].fillna(0).astype(int)
    X["axis"] = X["variant"].map(AXIS)
    return X


def load_band(path):
    """P1a noise band: noise-band.csv (per coin). Returns a DataFrame or None; the column rules are read from the file by `band_of`."""
    if not path or not os.path.exists(path):
        return None
    return pd.read_csv(path)


def band_of(B, sym):
    """the half-width of the coin's noise band in net % (|a variant's net % - the base's| <= band = inside) or None when the coin is not in the file. The columns of P1a's file are matched by name: `coin` / `sym`, and a width column (`band_pct`, `half_width_pct`, `band`)."""
    if B is None:
        return None
    ck = "sym" if "sym" in B.columns else "coin"
    wk = next((c for c in ("band_pct", "half_width_pct", "band", "range_pct") if c in B.columns), None)
    if wk is None:
        raise KeyError(f"noise-band.csv: no width column in {list(B.columns)}")
    r = B[B[ck] == sym]
    return float(r[wk].iloc[0]) if len(r) else None


def fmt(x, d=1, plus=False):
    if x is None or (isinstance(x, float) and np.isnan(x)):
        return "–"
    return f"{x:+.{d}f}" if plus else f"{x:.{d}f}"


def table_md(X, variants, coins, band=None, base=BASE):
    """the per-coin table of the brief: one row per (coin, variant), band = inside / outside the P1a noise band around the base's net % of the coin."""
    head = ["| coin | variant | trades | net % | gross profit % / loss % | max DD % | Sharpe (daily) | best / worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | $ last | vs P1a band |",
            "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    out = list(head)
    for c in coins:
        x = X[(X.sym == c) & (X.variant.isin(variants))].set_index("variant")
        if base in x.index and x.loc[base, "trades"] > 0:
            bnet = x.loc[base, "net_pct"]
        else:
            bnet = None
        bw = band_of(band, c) if band is not None else None
        for v in variants:
            if v not in x.index:
                continue
            r = x.loc[v]
            if r.trades == 0:
                out.append(f"| {c} | {v} | 0 | – | – | – | – | – | – | – | – | – | 0 | – |")
                continue
            if band is None:
                mark = "n/a (no noise-band.csv yet)"
            elif bw is None or bnet is None:
                mark = "n/a (coin not in the band file / no base fill)"
            elif v == base:
                mark = "base"
            else:
                mark = "inside" if abs(r.net_pct - bnet) <= bw else "outside"
            out.append(f"| {c} | {v} | {int(r.trades)} | {fmt(r.net_pct, 1, True)} | {fmt(r.gp_pct)} / {fmt(r.gl_pct)} | {fmt(r.dd_pct)} | {fmt(r.sharpe, 2, True)} | {fmt(r.best_pct)} / {fmt(r.worst_pct)} | {int(r.max_loss_run)} | {fmt(r.win_pct, 0)} | "
                       f"{fmt(r.mfe_med, 2)} / {fmt(r.mfe_worst, 2)} | {fmt(r.mae_med, 2)} / {fmt(r.mae_worst, 2)} | {r.usd:+.0f} | {mark} |")
    return "\n".join(out) + "\n"


def curve_md(X, axis, col="net_pct", d=1, coins=None, plus=True):
    """wide table: one row per coin (the coins with a fill in the base), one column per variant of the axis."""
    P = X.pivot(index="sym", columns="variant", values=col)
    T = X.pivot(index="sym", columns="variant", values="trades")
    base_n = T[BASE]
    rows = [c for c in P.index if base_n[c] > 0] if coins is None else [c for c in coins if c in P.index]
    out = ["| coin | " + " | ".join(axis) + " |", "|---|" + "---|" * len(axis)]
    for c in rows:
        out.append(f"| {c} | " + " | ".join(("0 tr" if T.loc[c, v] == 0 else fmt(P.loc[c, v], d, plus)) for v in axis) + " |")
    return "\n".join(out) + "\n"


def shapes(X, axis, neigh):
    """how the base sits on an axis, per coin with a base fill; a variant with no fill counts as 0 %; counts of coins, no number is a threshold:
    best = the base's net % is the highest of the axis (ties count), worst = the lowest, sign = both neighbours have the sign of the base (base != 0), mono = the curve is monotone along the axis.
    label: peak = the base is the highest and above at least one neighbour; flip = a neighbour has the opposite sign; same-sign = both neighbours keep the sign and the base is not the highest; flat = every variant equal."""
    P = X.pivot(index="sym", columns="variant", values="net_pct")
    T = X.pivot(index="sym", columns="variant", values="trades")
    rows = []
    for c in P.index:
        if T.loc[c, BASE] == 0:
            continue
        pv = P.loc[c, axis].fillna(0.0).to_numpy(float)
        miss = [v for v in axis if T.loc[c, v] == 0]
        b = P.loc[c, BASE]
        nb = [pv[axis.index(v)] for v in neigh]
        best, worst = bool(b >= pv.max() - 1e-12), bool(b <= pv.min() + 1e-12)
        sign = bool(b != 0 and all(np.sign(x) == np.sign(b) for x in nb))
        flat = bool(pv.max() - pv.min() < 1e-9)
        label = "flat" if flat else ("peak" if best and any(x < b - 1e-12 for x in nb) else ("flip" if any(np.sign(x) != np.sign(b) for x in nb) else "same-sign"))
        rows.append(dict(sym=c, trades=int(T.loc[c, BASE]), base=b, best=best, worst=worst, sign=sign, mono=bool(np.all(np.diff(pv) >= 0) or np.all(np.diff(pv) <= 0)), no_fill_in=",".join(miss), label=label))
    return pd.DataFrame(rows)


def shapes_md(S, label, n_axis):
    n = len(S)
    lab = {k: int((S.label == k).sum()) for k in ("peak", "same-sign", "flip", "flat")}
    return (f"| {label} | {n} | {int(S.best.sum())} | {int(S.worst.sum())} | {int(S.sign.sum())} | {int(S.mono.sum())} | {lab['peak']} / {lab['same-sign']} / {lab['flip']} / {lab['flat']} | {int((S.no_fill_in != '').sum())} |")


def v_vs_base(X, min_trades=1):
    """per coin with at least `min_trades` base fills: every variant's net $ against the base, counts of coins (equal = |difference of $| <= 1, the N1 / N2 convention)."""
    U = X.pivot(index="sym", columns="variant", values="usd")
    T = X.pivot(index="sym", columns="variant", values="trades")
    rows = []
    for v in ["1V", "2V", "4V", "q0", "q5", "q30", "q50", "nofloor", "W3", "W5", "W20", "W30", "W60"]:
        sel = T.index[T[BASE] >= min_trades]
        d = U.loc[sel, v].fillna(0.0) - U.loc[sel, BASE].fillna(0.0)
        rows.append(dict(variant=v, coins=len(sel), higher=int((d > 1).sum()), equal=int((d.abs() <= 1).sum()), lower=int((d < -1).sum())))
    return pd.DataFrame(rows)


def reading_md(X, S, min_trades=10):
    """the coins with at least `min_trades` base fills, one row each: net % along the window axis and along the floor axes with the shape label of each (`shapes`)."""
    P = X.pivot(index="sym", columns="variant", values="net_pct")
    T = X.pivot(index="sym", columns="variant", values="trades")
    cols = WIN_AX + Q_AX[:2] + Q_AX[3:] + V_AX[:3] + ["nofloor"]
    out = ["| coin | base trades | " + " | ".join(WIN_AX) + " | window shape | " + " | ".join(Q_AX) + " | floor shape | 1V | 2V | 4V | nofloor |", "|---|---|" + "---|" * (len(WIN_AX) + 1 + len(Q_AX) + 1 + 4)]
    sw, sq = S["window"].set_index("sym"), S["floor quantile"].set_index("sym")
    f = lambda c, v: "0 tr" if T.loc[c, v] == 0 else fmt(P.loc[c, v], 1, True)
    for c in sw.index[sw.trades >= min_trades]:
        out.append(f"| {c} | {int(sw.loc[c, 'trades'])} | " + " | ".join(f(c, v) for v in WIN_AX) + f" | {sw.loc[c, 'label']} | " + " | ".join(f(c, v) for v in Q_AX) + f" | {sq.loc[c, 'label']} | " + " | ".join(f(c, v) for v in ["1V", "2V", "4V", "nofloor"]) + " |")
    return "\n".join(out) + "\n"


def vs_md(V):
    """the counts of coins above / equal / below the base, as a markdown table (no tabulate on srv)."""
    out = ["| variant | coins | net $ higher / equal / lower than the base (equal = within 1 $) |", "|---|---|---|"]
    for _, r in V.iterrows():
        out.append(f"| {r.variant} | {int(r.coins)} | {int(r.higher)} / {int(r.equal)} / {int(r.lower)} |")
    return "\n".join(out) + "\n"


def episode_md(F, key):
    sym, a, b, title = EPIS[key]
    lo, hi = ms4(a), ms4(b)
    cap = {v: coin_metrics(g)["capital"] if len(g) else np.nan for v, g in month(F)[month(F).sym == sym].groupby("variant")}
    out = [f"# {title} GMT+4: every fill of {sym} entered {a[11:16]}-{b[11:16]} GMT+4 on {a[8:10]}.{a[5:7]}, under every variant (% of the coin's month capital of the same variant; $ last)\n",
           "| variant | fills | net % | worst fill % | held < 1 s | first / last exit | $ last |", "|---|---|---|---|---|---|---|"]
    G = F[(F.sym == sym) & (F.t_in >= lo) & (F.t_in < hi)]
    for v in ORDER:
        g = G[G.variant == v]
        if g.empty:
            out.append(f"| {v} | 0 | 0 | – | 0 | – | 0 |")
            continue
        c = cap.get(v, np.nan)
        out.append(f"| {v} | {len(g)} | {fmt(g.usd.sum() / c * 100, 1, True)} | {fmt(g.net.min() / 100.0)} | {int(((g.t_out - g.t_in) < 1000).sum())} | {hm4(g.t_out.min())} / {hm4(g.t_out.max())} | {g.usd.sum():+.0f} |")
    out.append("")
    return "\n".join(out) + "\n"


def churn_md(F):
    """the low-floor coins IDOL / CYBER / THE, month, per variant: fills, held < 1 s (any result), the N1 class b (held < 1 s and lost; episodes = coin, side, rung, second), b0 (held <= 10 ms), rungs collapsed onto one price (class d groups), net %."""
    G = month(F)
    out = ["| coin | variant | trades | held < 1 s | class b episodes / fills (b0 <= 10 ms) | class d groups | net % | max DD % |", "|---|---|---|---|---|---|---|---|"]
    for c in CHURN:
        for v in ORDER:
            g = G[(G.sym == c) & (G.variant == v)]
            if g.empty:
                out.append(f"| {c} | {v} | 0 | 0 | 0 / 0 (0) | 0 | – | – |")
                continue
            m = coin_metrics(g)
            cl = nc.per_coin(g["sym"].to_numpy(), g["sd"].to_numpy(), g["rung"].to_numpy(), g["t_in"].to_numpy(float), g["t_out"].to_numpy(float), g["p_in"].to_numpy(float), g["net"].to_numpy(float), g["usd"].to_numpy(float))[c]
            out.append(f"| {c} | {v} | {len(g)} | {int(((g.t_out - g.t_in) < 1000).sum())} | {cl['b'][0]} / {cl['b'][1]} ({cl['b0'][0]}) | {cl['d'][0]} | {fmt(m['net_pct'], 1, True)} | {fmt(m['dd_pct'])} |")
    return "\n".join(out) + "\n"


def reconcile_k1(F, k1path):
    """variant 14 (the ladder with re-entry and doubles, maker forced, every armed window) against K1's stored h6c-all fills, fill by fill, over the month (coin, window, rung, side, entry ms)."""
    z = np.load(k1path, allow_pickle=False)
    K = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    K["sym"] = [str(z["syms"][int(c)]) for c in K["coin"]]
    lo, hi = LO, HI
    KEYC = ["sym", "D", "rung", "sd", "t_in"]
    a = F[(F.variant == REC) & (F.t_in >= lo) & (F.t_in < hi)][KEYC + ["net", "t_out"]]
    b = K[(K.t_in >= lo) & (K.t_in < hi)][KEYC + ["net", "t_out"]]
    m = a.merge(b, on=KEYC, how="outer", suffixes=("_p1b", "_k1"), indicator=True)
    both = m[m["_merge"] == "both"]
    return pd.DataFrame([dict(compared="variant 14 (re-entry, doubles) vs K1 h6c-all", fills_p1b=len(a), fills_ref=len(b), only_in_p1b=int((m["_merge"] == "left_only").sum()), only_in_ref=int((m["_merge"] == "right_only").sum()),
                              max_abs_net_diff_bps=float((both.net_p1b - both.net_k1).abs().max()) if len(both) else np.nan, max_abs_tout_diff_ms=float((both.t_out_p1b - both.t_out_k1).abs().max()) if len(both) else np.nan)])


def main(argv):
    outd, kbout = argv[:2]
    refpath = argv[2] if len(argv) > 2 and argv[2] != "-" else None
    bandpath = argv[3] if len(argv) > 3 and argv[3] != "-" else None
    os.makedirs(kbout, exist_ok=True)
    F, W = load(outd)
    if refpath and os.path.exists(refpath):
        rec = reconcile_k1(F, refpath)
        rec.to_csv(f"{kbout}/reconcile.csv", index=False)
        print(rec.to_string(), flush=True)
    F.sort_values(["variant", "coin", "t_in"]).to_csv(f"{kbout}/fills.csv.gz", index=False)
    R = metrics(F)
    X = full_grid(R)
    X.to_csv(f"{kbout}/per-coin-variants.csv", index=False)
    band = load_band(bandpath)
    coins = sorted(X[(X.variant == BASE) & (X.trades > 0)].sym)
    with open(f"{kbout}/tables-window.md", "w", encoding="utf-8") as fh:
        fh.write(table_md(X, WIN_AX, coins, band))
    with open(f"{kbout}/tables-floor.md", "w", encoding="utf-8") as fh:
        fh.write(table_md(X, ["q0", "q5", BASE, "q30", "q50", "1V", "2V", "4V", "nofloor"], coins, band))
    with open(f"{kbout}/key-coins.md", "w", encoding="utf-8") as fh:
        fh.write(table_md(X, ORDER, [c for c in KEY if c in set(X.sym)], band))
    with open(f"{kbout}/curves.md", "w", encoding="utf-8") as fh:
        fh.write("## net % by leg window (floor p15)\n\n" + curve_md(X, WIN_AX) + "\n## trades by leg window\n\n" + curve_md(X, WIN_AX, "trades", 0, plus=False) + "\n## net % by floor\n\n" + curve_md(X, Q_AX + V_AX) + "\n## trades by floor\n\n" + curve_md(X, Q_AX + V_AX, "trades", 0, plus=False))
    S = {"window": shapes(X, WIN_AX, ["W5", "W20"]), "floor quantile": shapes(X, Q_AX, ["q5", "q30"])}
    with open(f"{kbout}/shapes.md", "w", encoding="utf-8") as fh:
        fh.write("| axis (coins) | coins with a base fill | base is the best of the axis | base is the worst | both neighbours keep the base's sign | monotone curve | peak / same-sign / flip / flat | coins with a variant without a fill |\n|---|---|---|---|---|---|---|---|\n")
        for k, s_ in S.items():
            fh.write(shapes_md(s_, k + " (all)", 0) + "\n")
            fh.write(shapes_md(s_[s_.trades >= 10], k + " (base trades >= 10)", 0) + "\n")
        fh.write("\n" + vs_md(v_vs_base(X)) + "\n\n" + vs_md(v_vs_base(X, 10)) + "\n")
    for k, s_ in S.items():
        s_.to_csv(f"{kbout}/shapes-{k.split()[0]}.csv", index=False)
    with open(f"{kbout}/reading-trades10.md", "w", encoding="utf-8") as fh:
        fh.write(reading_md(X, S))
    v_vs_base(X).to_csv(f"{kbout}/vs-base.csv", index=False)
    v_vs_base(X, 10).to_csv(f"{kbout}/vs-base-trades10.csv", index=False)
    for key in EPIS:
        with open(f"{kbout}/episode-{key.lower()}.md", "w", encoding="utf-8") as fh:
            fh.write(episode_md(F, key))
    with open(f"{kbout}/churn.md", "w", encoding="utf-8") as fh:
        fh.write(churn_md(F))
    Wm = W[(W.D >= LO - 2 * 3600 * 1000) & (W.D < HI) & (W.variant >= 0)]
    Wm.groupby(["sym", "name"])[["fills", "n_ref_price"]].sum().reset_index().to_csv(f"{kbout}/refusals-month.csv", index=False)
    print(f"agg done: variants {sorted(F.variant.unique())}, fills {len(F)}, coins {F.sym.nunique()}, month fills {len(month(F))}", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
