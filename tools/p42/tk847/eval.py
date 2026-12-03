#!/usr/bin/env python3
"""TK-847 (PS-1145): the batch table, the PS-1145 reading, the portfolio cascade, the quiet-group check. Reads engine outputs (run.sh + var.txt); seconds. Runs on srv (numpy, pandas).

  python3 eval.py [batch-root]    -> sqlite /data/p42-tk847/tk847.sqlite (ps1145_*), markdown /data/p42-tk847/ps1145_tables.md

Ids: <regime>_t<thousands>_p<positions>: regime x4 = the engine's 4 ms (В-162, the reading), x200 = 200 ms ENb of TK-834 (method check, п. 45); t = nc24 / 1000 (t0 = R2 control);
p3 = the base, p1 = one position at a time (reference column, п. 44). A line is compared with the control of the same regime and p. Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026
(entry day UTC); nothing after 24.11 is read. Money: engine notional 500 $ x3 = 1 500 $ position (leverage 3, margin 500 $) and x1 (leverage 1, position 500 $, % of the 500 $).
Delta interval - circular block bootstrap by days, 10 000 draws, block ceil(n^(1/3)), seed 847; p = share of draws with sum <= 0. Every number is "found on these data" (PS-1145, L-680).
Reading (PS-1145): "plateau" if delta A > 0 and delta B >= 0 at 190 000, 225 000 and 260 000 (x4, p3, leverage 3); otherwise "point / not seen".
"""
import math
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk824/code")
import lib824 as G  # noqa: E402
from lib824 import L  # noqa: E402

D = L.D
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk847/batch"
DB = "/data/p42-tk847/tk847.sqlite"
MD = "/data/p42-tk847/ps1145_tables.md"
OUT_FIX1 = "/data/p42-tk800/out-fix1"
NCOIN = "/data/p42-ncoin/ncoin.csv"
SEED = 847
THR = [0, 150, 190, 225, 260, 300]
REG = {"x4": "4 ms (В-162)", "x200": "200 ms ENb (check)"}
LEV = {3: 3.0, 1: 1.0}
MAIN = 225


def vid(reg, t, p):
    return f"{reg}_t{t}_p{p}"


def boot(v, n_boot=10000, seed=SEED):
    """-> (lo, hi, p_le0, sd) of the period sum; circular block bootstrap by days, block ceil(n^(1/3))."""
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    return float(np.quantile(sums, 0.025)), float(np.quantile(sums, 0.975)), float((sums <= 0).mean()), float(sums.std())


def own_trades(v, w):
    tr = pd.read_csv(f"{ROOT}/{w}/{v}/short-trades.csv")
    tr["day"] = pd.to_datetime(tr.entry_ms + L.t0_ms(w), unit="ms").dt.date
    lo, hi = L.WIN[w][1], L.WIN[w][2]
    return tr, (tr.day >= D.fromisoformat(lo)) & (tr.day <= D.fromisoformat(hi))


def load(v):
    fr = []
    for w in L.WIN:
        tr, m = own_trades(v, w)
        tr = tr[m].copy()
        tr["win"] = w
        fr.append(tr)
    t = pd.concat(fr, ignore_index=True)
    t["usd1"] = t.net
    t["usd3"] = t.net * G.MULT
    t["period"] = t.day.map(L.period_of)
    t["month"] = [str(d)[:7] for d in t.day]
    return t[t.period.notna()].reset_index(drop=True)


def cell(t, base, p, lev):
    col = f"usd{lev}"
    tp = t[t.period == p]
    s = G.daily(t.day, t[col], p)
    m = L.metrics(pd.Series(s), tp[col].values)
    ns = tp[tp.kind != "stop"]
    st = tp[tp.kind == "stop"]
    wn, ls = ns[ns[col] > 0], ns[ns[col] <= 0]
    r = {"period": p, "lev": lev, "sum_usd": m["sum_usd"], "pct_margin": m["sum_pct_margin"], "compound_pct": m["compound_pct"], "sharpe_day": m["sharpe_day"],
         "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"], "rehigh_longest": m["rehigh_longest_d"], "rehigh_mean": m["rehigh_mean_d"], "rehigh_tail": m["rehigh_tail_d"],
         "n_trades": m["n_trades"], "win_n": len(wn), "win_avg": float(wn[col].mean()) if len(wn) else 0.0, "win_sum": float(wn[col].sum()),
         "loss_n": len(ls), "loss_avg": float(ls[col].mean()) if len(ls) else 0.0, "loss_sum": float(ls[col].sum()),
         "stops_n": len(st), "stops_avg": float(st[col].mean()) if len(st) else 0.0, "stops_usd": float(st[col].sum()),
         "win_share": float((tp[col] > 0).mean()) if len(tp) else float("nan")}
    if base is not None:
        sb = G.daily(base.day, base[col], p)
        d = s - sb
        lo, hi, pv, sd = boot(d)
        mb = L.metrics(pd.Series(sb), base[base.period == p][col].values)
        r.update({"delta_usd": float(d.sum()), "d_lo": lo, "d_hi": hi, "p_le0": pv, "d_sd": sd, "d_mdd": m["mdd_usd"] - mb["mdd_usd"], "days_pos": int((d > 1e-9).sum()),
                  "days_neg": int((d < -1e-9).sum()), "base_sum": mb["sum_usd"], "d_stops_n": len(st) - int((base[base.period == p].kind == "stop").sum()),
                  "d_stops_usd": float(st[col].sum() - base[(base.period == p) & (base.kind == "stop")][col].sum())})
    return r


