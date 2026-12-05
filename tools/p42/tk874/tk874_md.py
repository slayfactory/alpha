#!/usr/bin/env python3
"""TK-874: final tables (the three hot-hour hypotheses, 2x2 hot x quiet, equity) -> tables.md.   python tk874_md.py <out dir> <tables.md>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk874_an as A  # noqa: E402
import tk874_an2 as B  # noqa: E402


def md(df, cols, fmts=None):
    fmts = fmts or {}
    out = ["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)]
    for _, r in df.iterrows():
        cells = []
        for c in cols:
            v = r[c]
            if isinstance(v, (float, np.floating)):
                cells.append("-" if np.isnan(v) else f"{v:.{fmts.get(c, 1)}f}")
            else:
                cells.append(str(v))
        out.append("| " + " | ".join(cells) + " |")
    return "\n".join(out)


def main():
    out, path = sys.argv[1:3]
    an = f"{out}/an"
    m = pd.read_csv(f"{an}/feat436_joined.csv")
    nf = pd.read_csv(f"{out}/feat436.csv")[["i", "ret60", "sell60", "ret15", "pos24"]]
    m = m.drop(columns=[c for c in ("ret60", "sell60", "ret15", "pos24") if c in m.columns]).merge(nf, on="i", how="left")
    quiet = m.natr30 <= 3.0
    H = {"H1 HOT-N-Q: n60 >= 1.25 x nc24/24 AND NATR30 <= 3 %": (m.l685_n >= 1.25) & quiet,
         "H2 HOT-QV-Q: qv60 >= 1.0 x qv24/24 AND NATR30 <= 3 %": (m.l685_qv >= 1.0) & quiet,
         "H3 HOT-N: n60 >= 1.25 x nc24/24 (all coins)": (m.l685_n >= 1.25)}
    rows, wrows, srows, mrows, crow = [], [], [], [], []
    eq = [dict(cell="BASE", **B.equity(m, np.ones(len(m), bool)))]
    for k, mask in H.items():
        r = {"cell": k}
        r.update(A.stats(m, mask))
        r.update(A.skip_eval(m, mask))
        rows.append(r)
        s = m[mask]
        for _, x in s.sort_values("usd", ascending=False).head(5).iterrows():
            wrows.append(dict(cell=k.split(" ")[0], sym=x.sym, date=pd.to_datetime((x.entry_ms + A.GMT4) // 1000, unit="s").strftime("%d.%m %H:%M"), usd=float(x.usd), period=x.period))
        for _, x in s[s.cls == "stop"].sort_values("usd").iterrows():
            srows.append(dict(cell=k.split(" ")[0], sym=x.sym, date=pd.to_datetime((x.entry_ms + A.GMT4) // 1000, unit="s").strftime("%d.%m %H:%M"), usd=float(x.usd), period=x.period))
        for mo, g in m.groupby(pd.to_datetime((m.entry_ms + A.GMT4) // 1000, unit="s").dt.strftime("%Y-%m")):
            t = g[mask.loc[g.index]]
            mrows.append(dict(cell=k.split(" ")[0], month=mo, n_skip=len(t), delta=float(-t.usd.sum()), n_stop=int((t.cls == "stop").sum())))
        cg = s.groupby("sym").usd.agg(["count", "sum"])
        crow.append(dict(cell=k.split(" ")[0], coins=len(cg), top_coin_share=float(cg["sum"].min() / s.usd.sum()) if s.usd.sum() < 0 else np.nan, worst_coin=cg["sum"].idxmin(), worst_coin_sum=float(cg["sum"].min())))
        eq.append(dict(cell=f"BASE minus {k.split(' ')[0]}", **B.equity(m, ~mask)))
        # without the worst coin
        wc = cg["sum"].idxmin()
        rows[-1]["d_wo_worst_coin"] = float(-s[s.sym != wc].usd.sum())
    R = pd.DataFrame(rows)
    # 2x2 hot x quiet
    q22 = []
    for hn, hm in (("n60 >= 1.25 x day avg", m.l685_n >= 1.25), ("qv60 >= 1.0 x day avg", m.l685_qv >= 1.0)):
        for qn, qm in (("quiet NATR30<=3", quiet), ("active NATR30>3", ~quiet)):
            for tn, tm in (("hot", hm), ("not hot", ~hm)):
                r = {"cell": f"{hn} | {qn} | {tn}"}
                r.update(A.stats(m, qm & tm))
                q22.append(r)
    Q = pd.DataFrame(q22)
    ab = pd.read_csv(f"{an}/abs_cells.csv")
    hr = pd.read_csv(f"{an}/hot_restricted.csv")
    cols = ["cell", "n", "sum", "n_win", "avg_win", "n_loss", "avg_loss", "n_stop", "sum_stop", "n_A1", "sum_A1", "n_A2", "sum_A2", "sum_F", "sum_wo_best", "brk60"]
    skc = ["cell", "n_skip", "delta", "d_A1", "d_A2", "d_F", "d_wo_worst", "ci_lo", "ci_hi", "p_perm", "p_A1", "p_A2", "n_stop_skip", "d_stop_part", "n_win_skip", "d_win_part"]
    with open(path, "w", encoding="utf-8") as f:
        f.write("# TK-874 tables (all $ = page money, lev 5, 500 $ margin; Delta = static skip, freed slots not refilled)\n\n")
        f.write("## The three hypotheses (static skip)\n\n" + md(R, skc, {"p_perm": 4, "p_A1": 3, "p_A2": 3}) + "\n\n")
        f.write("Removed set (bucket stats):\n\n" + md(R, cols, {"brk60": 2}) + "\n\n")
        f.write("Without the worst coin: " + ", ".join(f"{r['cell'].split(' ')[0]} {r['d_wo_worst_coin']:.1f}" for _, r in R.iterrows()) + "\n\n")
        f.write("## Removed winners (top 5 per hypothesis — what the rule cuts)\n\n" + md(pd.DataFrame(wrows), ["cell", "sym", "date", "usd", "period"], {"usd": 1}) + "\n\n")
        f.write("## Removed stops (all)\n\n" + md(pd.DataFrame(srows), ["cell", "sym", "date", "usd", "period"], {"usd": 1}) + "\n\n")
        f.write("## Delta by month (entry month, GMT+4)\n\n" + md(pd.DataFrame(mrows), ["cell", "month", "n_skip", "delta", "n_stop"]) + "\n\n")
        f.write("## Coin spread\n\n" + md(pd.DataFrame(crow), ["cell", "coins", "worst_coin", "worst_coin_sum"]) + "\n\n")
        f.write("## Equity (daily series by exit day; base minus removed; p = 3 as the base)\n\n" + md(pd.DataFrame(eq), ["cell", "n", "sum", "sharpe", "dd", "dd_pct", "rehigh_max", "rehigh_mean", "rehigh_p90", "under_water"], {"sharpe": 2}) + "\n\n")
        f.write("## 2x2: hot last hour x quiet coin (bucket stats)\n\n" + md(Q, cols, {"brk60": 2}) + "\n\n")
        f.write("## Hot hour restricted by coin character (all 16 cells)\n\n" + md(hr, skc, {"p_perm": 4, "p_A1": 3, "p_A2": 3}) + "\n\n")
        f.write("## Absolute-threshold cells (HA unrestricted, HB quiet and thin $)\n\n" + md(ab, skc, {"p_perm": 4, "p_A1": 3, "p_A2": 3}) + "\n\n")
        for nm, cap in (("tertiles.csv", "Tertile buckets of every feature (T1 low … T3 high)"), ("plateau.csv", "Sweep plateau per feature (skip the worst-direction x % = 10 … 50, 9 cuts)")):
            d = pd.read_csv(f"{an}/{nm}")
            f.write(f"## {cap}\n\n" + md(d, list(d.columns) if nm == "plateau.csv" else cols, {"brk60": 2}) + "\n\n")
        for nm, cap in (("sweeps.csv", "All sweeps"), ("h5_cells.csv", "H5 2-D and absolute cells"), ("h12_cat.csv", "H12 by coin category (L-682)"), ("h9_cells.csv", "H9 cascade n_mem"),
                        ("h2h.csv", "Quiet AND nc24 vs quiet AND qv24, same rank cuts"), ("incremental.csv", "Incremental / overlap")):
            d = pd.read_csv(f"{an}/{nm}")
            c2 = [c for c in (["cell"] if "cell" in d.columns else []) + ["n", "sum", "n_stop", "sum_stop", "n_A1", "sum_A1", "n_A2", "sum_A2", "sum_F"] if c in d.columns]
            if nm == "sweeps.csv":
                c2 = ["feature", "direction", "pct", "thr", "n_skip", "delta", "d_A1", "d_A2", "d_F", "n_stop_skip", "d_stop_part", "n_win_skip", "d_win_part", "d_wo_worst", "ci_lo", "ci_hi", "p_perm", "p_A1", "p_A2"]
                f.write(f"## {cap}\n\n" + md(d, c2, {"thr": 3, "p_perm": 4, "p_A1": 3, "p_A2": 3}) + "\n\n")
            else:
                f.write(f"## {cap}\n\n" + md(d, c2 + [c for c in ("delta", "d_A1", "d_A2") if c in d.columns]) + "\n\n")
        for nm, cap in (("rank_tests.csv", "Rank tests"), ("cuts.csv", "Feature cuts"), ("overlap.csv", "Overlap of candidate sets")):
            d = pd.read_csv(f"{an}/{nm}")
            f.write(f"## {cap}\n\n" + md(d, list(d.columns), {c: 3 for c in d.columns}) + "\n\n")
        mech = pd.read_csv(f"{an}/mechanism.csv")
        f.write("## Mechanism: removed vs kept (medians; p = Mann-Whitney)\n\n" + md(mech, list(mech.columns), {c: 3 for c in mech.columns}) + "\n\n")
        strata = pd.read_csv(f"{an}/strata.csv")
        f.write("## Strata of the unrestricted candidates\n\n" + md(strata, list(strata.columns)) + "\n")
    print("written", path)
    R.to_csv(f"{an}/final_hyp.csv", index=False)
    pd.DataFrame(eq).to_csv(f"{an}/final_equity.csv", index=False)
    Q.to_csv(f"{an}/q22.csv", index=False)


if __name__ == "__main__":
    main()
