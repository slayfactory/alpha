#!/usr/bin/env python3
"""TK-845 step 4 (PS-1142): candidate tables of the 10 windows from the engine outputs of build_lab.sh, gate a «labels = engine» on every window, counts.
One sqlite table c_<w> per window in tk845.sqlite (row_id unique across windows: 10 000 000 x window index + row number), columns as the pilot cand_m02 plus `win`, `owned`, `warm`.
Silence rule (ruling of 03.12): for windows with days from 01.04.2026 (m04 ... n1) only row counts, no_fill counts and gate checks are printed or stored in the counts file — no sum, mean or other statistic of a label.
  /data/tk592/venv/bin/python cand_all.py [root=/data/p42-tk845] [windows ...]   -> root/build/counts.json
Money: engine notional 500 $ x 3 = 1 500 $ position. Candidate base = color=1 with sens.live/turn/window off (the pilot's route)."""
import json, sqlite3, sys, time
import numpy as np, pandas as pd

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk845"
WINS = sys.argv[2:] or ["m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc", "n1"]
B = f"{ROOT}/build"
W = {"m01": ("2025-12-12", "2026-01-01", "2026-01-31"), "m02": ("2026-01-12", "2026-02-01", "2026-02-28"), "m03": ("2026-02-09", "2026-03-01", "2026-03-31"),
     "m04": ("2026-03-12", "2026-04-01", "2026-04-30"), "m05": ("2026-04-11", "2026-05-01", "2026-05-31"), "m06": ("2026-05-12", "2026-06-01", "2026-06-30"),
     "wa": ("2026-06-17", "2026-07-01", "2026-08-25"), "wb": ("2026-07-25", "2026-08-26", "2026-09-24"), "wc": ("2026-09-01", "2026-09-25", "2026-11-13"),
     "n1": ("2026-10-25", "2026-11-14", "2026-11-24")}
MULT = 3.0
COLS = ["row_id", "win", "sym", "level", "sig_ms", "sig_day", "owned", "warm", "dist_e8", "level_px_e8", "natr_e8", "born", "end", "first_bar", "wait_min", "sig_min_hour",
        "pass_live", "pass_turn", "pass_window", "pass_zone", "base_pass", "no_fill", "rej_why", "y_usd", "y_stop", "y_entry_ms", "y_exit_ms", "kind",
        "y_usd_xp0", "y_stop_xp0", "exit_ms_xp0", "kind_xp0"]


def trades(path, t0):
    t = pd.read_csv(path)
    t["usd"] = t.net * MULT
    t["entry_day"] = pd.to_datetime(t.entry_ms + t0, unit="ms").dt.date
    return t


def keyset(path):
    s = pd.read_csv(path, usecols=["sym", "level", "sig_ms"])
    return set(zip(s.sym, s.level, s.sig_ms))


