#!/usr/bin/env python3
"""TK-846 stage 3 (PS-1142 steps 8, 10): engine readings (cells r2 / b / a at xp 2, 0 x p 3, 1), engine dSigma with the day-bootstrap interval, the metrics lines of the card,
the five outcomes by the written rule, causes (p. 43). Reads <engdir> (engine_run.sh) and stage1.json. Nothing is tuned.
  python3 report.py <engdir>   -> /data/p42-tk846/{stage3.json, tk846.sqlite (s3_*)}, prints compact tables
"""
import datetime as dt
import json
import os
import sqlite3
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, "/data/p42-tk822/code")
import lib822 as L  # noqa: E402
from lib846 import boot_sums, holm  # noqa: E402

OUT = "/data/p42-tk846"
ENG = sys.argv[1] if len(sys.argv) > 1 else f"{OUT}/engine"
TAG = os.environ.get("TK846_TAG", "")  # smoke only: fake scores / dummy engine
WINS = os.environ.get("TK846_WINS", "m04,m05,m06,wa,wb,wc,n1").split(",")
WF = pd.date_range("2026-04-01", "2026-11-24").date
NWF = len(WF)
DPOS = {d: i for i, d in enumerate(WF)}
A_DAYS = np.array([d <= dt.date(2026, 9, 24) for d in WF])
X_B, XM_B = 149.0, 225.0  # PS-1142 item 3 (b)
S1 = json.load(open(f"{OUT}/stage1_real{TAG}.json" if not TAG else f"{OUT}/stage1_all{TAG}.json"))
if not TAG and os.path.exists(f"{OUT}/stage1_gates.json"):  # absent only while the gates are still being computed: the numbers are NOT read before the gates have passed
    S1.update({k: v for k, v in json.load(open(f"{OUT}/stage1_gates.json")).items() if k.startswith("gate_")})
X_A = json.load(open("/data/p42-tk845/ktable.json"))["chosen"]["X_usd_238d"]  # +2 935 $ (PS-1143)
M = pd.read_pickle(f"{OUT}/meta.pkl")
M["row"] = np.arange(len(M))
_XL = open(f"{OUT}/xlist.txt").read().split()
_X = np.load(f"{OUT}/X.npy", mmap_mode="r")
for _c in ("pass_live", "pass_turn", "pass_window"):  # sens pass flags live in X, not in meta.pkl
    M[_c] = np.asarray(_X[:, _XL.index(_c)])
KEY = ["win", "sym", "level", "sig_ms"]
RES = {}


def load_cell(vid):
    fr = []
    for w in WINS:
        tr = pd.read_csv(f"{ENG}/{w}/{vid}/short-trades.csv")
        tr["day"] = pd.to_datetime(tr.entry_ms + L.t0_ms(w), unit="ms").dt.date
        lo, hi = L.WIN[w][1], L.WIN[w][2]
        tr = tr[(tr.day >= dt.date.fromisoformat(lo)) & (tr.day <= dt.date.fromisoformat(hi))].copy()
        tr["win"] = w
        fr.append(tr)
    t = pd.concat(fr, ignore_index=True)
    t = t[(t.day >= WF[0]) & (t.day <= WF[-1])].copy()
    t["usd"] = t.net * 3.0
    t["period"] = np.where(t.day <= dt.date(2026, 9, 24), "A", "B")
    return t.reset_index(drop=True)


def daily(t):
    s = np.zeros(NWF)
    for d, v in zip(t.day.values, t.usd.values):
        s[DPOS[d]] += v
    return s


def metr(t, mask=None):
    s = daily(t)
    if mask is not None:
        s = s[mask]
        tt = t[(t.period == ("A" if mask[0] else "B"))]
    else:
        tt = t
    m = L.metrics(pd.Series(s), tt.usd.values)
    st = tt[tt.kind == "stop"]
    m.update({"stops_n": int(len(st)), "stops_usd": float(st.usd.sum())})
    return m, s


def delta(sv, sb, mask=None):
    d = sv - sb
    if mask is not None:
        d = d[mask]
    b = boot_sums(d, 20000, 844)
    return {"d": float(d.sum()), "lo": float(np.quantile(b, 0.025)), "hi": float(np.quantile(b, 0.975)), "sd": float(b.std()), "p_le0": float((b <= 0).mean()), "days_pos": int((d > 1e-9).sum()), "days_neg": int((d < -1e-9).sum())}


