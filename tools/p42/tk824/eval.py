#!/usr/bin/env python3
"""TK-824 step 3: candidates against R2 on history, in three execution regimes (reads engine outputs; seconds).

  python3 eval.py       -> tables variants (per variant x period), variant_days (daily $), forward (noise and horizon)

Regimes (TK-822): b = engine as is (order arrival 4 ms, entry reject `Beyond`), l = ELAT (lat=200 ew=200),
p = EPESS (lat=200 ew=200 ex=10000: 200 ms and no `Beyond` reject). A candidate is compared with R2 of the same regime.
Sources: R2 / ELAT / EPESS - TK-822 (not recomputed); b_rs15 - TK-815 X1 (not recomputed); the rest - run1, run2, run3 (var1-3.txt) of this task.
History only (entry days 01.01-24.11.2026): every number here is "found on these data", not a confirmation (PS-1120).
Delta = candidate - base by day; interval - circular block bootstrap by days, 10 000 draws; Holm over the whole family.
`forward`: mean and noise of the daily delta on 01.01-24.11 (328 days) and the number of days for 80 % power of a
one-sided test at 5 % (and at 5 % / 3 - Holm for three candidates), for the found delta and for half of it.
"""
import math
import os

import numpy as np
import pandas as pd

import lib824 as G
from lib824 import L

D = L.D


def src(v):
    if v == "r2":
        return lambda w: f"/data/p42-tk822/base/{w}/r2"
    if v in ("elat", "epess", "erej"):
        return lambda w: f"/data/p42-tk822/exec/{w}/{v}"
    if v == "b_rs15":
        return lambda w: f"/data/p42-tk815/{'dev' if w.startswith('m') else 'conf'}/{w}/X1"
    run = "run1"
    if v[2:] in ("e10", "e15", "e20"):
        run = "run3" if v in ("l_e20", "p_e20") else "run2"
    return lambda w: f"/data/p42-tk824/{run}/{w}/{v}"


BASE = {"b": "r2", "l": "elat", "p": "epess"}
IDEAS = ("rs15", "e2x15", "re1", "re2", "s2", "e10", "e15", "e20")


def load(v):
    f, fr = src(v), []
    for w, (t0, lo, hi, _) in L.WIN.items():
        p = f(w) + "/short-trades.csv"
        if not os.path.exists(p):
            raise SystemExit(f"missing {p}")
        df = pd.read_csv(p)
        df["win"] = w
        df["day"] = pd.to_datetime(df.entry_ms + L.t0_ms(w), unit="ms").dt.date
        fr.append(df[(df.day >= D.fromisoformat(lo)) & (df.day <= D.fromisoformat(hi))])
    t = pd.concat(fr, ignore_index=True)
    t["usd"] = t.net * G.MULT
    t["period"] = t.day.map(L.period_of)
    return t[t.period.notna()]


def series(t, p):
    if p == "AB":
        return np.concatenate([G.daily(t.day, t.usd, "A"), G.daily(t.day, t.usd, "B")])
    return G.daily(t.day, t.usd, p)


def boot_sd(v, n_boot=10000, seed=824):
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    return float(sums.std(ddof=1)), float((sums <= 0).mean()), float((sums >= 0).mean())


