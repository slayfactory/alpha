#!/usr/bin/env python3
"""TK-842 (PS-1137): the five strengthening keys against R2 in the exit-price corridor; outcome per variant, R2 range, horizon, causes, concentration.
Reads engine outputs (run.sh + var.txt); seconds. Runs on srv (numpy, pandas). Adapted from tools/p42/tk834/eval.py (seed 842).

  python3 eval.py [batch-root]   -> sqlite /data/p42-tk842/tk842.sqlite (ps1137_*), markdown /data/p42-tk842/ps1137_tables.md

Ids: <variant>_x<xp>[_p1]: variant r0 = R2, w1 = rs=15 (K1), w2 = e=0.2 (K2), w3 = rnt=100, w4 = rns=300, w5 = lvs=300; xp 2 = ENb (bottom of the corridor, main),
xp 0 = ED (top); _p1 = one position (reference column, p. 44). R0 is taken, not recomputed: xp=2 - TK-834 batch (r0_x2, r0_x2_p1), xp=0 - TK-833 run
(a200x200, a200x200p); the new binary reproduces it byte for byte (guard equiv, card section «Сверка метода»). A variant is compared with R0 of the same xp and p.
Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026 (entry day UTC). Nothing from 01.12.2026 is read. Money: engine notional x3 (1 500 $ position), margin 500 $.
Delta interval - circular block bootstrap by days, 10 000 draws, block ceil(n^(1/3)), seed 842; p = share of draws with sum <= 0 (and >= 0 for W3-W5).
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
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk842/batch"
R834 = "/data/p42-tk834/batch"
R833 = "/data/p42-tk833/run"
DB = "/data/p42-tk842/tk842.sqlite"
MD = "/data/p42-tk842/ps1137_tables.md"
SEED = 842
XPS = {2: "ENb", 0: "ED"}
VARS = ["r0", "w1", "w2", "w3", "w4", "w5"]
VNAME = {"r0": "R0 (R2)", "w1": "W1 rs=15", "w2": "W2 e=0.2", "w3": "W3 rnt=100", "w4": "W4 rns=300", "w5": "W5 lvs=300"}
PRED = {"w1": "+", "w2": "+", "w3": "-", "w4": "-", "w5": "-"}  # PS-1137 prediction by mechanism: sign of the delta
Z5, Z25, Z80 = 1.645, 1.960, 0.842


def vdir(vid, w):
    if vid == "r0_x2" or vid == "r0_x2_p1":
        return f"{R834}/{w}/{vid}"
    if vid == "r0_x0":
        return f"{R833}/{w}/a200x200"
    if vid == "r0_x0_p1":
        return f"{R833}/{w}/a200x200p"
    return f"{ROOT}/{w}/{vid}"


def boot(v, n_boot=10000, seed=SEED):
    """-> (lo, hi, p_le0, p_ge0, sd) of the period sum; circular block bootstrap by days, block ceil(n^(1/3))."""
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    return float(np.quantile(sums, 0.025)), float(np.quantile(sums, 0.975)), float((sums <= 0).mean()), float((sums >= 0).mean()), float(sums.std())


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
    rr = abs(m["win_avg"] / m["loss_avg"]) if m["loss_avg"] else float("nan")
    r = {"period": p, "sum_usd": m["sum_usd"], "pct_margin": m["sum_pct_margin"], "n_trades": m["n_trades"], "win_n": m["win_n"], "win_avg": m["win_avg"],
         "loss_n": m["loss_n"], "loss_avg": m["loss_avg"], "rr": rr, "stops_n": len(st), "stops_usd": float(st.usd.sum()),
         "loss_per_stop": float(st.usd.sum() / len(st)) if len(st) else 0.0, "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"],
         "rehigh_longest": m["rehigh_longest_d"], "rehigh_mean": m["rehigh_mean_d"], "rehigh_p90": m["rehigh_p90_d"], "rehigh_tail": m["rehigh_tail_d"],
         "sharpe_day": m["sharpe_day"], "compound_pct": m["compound_pct"]}
    if base_t is not None:
        sb = G.daily(base_t.day, base_t.usd, p)
        d = s - sb
        lo, hi, pv, pg, sd = boot(d)
        mb = L.metrics(pd.Series(sb), base_t[base_t.period == p].usd.values)
        r.update({"delta_usd": float(d.sum()), "d_lo": lo, "d_hi": hi, "p_le0": pv, "p_ge0": pg, "d_sd": sd, "d_mdd": m["mdd_usd"] - mb["mdd_usd"],
                  "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum()), "base_sum": mb["sum_usd"]})
    return r


def holm(ps):
    """ps: dict name -> p; Holm step-down adjusted p."""
    order = sorted(ps, key=lambda k: ps[k])
    run, out = 0.0, {}
    for rank, k in enumerate(order):
        run = max(run, min(1.0, ps[k] * (len(order) - rank)))
        out[k] = run
    return out


def conc(vt, bt, p):
    """Concentration of the delta (variant - R0) in period p: by trade, by coin, by day. Direction = the sign of the sum."""
    k = ["win", "sym", "sig_ms"]
    a = bt[bt.period == p][k + ["day", "usd"]].rename(columns={"usd": "u0", "day": "d0"})
    b = vt[vt.period == p][k + ["day", "usd"]].rename(columns={"usd": "u1", "day": "d1"})
    j = a.merge(b, on=k, how="outer")
    j["u0"], j["u1"] = j.u0.fillna(0.0), j.u1.fillna(0.0)
    j["day"] = j.d1.fillna(j.d0)
    j["du"] = j.u1 - j.u0
    tot = float(j.du.sum())
    asc = tot < 0
    srt = j.sort_values("du", ascending=asc)
    top = srt.head(3)
    bys = j.groupby("sym").du.sum().sort_values(ascending=asc)
    byd = j.groupby("day").du.sum().sort_values(ascending=asc)
    return {"delta": tot, "n_changed": int((j.du.abs() > 1e-9).sum()), "top_trade": f"{top.iloc[0].sym} {top.iloc[0].du:+.2f}" if len(top) else "", "wo_top1": tot - float(top.du.head(1).sum()),
            "wo_top3": tot - float(top.du.sum()), "top_sym": f"{bys.index[0]} {bys.iloc[0]:+.2f}" if len(bys) else "", "wo_sym": tot - float(bys.iloc[:1].sum()),
            "top_day": f"{byd.index[0]} {byd.iloc[0]:+.2f}" if len(byd) else "", "wo_day": tot - float(byd.iloc[:1].sum()), "days_changed": int((byd.abs() > 1e-9).sum())}


def causes(vid, base_id, vt, bt):
    """Trade-level and lot-level changes of V against R0 (same mode, p=3): kind transitions, vanished / appeared, best and worst trades."""
    k = ["win", "sym", "sig_ms"]
    j = bt.merge(vt, on=k, how="outer", suffixes=("_r0", "_v"), indicator=True)
    j["period"] = j.period_r0.fillna(j.period_v)
    both = j[j._merge == "both"].copy()
    both["dly"] = both.exit_ms_v - both.exit_ms_r0
    both["dusd"] = both.usd_v - both.usd_r0
    ch = both[(both.kind_r0 != both.kind_v) | (both.dusd.abs() > 1e-9) | (both.dly.abs() > 0)]
    tr_rows, top_rows = [], []
    for p in ("A", "B"):
        x = ch[ch.period == p]
        for (k0, kv), g in x.groupby(["kind_r0", "kind_v"]):
            tr_rows.append({"period": p, "kind_r0->variant": f"{k0}->{kv}", "n": len(g), "usd_r0": float(g.usd_r0.sum()), "usd_variant": float(g.usd_v.sum()), "delta": float(g.dusd.sum()),
                            "delay_med_ms": float(g.dly.median()), "delay_p90_ms": float(g.dly.quantile(0.9))})
        for side, lab in (("left_only", "vanished"), ("right_only", "appeared")):
            y = j[(j._merge == side) & (j.period == p)]
            u0, u1 = float(y.usd_r0.sum()), float(y.usd_v.sum())
            tr_rows.append({"period": p, "kind_r0->variant": lab, "n": len(y), "usd_r0": u0, "usd_variant": u1, "delta": u1 - u0, "delay_med_ms": float("nan"), "delay_p90_ms": float("nan")})
        w = x.sort_values("dusd")
        for tag, h in (("worst", w.head(3)), ("best", w.tail(3).iloc[::-1])):
            for r in h.itertuples():
                top_rows.append({"period": p, "rank": tag, "win": r.win, "sym": r.sym, "kinds": f"{r.kind_r0}->{r.kind_v}", "delta": float(r.dusd), "delay_ms": float(r.dly)})
    a, b = load_lots(base_id), load_lots(vid)
    kk = k + ["lot"]
    jl = a.merge(b, on=kk, how="outer", suffixes=("_r0", "_v"), indicator=True)
    jl["period"] = jl.period_r0.fillna(jl.period_v)
    bl = jl[jl._merge == "both"]
    cl = bl[(bl.kind_r0 != bl.kind_v) | ((bl.usd_r0 - bl.usd_v).abs() > 1e-9)]
    lot_rows = []
    for p in ("A", "B"):
        x = cl[cl.period == p]
        for (k0, kv), g in x.groupby(["kind_r0", "kind_v"]):
            lot_rows.append({"period": p, "kind_r0->variant": f"{k0}->{kv}", "n": len(g), "usd_r0": float(g.usd_r0.sum()), "usd_variant": float(g.usd_v.sum()), "delta": float((g.usd_v - g.usd_r0).sum())})
        for side, lab in (("left_only", "vanished"), ("right_only", "appeared")):
            y = jl[(jl._merge == side) & (jl.period == p)]
            lot_rows.append({"period": p, "kind_r0->variant": lab, "n": len(y), "usd_r0": float(y.usd_r0.sum()), "usd_variant": float(y.usd_v.sum()), "delta": float(y.usd_v.sum() - y.usd_r0.sum())})
    return pd.DataFrame(tr_rows), pd.DataFrame(lot_rows), pd.DataFrame(top_rows)


def main():
    ids = [f"r0_x{xp}{s}" for xp in XPS for s in ("", "_p1")] + [f"{v}_x{xp}{s}" for v in VARS[1:] for xp in XPS for s in ("", "_p1")]
    tr = {i: load(i) for i in ids}
    rows, days, kind_rows, conc_rows = [], [], [], []
    for i in ids:
        v, xp = i.split("_")[0], int(i.split("_")[1][1:])
        one = i.endswith("_p1")
        bid = f"r0_x{xp}" + ("_p1" if one else "")
        base = tr[bid] if v != "r0" else None
        for p in ("A", "B"):
            r = cell(tr[i], base, p)
            r.update({"id": i, "variant": VNAME[v], "regime": XPS[xp], "one_position": one})
            rows.append(r)
            tp = tr[i][tr[i].period == p]
            for kd, g in tp.groupby("kind"):
                kind_rows.append({"id": i, "variant": VNAME[v], "regime": XPS[xp], "one_position": one, "period": p, "kind": kd, "n": len(g), "usd": float(g.usd.sum())})
            for jx, x in enumerate(G.daily(tr[i].day, tr[i].usd, p)):
                days.append((i, p, str(G.PER_DAYS[p][jx]), float(x)))
            if base is not None:
                c = conc(tr[i], base, p)
                c.update({"id": i, "variant": VNAME[v], "regime": XPS[xp], "one_position": one, "period": p})
                conc_rows.append(c)
    cells = pd.DataFrame(rows)
    # Holm over W1-W5, period A, ENb, p=3 (PS-1137)
    a = cells[(cells.regime == "ENb") & (cells.period == "A") & ~cells.one_position & (cells.variant != VNAME["r0"])]
    hh = holm({r.variant: r.p_le0 for r in a.itertuples()})
    cells["p_holm"] = cells.apply(lambda r: hh.get(r.variant, np.nan) if (r.regime == "ENb" and r.period == "A" and not r.one_position) else np.nan, axis=1)

    def g(v, xp, p, col, one=False):
        x = cells[(cells.id == f"{v}_x{xp}" + ("_p1" if one else "")) & (cells.period == p)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    out = []
    for v in VARS[1:]:
        c1 = hh[VNAME[v]] < 0.05 and g(v, 2, "B", "delta_usd") > 0 and all(g(v, 0, p, "delta_usd") > 0 for p in ("A", "B"))
        thr = {xp: (0.10 * g("r0", xp, "A", "sum_usd") if g("r0", xp, "A", "sum_usd") > 0 else 0.0) for xp in (2, 0)}
        c2 = g(v, 2, "A", "d_hi") < thr[2] and g(v, 0, "A", "d_hi") < thr[0]
        mv = {xp: 2.49 * g(v, xp, "A", "d_sd") for xp in (2, 0)}
        blind = [XPS[xp] for xp in (2, 0) if mv[xp] > abs(g("r0", xp, "A", "sum_usd"))]
        res = "candidate for the forward check" if c1 else ("refuted" if c2 else "not seen" + (f"; check blind ({', '.join(blind)})" if blind else ""))
        dA, lo, hi = g(v, 2, "A", "delta_usd"), g(v, 2, "A", "d_lo"), g(v, 2, "A", "d_hi")
        if PRED[v] == "+":
            pred = "prediction refuted (delta < 0, interval below 0)" if dA < 0 and hi < 0 else "prediction not refuted"
        else:
            pred = "prediction refuted (delta > 0, interval above 0)" if dA > 0 and lo > 0 else "prediction not refuted"
        out.append({"variant": VNAME[v], "predicted": PRED[v], "delta_A_ENb": dA, "ci_A_ENb": f"[{lo:.2f}; {hi:.2f}]", "p_A_ENb": g(v, 2, "A", "p_le0"), "p_ge0_A_ENb": g(v, 2, "A", "p_ge0"),
                    "p_holm": hh[VNAME[v]], "delta_B_ENb": g(v, 2, "B", "delta_usd"), "delta_A_ED": g(v, 0, "A", "delta_usd"), "ci_A_ED": f"[{g(v, 0, 'A', 'd_lo'):.2f}; {g(v, 0, 'A', 'd_hi'):.2f}]",
                    "delta_B_ED": g(v, 0, "B", "delta_usd"), "thr_ENb": thr[2], "thr_ED": thr[0], "item1": bool(c1), "item2": bool(c2), "min_visible_A_ENb": mv[2], "abs_sum_R0_A_ENb": abs(g("r0", 2, "A", "sum_usd")),
                    "min_visible_A_ED": mv[0], "abs_sum_R0_A_ED": abs(g("r0", 0, "A", "sum_usd")), "pred_check": pred, "outcome": res})
    out = pd.DataFrame(out)
    # sign matrix: delta by mode x p x period
    sg = []
    for v in VARS[1:]:
        r = {"variant": VNAME[v]}
        for xp in (2, 0):
            for one in (False, True):
                for p in ("A", "B"):
                    r[f"{XPS[xp]}_p{1 if one else 3}_{p}"] = g(v, xp, p, "delta_usd", one)
        sg.append(r)
    sg = pd.DataFrame(sg)
    # forward horizon (form of PS-1121): daily delta over 01.01-24.11 (A + B, 328 days), p=3
    hz = []
    for v in VARS[1:]:
        for xp in (2, 0):
            d = np.concatenate([G.daily(tr[f"{v}_x{xp}"].day, tr[f"{v}_x{xp}"].usd, p) - G.daily(tr[f"r0_x{xp}"].day, tr[f"r0_x{xp}"].usd, p) for p in ("A", "B")])
            n = len(d)
            _, _, _, _, sd = boot(d)
            mu, sig = float(d.mean()), sd / math.sqrt(n)
            row = {"variant": VNAME[v], "regime": XPS[xp], "days": n, "delta_sum": float(d.sum()), "delta_day": mu, "noise_day_block": sig, "noise_day_plain": float(d.std(ddof=1))}
            for tag, z in (("a05", Z5), ("holm2", Z25)):
                row[f"n80_{tag}"] = float(((z + Z80) * sig / abs(mu)) ** 2) if abs(mu) > 1e-9 else float("inf")
                for h in (60, 120):
                    row[f"mde_{h}d_{tag}"] = float((z + Z80) * sig / math.sqrt(h))
            hz.append(row)
    hz = pd.DataFrame(hz)
    # causes (p. 43): variants with |delta A ENb| > sigma of the delta; ENb, p=3
    cs_tr, cs_lot, cs_top, flagged = [], [], [], []
    for v in VARS[1:]:
        if abs(g(v, 2, "A", "delta_usd")) > g(v, 2, "A", "d_sd"):
            flagged.append(VNAME[v])
            t, lt, tp_ = causes(f"{v}_x2", "r0_x2", tr[f"{v}_x2"], tr["r0_x2"])
            for df in (t, lt, tp_):
                df.insert(0, "variant", VNAME[v])
            cs_tr.append(t)
            cs_lot.append(lt)
            cs_top.append(tp_)
    cs_tr = pd.concat(cs_tr, ignore_index=True) if cs_tr else pd.DataFrame()
    cs_lot = pd.concat(cs_lot, ignore_index=True) if cs_lot else pd.DataFrame()
    cs_top = pd.concat(cs_top, ignore_index=True) if cs_top else pd.DataFrame()
    conc_df = pd.DataFrame(conc_rows)
    kinds = pd.DataFrame(kind_rows)
    for nm, df in (("ps1137_cells", cells), ("ps1137_days", pd.DataFrame(days, columns=["id", "period", "day", "usd"])), ("ps1137_kinds", kinds), ("ps1137_outcome", out), ("ps1137_signs", sg),
                   ("ps1137_horizon", hz), ("ps1137_conc", conc_df), ("ps1137_causes_trades", cs_tr), ("ps1137_causes_lots", cs_lot), ("ps1137_causes_top", cs_top)):
        G.put(nm, df, DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    show = ["id", "period", "sum_usd", "pct_margin", "delta_usd", "d_lo", "d_hi", "p_le0", "p_ge0", "p_holm", "n_trades", "win_n", "win_avg", "loss_n", "loss_avg", "rr", "stops_n", "stops_usd",
            "loss_per_stop", "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_p90", "rehigh_tail", "sharpe_day", "compound_pct", "days_pos", "days_neg"]
    kp = kinds.pivot_table(index=["id", "period"], columns="kind", values=["n", "usd"], aggfunc="sum", fill_value=0)
    txt = ["## cells", cells[show].to_string(index=False), "## kinds", kp.to_string(), "## outcome", out.T.to_string(), "## signs", sg.to_string(index=False), "## horizon", hz.to_string(index=False),
           "## concentration", conc_df.to_string(index=False), f"## flagged for causes: {flagged}", "## causes trades", cs_tr.to_string(index=False), "## causes lots", cs_lot.to_string(index=False),
           "## causes top", cs_top.to_string(index=False)]
    print("\n".join(txt))
    with open(MD, "w", encoding="utf-8") as f:
        f.write("\n\n".join([G.md(cells[show]), G.md(kinds), G.md(out), G.md(sg), G.md(hz), G.md(conc_df), G.md(cs_tr), G.md(cs_lot), G.md(cs_top)]) + "\n")


if __name__ == "__main__":
    main()