def conc(vt, bt):
    """Concentration of dSigma (variant - R2): by trade (best 1 / 3), by coin, by day; direction = sign of the sum."""
    a = bt[KEY + ["day", "usd"]].rename(columns={"usd": "u0", "day": "d0"})
    b = vt[KEY + ["day", "usd"]].rename(columns={"usd": "u1", "day": "d1"})
    j = a.merge(b, on=KEY, how="outer")
    j["u0"], j["u1"] = j.u0.fillna(0.0), j.u1.fillna(0.0)
    j["day"] = j.d1.fillna(j.d0)
    j["du"] = j.u1 - j.u0
    tot = float(j.du.sum())
    asc = tot < 0
    srt = j.sort_values("du", ascending=asc)
    byd = j.groupby("day").du.sum().sort_values(ascending=asc)
    top1, top3, topd = float(srt.du.head(1).sum()), float(srt.du.head(3).sum()), float(byd.head(1).sum())
    return {"d_sigma": tot, "share_best1": top1 / tot if tot else float("nan"), "share_best3": top3 / tot if tot else float("nan"), "share_best_day": topd / tot if tot else float("nan"),
            "wo_best1": tot - top1, "wo_best3": tot - top3, "wo_best_day": tot - topd, "n_changed": int((j.du.abs() > 1e-9).sum()), "joined": j, "top10": srt.head(10)}


def outcome_a_void(e):
    """(a') after the coordinator's ruling PS-1144: the ordering test is VOID (shuffled gate failed 5 / 5), so only the engine dSigma and its day-bootstrap interval are read."""
    d, lo, hi = e["d"], e["lo"], e["hi"]
    if hi < 0:
        return "worse than the base (the ordering test is void: shuffled gate failed 5 / 5 — no statement about ordering)"
    return f"no outcome: the ordering test is void (shuffled gate failed 5 / 5); engine dSigma = {d:+.0f} $ [{lo:+.0f}; {hi:+.0f}], descriptive"


def outcome(q, test_sig, e, X, Xm):
    d, lo, hi = e["d"], e["lo"], e["hi"]
    if hi < 0:
        return "worse than the base" + (" — ordering significant" if test_sig else "")
    if test_sig and lo > 0:
        return "money seen"
    if test_sig and d > 0:
        return f"ordering seen, money not shown: engine {d:+.0f} $ [{lo:+.0f}; {hi:+.0f}]"
    if test_sig:
        return "ordering seen, money lost on re-entry" if q == "b" else "ordering seen, money lost to R2"
    return (f"not seen: an ordering worth less than +{X:.0f} $ (arithmetic, a skipped trade vanishes) was not testable; engine money below ≈ +{Xm:.0f} $ was not testable; "
            f"a gain above {hi:+.0f} $ (engine) is excluded at 95 %")