def months(t, v, lev):
    col = f"usd{lev}"
    rows = []
    for (p, mo), g in t.groupby(["period", "month"]):
        rows.append({"id": v, "lev": lev, "period": p, "month": mo, "n": len(g), "sum_usd": float(g[col].sum()), "win_share": float((g[col] > 0).mean())})
    return rows


KEY = ["win", "sym", "sig_ms"]


def cascade(v, base_id, tr, nc):
    """Trades removed / new / changed against the control of the same regime and p (key win, sym, sig_ms); removed split by the L-680 activity n24 (ncoin.csv, ms-exact at entry)."""
    b, x = tr[base_id], tr[v]
    thr = int(v.split("_t")[1].split("_")[0]) * 1000
    j = b.merge(x, on=KEY, how="outer", suffixes=("_b", "_v"), indicator=True)
    j["period"] = j.period_b.fillna(j.period_v)
    rows = []
    for p in ("A", "B"):
        y = j[j.period == p]
        rem, new, both = y[y._merge == "left_only"], y[y._merge == "right_only"], y[y._merge == "both"]
        ch = both[(both.usd1_b - both.usd1_v).abs() > 1e-9]
        rem = rem.merge(nc[["win", "sym", "entry_ms", "n24"]], left_on=["win", "sym", "entry_ms_b"], right_on=["win", "sym", "entry_ms"], how="left")
        for lev in (3, 1):
            u = f"usd{lev}"
            r = {"id": v, "period": p, "lev": lev, "removed_n": len(rem), "removed_usd": float(rem[u + "_b"].sum()),
                 "removed_stops_n": int((rem.kind_b == "stop").sum()), "removed_stops_usd": float(rem[rem.kind_b == "stop"][u + "_b"].sum()),
                 "removed_loss_n": int(((rem.kind_b != "stop") & (rem[u + "_b"] <= 0)).sum()), "removed_loss_usd": float(rem[(rem.kind_b != "stop") & (rem[u + "_b"] <= 0)][u + "_b"].sum()),
                 "removed_win_n": int((rem[u + "_b"] > 0).sum()), "removed_win_usd": float(rem[rem[u + "_b"] > 0][u + "_b"].sum()),
                 "removed_quiet_n": int((rem.n24 < thr).sum()), "removed_quiet_usd": float(rem[rem.n24 < thr][u + "_b"].sum()),
                 "removed_active_n": int((rem.n24 >= thr).sum()), "removed_active_usd": float(rem[rem.n24 >= thr][u + "_b"].sum()),
                 "removed_n24_unknown": int(rem.n24.isna().sum()),
                 "new_n": len(new), "new_usd": float(new[u + "_v"].sum()), "new_stops_n": int((new.kind_v == "stop").sum()), "new_stops_usd": float(new[new.kind_v == "stop"][u + "_v"].sum()),
                 "new_loss_n": int(((new.kind_v != "stop") & (new[u + "_v"] <= 0)).sum()), "new_loss_usd": float(new[(new.kind_v != "stop") & (new[u + "_v"] <= 0)][u + "_v"].sum()),
                 "new_win_n": int((new[u + "_v"] > 0).sum()), "new_win_usd": float(new[new[u + "_v"] > 0][u + "_v"].sum()),
                 "changed_n": len(ch), "changed_delta_usd": float((ch[u + "_v"] - ch[u + "_b"]).sum()), "common_n": len(both)}
            r["delta_check"] = -r["removed_usd"] + r["new_usd"] + r["changed_delta_usd"]
            rows.append(r)
    return rows


def quiet_group(tr0, nc):
    """L-680 reproduction on the control: R2 trades with n24 below the threshold (ncoin.csv) - n, sum, stops (leverage 1, A and B)."""
    j = tr0.merge(nc[["win", "sym", "entry_ms", "n24", "n1"]], on=["win", "sym", "entry_ms"], how="left")
    rows = []
    for t in THR[1:]:
        for p in ("A", "B"):
            y = j[(j.period == p)]
            q = y[y.n24 < t * 1000]
            rows.append({"thr": t * 1000, "period": p, "trades": len(y), "n24_missing": int(y.n24.isna().sum()), "quiet_n": len(q), "quiet_usd1": float(q.usd1.sum()),
                         "quiet_stops_n": int((q.kind == "stop").sum()), "quiet_stops_usd1": float(q[q.kind == "stop"].usd1.sum()), "active_n": len(y) - len(q) - int(y.n24.isna().sum()),
                         "active_usd1": float(y[y.n24 >= t * 1000].usd1.sum()), "active_stops_n": int((y[y.n24 >= t * 1000].kind == "stop").sum())})
    return rows


