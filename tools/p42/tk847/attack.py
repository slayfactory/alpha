#!/usr/bin/env python3
"""TK-847 (PS-1145, preferences п. 45): attacks on the nc24 reading - where the delta comes from, whether the removed trades are the L-680 quiet group, how concentrated it is.
  python3 attack.py [batch-root]   (srv, after eval.py; writes ps1145_attack_* tables into /data/p42-tk847/tk847.sqlite and prints them)
Main line: x4 (4 ms), p3, nc24 = 225 000, leverage 3 (money x3 = 1 500 $ position); L-680 quiet group = n24 < 225 000 from ncoin.csv (ms-exact at entry). Found on these data.
"""
import math
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk847")
import eval as E  # noqa: E402  (eval.py of this directory; reads sys.argv[1] as the batch root)

G = E.G
T = 225
nc = pd.read_csv(E.NCOIN)


def hyper_tail(N, K, n, k):
    """P(X >= k): X ~ hypergeometric (N items, K marked, n drawn)."""
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / math.comb(N, n)


def main():
    c = E.load(E.vid("x4", 0, 3))
    v = E.load(E.vid("x4", T, 3))
    j = c.merge(nc[["win", "sym", "entry_ms", "n24"]], on=["win", "sym", "entry_ms"], how="left")
    q = j.n24 < T * 1000
    rows = []
    # 1. stop concentration in the quiet group (control, A and B)
    for p in ("A", "B"):
        y = j[j.period == p]
        yq = y[y.n24 < T * 1000]
        n, k, s, sq = len(y), len(yq), int((y.kind == "stop").sum()), int((yq.kind == "stop").sum())
        rows.append({"item": "stops in the quiet group", "period": p, "trades": n, "quiet": k, "stops": s, "stops_in_quiet": sq, "quiet_share_of_trades": k / n,
                     "quiet_share_of_stops": sq / s if s else float("nan"), "stop_rate_quiet": sq / k if k else float("nan"), "stop_rate_active": (s - sq) / (n - k) if n > k else float("nan"),
                     "p_hypergeom_ge": hyper_tail(n, k, s, sq) if s else float("nan")})
    # 2. what the removed trades are (A, leverage 3): stops / other losses / winners, the same on non-stop only
    key = ["win", "sym", "sig_ms"]
    m = c.merge(v[key + ["usd3"]], on=key, how="left", suffixes=("", "_v"), indicator=True)
    rem = m[m._merge == "left_only"]
    for p in ("A", "B"):
        r = rem[rem.period == p]
        ns = r[r.kind != "stop"]
        rows.append({"item": "removed trades", "period": p, "n": len(r), "usd3": float(r.usd3.sum()), "stops_n": int((r.kind == "stop").sum()), "stops_usd3": float(r[r.kind == "stop"].usd3.sum()),
                     "nonstop_n": len(ns), "nonstop_usd3": float(ns.usd3.sum()), "nonstop_win_n": int((ns.usd3 > 0).sum()), "nonstop_win_usd3": float(ns[ns.usd3 > 0].usd3.sum()),
                     "nonstop_loss_n": int((ns.usd3 <= 0).sum()), "nonstop_loss_usd3": float(ns[ns.usd3 <= 0].usd3.sum()), "delta_if_only_stops_removed": float(-r[r.kind == "stop"].usd3.sum()),
                     "delta_if_stops_kept": float(-ns.usd3.sum()), "distinct_coins": r.sym.nunique(), "distinct_days": r.day.nunique(),
                     "stops_distinct_coins": r[r.kind == "stop"].sym.nunique(), "stops_distinct_days": r[r.kind == "stop"].day.nunique()})
    st = rem[(rem.kind == "stop")].sort_values("usd3")[["win", "sym", "day", "period", "usd3", "entry_ms"]].merge(nc[["win", "sym", "entry_ms", "n24"]], on=["win", "sym", "entry_ms"], how="left")
    top = st.usd3.sort_values().values
    rows.append({"item": "removed stops: top-1 / top-3 share of their $", "period": "A+B", "top1_share": float(top[0] / top.sum()), "top3_share": float(top[:3].sum() / top.sum()),
                 "delta_A_without_top1_stop": float(E.cell(v, c, "A", 3)["delta_usd"] + (-top[0] if st.period.iloc[0] == "A" else 0.0))})
    # 3. delta by window and by month (x4 p3 225k, leverage 3), A and B
    byw = []
    for w in E.L.WIN:
        a, b = c[c.win == w], v[v.win == w]
        byw.append({"win": w, "control_usd3": float(a.usd3.sum()), "line_usd3": float(b.usd3.sum()), "delta": float(b.usd3.sum() - a.usd3.sum()), "n_removed": int(len(a) - len(b)),
                    "stops_control": int((a.kind == "stop").sum()), "stops_line": int((b.kind == "stop").sum())})
    bym = []
    for (p, mo), g in c.groupby(["period", "month"]):
        h = v[(v.period == p) & (v.month == mo)]
        bym.append({"period": p, "month": mo, "control_usd3": float(g.usd3.sum()), "line_usd3": float(h.usd3.sum()), "delta": float(h.usd3.sum() - g.usd3.sum()), "n_control": len(g), "n_line": len(h),
                    "stops_control": int((g.kind == "stop").sum()), "stops_line": int((h.kind == "stop").sum())})
    # 4. the quiet group's own money apart from stops (control, leverage 1): L-680 said -58 $ (14 of 27 stops)
    qg = j[q]
    rows.append({"item": "quiet group all (control, leverage 1)", "period": "A+B", "n": len(qg), "usd1": float(qg.usd1.sum()), "stops_n": int((qg.kind == "stop").sum()),
                 "nonstop_usd1": float(qg[qg.kind != "stop"].usd1.sum()), "n_missing_n24": int(j.n24.isna().sum())})
    out = pd.DataFrame(rows)
    byw, bym = pd.DataFrame(byw), pd.DataFrame(bym)
    for nm, df in (("ps1145_attack_items", out), ("ps1145_attack_removed_stops", st), ("ps1145_attack_by_window", byw), ("ps1145_attack_by_month", bym)):
        G.put(nm, df, E.DB)
    pd.set_option("display.width", 300, "display.max_columns", 60, "display.float_format", "{:.3f}".format)
    print(out.T.to_string())
    print(st.to_string(index=False))
    print(byw.to_string(index=False))
    print(bym.to_string(index=False))


if __name__ == "__main__":
    main()
