"""TK-817 v2: whole-period (01.01-29.11, + 30.11 = 0 trades) table of R2 trades, x3 = 1 500 $ position, at-entry facts and structure columns (past only).
srv, pandas. Sources: tk815 dev/conf R2 dirs (= out-fix1 byte for byte, with detail jsonl); features: tk817 feat.csv (+ feat_n2.csv for the 5 forward trades).
  python3 v2_table.py  ->  /data/p42-tk817/v2/table.csv"""
import csv, json, datetime as dt, os
import numpy as np, pandas as pd

K = 3.0
DAY_MS = 86_400_000
OUT = "/data/p42-tk817/v2"
WIN = {  # window: (T0, dir, first day, last day)
    "m01": ("2025-12-12", "dev", "2026-01-01", "2026-01-31"), "m02": ("2026-01-12", "dev", "2026-02-01", "2026-02-28"),
    "m03": ("2026-02-09", "dev", "2026-03-01", "2026-03-31"), "m04": ("2026-03-12", "dev", "2026-04-01", "2026-04-30"),
    "m05": ("2026-04-11", "dev", "2026-05-01", "2026-05-31"), "m06": ("2026-05-12", "dev", "2026-06-01", "2026-06-30"),
    "wa": ("2026-06-17", "conf", "2026-07-01", "2026-08-25"), "wb": ("2026-07-25", "conf", "2026-08-26", "2026-09-24"),
    "wc": ("2026-09-01", "conf", "2026-09-25", "2026-11-13"), "n1": ("2026-10-25", "conf", "2026-11-14", "2026-11-24"),
    "n2": ("2026-11-05", "conf", "2026-11-25", "2026-11-30"),
}
rows = []
for w, (t0, d, lo, hi) in WIN.items():
    base = f"/data/p42-tk815/{d}/{w}/R2"
    d0 = dt.date.fromisoformat(t0)
    lots = {}
    for r in csv.DictReader(open(f"{base}/short-lots.csv")):
        lots[(r["sym"], r["level"], r["sig_ms"])] = r
    for line in open(f"{base}/short-detail.jsonl"):
        j = json.loads(line)
        day = d0 + dt.timedelta(days=j["entry_ms"] // DAY_MS)
        if not (dt.date.fromisoformat(lo) <= day <= dt.date.fromisoformat(hi)):
            continue
        lt = lots.get((j["sym"], str(j["level"]), str(j["sig_ms"])))
        l2 = bool(lt and lt["lot2"] not in ("0", ""))
        mem = j.get("members", [])
        S = (d0 - dt.date(1970, 1, 1)).days * DAY_MS + j["sig_ms"]
        rows.append(dict(win=w, sym=j["sym"], level=j["level"], sig_ms=j["sig_ms"], entry_ms=j["entry_ms"], exit_ms=j["exit_ms"],
                         abs_sig=S, abs_entry=(d0 - dt.date(1970, 1, 1)).days * DAY_MS + j["entry_ms"],
                         abs_exit=(d0 - dt.date(1970, 1, 1)).days * DAY_MS + j["exit_ms"], day=str(day), kind=j["kind"], takes=j["takes"],
                         net=j["net"] * K, fees=j["fees"] * K, gross=j["gross"] * K, hold_min=(j["exit_ms"] - j["entry_ms"]) / 60000,
                         lot2=l2, net2=float(lt["net2"]) * K if l2 else 0.0,
                         lvl_e_bp=(j["entry_px_e8"] / j["level_px_e8"] - 1) * 1e4, lvpx=j["level_px_e8"], natr_bp=j["natr_e8"] / 1e4, zone_bp=j["dist_e8"] / 1e4,
                         n_piv=len(mem), age_born_min=j["sig_min"] - j["born"], first_bar=j["first_bar"], sig_min_of_day=(S // 60000) % 1440))
t = pd.DataFrame(rows).sort_values("abs_entry").reset_index(drop=True)
t["grp"] = np.where(t.kind == "stop", "stop", np.where(t.net > 0, "win", "small"))
t["month"] = t.day.str[:7]
t["dow"] = pd.to_datetime(t.day).dt.dayofweek
t["hour"] = (t.abs_sig // 3_600_000) % 24
# features from feat.csv (+ n2)
f = pd.read_csv("/data/p42-tk817/feat.csv")
if os.path.exists(f"{OUT}/feat_n2.csv"):
    f = pd.concat([f, pd.read_csv(f"{OUT}/feat_n2.csv")], ignore_index=True)
keep = ["win", "sym", "sig_ms", "t24", "t1h", "t5m", "mv24", "rng1h", "app15", "app60", "rng4h", "btc24", "btc1h", "age_min", "n500", "n1000", "n2000", "h2000_pm",
        "line_pm", "casc_k", "vol_m", "leg_pm"]
t = t.merge(f[[c for c in keep if c in f.columns]], on=["win", "sym", "sig_ms"], how="left")
# structure, past only (by entry order)
ent, ext, sym, net, kind, lvp = t.abs_entry.values, t.abs_exit.values, t.sym.values, t.net.values, t.kind.values, t.lvpx.values.astype(float)
dayv = t.day.values
cols = {k: [] for k in ["coin_n", "coin_sum", "coin_stops", "coin_losses", "coin_last_net", "coin_last_kind", "coin_gap_h", "same_lv_prior", "day_n", "day_sum", "day_loss_n",
                        "open_n", "prev30_n", "prev30_sum", "prev60_n", "prev60_sum", "last5_net_sum", "last3_stops"]}
for i in range(len(t)):
    prior = [j for j in range(i) if ext[j] <= ent[i]]  # closed before this entry (result known)
    pc = [j for j in prior if sym[j] == sym[i]]
    cols["coin_n"].append(len(pc)); cols["coin_sum"].append(float(sum(net[j] for j in pc)))
    cols["coin_stops"].append(sum(1 for j in pc if kind[j] == "stop")); cols["coin_losses"].append(sum(1 for j in pc if net[j] < 0))
    cols["coin_last_net"].append(float(net[pc[-1]]) if pc else np.nan); cols["coin_last_kind"].append(kind[pc[-1]] if pc else "")
    cols["coin_gap_h"].append((ent[i] - ext[pc[-1]]) / 3.6e6 if pc else np.nan)
    cols["same_lv_prior"].append(sum(1 for j in pc if abs(lvp[j] / lvp[i] - 1) < 0.005))
    dd = [j for j in prior if dayv[j] == dayv[i]]
    cols["day_n"].append(len(dd)); cols["day_sum"].append(float(sum(net[j] for j in dd))); cols["day_loss_n"].append(sum(1 for j in dd if net[j] < 0))
    cols["open_n"].append(sum(1 for j in range(len(t)) if j != i and ent[j] <= ent[i] < ext[j]))
    for m, nm in ((30, "prev30"), (60, "prev60")):
        pp = [j for j in range(i) if ent[i] - ent[j] <= m * 60000 and sym[j] != sym[i]]
        cols[nm + "_n"].append(len(pp)); cols[nm + "_sum"].append(float(sum(net[j] for j in pp if ext[j] <= ent[i])))
    l5 = prior[-5:]
    cols["last5_net_sum"].append(float(sum(net[j] for j in l5))); cols["last3_stops"].append(sum(1 for j in prior[-3:] if kind[j] == "stop"))
for k, v in cols.items():
    t[k] = v
os.makedirs(OUT, exist_ok=True)
t.to_csv(f"{OUT}/table.csv", index=False)
print(len(t), "trades; sum", round(t.net.sum(), 2), "; by grp"); print(t.groupby("grp").net.agg(["count", "sum", "mean"]).round(2))
print("by win"); print(t.groupby("win").net.agg(["count", "sum"]).round(2).T.to_string())
print("feat missing (t1h):", int(t.t1h.isna().sum()), " pdiag missing (age_min):", int(t.age_min.isna().sum()))
