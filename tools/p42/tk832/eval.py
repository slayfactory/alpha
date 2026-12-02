#!/usr/bin/env python3
"""TK-832 (PS-1129 + PS-1131): the batch table. Reads engine outputs (run.sh, var.txt) and ready R0 outputs; seconds. Runs on srv (numpy, pandas).

  python3 eval.py    -> sqlite tables ps1129_cells, ps1129_days, ps1129_kinds, ps1129_outcome in /data/p42-tk832/tk832.sqlite (own tables, the critic's are not touched);
                        markdown /data/p42-tk832/ps1129_tables.md

Regimes: x0 = E0 (lat=200 ew=200 latx=0), x2 = E200 (lat=200 ew=200 latx=200), b = lat=4 latx=4 (reference, delay credit), e = ELAT lat=200 ew=200 latx=4 (reference).
Ids of the batch: <regime>_<v1..v4>[p]; p = one position (p=1, reference column). R0 = ready outputs (byte-identical gate: gate.py): ROOT0 below.
Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026 (entry day of the position, UTC). Nothing from 01.12.2026 is read. Money: engine notional x3 (1 500 $ position), margin 500 $.
Delta - circular block bootstrap by days, 10 000 draws, block ceil(n^(1/3)), seed 832; p = share of draws with sum delta <= 0 (PS-1129, one-sided). Holm over 4 variants by p in A, E0, p=3.
Outcome - PS-1131 items 1-3, mechanically. Every number is "found on these data" (PS-1120).
"""
import math
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk824/code")
import lib824 as G  # noqa: E402
from lib824 import L  # noqa: E402

D = L.D
BATCH = "/data/p42-tk832/batch"
DB = "/data/p42-tk832/tk832.sqlite"
SEED = 832
RG = {"x0": "E0", "x2": "E200", "b": "lat4", "e": "ELAT"}
VARS = ["v1", "v2", "v3", "v4"]
VNAME = {"r0": "R0 = R2", "v1": "V1 sw=1 (b)", "v2": "V2 sw=2 swd=2 (v)", "v3": "V3 sw=4 (a)", "v4": "V4 sw=7 swd=2"}
# ready R0 outputs: (regime, p) -> (root, id)
R0 = {("b", 3): ("/data/p42-tk822/base", "r2"), ("b", 1): ("/data/p42-tk822/h8", "r2"), ("e", 3): ("/data/p42-tk822/exec", "elat"), ("e", 1): ("/data/p42-tk831/run", "l200p"),
      ("x0", 3): ("/data/p42-tk833/run", "a200x0"), ("x0", 1): ("/data/p42-tk833/run", "a200x0p"), ("x2", 3): ("/data/p42-tk833/run", "a200x200"), ("x2", 1): ("/data/p42-tk833/run", "a200x200p")}


def boot(v, n_boot=10000, seed=SEED):
    """-> (lo 2.5 %, hi 97.5 %, p_one = share of draws with sum <= 0, sd of the sum); circular block bootstrap by days, block ceil(n^(1/3))."""
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    return float(np.quantile(sums, 0.025)), float(np.quantile(sums, 0.975)), float((sums <= 0).mean()), float(sums.std())


def src(rg, v, p):
    """-> (root, id) of the output: v = 'r0' - ready R0, else the batch."""
    if v == "r0":
        return R0[(rg, p)]
    return BATCH, f"{rg}_{v}" + ("p" if p == 1 else "")


def load(rg, v, p):
    root, vid = src(rg, v, p)
    fr = []
    for w, (t0, lo, hi, _) in L.WIN.items():
        f = f"{root}/{w}/{vid}/short-trades.csv"
        if not os.path.exists(f):
            raise SystemExit(f"missing {f}")
        df = pd.read_csv(f)
        df["win"] = w
        df["day"] = pd.to_datetime(df.entry_ms + L.t0_ms(w), unit="ms").dt.date
        fr.append(df[(df.day >= D.fromisoformat(lo)) & (df.day <= D.fromisoformat(hi))])
    t = pd.concat(fr, ignore_index=True)
    t["usd"] = t.net * G.MULT
    t["period"] = t.day.map(L.period_of)
    return t[t.period.notna()].reset_index(drop=True)


