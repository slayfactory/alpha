#!/usr/bin/env python3
"""TK-834 (PS-1132): the batch table, the PS-1132 outcome per variant, causes, method check. Reads engine outputs (run.sh + var.txt); seconds. Runs on srv (numpy, pandas).

  python3 eval.py [batch-root]    -> sqlite /data/p42-tk834/tk834.sqlite (ps1132_*), markdown /data/p42-tk834/ps1132_tables.md

Ids: <variant>_x<xp>[_p1]: variant r0 = R2, v1 = xc=3, v2 = xc=7, v3 = rs=1; xp 2 = ENb (main), 1 = EN, 0 = ED; _p1 = one position (reference column).
R0 at xp=0 is the ready TK-833 output (a200x200, a200x200p). A variant is compared with R0 of the same xp and p. Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026
(entry day UTC). Nothing from 01.12.2026 is read. Money: engine notional x3 (1 500 $ position), margin 500 $. Delta interval - circular block bootstrap by days,
10 000 draws, block ceil(n^(1/3)), seed 834; p = share of draws with sum <= 0 (PS-1132). Every number is "found on these data" (PS-1120).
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
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk834/batch"
R833 = "/data/p42-tk833/run"
DB = "/data/p42-tk834/tk834.sqlite"
ANA = "/data/p42-tk833/rev/tape_elat_ana.csv"
SEED = 834
XPS = {2: "ENb", 1: "EN", 0: "ED"}
VARS = ["r0", "v1", "v2", "v3"]
VNAME = {"r0": "R0 (R2)", "v1": "V1 xc=3", "v2": "V2 xc=7", "v3": "V3 rs=1"}


def vdir(vid, w):
    if vid == "r0_x0":
        return f"{R833}/{w}/a200x200"
    if vid == "r0_x0_p1":
        return f"{R833}/{w}/a200x200p"
    return f"{ROOT}/{w}/{vid}"


def boot(v, n_boot=10000, seed=SEED):
    """-> (lo, hi, p_le0, sd) of the period sum; circular block bootstrap by days, block ceil(n^(1/3)); p = share of draws with sum <= 0."""
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    return float(np.quantile(sums, 0.025)), float(np.quantile(sums, 0.975)), float((sums <= 0).mean()), float(sums.std())


def own_trades(vid, w):
    tr = pd.read_csv(f"{vdir(vid, w)}/short-trades.csv")
    tr["day"] = pd.to_datetime(tr.entry_ms + L.t0_ms(w), unit="ms").dt.date
    lo, hi = L.WIN[w][1], L.WIN[w][2]
    return tr, (tr.day >= D.fromisoformat(lo)) & (tr.day <= D.fromisoformat(hi))


def load(vid):
    fr = []
    for w in L.WIN:
        tr, m = own_trades(vid, w)
        tr = tr[m].copy()
        tr["win"] = w
        fr.append(tr)
    t = pd.concat(fr, ignore_index=True)
    t["usd"] = t.net * G.MULT
    t["period"] = t.day.map(L.period_of)
    return t[t.period.notna()].reset_index(drop=True)


def load_lots(vid):
    """One row per filled lot (lot 1 / 2): win, sym, sig_ms, lot, kind, usd; only lots of owned trades (entry day inside the window)."""
    fr = []
    for w in L.WIN:
        tr, m = own_trades(vid, w)
        own = tr[m][["sym", "sig_ms", "day"]]
        lt = pd.read_csv(f"{vdir(vid, w)}/short-lots.csv", keep_default_na=False).merge(own, on=["sym", "sig_ms"])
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


def cell(t, base_t, p):
    tp = t[t.period == p]
    s = G.daily(t.day, t.usd, p)
    m = L.metrics(pd.Series(s), tp.usd.values)
    st = tp[tp.kind == "stop"]
    r = {"period": p, "sum_usd": m["sum_usd"], "pct_margin": m["sum_pct_margin"], "n_trades": m["n_trades"], "win_n": m["win_n"], "win_avg": m["win_avg"],
         "loss_n": m["loss_n"], "loss_avg": m["loss_avg"], "stops_n": len(st), "stops_usd": float(st.usd.sum()), "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"],
         "rehigh_longest": m["rehigh_longest_d"], "rehigh_mean": m["rehigh_mean_d"], "rehigh_tail": m["rehigh_tail_d"], "sharpe_day": m["sharpe_day"],
         "compound_pct": m["compound_pct"]}
    if base_t is not None:
        sb = G.daily(base_t.day, base_t.usd, p)
        d = s - sb
        lo, hi, pv, sd = boot(d)
        mb = L.metrics(pd.Series(sb), base_t[base_t.period == p].usd.values)
        r.update({"delta_usd": float(d.sum()), "d_lo": lo, "d_hi": hi, "p_le0": pv, "d_sd": sd, "d_mdd": m["mdd_usd"] - mb["mdd_usd"],
                  "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum()), "base_sum": mb["sum_usd"]})
    return r


def method_check():
    """PS-1132 'Sverka metoda': R0 xp=0 (TK-833), R0 xp=1 vs the tape copy N200 (net_lb200) lot by lot class."""
    out = {}
    ana = pd.read_csv(ANA)
    ana = ana[ana.comp == "elat"].copy()
    ana["usd_copy"] = ana.net_lb200  # the copy of TK-833 already holds $ of the 1 500 $ position (x3)
    ana["lot"] = ana.lot + 1
    e = load_lots("r0_x1")
    k = ["win", "sym", "sig_ms", "lot"]
    j = e.merge(ana[k + ["usd_copy", "period"]], on=k, how="outer", suffixes=("", "_c"), indicator=True)
    j["period"] = j.period.fillna(j.period_c)
    rows = []
    for p in ("A", "B"):
        x = j[j.period == p]
        for lot in (1, 2):
            y = x[x.lot == lot]
            both = y[y._merge == "both"]
            rows.append({"period": p, "lot": lot, "engine_sum": float(y.usd.sum()), "copy_sum": float(y.usd_copy.sum()), "both_n": len(both),
                         "both_engine": float(both.usd.sum()), "both_copy": float(both.usd_copy.sum()), "both_absdiff": float((both.usd - both.usd_copy).abs().sum()),
                         "only_engine_n": int((y._merge == "left_only").sum()), "only_engine_usd": float(y[y._merge == "left_only"].usd.sum()),
                         "only_copy_n": int((y._merge == "right_only").sum()), "only_copy_usd": float(y[y._merge == "right_only"].usd_copy.sum())})
    out["lots"] = pd.DataFrame(rows)
    return out


def causes(vid, base_id):
    """Lots of R0 whose exit changed in the variant, split spike / move (verifier's Attack C on the ELAT composition) / no class."""
    a, b = load_lots(base_id), load_lots(vid)
    k = ["win", "sym", "sig_ms", "lot"]
    j = a.merge(b, on=k, how="outer", suffixes=("_r0", "_v"), indicator=True)
    j["period"] = j.period_r0.fillna(j.period_v)
    ana = pd.read_csv(ANA)
    ana = ana[ana.comp == "elat"].copy()
    ana["lot"] = ana.lot + 1
    ana["cls"] = np.where(ana.move, "move", "spike")
    j = j.merge(ana[k + ["cls"]], on=k, how="left")
    j["cls"] = j.cls.fillna("no class")
    rows, ends = [], []
    both = j[j._merge == "both"]
    ch = both[(both.kind_r0 != both.kind_v) | ((both.usd_r0 - both.usd_v).abs() > 1e-9)]
    for p in ("A", "B"):
        for c in ("spike", "move", "no class"):
            x = ch[(ch.period == p) & (ch.cls == c)]
            rows.append({"period": p, "class": c, "lots_changed": len(x), "usd_r0": float(x.usd_r0.sum()), "usd_variant": float(x.usd_v.sum()),
                         "stops_r0": int((x.kind_r0 == "stop").sum()), "stops_variant": int((x.kind_v == "stop").sum()),
                         "stop_usd_variant": float(x[x.kind_v == "stop"].usd_v.sum())})
            for (k0, kv), g in x.groupby(["kind_r0", "kind_v"]):
                ends.append({"period": p, "class": c, "kind_r0->variant": f"{k0}->{kv}", "n": len(g), "usd_variant": float(g.usd_v.sum()), "usd_r0": float(g.usd_r0.sum())})
        for side, lab in (("left_only", "vanished"), ("right_only", "appeared")):
            x = j[(j._merge == side) & (j.period == p)]
            u = x.usd_r0 if side == "left_only" else x.usd_v
            rows.append({"period": p, "class": lab, "lots_changed": len(x), "usd_r0": float(x.usd_r0.sum()), "usd_variant": float(x.usd_v.sum()), "stops_r0": 0, "stops_variant": 0,
                         "stop_usd_variant": float(u.sum()) if lab == "appeared" else 0.0})
    return pd.DataFrame(rows), pd.DataFrame(ends)


def holm(ps):
    """ps: dict name -> p; Holm step-down adjusted p."""
    order = sorted(ps, key=lambda k: ps[k])
    run, out = 0.0, {}
    for rank, k in enumerate(order):
        run = max(run, min(1.0, ps[k] * (len(order) - rank)))
        out[k] = run
    return out


def main():
    ids = [f"{v}_x{xp}{s}" for v in VARS for xp in XPS for s in ("", "_p1")]
    ids = [i for i in ids if i == "r0_x0" or i == "r0_x0_p1" or os.path.exists(f"{ROOT}/m01/{i}/short-trades.csv")]
    tr = {i: load(i) for i in ids}
    rows, days, kind_rows = [], [], []
    for i in ids:
        v, xp = i.split("_")[0], int(i.split("_")[1][1:])
        base = tr.get(f"r0_x{xp}" + ("_p1" if i.endswith("_p1") else "")) if v != "r0" else None
        for p in ("A", "B"):
            r = cell(tr[i], base, p)
            r.update({"id": i, "variant": VNAME[v], "regime": XPS[xp], "one_position": i.endswith("_p1")})
            rows.append(r)
            tp = tr[i][tr[i].period == p]
            for kd, g in tp.groupby("kind"):
                kind_rows.append({"id": i, "variant": VNAME[v], "regime": XPS[xp], "period": p, "kind": kd, "n": len(g), "usd": float(g.usd.sum())})
            for jx, x in enumerate(G.daily(tr[i].day, tr[i].usd, p)):
                days.append((i, p, str(G.PER_DAYS[p][jx]), float(x)))
    cells = pd.DataFrame(rows)
    # Holm over V1-V3, period A, ENb, p=3 (PS-1132)
    a = cells[(cells.regime == "ENb") & (cells.period == "A") & ~cells.one_position & (cells.variant != VNAME["r0"])]
    hh = holm({r.variant: r.p_le0 for r in a.itertuples()})
    cells["p_holm"] = cells.apply(lambda r: hh.get(r.variant, np.nan) if (r.regime == "ENb" and r.period == "A" and not r.one_position) else np.nan, axis=1)

    def g(v, xp, p, col, one=False):
        x = cells[(cells.id == f"{v}_x{xp}" + ("_p1" if one else "")) & (cells.period == p)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    out = []
    for v in VARS[1:]:
        pass_holm = hh[VNAME[v]] < 0.05
        c1 = pass_holm and g(v, 2, "B", "delta_usd") > 0 and all(g(v, xp, p, "delta_usd") > 0 for xp in (1, 0) for p in ("A", "B"))
        thr = {xp: max(0.0, 0.10 * g("r0", xp, "A", "sum_usd")) for xp in (2, 0)}
        c2 = g(v, 2, "A", "d_hi") < thr[2] and g(v, 0, "A", "d_hi") < thr[0]
        mdd = 2.49 * g(v, 2, "A", "d_sd")
        blind = mdd > abs(g("r0", 2, "A", "sum_usd"))
        res = "candidate for forward check" if c1 else ("refuted" if c2 else "not seen" + ("; check blind" if blind else ""))
        out.append({"variant": VNAME[v], "delta_A_ENb": g(v, 2, "A", "delta_usd"), "ci_A_ENb": f"[{g(v, 2, 'A', 'd_lo'):.2f}; {g(v, 2, 'A', 'd_hi'):.2f}]", "p_A_ENb": g(v, 2, "A", "p_le0"),
                    "p_holm": hh[VNAME[v]], "delta_B_ENb": g(v, 2, "B", "delta_usd"), "delta_A_EN": g(v, 1, "A", "delta_usd"), "delta_B_EN": g(v, 1, "B", "delta_usd"),
                    "delta_A_ED": g(v, 0, "A", "delta_usd"), "delta_B_ED": g(v, 0, "B", "delta_usd"), "thr_ENb": thr[2], "thr_ED": thr[0], "item1": bool(c1), "item2": bool(c2),
                    "min_visible_A_ENb": mdd, "abs_sum_R0_A_ENb": abs(g("r0", 2, "A", "sum_usd")), "outcome": res})
    out = pd.DataFrame(out)
    mc = method_check()
    cs, es = [], []
    for v in VARS[1:]:
        for xp in XPS:
            if f"{v}_x{xp}" in tr:
                c, e = causes(f"{v}_x{xp}", f"r0_x{xp}")
                c.insert(0, "regime", XPS[xp])
                c.insert(0, "variant", VNAME[v])
                e.insert(0, "regime", XPS[xp])
                e.insert(0, "variant", VNAME[v])
                cs.append(c)
                es.append(e)
    cs, es = pd.concat(cs, ignore_index=True), pd.concat(es, ignore_index=True)
    for nm, df in (("ps1132_cells", cells), ("ps1132_days", pd.DataFrame(days, columns=["id", "period", "day", "usd"])), ("ps1132_kinds", pd.DataFrame(kind_rows)),
                   ("ps1132_outcome", out), ("ps1132_method_lots", mc["lots"]), ("ps1132_causes", cs), ("ps1132_ends", es)):
        G.put(nm, df, DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    show = ["id", "period", "sum_usd", "pct_margin", "delta_usd", "d_lo", "d_hi", "p_le0", "p_holm", "n_trades", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd",
            "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_tail", "sharpe_day", "compound_pct", "days_pos", "days_neg"]
    kp = pd.DataFrame(kind_rows).pivot_table(index=["id", "period"], columns="kind", values=["n", "usd"], aggfunc="sum", fill_value=0)
    txt = ["## cells", cells[show].to_string(index=False), "## kinds", kp.to_string(), "## outcome", out.to_string(index=False), "## method check lots", mc["lots"].to_string(index=False),
           "## causes", cs.to_string(index=False), "## lot ends", es.to_string(index=False)]
    print("\n".join(txt))
    with open("/data/p42-tk834/ps1132_tables.md", "w", encoding="utf-8") as f:
        f.write("\n\n".join([G.md(cells[show]), G.md(pd.DataFrame(kind_rows)), G.md(out), G.md(mc["lots"]), G.md(cs), G.md(es)]) + "\n")


if __name__ == "__main__":
    main()