def main():
    names = ["r2", "elat", "epess"] + [f"{r}_{i}" for i in IDEAS for r in "blp" if os.path.exists(src(f"{r}_{i}")("m01"))]
    tr = {v: load(v) for v in names}
    rows, days, fwd, pv = [], [], [], []
    for v in names:
        base = None if v in BASE.values() else BASE[v[0]]
        for p in ("A", "B"):
            t = tr[v][tr[v].period == p]
            s = series(tr[v], p)
            m = L.metrics(pd.Series(s), t.usd.values)
            lo, hi, _ = G.boot(s)
            st = t[t.kind == "stop"]
            r = {"variant": v, "base": base or "", "period": p, "sum_usd": m["sum_usd"], "ci_lo": lo, "ci_hi": hi, "pct_margin": m["sum_pct_margin"],
                 "n_trades": m["n_trades"], "sharpe_day": m["sharpe_day"], "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"],
                 "rehigh_longest": m["rehigh_longest_d"], "rehigh_mean": m["rehigh_mean_d"], "rehigh_tail": m["rehigh_tail_d"],
                 "compound_pct": m["compound_pct"], "win_n": m["win_n"], "win_avg": m["win_avg"], "loss_n": m["loss_n"], "loss_avg": m["loss_avg"],
                 "stops_n": len(st), "stops_usd": float(st.usd.sum()),
                 "rt_n": int((t.kind == "rt").sum()), "rt_usd": float(t[t.kind == "rt"].usd.sum()),
                 "trail_n": int((t.kind == "trail").sum()), "trail_usd": float(t[t.kind == "trail"].usd.sum())}
            if base:
                sb = series(tr[base], p)
                d = s - sb
                dlo, dhi, _ = G.boot(d)
                sd, ple, pge = boot_sd(d)
                mb = L.metrics(pd.Series(sb), tr[base][tr[base].period == p].usd.values)
                r.update({"delta_usd": float(d.sum()), "d_lo": dlo, "d_hi": dhi, "p_two": min(1.0, 2 * min(ple, pge)), "base_usd": float(sb.sum()),
                          "base_mdd": mb["mdd_usd"], "d_mdd": m["mdd_usd"] - mb["mdd_usd"], "days_delta_pos": int((d > 1e-9).sum()), "days_delta_neg": int((d < -1e-9).sum())})
                pv.append((len(rows), r["p_two"]))
            rows.append(r)
            for i, x in enumerate(s):
                days.append((v, p, str(G.PER_DAYS[p][i]), float(x)))
        if base:
            d = series(tr[v], "AB") - series(tr[base], "AB")
            n = len(d)
            sd, _, _ = boot_sd(d)
            mu, sig = float(d.mean()), sd / math.sqrt(n)
            row = {"variant": v, "base": base, "days": n, "delta_sum": float(d.sum()), "delta_day": mu, "sd_day_plain": float(d.std(ddof=1)),
                   "sd_day_block": sig, "days_nonzero": int((np.abs(d) > 1e-9).sum())}
            for tag, za in (("a05", 1.645), ("a05_2", 1.960), ("a05_3", 2.128)):
                for nm, k in (("full", 1.0), ("half", 0.5)):
                    row[f"n80_{tag}_{nm}"] = float(((za + 0.842) * sig / (abs(mu) * k)) ** 2) if abs(mu) > 1e-9 else float("inf")
            for h in (90, 180, 365):
                row[f"power_{h}d"] = float(0.5 * (1 + math.erf((abs(mu) * math.sqrt(h) / sig - 1.960) / math.sqrt(2)))) if sig > 0 else 0.0
                row[f"mde_{h}d_day"] = float((1.960 + 0.842) * sig / math.sqrt(h))
            # part of the period outside the one the idea was found on (rs: TK-815 development 01.01-30.06)
            cut = (D(2026, 6, 30) - D(2026, 1, 1)).days + 1
            row["delta_day_from_0107"] = float(d[cut:].mean())
            # hard stops: money of stop trades per day, candidate minus base
            tv, tb = tr[v], tr[base]
            ds = series(tv[tv.kind == "stop"], "AB") - series(tb[tb.kind == "stop"], "AB")
            sds, _, _ = boot_sd(ds)
            row.update({"stops_n": int((tv.kind == "stop").sum()), "base_stops_n": int((tb.kind == "stop").sum()), "n_trades": len(tv), "base_trades": len(tb),
                        "stop_usd_day_delta": float(ds.mean()), "stop_sd_day_block": sds / math.sqrt(n),
                        "n80_stop_a05_2": float(((1.960 + 0.842) * (sds / math.sqrt(n)) / abs(ds.mean())) ** 2) if abs(ds.mean()) > 1e-9 else float("inf")})
            fwd.append(row)
    # Holm over the family of delta tests
    order = sorted(pv, key=lambda x: x[1])
    mfam, run = len(order), 0.0
    for rank, (i, p) in enumerate(order):
        run = max(run, min(1.0, p * (mfam - rank)))
        rows[i]["p_holm"] = run
        rows[i]["family"] = mfam
    t1, t2, t3 = pd.DataFrame(rows), pd.DataFrame(days, columns=["variant", "period", "day", "usd"]), pd.DataFrame(fwd)
    G.put("variants", t1)
    G.put("variant_days", t2)
    G.put("forward", t3)
    pd.set_option("display.width", 320, "display.max_columns", 60, "display.float_format", "{:.2f}".format)
    print(t1[["variant", "period", "sum_usd", "ci_lo", "ci_hi", "n_trades", "sharpe_day", "mdd_usd", "rehigh_longest", "rehigh_tail", "compound_pct",
              "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd", "rt_n", "rt_usd", "trail_n", "trail_usd"]].to_string(index=False))
    print(t1[t1.base != ""][["variant", "base", "period", "delta_usd", "d_lo", "d_hi", "p_two", "p_holm", "base_usd", "base_mdd", "d_mdd", "days_delta_pos", "days_delta_neg"]].to_string(index=False))
    print(t3.to_string(index=False))


if __name__ == "__main__":
    main()