def cell(t, base_t, p):
    tp = t[t.period == p]
    s = G.daily(t.day, t.usd, p)
    m = L.metrics(pd.Series(s), tp.usd.values)
    st = tp[tp.kind == "stop"]
    r = {"period": p, "sum_usd": m["sum_usd"], "pct_margin": m["sum_pct_margin"], "n_trades": m["n_trades"],
         "win_n": m["win_n"], "win_avg": m["win_avg"], "loss_n": m["loss_n"], "loss_avg": m["loss_avg"],
         "stops_n": len(st), "stops_usd": float(st.usd.sum()),
         "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"], "rehigh_longest": m["rehigh_longest_d"],
         "rehigh_mean": m["rehigh_mean_d"], "rehigh_tail": m["rehigh_tail_d"], "sharpe_day": m["sharpe_day"], "compound_pct": m["compound_pct"]}
    if base_t is not None:
        sb = G.daily(base_t.day, base_t.usd, p)
        d = s - sb
        lo, hi, pone, sd = boot(d)
        r.update({"delta_usd": float(d.sum()), "d_lo": lo, "d_hi": hi, "p_one": pone, "d_sd": sd, "mde80": 2.49 * sd,
                  "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum())})
    return r, s


def main():
    rows, days, kind_rows = [], [], []
    for pp in (3, 1):
        for rg in RG:
            base = load(rg, "r0", pp)
            for v in ["r0"] + VARS:
                t = base if v == "r0" else load(rg, v, pp)
                for per in ("A", "B"):
                    r, s = cell(t, None if v == "r0" else base, per)
                    r.update({"id": f"{rg}_{v}" + ("p" if pp == 1 else ""), "regime": RG[rg], "p": pp, "variant": VNAME[v]})
                    rows.append(r)
                    g = t[t.period == per].groupby("kind").usd.agg(["size", "sum"])
                    for k, x in g.iterrows():
                        kind_rows.append({"id": r["id"], "period": per, "kind": k, "n": int(x["size"]), "usd": float(x["sum"])})
                    for j, x in enumerate(s):
                        days.append((r["id"], per, str(G.PER_DAYS[per][j]), float(x)))
    cells = pd.DataFrame(rows)
    # Holm over V1-V4 by one-sided p in A, E0, p=3
    eng = cells[(cells.regime == "E0") & (cells.p == 3) & (cells.period == "A") & (cells.variant != VNAME["r0"])]
    order = eng.sort_values("p_one")
    run, holm = 0.0, {}
    for rank, (ix, r) in enumerate(order.iterrows()):
        run = max(run, min(1.0, r.p_one * (len(order) - rank)))
        holm[ix] = run
    cells["p_holm"] = pd.Series(holm)

    def c(rg, v, per, col, pp=3):
        x = cells[(cells.id == f"{rg}_{v}" + ("p" if pp == 1 else "")) & (cells.period == per)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    out = []
    for v in VARS:
        thr = {rg: (0.1 * c(rg, "r0", "A", "sum_usd") if c(rg, "r0", "A", "sum_usd") > 0 else 0.0) for rg in ("x0", "x2")}
        cand = (c("x0", v, "A", "p_holm") < 0.05 and c("x0", v, "B", "delta_usd") > 0 and c("x2", v, "A", "delta_usd") > 0 and c("x2", v, "B", "delta_usd") > 0)
        ref = all(c(rg, v, "A", "d_hi") < thr[rg] for rg in ("x0", "x2"))
        mde = {rg: c(rg, v, "A", "mde80") for rg in ("x0", "x2")}
        blind = {rg: mde[rg] > abs(c(rg, "r0", "A", "sum_usd")) for rg in ("x0", "x2")}
        res = "candidate for forward check" if cand else ("refuted" if ref else "not seen")
        out.append({"variant": VNAME[v],
                    "dA_E0": c("x0", v, "A", "delta_usd"), "ciA_E0": f"[{c('x0', v, 'A', 'd_lo'):.2f}; {c('x0', v, 'A', 'd_hi'):.2f}]", "p_E0": c("x0", v, "A", "p_one"),
                    "holm_E0": c("x0", v, "A", "p_holm"), "dB_E0": c("x0", v, "B", "delta_usd"),
                    "dA_E200": c("x2", v, "A", "delta_usd"), "ciA_E200": f"[{c('x2', v, 'A', 'd_lo'):.2f}; {c('x2', v, 'A', 'd_hi'):.2f}]", "dB_E200": c("x2", v, "B", "delta_usd"),
                    "thr_E0": thr["x0"], "thr_E200": thr["x2"], "mde80_E0": mde["x0"], "mde80_E200": mde["x2"],
                    "blind_E0": blind["x0"], "blind_E200": blind["x2"], "outcome": res,
                    "dA_lat4": c("b", v, "A", "delta_usd"), "dB_lat4": c("b", v, "B", "delta_usd"), "dA_ELAT": c("e", v, "A", "delta_usd"), "dB_ELAT": c("e", v, "B", "delta_usd"),
                    "credit_gap_A_lat4_minus_E0": c("b", v, "A", "delta_usd") - c("x0", v, "A", "delta_usd"), "credit_gap_A_ELAT_minus_E0": c("e", v, "A", "delta_usd") - c("x0", v, "A", "delta_usd")})
    out = pd.DataFrame(out)
    for nm, df in (("ps1129_cells", cells), ("ps1129_days", pd.DataFrame(days, columns=["id", "period", "day", "usd"])), ("ps1129_kinds", pd.DataFrame(kind_rows)), ("ps1129_outcome", out)):
        G.put(nm, df, DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    show = ["id", "period", "sum_usd", "pct_margin", "delta_usd", "d_lo", "d_hi", "p_one", "p_holm", "n_trades", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd",
            "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_tail", "sharpe_day", "compound_pct", "days_pos", "days_neg"]
    print(cells[show].to_string(index=False))
    print(out.T.to_string())
    with open("/data/p42-tk832/ps1129_tables.md", "w", encoding="utf-8") as f:
        f.write(G.md(cells[show]) + "\n\n" + G.md(pd.DataFrame(kind_rows)) + "\n\n" + G.md(out) + "\n")


if __name__ == "__main__":
    main()