def main():
    cells = {}
    ids = [f"{k}_x{xp}{p}" for k in ("r2", "b", "a") for xp in (2, 0) for p in ("", "_p1")] + ["a5_x2"]
    for i in ids:
        cells[i] = load_cell(i)
    lines, ds = {}, {}
    for i, t in cells.items():
        m, s = metr(t)
        ma, _ = metr(t, A_DAYS)
        mb, _ = metr(t, ~A_DAYS)
        lines[i] = {"all": m, "A": ma, "B": mb}
        ds[i] = s
    RES["lines"] = lines
    # counters of the filter and of the portfolio (meta.json), summed over the windows
    ctr = {}
    for i in ids:
        c = {"cands": 0, "dropped": 0, "no_key": 0, "no_value": 0, "rej": np.zeros(6, int), "signals": 0, "trades": 0}
        for w in WINS:
            mj = json.load(open(f"{ENG}/{w}/{i}/meta.json"))
            sh = mj["short"]
            c["rej"] += np.array(sh.get("rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]", [0] * 6))
            for k in ("signals_total", "trades"):
                c["signals" if k == "signals_total" else "trades"] += sh.get(k, 0)
            fl = sh.get("filter_[cands,dropped,no_key,no_value]", [0, 0, 0, 0])
            for k, x in zip(("cands", "dropped", "no_key", "no_value"), fl):
                c[k] += x
        c["rej"] = c["rej"].tolist()
        ctr[i] = c
    RES["counters"] = ctr
    # engine dSigma vs R2 (same xp, same p)
    eng = {}
    for kind in ("b", "a"):
        for xp in (2, 0):
            for p in ("", "_p1"):
                v, b = f"{kind}_x{xp}{p}", f"r2_x{xp}{p}"
                eng[v] = {"all": delta(ds[v], ds[b]), "A": delta(ds[v], ds[b], A_DAYS), "B": delta(ds[v], ds[b], ~A_DAYS)}
    eng["a5_x2"] = {"all": delta(ds["a5_x2"], ds["r2_x2"]), "A": delta(ds["a5_x2"], ds["r2_x2"], A_DAYS), "B": delta(ds["a5_x2"], ds["r2_x2"], ~A_DAYS)}
    RES["engine_delta"] = eng
    # outcomes
    hol = S1["holm"]
    out = {}
    out["b"] = outcome("b", hol["sig_b"], eng["b_x2"]["all"], X_B, XM_B)
    out["a_prime"] = outcome_a_void(eng["a_x2"]["all"])
    # (b): Holm m = 2 as written; its second member (a') is void, so the conservative check p_b < 0.025 is printed next to it (never reading the void p of (a'))
    RES["b_holm_check"] = {"sig_b_holm_as_computed": bool(hol["sig_b"]), "sig_b_p_lt_0.025": bool(S1["b"]["p"] < 0.025), "p_b": S1["b"]["p"]}
    RES["outcomes"] = out
    # suffixes (never a veto)
    suf = {"b": [], "a_prime": []}
    for q, v in (("b", "b"), ("a_prime", "a")):
        if eng[f"{v}_x2"]["B"]["d"] < 0:
            suf[q].append("Б negative")
        e0 = eng[f"{v}_x0"]["all"]
        # a gain (not «worse») must hold at xp=0 with lo > 0; a «worse» outcome holds at xp=0 unless the xp=0 upper bound reaches 0 (verifier TK-846: the old test was wrong for «worse»)
        worse = out[q if q == "b" else "a_prime"].startswith("worse")
        if (worse and not (e0["hi"] < 0)) or (not worse and not (e0["lo"] > 0)):
            suf[q].append("not significant at the corridor top (xp=0)")
    if not S1["b"]["rule_ran"]:
        suf["b"].append("the rule did not run at q 10 %")
    fc = S1["feature_controls"]
    if fc["b_d_sigma"] >= S1["b"]["d_sigma"]:
        suf["b"].append("a single feature (" + "/".join(sorted({x["b_feature"] for x in fc["folds"]})) + ") does as well")
    cb = conc(cells["b_x2"], cells["r2_x2"])
    ca = conc(cells["a_x2"], cells["r2_x2"])
    for q, c in (("b", cb), ("a_prime", ca)):
        if max(abs(c["share_best1"]), abs(c["share_best3"]) * 0 + abs(c["share_best_day"])) > 0.5 and c["d_sigma"] > 0:
            suf[q].append("carried by one trade / day (> 50 % of dSigma)")
    RES["suffixes"] = suf
    RES["concentration"] = {k: {kk: vv for kk, vv in c.items() if kk not in ("joined", "top10")} for k, c in (("b", cb), ("a_prime", ca))}
    # ---------------------------------------------------------------- causes (b)
    r2 = cells["r2_x2"].merge(M[KEY + ["row", "base_pass", "pass_live", "pass_turn", "pass_window", "sig_min_hour"]], on=KEY, how="left") if False else cells["r2_x2"]
    dec = np.load(f"{OUT}/decisions{TAG}.npz")
    r2m = cells["r2_x2"].merge(M[KEY + ["row"]], on=KEY, how="left")
    r2m["flagged"] = dec["flag_b"][r2m.row.values.astype(int)]
    r2m["hour"] = ((r2m.sig_ms + np.array([L.t0_ms(w) for w in r2m.win])) // 3600000 % 24).astype(int)
    rj = r2m[r2m.flagged]
    cause_b = {"rejected_by_kind": rj.groupby("kind").usd.agg(["size", "sum"]).reset_index().to_dict("records"),
               "kept_by_kind": r2m[~r2m.flagged].groupby("kind").usd.agg(["size", "sum"]).reset_index().to_dict("records"),
               "rejected_by_coin": rj.groupby("sym").usd.agg(["size", "sum"]).sort_values("sum").head(8).reset_index().to_dict("records"),
               "rejected_by_hour4": rj.assign(h4=rj.hour // 4 * 4).groupby("h4").usd.agg(["size", "sum"]).reset_index().to_dict("records")}
    j = cb["joined"]
    van = j[(j.u1 == 0) & (j.d1.isna())]
    app = j[(j.u0 == 0) & (j.d0.isna())]
    both = j[(~j.d0.isna()) & (~j.d1.isna())]
    cause_b["engine_vs_r2"] = {"vanished_n": int(len(van)), "vanished_usd": float(van.u0.sum()), "appeared_n": int(len(app)), "appeared_usd": float(app.u1.sum()), "common_changed_n": int((both.du.abs() > 1e-9).sum()),
                               "common_changed_delta": float(both.du.sum())}
    ap = cells["b_x2"].merge(j[j.d0.isna()][KEY], on=KEY, how="inner")
    cause_b["appeared_by_kind"] = ap.groupby("kind").usd.agg(["size", "sum"]).reset_index().to_dict("records")
    cause_b["top10"] = cb["top10"][KEY + ["u0", "u1", "du"]].to_dict("records")
    RES["causes_b"] = cause_b
    # ---------------------------------------------------------------- causes (a')
    ta = cells["a_x2"].merge(M[KEY + ["row", "pass_live", "pass_turn", "pass_window", "base_pass", "sig_min_hour"]], on=KEY, how="left")
    ta["hour"] = ((ta.sig_ms + np.array([L.t0_ms(w) for w in ta.win]) ) // 3600000 % 24).astype(int)
    ta["delay_ms"] = ta.entry_ms - ta.sig_ms
    r2k = cells["r2_x2"][KEY].assign(in_r2=1)
    ta = ta.merge(r2k, on=KEY, how="left")
    ta["in_r2"] = ta.in_r2.fillna(0).astype(int)
    ca_ = {"by_kind": ta.groupby("kind").usd.agg(["size", "sum"]).reset_index().to_dict("records"),
           "in_r2": ta.groupby("in_r2").usd.agg(["size", "sum"]).reset_index().to_dict("records"),
           "by_coin_top10": ta.groupby("sym").usd.agg(["size", "sum"]).sort_values("sum", ascending=False).head(10).reset_index().to_dict("records"),
           "by_coin_bottom5": ta.groupby("sym").usd.agg(["size", "sum"]).sort_values("sum").head(5).reset_index().to_dict("records"),
           "by_hour4": ta.assign(h4=ta.hour // 4 * 4).groupby("h4").usd.agg(["size", "sum"]).reset_index().to_dict("records"),
           "delay_ms": {"median": float(ta.delay_ms.median()), "p90": float(ta.delay_ms.quantile(0.9)), "max": float(ta.delay_ms.max())},
           "cap_rejects": {"a_x2": ctr["a_x2"]["rej"], "r2_x2": ctr["r2_x2"]["rej"]},
           "sens_fail_live_or_turn": {"n": int(((ta.pass_live == 0) | (ta.pass_turn == 0)).sum()), "usd": float(ta.usd[(ta.pass_live == 0) | (ta.pass_turn == 0)].sum())},
           "base_pass_split": ta.groupby("base_pass").usd.agg(["size", "sum"]).reset_index().to_dict("records"),
           "top10": ca["top10"][KEY + ["u0", "u1", "du"]].to_dict("records"), "wo_best3": ca["wo_best3"]}
    gain = ca["d_sigma"]
    sf = ca_["sens_fail_live_or_turn"]["usd"]
    ca_["share_of_gain_on_sens_fail"] = float(sf / gain) if gain else float("nan")
    if gain > 0 and ca_["share_of_gain_on_sens_fail"] > 0.20:
        suf["a_prime"].append("gain on rows the base refuses — fill model untested (> 20 % of the gain on rows failing sens.live / sens.turn)")
    RES["causes_a"] = ca_
    # simulation vs engine gap for the model's picks (a'): printed next to the cap simulation
    RES["a_sim_vs_engine"] = {"cap_simulation_sum": S1["a"]["a100"]["model_sum"], "engine_sum": lines["a_x2"]["all"]["sum_usd"], "gap": S1["a"]["a100"]["model_sum"] - lines["a_x2"]["all"]["sum_usd"]}
    json.dump(RES, open(f"{OUT}/stage3{TAG}.json", "w"), indent=1, default=str)
    db = sqlite3.connect(f"{OUT}/tk846{TAG}.sqlite")
    rows = []
    for i, d in lines.items():
        for per in ("all", "A", "B"):
            r = {"cell": i, "period": per}
            r.update(d[per])
            rows.append(r)
    pd.DataFrame(rows).to_sql("s3_lines", db, if_exists="replace", index=False)
    rows = []
    for i, d in eng.items():
        for per in ("all", "A", "B"):
            r = {"cell": i, "period": per}
            r.update(d[per])
            rows.append(r)
    pd.DataFrame(rows).to_sql("s3_engine_delta", db, if_exists="replace", index=False)
    pd.DataFrame({"day": [str(d) for d in WF], **{i: ds[i] for i in ids}}).to_sql("s3_day_series", db, if_exists="replace", index=False)
    print(json.dumps({"outcomes": out, "suffixes": suf, "b_holm_check": RES["b_holm_check"], "engine_delta_x2p3": {k: eng[k]["all"] for k in ("b_x2", "a_x2")}, "a_sim_vs_engine": RES["a_sim_vs_engine"]}, indent=1, default=str))


if __name__ == "__main__":
    main()
