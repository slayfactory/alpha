#!/usr/bin/env python3
"""TK-866 stage 3: (c) named coins / trades, per-stratum tests, plateau of the one written rule, static Δ$ of the hypotheses. Descriptive, no engine.
All numbers here are looked at AFTER stage 2 (found on these data); every printed cell is counted in `trials3` below."""
from __future__ import annotations

import json
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk864"))
import tk864_btc_eth as T864  # noqa: E402

OUT = os.environ.get("TK866_OUT", "/data/tk866/out")
TR = {"strata_tests": 0, "plateau": 0, "extra_feature": 0, "named_cells": 0}
FEATS = ["r2_24h", "r2_7d", "beta_24h", "beta_7d", "asym_24h", "asym_7d", "res_60", "res_240", "res_1440", "dec_rho", "lead5", "res_15", "btc_part_60", "own_share_60", "rho5_24h"]
PRI = {"F01": "r2_24h"}


def sb(df, m):
    m = np.asarray(m, bool)
    if m.sum() == 0 or m.sum() == len(df):
        return np.nan, np.nan
    try:
        lo, hi, _ = T864.boot_diff(df, m)
        return lo, hi
    except Exception:  # noqa: BLE001
        return np.nan, np.nan


def st(g):
    s = T864.sstats(g)
    return f"{s['n']} · {s['sum']:+.1f} · w {s['win_n']}·{s['win_avg']:.2f} · l {s['loss_n']}·{s['loss_avg']:.2f} · stop {s['stop_n']}·{s['stop_sum']:.1f}" if s["n"] else "0"