def gate():
    """R2 control (x4_t0_p3) = the TK-800 out-fix1 r2 byte for byte in every window (short-trades.csv)."""
    rows = []
    for w in L.WIN:
        a = open(f"{ROOT}/{w}/x4_t0_p3/short-trades.csv", "rb").read()
        b = open(f"{OUT_FIX1}/{w}/r2/short-trades.csv", "rb").read()
        rows.append({"win": w, "bytes": len(a), "equal": a == b})
    return pd.DataFrame(rows)


def main():
    nc = pd.read_csv(NCOIN)
    ids = [vid(r, t, p) for r in REG for p in (3, 1) for t in THR]
    tr = {i: load(i) for i in ids}
    gt = gate()
    rows, kinds, mrows, casc = [], [], [], []
    for i in ids:
        r, t, p = i.split("_")[0], int(i.split("_")[1][1:]), int(i.split("_")[2][1:])
        base = tr[vid(r, 0, p)] if t else None
        for per in ("A", "B"):
            for lev in (3, 1):
                c = cell(tr[i], base, per, lev)
                c.update({"id": i, "regime": r, "thr": t * 1000, "p": p})
                rows.append(c)
            tp = tr[i][tr[i].period == per]
            for kd, g in tp.groupby("kind"):
                kinds.append({"id": i, "period": per, "kind": kd, "n": len(g), "usd3": float(g.usd3.sum()), "usd1": float(g.usd1.sum())})
        for lev in (3, 1):
            mrows += months(tr[i], i, lev)
        if t:
            casc += cascade(i, vid(r, 0, p), tr, nc)
    cells = pd.DataFrame(rows)
    casc = pd.DataFrame(casc)
    qg = pd.DataFrame(quiet_group(tr[vid("x4", 0, 3)], nc))

    def g(i, per, col, lev=3):
        x = cells[(cells.id == i) & (cells.period == per) & (cells.lev == lev)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    out = []
    for r in REG:
        plat = all(g(vid(r, t, 3), "A", "delta_usd") > 0 and g(vid(r, t, 3), "B", "delta_usd") >= 0 for t in (190, 260, 225))
        for t in THR[1:]:
            i = vid(r, t, 3)
            out.append({"regime": r, "thr": t * 1000, "dA": g(i, "A", "delta_usd"), "ciA": f"[{g(i, 'A', 'd_lo'):.1f}; {g(i, 'A', 'd_hi'):.1f}]", "pA": g(i, "A", "p_le0"),
                        "dB": g(i, "B", "delta_usd"), "ciB": f"[{g(i, 'B', 'd_lo'):.1f}; {g(i, 'B', 'd_hi'):.1f}]", "pB": g(i, "B", "p_le0"),
                        "dA_p1": g(vid(r, t, 1), "A", "delta_usd"), "dB_p1": g(vid(r, t, 1), "B", "delta_usd"),
                        "rule": ("plateau" if plat else "point / not seen") if t in (190, 225, 260) else "(outside the rule)",
                        "A_pos": g(i, "A", "delta_usd") > 0, "B_nonneg": g(i, "B", "delta_usd") >= 0})
    out = pd.DataFrame(out)
    for nm, df in (("ps1145_cells", cells), ("ps1145_kinds", pd.DataFrame(kinds)), ("ps1145_months", pd.DataFrame(mrows)), ("ps1145_cascade", casc), ("ps1145_quiet", qg),
                   ("ps1145_outcome", out), ("ps1145_gate", gt)):
        G.put(nm, df, DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    show = ["id", "period", "lev", "sum_usd", "pct_margin", "delta_usd", "d_lo", "d_hi", "p_le0", "n_trades", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_avg", "stops_usd", "mdd_usd",
            "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_tail", "sharpe_day", "compound_pct", "win_share"]
    c3 = cells[(cells.regime == "x4") & (cells.p == 3)]
    txt = ["## gate (control = out-fix1 r2, byte for byte)", gt.to_string(index=False), "## cells x4 p3", c3[show].to_string(index=False), "## outcome", out.to_string(index=False),
           "## cascade x4 p3 lev3", casc[(casc.id.str.startswith("x4_")) & (casc.id.str.endswith("_p3")) & (casc.lev == 3)].to_string(index=False), "## quiet group L-680 (control, leverage 1)", qg.to_string(index=False)]
    print("\n".join(txt))
    with open(MD, "w", encoding="utf-8") as f:
        f.write("\n\n".join([G.md(gt), G.md(cells[show]), G.md(out), G.md(casc), G.md(qg), G.md(pd.DataFrame(kinds)), G.md(pd.DataFrame(mrows))]) + "\n")


if __name__ == "__main__":
    main()