def one(wi, w):
    t_start = time.time()
    t0s, los, his = W[w]
    t0 = int(pd.Timestamp(t0s).value // 10**6)
    lo, hi = pd.Timestamp(los).date(), pd.Timestamp(his).date()
    sg = pd.read_csv(f"{B}/{w}/x2/short-sigsx.csv", usecols=["sym", "level", "sig_ms", "dist_e8", "level_px_e8", "natr_e8", "born", "end", "first_bar"])
    sg["sig_day"] = pd.to_datetime(sg.sig_ms + t0, unit="ms").dt.date
    sg["owned"] = ((sg.sig_day >= lo) & (sg.sig_day <= hi)).astype(int)
    sg["warm"] = (sg.sig_day < lo).astype(int)
    sg["sig_min_hour"] = ((sg.sig_ms // 60000) % 60).astype(int)
    sg["wait_min"] = sg.sig_ms // 60000 - sg.born
    lab2 = trades(f"{B}/{w}/x2/short-trades.csv", t0)
    lab0 = trades(f"{B}/{w}/x0/short-trades.csv", t0)
    rej = pd.read_csv(f"{B}/{w}/x2/short-entryrej.csv")
    K = ["sym", "level", "sig_ms"]
    c = sg.merge(lab2[K + ["entry_ms", "exit_ms", "kind", "usd"]], on=K, how="left")
    c = c.merge(lab0[K + ["usd", "exit_ms", "kind"]].rename(columns={"usd": "usd_xp0", "exit_ms": "exit_ms_xp0", "kind": "kind_xp0"}), on=K, how="left")
    c = c.merge(rej[K + ["why"]].rename(columns={"why": "rej_why"}), on=K, how="left")
    c["no_fill"] = c.usd.isna().astype(int)
    c["y_usd"] = c.usd.fillna(0.0)
    c["y_usd_xp0"] = c.usd_xp0.fillna(0.0)
    c["y_stop"] = (c.kind == "stop").astype(int)
    c["y_stop_xp0"] = (c.kind_xp0 == "stop").astype(int)
    c["y_exit_ms"] = c.exit_ms
    c["y_entry_ms"] = c.entry_ms
    sets = {"pass_live": keyset(f"{B}/{w}/c_live/short-sigsx.csv"), "pass_turn": keyset(f"{B}/{w}/c_turn/short-sigsx.csv"), "pass_window": keyset(f"{B}/{w}/c_win/short-sigsx.csv"),
            "pass_zone": keyset(f"{B}/{w}/x2/short-sigsx.csv"), "base_pass": keyset(f"{B}/{w}/r2free/short-sigsx.csv")}
    ck = list(zip(c.sym, c.level, c.sig_ms))
    for nm, s in sets.items():
        c[nm] = np.fromiter((k in s for k in ck), dtype=np.int8, count=len(ck))
    inter = c.pass_live & c.pass_turn & c.pass_window & c.pass_zone
    keys = set(ck)
    cnt = {"win": w, "rows": int(len(c)), "rows_owned": int(c.owned.sum()), "rows_warm": int(c.warm.sum()), "no_fill": int(c.no_fill.sum()), "no_fill_owned": int(c.no_fill[c.owned == 1].sum()),
           "base_pass_rows": int(c.base_pass.sum()), "base_pass_rows_owned": int(c.base_pass[c.owned == 1].sum()),
           "dup_keys": int(sg.duplicated(K).sum()), "flag_sets_outside_candidates": {k: int(len(s - keys)) for k, s in sets.items()},
           "base_pass_ne_intersection_of_4_flags": int((c.base_pass != inter).sum()),
           "rows_no_trade_no_entryrej": int((c.no_fill.astype(bool) & c.rej_why.isna()).sum())}
    # gate a: R2 stored trades (lat = 200) vs the labels of the same key; labels at lat = 200 from k200 when the study lat differs
    ctl = f"{B}/{w}/k200" if __import__("os").path.isdir(f"{B}/{w}/k200") else f"{B}/{w}/x2"
    r2 = trades(f"/data/p42-tk834/batch/{w}/r0_x2/short-trades.csv", t0)
    lc = trades(f"{ctl}/short-trades.csv", t0)
    g = r2.merge(lc, on=K, how="left", suffixes=("", "_lab"))
    miss = g.usd_lab.isna()
    diff = (g.usd - g.usd_lab).abs()
    own = (g.entry_day >= lo) & (g.entry_day <= hi)
    cnt["gate_a"] = {"label_lat_source": ctl.rsplit("/", 1)[1], "r2_trades": int(len(g)), "r2_trades_owned": int(own.sum()), "not_in_label_run": int(miss.sum()),
                     "mismatch_gt_0.01usd": int((diff > 0.01).sum()), "mismatch_gt_0.01usd_owned": int(((diff > 0.01) & own).sum()), "max_abs_diff_usd": float(diff.max()),
                     "entry_exit_kind_differ": int((((g.exit_ms != g.exit_ms_lab) | (g.entry_ms != g.entry_ms_lab) | (g.kind != g.kind_lab)) & ~miss).sum())}
    cnt["gate_a"]["verdict"] = "PASS" if (cnt["gate_a"]["mismatch_gt_0.01usd"] == 0 and cnt["gate_a"]["not_in_label_run"] == 0 and cnt["gate_a"]["entry_exit_kind_differ"] == 0) else "FAIL"
    cnt["engine_counters"] = json.load(open(f"{B}/{w}/x2/meta.json"))["short"]
    c["win"] = w
    c["sig_day"] = c.sig_day.astype(str)
    c = c.sort_values(["sym", "sig_ms", "level"], kind="stable").reset_index(drop=True)
    c["row_id"] = wi * 10_000_000 + np.arange(len(c))
    db = sqlite3.connect(f"{ROOT}/tk845.sqlite")
    c[COLS].to_sql(f"c_{w}", db, if_exists="replace", index=False)
    db.close()
    cnt["seconds"] = round(time.time() - t_start, 1)
    return cnt


if __name__ == "__main__":
    out = {}
    for w in WINS:
        wi = list(W).index(w)
        out[w] = one(wi, w)
        print(w, json.dumps({k: v for k, v in out[w].items() if k != "engine_counters"}), flush=True)
    json.dump(out, open(f"{B}/counts.json", "w"), indent=1)
