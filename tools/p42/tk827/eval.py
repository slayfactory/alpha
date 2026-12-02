#!/usr/bin/env python3
"""TK-827 (PS-1124 + PS-1125): the batch table. Reads engine outputs of the batch (run.sh, var.txt); seconds. Runs on srv (numpy, pandas).

  python3 eval.py [batch-root]    -> sqlite tables ps1124_cells, ps1124_days, ps1124_kinds, ps1124_outcome; markdown /data/p42-tk827/ps1124_tables.md

Ids: <mode>_<variant>: mode b = engine, l = ELAT (lat=200 ew=200), x = EPESS (lat=200 ew=200 ex=10000), o = one position (p=1, engine; PS-1125 reference column);
variant v0 = R2, v1 = +rnt=100, v2 = +rns=300, v3 = +lvs=300, v4 = all three. A variant is compared with v0 of the same mode and period.
Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026 (entry day of the position, UTC). Nothing from 01.12.2026 is read. Money: engine notional x3 (1 500 $ position), margin 500 $.
Delta interval - circular block bootstrap by days, 10 000 draws, block ceil(n^(1/3)), seed 827 (PS-1124). Outcome - PS-1124 rule items 1-3, mechanically; Holm over 4 comparisons (v1-v4, engine, A) - report only.
Every number is "found on these data" (PS-1120).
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
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk827/batch"
DB = "/data/p42-tk827/tk827.sqlite"
MODES = {"b": "engine", "l": "ELAT", "x": "EPESS", "o": "one position"}
VARS = ["v0", "v1", "v2", "v3", "v4"]
VNAME = {"v0": "B0 R2", "v1": "B1 rnt=100", "v2": "B2 rns=300", "v3": "B3 lvs=300", "v4": "B4 all three"}
SEED = 827


def boot(v, n_boot=10000, seed=SEED):
    """-> (lo, hi, p_two) of the period sum; circular block bootstrap by days, block ceil(n^(1/3))."""
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    p_two = min(1.0, 2 * min(float((sums <= 0).mean()), float((sums >= 0).mean())))
    return float(np.quantile(sums, 0.025)), float(np.quantile(sums, 0.975)), p_two


def load(vid):
    fr = []
    for w, (t0, lo, hi, _) in L.WIN.items():
        p = f"{ROOT}/{w}/{vid}/short-trades.csv"
        if not os.path.exists(p):
            raise SystemExit(f"missing {p}")
        df = pd.read_csv(p)
        df["win"] = w
        df["day"] = pd.to_datetime(df.entry_ms + L.t0_ms(w), unit="ms").dt.date
        fr.append(df[(df.day >= D.fromisoformat(lo)) & (df.day <= D.fromisoformat(hi))])
    t = pd.concat(fr, ignore_index=True)
    t["usd"] = t.net * G.MULT
    t["period"] = t.day.map(L.period_of)
    return t[t.period.notna()].reset_index(drop=True)


def load_lots(vid):
    """One row per filled lot: win, sym, sig_ms, lot (1/2), kind, usd; only lots of owned trades (entry day inside the window)."""
    fr = []
    for w, (t0, lo, hi, _) in L.WIN.items():
        tr = pd.read_csv(f"{ROOT}/{w}/{vid}/short-trades.csv")
        lt = pd.read_csv(f"{ROOT}/{w}/{vid}/short-lots.csv", keep_default_na=False)
        tr["day"] = pd.to_datetime(tr.entry_ms + L.t0_ms(w), unit="ms").dt.date
        own = tr[(tr.day >= D.fromisoformat(lo)) & (tr.day <= D.fromisoformat(hi))][["sym", "sig_ms", "day"]]
        lt = lt.merge(own, on=["sym", "sig_ms"])
        a = lt[["sym", "sig_ms", "day", "kind1", "net1"]].rename(columns={"kind1": "kind", "net1": "net"})
        a["lot"] = 1
        b = lt[lt.lot2 == 1][["sym", "sig_ms", "day", "kind2", "net2"]].rename(columns={"kind2": "kind", "net2": "net"})
        b["lot"] = 2
        x = pd.concat([a, b], ignore_index=True)
        x["win"] = w
        fr.append(x)
    x = pd.concat(fr, ignore_index=True)
    x["usd"] = x.net * G.MULT
    x["period"] = x.day.map(L.period_of)
    return x[x.period.notna()].reset_index(drop=True)


def series(t, p):
    return G.daily(t.day, t.usd, p)


def cell(t, base_t, p):
    tp = t[t.period == p]
    s = series(t, p)
    m = L.metrics(pd.Series(s), tp.usd.values)
    st = tp[tp.kind == "stop"]
    r = {"period": p, "sum_usd": m["sum_usd"], "pct_margin": m["sum_pct_margin"], "n_trades": m["n_trades"],
         "win_n": m["win_n"], "win_avg": m["win_avg"], "loss_n": m["loss_n"], "loss_avg": m["loss_avg"],
         "stops_n": len(st), "stops_usd": float(st.usd.sum()),
         "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"], "rehigh_longest": m["rehigh_longest_d"],
         "rehigh_mean": m["rehigh_mean_d"], "rehigh_tail": m["rehigh_tail_d"], "sharpe_day": m["sharpe_day"], "compound_pct": m["compound_pct"]}
    if base_t is not None:
        sb = series(base_t, p)
        d = s - sb
        lo, hi, pt = boot(d)
        mb = L.metrics(pd.Series(sb), base_t[base_t.period == p].usd.values)
        r.update({"delta_usd": float(d.sum()), "d_lo": lo, "d_hi": hi, "p_two": pt, "d_mdd": m["mdd_usd"] - mb["mdd_usd"],
                  "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum())})
    return r, s


def kinds(t, p):
    tp = t[t.period == p]
    g = tp.groupby("kind").usd.agg(["size", "sum"])
    return {k: (int(v["size"]), float(v["sum"])) for k, v in g.iterrows()}


def mech_lots(vid, v0, kind):
    """Lots closed by `kind` in variant vid vs the same lots in v0: -> {period: (n, usd_variant, usd_base, n_base_trail)}."""
    a, b = load_lots(vid), load_lots(v0)
    k = ["win", "sym", "sig_ms", "lot"]
    sel = a[a.kind == kind][k + ["period", "usd"]]
    j = sel.merge(b[k + ["usd", "kind"]], on=k, how="left", suffixes=("", "_b"))
    out = {}
    for p in ("A", "B"):
        x = j[j.period == p]
        out[p] = (len(x), float(x.usd.sum()), float(x.usd_b.fillna(0).sum()), int((x.kind == "trail").sum()))
    return out


def main():
    ids = [f"{m}_{v}" for m in MODES for v in VARS if os.path.exists(f"{ROOT}/m01/{m}_{v}/short-trades.csv")]
    tr = {i: load(i) for i in ids}
    rows, days, kind_rows = [], [], []
    for i in ids:
        m, v = i.split("_")
        base = tr.get(f"{m}_v0") if v != "v0" else None
        for p in ("A", "B"):
            r, s = cell(tr[i], base, p)
            r.update({"id": i, "mode": MODES[m], "variant": VNAME[v]})
            rows.append(r)
            for k, (n, u) in kinds(tr[i], p).items():
                kind_rows.append({"id": i, "mode": MODES[m], "variant": VNAME[v], "period": p, "kind": k, "n": n, "usd": u})
            for j, x in enumerate(s):
                days.append((i, p, str(G.PER_DAYS[p][j]), float(x)))
    cells = pd.DataFrame(rows)
    # Holm over v1-v4 in engine mode, period A (report only)
    eng = cells[(cells["mode"] == "engine") & (cells.period == "A") & (cells.variant != VNAME["v0"])].copy()
    order = eng.sort_values("p_two")
    run, holm = 0.0, {}
    for rank, (ix, r) in enumerate(order.iterrows()):
        run = max(run, min(1.0, r.p_two * (len(order) - rank)))
        holm[ix] = run
    cells["p_holm"] = pd.Series(holm)
    # mechanism: lots closed by the anchor against the same lots in v0 (engine mode)
    mech = []
    for m in ("b", "l", "x"):
        for v, kind in (("v2", "rn"), ("v3", "lv"), ("v4", "rn"), ("v4", "lv")):
            if f"{m}_{v}" in tr:
                for p, (n, uv, ub, ntr) in mech_lots(f"{m}_{v}", f"{m}_v0", kind).items():
                    mech.append({"mode": MODES[m], "variant": VNAME[v], "kind": kind, "period": p, "lots": n, "usd_variant": uv, "usd_same_lots_v0": ub, "diff": uv - ub, "v0_closed_by_trail": ntr})
    mech = pd.DataFrame(mech)
    # outcome by the PS-1124 rule, mechanically (v1 mechanism from mech.py: table ps1124_mech_rnt)
    mr = None
    try:
        import sqlite3
        c = sqlite3.connect(DB)
        mr = pd.read_sql("select * from ps1124_mech_rnt", c)
        c.close()
    except Exception:
        pass

    def d(m, v, p, col="delta_usd"):
        x = cells[(cells.id == f"{m}_{v}") & (cells.period == p)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    out = []
    for v in VARS[1:]:
        harm = d("b", v, "A", "d_hi") < 0
        pos = d("b", v, "A") > 0 and d("b", v, "B") > 0 and d("l", v, "A") > 0 and d("x", v, "A") > 0
        if v == "v1":
            mm = None if mr is None else bool((mr[mr.period == "A"].diff_usd.sum() > 0) and (mr[mr.period == "B"].diff_usd.sum() > 0) or False)
            mm_txt = "needs ps1124_mech_rnt" if mr is None else f"shifted-take lots: A {mr[mr.period=='A'].diff_usd.sum():.2f} $, B {mr[mr.period=='B'].diff_usd.sum():.2f} $ (variant - v0)"
        else:
            kk = {"v2": ["rn"], "v3": ["lv"], "v4": ["rn", "lv"]}[v]
            sub = mech[(mech["mode"] == "engine") & (mech.variant == VNAME[v]) & mech.kind.isin(kk)]
            mm = bool(len(sub) and all(sub.groupby("kind")["diff"].sum() > 0))
            mm_txt = "; ".join(f"{k}: diff {x:.2f} $" for k, x in sub.groupby("kind")["diff"].sum().items())
        # sign of mechanism matched = anchor / shifted lots earned more than the same lots in v0, over A + B
        if v == "v1":
            mm = None if mr is None else bool(mr.diff_usd.sum() > 0)
        cand = bool(pos and mm)
        res = "harms on history" if harm else ("forward candidate" if cand else "not seen")
        out.append({"variant": VNAME[v], "delta_A_engine": d("b", v, "A"), "ci_A": f"[{d('b', v, 'A', 'd_lo'):.2f}; {d('b', v, 'A', 'd_hi'):.2f}]",
                    "delta_B_engine": d("b", v, "B"), "delta_A_ELAT": d("l", v, "A"), "delta_A_EPESS": d("x", v, "A"), "mechanism": mm_txt,
                    "mechanism_sign_matched": mm, "harms_item1": harm, "candidate_item2": cand, "outcome": res,
                    "p_holm_A_engine": float(cells[(cells.id == f"b_{v}") & (cells.period == "A")].p_holm.iloc[0])})
    out = pd.DataFrame(out)
    for nm, df in (("ps1124_cells", cells), ("ps1124_days", pd.DataFrame(days, columns=["id", "period", "day", "usd"])), ("ps1124_kinds", pd.DataFrame(kind_rows)),
                   ("ps1124_mech_lots", mech), ("ps1124_outcome", out)):
        G.put(nm, df, DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    show = ["id", "period", "sum_usd", "pct_margin", "delta_usd", "d_lo", "d_hi", "n_trades", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd",
            "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_tail", "sharpe_day", "compound_pct", "days_pos", "days_neg"]
    print(cells[show].to_string(index=False))
    kp = pd.DataFrame(kind_rows).pivot_table(index=["id", "period"], columns="kind", values=["n", "usd"], aggfunc="sum", fill_value=0)
    print(kp.to_string())
    print(mech.to_string(index=False))
    print(out.to_string(index=False))
    with open("/data/p42-tk827/ps1124_tables.md", "w", encoding="utf-8") as f:
        f.write(G.md(cells[show]) + "\n\n" + G.md(pd.DataFrame(kind_rows)) + "\n\n" + G.md(mech) + "\n\n" + G.md(out) + "\n")


if __name__ == "__main__":
    main()