def main():
    d = pd.read_csv(f"{OUT}/trades_table.csv")
    d["day"] = (d.entry_ms // 86_400_000).astype(int)
    d["natr_hi"] = d.natr30 > 3
    d["res_240n"] = d.res_240 / d.natr30
    q1, q2 = np.nanpercentile(d.r2_24h, [100 / 3, 200 / 3])
    rows = []
    # per-stratum extreme-tertile tests (tertile cuts of the WHOLE sample, as in stage 2)
    for col in FEATS + ["res_240n"]:
        x = d[col].to_numpy(float)
        c1, c2 = np.nanpercentile(x, [100 / 3, 200 / 3])
        if col == "res_240n":
            TR["extra_feature"] += 1
        for sn, sm in (("natr<=3", ~d.natr_hi.to_numpy()), ("natr>3", d.natr_hi.to_numpy())):
            for bk, nm in ((0, "T1"), (2, "T3")):
                ok = np.isfinite(x) & sm
                sub = d[ok].reset_index(drop=True)
                xv = x[ok]
                m = (xv <= c1) if bk == 0 else (xv > c2)
                TR["strata_tests"] += 1
                if m.sum() < 5 or (~m).sum() < 5:
                    continue
                lo, hi = sb(sub, m)
                r = dict(feature=col, stratum=sn, bucket=nm, n=int(m.sum()), sum=sub[m].usd.sum(), d_mean=sub[m].usd.mean() - sub[~m].usd.mean(), d_lo=lo, d_hi=hi)
                for p in ("A1", "A2", "F"):
                    sp = sub[sub.period == p]
                    mp = m[(sub.period == p).to_numpy()]
                    r[f"n_{p}"] = int(mp.sum())
                    r[f"d_{p}"] = (sp[mp].usd.mean() - sp[~mp].usd.mean()) if mp.sum() >= 3 and (~mp).sum() >= 3 else np.nan
                    r[f"sum_{p}"] = sp[mp].usd.sum()
                w3 = sub[m].nsmallest(3, "usd").index
                m2 = m.copy()
                m2[w3] = False
                r["d_wo3"] = sub[m2].usd.mean() - sub[~m].usd.mean()
                sg = lambda v: np.sign(v) if np.isfinite(v) else 0  # noqa: E731
                r["cand"] = bool(sg(r["d_A1"]) == sg(r["d_A2"]) == sg(r["d_mean"]) != 0 and (lo > 0 or hi < 0) and sg(r["d_wo3"]) == sg(r["d_mean"]))
                rows.append(r)
    S = pd.DataFrame(rows)
    S.to_csv(f"{OUT}/strata_tests.csv", index=False)

    # monotone R² gradient inside NATR ≤ 3 (T1 / T2 / T3 by A1, A2)
    lines = []
    for col in ("r2_24h", "r2_7d", "rho5_24h", "beta_24h", "beta_7d"):
        x = d[col].to_numpy(float)
        c1, c2 = np.nanpercentile(x, [100 / 3, 200 / 3])
        for sn, sm in (("natr<=3", ~d.natr_hi.to_numpy()), ("natr>3", d.natr_hi.to_numpy())):
            b = np.where(~np.isfinite(x), -1, np.where(x <= c1, 0, np.where(x <= c2, 1, 2)))
            out = []
            for bk in (0, 1, 2):
                g = d[sm & (b == bk)]
                out.append(f"T{bk + 1} {len(g)} {g.usd.sum():+.0f} (A1 {g[g.period == 'A1'].usd.sum():+.0f}/{(g.period == 'A1').sum()}, A2 {g[g.period == 'A2'].usd.sum():+.0f}/{(g.period == 'A2').sum()})")
            lines.append(f"{col:9s} {sn:8s} cuts {c1:.4g}/{c2:.4g}: " + " | ".join(out))
            TR["named_cells"] += 3
    gr = "\n".join(lines)

    # plateau of ONE written rule: skip trades with R²_24h ≥ c and NATR30 ≤ n  (static Δ$ = −Σ$ of skipped)
    pl = []
    for c in (0.006, 0.008, 0.0115, 0.015, 0.02, 0.03):
        for nn in (2.5, 3.0, 3.5, 4.0):
            m = (d.r2_24h >= c) & (d.natr30 <= nn)
            g = d[m]
            TR["plateau"] += 1
            lo, hi = sb(d, m.to_numpy())
            pl.append(dict(r2_min=c, natr_max=nn, n=len(g), sum=g.usd.sum(), A1_n=int((g.period == "A1").sum()), A1_sum=g[g.period == "A1"].usd.sum(), A2_n=int((g.period == "A2").sum()),
                           A2_sum=g[g.period == "A2"].usd.sum(), F_sum=g[g.period == "F"].usd.sum(), stops=f"{(g.kind3 == 'stop').sum()}·{g[g.kind3 == 'stop'].usd.sum():.1f}",
                           wins=f"{(g.kind3 == 'win').sum()}·{g[g.kind3 == 'win'].usd.sum():.1f}", best=g.usd.max(), d_mean=g.usd.mean() - d[~m].usd.mean(), d_lo=lo, d_hi=hi))
    P = pd.DataFrame(pl)
    P.to_csv(f"{OUT}/plateau_r2_natr.csv", index=False)

    # same for the residual: skip res_240 > c (pp)
    pl2 = []
    for c in (-3.0, -2.0, -1.5, -1.162, -1.0, -0.5, 0.0):
        m = d.res_240 > c
        g = d[m]
        TR["plateau"] += 1
        pl2.append(dict(res240_min=c, n=len(g), sum=g.usd.sum(), A1_n=int((g.period == "A1").sum()), A1_sum=g[g.period == "A1"].usd.sum(), A2_n=int((g.period == "A2").sum()),
                        A2_sum=g[g.period == "A2"].usd.sum(), F_sum=g[g.period == "F"].usd.sum(), stops=f"{(g.kind3 == 'stop').sum()}·{g[g.kind3 == 'stop'].usd.sum():.1f}",
                        wins=f"{(g.kind3 == 'win').sum()}·{g[g.kind3 == 'win'].usd.sum():.1f}", best=g.usd.max()))
    P2 = pd.DataFrame(pl2)
    P2.to_csv(f"{OUT}/plateau_res240.csv", index=False)

    # named lists
    cols = ["sym", "t4", "usd", "kind3", "r2_24h", "rho_24h", "beta_24h", "res_240", "res_60", "natr30", "label"]
    d["label"] = np.where(d.r2_24h.isna(), "—", np.where(d.r2_24h < q1, "own", np.where(d.r2_24h >= q2, "pass", "mix")))
    stops = d[d.kind3 == "stop"].sort_values("usd")[cols]
    best = d.sort_values("usd", ascending=False).head(12)[cols]
    cell = d[(d.label == "pass") & (~d.natr_hi)]
    worst_cell = cell.sort_values("usd").head(12)[cols]
    cc = cell.groupby("sym").usd.agg(["size", "sum"]).sort_values("sum").head(10)
    top_pass = d[d.label == "pass"].groupby("sym").usd.agg(["size", "sum"]).sort_values("sum")
    top_own = d[d.label == "own"].groupby("sym").usd.agg(["size", "sum"]).sort_values("sum")
    hi_r2 = d.sort_values("r2_24h", ascending=False).head(12)[cols]
    with open(f"{OUT}/named.md", "w", encoding="utf-8") as fh:
        fh.write("## Gradient inside NATR strata (tertile cuts of the whole sample): n, Σ $ (A1 Σ/n, A2 Σ/n)\n\n```\n" + gr + "\n```\n\n")
        fh.write("## 35 stops with the coin's relation to BTC\n\n" + stops.round(3).to_string(index=False) + "\n\n")
        fh.write("## 12 best trades\n\n" + best.round(3).to_string(index=False) + "\n\n")
        fh.write("## 12 trades with the highest R²24h (the coins that moved with BTC)\n\n" + hi_r2.round(3).to_string(index=False) + "\n\n")
        fh.write("## passive (R²24h ≥ %.4f) and NATR30 ≤ 3: %s\n\n" % (q2, st(cell)) + "worst coins by Σ (n, Σ):\n" + cc.round(1).to_string() + "\n\nworst 12 trades:\n" + worst_cell.round(3).to_string(index=False) + "\n\n")
        fh.write("## passive trades, coins by Σ — worst 8 / best 8 (n, Σ)\n\n" + top_pass.head(8).round(1).to_string() + "\n...\n" + top_pass.tail(8).round(1).to_string() + "\n\n")
        fh.write("## own-driven trades, coins by Σ — worst 8 / best 8\n\n" + top_own.head(8).round(1).to_string() + "\n...\n" + top_own.tail(8).round(1).to_string() + "\n\n")
        fh.write("## strata tests (cand = same sign A1/A2/all, CI excludes 0, survives removing the 3 worst)\n\n" + S[S.cand].round(2).to_string(index=False) + "\n\n")
        fh.write("## plateau: skip R²24h ≥ c and NATR30 ≤ n\n\n" + P.round(2).to_string(index=False) + "\n\n## plateau: skip res_240 > c\n\n" + P2.round(2).to_string(index=False) + "\n")
        # hypotheses static
    json.dump(TR, open(f"{OUT}/trials3.json", "w"))
    print(open(f"{OUT}/named.md", encoding="utf-8").read())
    print(TR)
    print(S[S.cand].round(2).to_string(index=False))


if __name__ == "__main__":
    main()
