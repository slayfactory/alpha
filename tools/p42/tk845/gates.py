#!/usr/bin/env python3
"""TK-845 (PS-1142 step 2, pilot m02): candidate table, labels, sensor flags, gates «labels = engine» (a) and «cap simulation» (b), tables.
Runs on srv (/opt/venv/bin/python: numpy, pandas). Reads engine outputs of tools/p42/tk845/run.sh (lab1 = labels xp=2 / xp=0 + control, sens1 = one sensor on at a time + R2 sensors on).
Only window m02 (test days 01.02-28.02.2026). Money: engine notional 500 $ x 3 = 1 500 $ position (preferences p. 42).

  /opt/venv/bin/python gates.py [root=/data/p42-tk845]   -> root/tk845.sqlite (cand_m02, gate_a, gate_b, tables), root/gates.json, root/gates.txt
"""
import json
import sqlite3
import sys
import time

import numpy as np
import pandas as pd

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk845"
LAB = f"{ROOT}/lab1/m02"
SENS = f"{ROOT}/sens1/m02"
SENS0 = f"{ROOT}/sens0/m02"
CFLAG = f"{ROOT}/cflag/m02"
R2 = "/data/p42-tk834/batch/m02/r0_x2"
T0 = pd.Timestamp("2026-01-12")
T0_MS = int(T0.value // 10**6)
LO, HI = pd.Timestamp("2026-02-01").date(), pd.Timestamp("2026-02-28").date()  # owned entry days of m02 (lib822 WIN)
MULT = 3.0
OUT = {}


def trades(path):
    t = pd.read_csv(path)
    t["usd"] = t.net * MULT
    t["entry_day"] = pd.to_datetime(t.entry_ms + T0_MS, unit="ms").dt.date
    t["sig_day"] = pd.to_datetime(t.sig_ms + T0_MS, unit="ms").dt.date
    return t


def keyset(path):
    s = pd.read_csv(path, usecols=["sym", "level", "sig_ms"])
    return set(zip(s.sym, s.level, s.sig_ms))


def sim_simple(t, p=3):
    """Pre-registered cap simulation: <= p open positions, one per coin, first come by entry time. t: rows with entry_ms, exit_ms, sym, usd."""
    t = t.sort_values(["entry_ms", "sig_ms", "sym"], kind="stable")
    open_, busy, take = [], set(), []
    for i, r in zip(t.index, t.itertuples()):
        open_ = [o for o in open_ if o[0] > r.entry_ms]
        busy = {o[1] for o in open_}
        if len(open_) >= p or r.sym in busy:
            continue
        open_.append((r.exit_ms, r.sym))
        take.append(i)
    return t.loc[take]


def sim_engine_rules(t, p=3, cool_ms=300_000, m_stops=3, mm_ms=3_600_000, s_glob=4, w_ms=600_000, ww_ms=3_600_000):
    """Replica of the engine portfolio rules (tick/run.rs close_due / reject, reentry=0, busy=1) over candidate rows in signal order;
    rows without outcome (no_fill) are skipped like `rej[5]`. t: all candidate rows with sig_ms, dist_e8, sym, level, exit_ms, usd, stop, has_y."""
    t = t.sort_values(["sig_ms", "dist_e8", "sym", "level"], kind="stable")
    open_, busy, cool, cpause, streak = [], {}, {}, {}, {}
    gstops, gpause, consumed, take = [], 0, set(), []
    rej = [0] * 6
    for i, r in zip(t.index, t.itertuples()):
        tt = r.sig_ms
        while open_ and open_[0][0] <= tt:
            ex, sym, stop = open_.pop(0)
            busy[sym] = False
            cool[sym] = ex + cool_ms
            if stop:
                streak[sym] = streak.get(sym, 0) + 1
                if streak[sym] >= m_stops:
                    cpause[sym] = ex + mm_ms
                    streak[sym] = 0
                gstops.append(ex)
                gstops = [f for f in gstops if ex < f + w_ms]
                if len(gstops) >= s_glob:
                    gpause = ex + ww_ms
                    gstops = []
            else:
                streak[sym] = 0
        key = (r.sym, r.level)
        if key in consumed:
            rej[0] += 1
        elif busy.get(r.sym, False):
            rej[1] += 1
        elif tt < cool.get(r.sym, 0) or tt < cpause.get(r.sym, 0):
            rej[2] += 1
        elif tt < gpause:
            rej[3] += 1
        elif len(open_) >= p:
            rej[4] += 1
        elif not r.has_y:
            rej[5] += 1
        else:
            consumed.add(key)
            busy[r.sym] = True
            open_.append((r.exit_ms, r.sym, bool(r.stop)))
            open_.sort(key=lambda o: o[0])
            take.append(i)
    return t.loc[take], rej


def main():
    t_all = time.time()
    steps = {}
    # ---- candidate rows: every signal of the labelling run (days 20..47 from T0 = 01.02-28.02), by engine output
    sg = pd.read_csv(f"{SENS}/s_zone/short-sigsx.csv", usecols=["sym", "level", "sig_ms", "dist_e8", "level_px_e8", "natr_e8", "born", "end", "first_bar"])
    sg["sig_day"] = pd.to_datetime(sg.sig_ms + T0_MS, unit="ms").dt.date
    sg["sig_min_hour"] = ((sg.sig_ms // 60000) % 60).astype(int)  # minute of the hour (UTC): T0 is midnight UTC
    sg["wait_min"] = sg.sig_ms // 60000 - sg.born  # minutes from the level's placement to the signal (sens.window value)
    lab = {}
    lab["lab_x2"] = trades(f"{SENS}/s_zone/short-trades.csv")      # candidate base: color=1 (R2's signal tick), every other sensor off, free portfolio, xp=2
    lab["lab_x0"] = trades(f"{SENS0}/s_zone_x0/short-trades.csv")  # same, xp=0
    relaxed = trades(f"{LAB}/lab_x2/short-trades.csv")             # color=0 as well (every sensor off): used only for the route statistics
    rej = pd.read_csv(f"{SENS}/s_zone/short-entryrej.csv")
    OUT["n_signals_dumped_m02_owned_days"] = int(len(sg))
    # unique key check
    OUT["dup_keys_sym_sigms_only"] = int(sg.duplicated(["sym", "sig_ms"]).sum())
    OUT["dup_keys_sym_level_sigms"] = int(sg.duplicated(["sym", "level", "sig_ms"]).sum())
    c = sg.merge(lab["lab_x2"][["sym", "level", "sig_ms", "entry_ms", "exit_ms", "kind", "usd", "takes", "entry_px_e8"]], on=["sym", "level", "sig_ms"], how="left")
    c = c.merge(lab["lab_x0"][["sym", "level", "sig_ms", "usd", "exit_ms", "kind"]].rename(columns={"usd": "usd_xp0", "exit_ms": "exit_ms_xp0", "kind": "kind_xp0"}), on=["sym", "level", "sig_ms"], how="left")
    c = c.merge(rej[["sym", "level", "sig_ms", "why"]].rename(columns={"why": "rej_why"}), on=["sym", "level", "sig_ms"], how="left")
    c["has_y"] = c.usd.notna()
    c["no_fill"] = (~c.has_y).astype(int)
    OUT["rows_without_trade_and_without_entryrej"] = int(((~c.has_y) & c.rej_why.isna()).sum())
    c["y_usd"] = c.usd.fillna(0.0)
    c["y_usd_xp0"] = c.usd_xp0.fillna(0.0)
    c["y_stop"] = (c.kind == "stop").astype(int)
    c["y_stop_xp0"] = (c.kind_xp0 == "stop").astype(int)
    c["y_exit_ms"] = c.exit_ms
    c["y_entry_ms"] = c.entry_ms
    # ---- sensor flags by engine membership (one sensor on at a time, others off; base_pass = R2 sensors all on)
    sets = {"s_live": keyset(f"{CFLAG}/c_live/short-sigsx.csv"), "s_turn": keyset(f"{CFLAG}/c_turn/short-sigsx.csv"), "s_win": keyset(f"{CFLAG}/c_win/short-sigsx.csv"),
            "s_zone": keyset(f"{SENS}/s_zone/short-sigsx.csv"), "r2free": keyset(f"{SENS}/r2free/short-sigsx.csv")}
    ck = list(zip(c.sym, c.level, c.sig_ms))
    for v, nm in (("s_live", "pass_live"), ("s_turn", "pass_turn"), ("s_win", "pass_window"), ("s_zone", "pass_zone"), ("r2free", "base_pass")):
        c[nm] = np.fromiter((k in sets[v] for k in ck), dtype=np.int8, count=len(ck))
        OUT[f"flag_{nm}_rows"] = int(c[nm].sum())
        OUT[f"flag_{nm}_set_size_dump"] = len(sets[v])
    # the supersets: is every single-sensor set inside the relaxed set, and r2free the intersection?
    lab_keys = set(ck)
    OUT["sens_sets_not_in_candidate_rows"] = {v: int(len(sets[v] - lab_keys)) for v in sets}
    inter = c.pass_live & c.pass_turn & c.pass_window & c.pass_zone
    OUT["base_pass_vs_all4_flags"] = {"both": int(((c.base_pass == 1) & (inter == 1)).sum()), "base_only": int(((c.base_pass == 1) & (inter == 0)).sum()), "all4_only": int(((c.base_pass == 0) & (inter == 1)).sum())}
    # ---- gate a: labels = engine (R2 stored trades m02 of TK-834 vs the labels; also the control run of the production binary vs the stored run)
    r2 = trades(f"{R2}/short-trades.csv")
    ctl = trades(f"{ROOT}/lab1/m02/ctl_x2/short-trades.csv")
    g = r2.merge(lab["lab_x2"], on=["sym", "level", "sig_ms"], how="left", suffixes=("", "_lab"))
    miss = g.usd_lab.isna()
    diff = (g.usd - g.usd_lab).abs()
    same_exit = (g.exit_ms == g.exit_ms_lab) & (g.entry_ms == g.entry_ms_lab) & (g.kind == g.kind_lab)
    own = (g.entry_day >= LO) & (g.entry_day <= HI)
    ga = {
        "r2_trades_all": int(len(g)), "r2_trades_owned": int(own.sum()),
        "not_in_label_run": int(miss.sum()), "not_in_label_run_owned": int((miss & own).sum()),
        "mismatch_gt_0.01usd_all": int((diff > 0.01).sum()), "mismatch_gt_0.01usd_owned": int(((diff > 0.01) & own).sum()),
        "max_abs_diff_usd_all": float(diff.max()), "sum_abs_diff_usd_all": float(diff.sum()),
        "r2_sum_usd_owned": float(g.usd[own].sum()), "label_sum_usd_same_trades_owned": float(g.usd_lab[own].sum()),
        "entry_exit_kind_differ_all": int((~same_exit & ~miss).sum()),
        "share_mismatch_pct": float((diff > 0.01).mean() * 100),
    }
    gc = r2.merge(ctl, on=["sym", "level", "sig_ms"], how="outer", suffixes=("", "_ctl"), indicator=True)
    ga["control_binary_vs_stored_R2"] = {"stored": int(len(r2)), "control": int(len(ctl)), "only_stored": int((gc._merge == "left_only").sum()), "only_control": int((gc._merge == "right_only").sum()),
                                         "max_abs_diff_usd": float((gc.usd - gc.usd_ctl).abs().max()), "sum_usd_stored": float(r2.usd.sum()), "sum_usd_control": float(ctl.usd.sum())}
    # labels of the same key under R2 sensors on (r2free) vs the relaxed run: a label must not depend on the gates
    rf = trades(f"{SENS}/r2free/short-trades.csv")
    gr = rf.merge(lab["lab_x2"], on=["sym", "level", "sig_ms"], how="left", suffixes=("", "_lab"))
    ga["r2free_vs_relaxed_labels"] = {"r2free_trades": int(len(rf)), "not_in_relaxed": int(gr.usd_lab.isna().sum()), "max_abs_diff_usd": float((gr.usd - gr.usd_lab).abs().max()), "n_diff_gt_0.01": int(((gr.usd - gr.usd_lab).abs() > 0.01).sum())}
    ga["verdict"] = "PASS" if (ga["mismatch_gt_0.01usd_all"] == 0 and ga["not_in_label_run"] == 0) else "FAIL"
    OUT["gate_a"] = ga
    # route statistic: coverage of R2's own signals by the candidate base with color=0 (every sensor off) vs color=1 (the base used)
    k_relaxed = keyset(f"{LAB}/lab_x2/short-sigsx.csv")
    k_r2f = sets["r2free"]
    OUT["route_color"] = {"rows_color0_all_off": len(k_relaxed), "rows_color1_base": len(sets["s_zone"]), "r2_signals_dumped_days": len(k_r2f),
                          "r2_signals_in_color0_rows": len(k_r2f & k_relaxed), "r2_signals_in_color1_rows": len(k_r2f & sets["s_zone"]),
                          "r2_trades_all_found_in_color0_labels": int(sum(k in set(zip(relaxed.sym, relaxed.level, relaxed.sig_ms)) for k in zip(r2.sym, r2.level, r2.sig_ms))), "r2_trades_all": int(len(r2))}
    # R2 trades inside the candidate rows (dumped days) and base_pass membership of R2's own trades
    key_r2 = set(zip(r2.sym, r2.level, r2.sig_ms))
    in_c = c[[k in key_r2 for k in ck]]
    OUT["r2_trades_in_dumped_candidates"] = {"r2_trades_owned": int(own.sum()), "found_in_candidate_rows": int(len(in_c)), "of_them_base_pass": int(in_c.base_pass.sum())}
    steps["labels_and_flags_s"] = time.time() - t_all
    # ---- gate b: cap simulations over the isolated labels of R2's own candidates (base_pass = 1), owned days
    own_c = c[(c.sig_day >= LO) & (c.sig_day <= HI)]
    bp = own_c[own_c.base_pass == 1]
    bt = bp[bp.has_y].copy()
    bt["exit_ms"] = bt.exit_ms.astype("int64")
    bt["entry_ms"] = bt.entry_ms.astype("int64")
    bt["usd"] = bt.y_usd
    bt["entry_day"] = pd.to_datetime(bt.entry_ms + T0_MS, unit="ms").dt.date
    r2_sum = float(r2.usd[(r2.entry_day >= LO) & (r2.entry_day <= HI)].sum())
    s1 = sim_simple(bt)
    s1o = s1[(s1.entry_day >= LO) & (s1.entry_day <= HI)]
    bp2 = bp.copy()
    bp2["usd"] = bp2.y_usd
    bp2["stop"] = bp2.y_stop
    bp2["exit_ms"] = bp2.exit_ms.fillna(0).astype("int64")
    s2, rej2 = sim_engine_rules(bp2)
    s2["entry_day"] = pd.to_datetime(s2.entry_ms + T0_MS, unit="ms").dt.date
    s2o = s2[(s2.entry_day >= LO) & (s2.entry_day <= HI)]
    # engine-rule replica over the candidates of all days (a trade's state before 01.02 matters): rebuild from the r2free run (all days)
    gb = {
        "r2_sum_usd_owned": r2_sum, "r2_trades_owned": int(((r2.entry_day >= LO) & (r2.entry_day <= HI)).sum()),
        "base_pass_rows_owned_days": int(len(bp)), "base_pass_rows_with_trade": int(len(bt)),
        "simple_cap_sim": {"trades": int(len(s1o)), "sum_usd": float(s1o.usd.sum()), "gap_usd": float(s1o.usd.sum() - r2_sum), "gap_pct": float((s1o.usd.sum() - r2_sum) / abs(r2_sum) * 100) if r2_sum else None,
                           "trades_in_common_with_R2": int(len(set(zip(s1o.sym, s1o.level, s1o.sig_ms)) & key_r2))},
        "engine_rule_replica_owned_days_only_rows": {"trades": int(len(s2o)), "sum_usd": float(s2o.usd.sum()), "gap_usd": float(s2o.usd.sum() - r2_sum), "gap_pct": float((s2o.usd.sum() - r2_sum) / abs(r2_sum) * 100) if r2_sum else None,
                                                     "rej_[consumed,busy,pause,gpause,cap,no_outcome]": rej2,
                                                     "trades_in_common_with_R2": int(len(set(zip(s2o.sym, s2o.level, s2o.sig_ms)) & key_r2))},
    }
    gb["verdict_simple"] = "PASS" if gb["simple_cap_sim"]["gap_pct"] is not None and abs(gb["simple_cap_sim"]["gap_pct"]) <= 1.0 else "FAIL (gap printed as the bias)"
    OUT["gate_b"] = gb
    steps["gate_b_s"] = time.time() - t_all - steps["labels_and_flags_s"]
    # ---- tables
    def cnt(df):
        return {"rows": int(len(df)), "no_fill": int(df.no_fill.sum()), "traded": int(df.has_y.sum()), "stops": int(df.y_stop.sum()), "stops_xp0": int(df.y_stop_xp0.sum()),
                "sum_usd_xp2": float(df.y_usd.sum()), "sum_usd_xp0": float(df.y_usd_xp0.sum())}
    own_c = own_c.copy()
    own_c["month"] = pd.to_datetime(own_c.sig_ms + T0_MS, unit="ms").dt.strftime("%Y-%m")
    tb = {"candidates_m02": cnt(own_c), "base_pass_m02": cnt(own_c[own_c.base_pass == 1])}
    for nm in ("pass_live", "pass_turn", "pass_window", "pass_zone"):
        tb[f"{nm}_m02"] = cnt(own_c[own_c[nm] == 1])
    tb["no_fill_causes_all_days"] = {k: int(v) for k, v in rej.why.value_counts().items()}
    tb["no_fill_causes_owned_days"] = {k: int(v) for k, v in own_c.rej_why.value_counts().items()}
    tb["no_fill_share_pct_owned"] = float(own_c.no_fill.mean() * 100)
    tb["no_fill_share_pct_base_pass_owned"] = float(own_c[own_c.base_pass == 1].no_fill.mean() * 100)
    h = (own_c.y_exit_ms - own_c.sig_ms)[own_c.has_y]
    qs = [0.5, 0.99, 0.999]
    tb["label_horizon_exit_minus_signal_xp2_min"] = {"p50": float(h.quantile(0.5) / 60000), "p99": float(h.quantile(0.99) / 60000), "p99.9": float(h.quantile(0.999) / 60000), "max": float(h.max() / 60000), "n": int(len(h))}
    h0 = (own_c.exit_ms_xp0 - own_c.sig_ms)[own_c.usd_xp0.notna()]
    tb["label_horizon_exit_minus_signal_xp0_min"] = {"p50": float(h0.quantile(0.5) / 60000), "p99": float(h0.quantile(0.99) / 60000), "p99.9": float(h0.quantile(0.999) / 60000), "max": float(h0.max() / 60000)}
    tb["stop_exit_loss_usd_xp2_owned"] = {"n": int(own_c.y_stop.sum()), "mean": float(own_c.y_usd[own_c.y_stop == 1].mean()), "min": float(own_c.y_usd[own_c.y_stop == 1].min())}
    tb["rows_per_coin_owned_median_max"] = [float(own_c.groupby("sym").size().median()), int(own_c.groupby("sym").size().max())]
    tb["rows_per_level_owned_median_p99_max"] = [float(own_c.groupby(["sym", "level"]).size().median()), float(own_c.groupby(["sym", "level"]).size().quantile(0.99)), int(own_c.groupby(["sym", "level"]).size().max())]
    tb["signal_minute_of_hour_G_0_6_share_pct_owned"] = float((own_c.sig_min_hour < 6).mean() * 100)
    OUT["tables"] = tb
    # whole-run engine counters (all days)
    OUT["engine_counters"] = {v: json.load(open(f"{LAB}/{v}/meta.json"))["short"] for v in ("lab_x2", "lab_x0", "ctl_x2")}
    OUT["engine_counters"]["r2free"] = json.load(open(f"{SENS}/r2free/meta.json"))["short"]
    OUT["engine_counters"]["s_zone"] = json.load(open(f"{SENS}/s_zone/meta.json"))["short"]
    for v in ("c_live", "c_turn", "c_win"):
        OUT["engine_counters"][v] = json.load(open(f"{CFLAG}/{v}/meta.json"))["short"]
    for v in ("s_live", "s_turn", "s_win"):
        OUT["engine_counters"][v + "_color0"] = json.load(open(f"{SENS}/{v}/meta.json"))["short"]
    # ---- sqlite (В-179)
    cols = ["sym", "level", "sig_ms", "sig_day", "dist_e8", "level_px_e8", "natr_e8", "born", "end", "first_bar", "wait_min", "sig_min_hour", "pass_live", "pass_turn", "pass_window", "pass_zone", "base_pass",
            "no_fill", "rej_why", "y_usd", "y_stop", "y_entry_ms", "y_exit_ms", "kind", "y_usd_xp0", "y_stop_xp0", "exit_ms_xp0", "kind_xp0"]
    out = c[cols].copy()
    out["sig_day"] = out.sig_day.astype(str)
    out.insert(0, "row_id", np.arange(len(out)))
    db = sqlite3.connect(f"{ROOT}/tk845.sqlite")
    out.to_sql("cand_m02", db, if_exists="replace", index=False)
    pd.DataFrame([{"gate": k, "value": json.dumps(v, ensure_ascii=False)} for k, v in OUT.items()]).to_sql("gates", db, if_exists="replace", index=False)
    db.close()
    steps["total_s"] = time.time() - t_all
    OUT["steps_s"] = steps
    json.dump(OUT, open(f"{ROOT}/gates.json", "w"), ensure_ascii=False, indent=1, default=str)
    print(json.dumps(OUT, ensure_ascii=False, indent=1, default=str))


if __name__ == "__main__":
    main()
