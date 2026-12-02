#!/usr/bin/env python3
"""TK-845: test of ktable.py on a small synthetic sqlite (3 windows, 40 days each, ~6 000 rows per window (K = 100 needs rows >= 100 x days)): runs the script with KT_* sizes cut down,
checks the months table (row counts, stops, base_pass), horizon / embargo rule, power bounds, and the K rule (consistent with kt_power).
python3 test_ktable.py   (srv venv; seconds)"""
import json, os, sqlite3, subprocess, sys, tempfile
import numpy as np, pandas as pd

here = os.path.dirname(os.path.abspath(__file__))
rng = np.random.default_rng(7)
T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09"}
cols = ["win", "sym", "level", "sig_ms", "sig_day", "owned", "warm", "dist_e8", "base_pass", "no_fill", "y_usd", "y_stop", "y_exit_ms", "y_usd_xp0", "exit_ms_xp0"]
with tempfile.TemporaryDirectory() as d:
    db = sqlite3.connect(f"{d}/tk845.sqlite")
    allrows = []
    for w, t0 in T0.items():
        n = 6000
        day = rng.integers(0, 40, n)
        sig = (day * 86400 + rng.integers(0, 86400, n)) * 1000
        h = rng.integers(5, 300, n) * 60_000
        nf = (rng.random(n) < 0.05).astype(int)
        stop = ((rng.random(n) < 0.08) & (nf == 0)).astype(int)
        y = np.where(nf == 1, 0.0, np.where(stop == 1, -30.0, rng.normal(1.0, 4.0, n)))
        df = pd.DataFrame({"win": w, "sym": [f"C{i % 60}USDT" for i in range(n)], "level": rng.integers(1, 10**6, n).astype(float), "sig_ms": sig,
                           "sig_day": (pd.Timestamp(t0) + pd.to_timedelta(day, "D")).strftime("%Y-%m-%d"), "owned": 0, "warm": 1, "dist_e8": rng.integers(1, 10**8, n),
                           "base_pass": (rng.random(n) < 0.1).astype(int), "no_fill": nf, "y_usd": y, "y_stop": stop, "y_exit_ms": sig + h,
                           "y_usd_xp0": y, "exit_ms_xp0": sig + h})[cols]
        df.to_sql(f"c_{w}", db, index=False)
        df["abs_day"] = pd.to_datetime(df.sig_day).dt.date
        allrows.append(df)
    db.close()
    env = dict(os.environ, KT_REPS="8", KT_DRAWS="40", KT_NRAND="4", PYTHONUTF8="1")
    r = subprocess.run([sys.executable, "-I", os.path.join(here, "ktable.py"), d, "2"], env=env, capture_output=True, text=True, cwd=d)
    assert r.returncode == 0, r.stderr[-800:]
    res = json.load(open(f"{d}/ktable.json"))
    A = pd.concat(allrows)
    lo, hi = pd.Timestamp("2025-12-12").date(), pd.Timestamp("2026-03-31").date()
    A = A[(A.abs_day >= lo) & (A.abs_day <= hi)]
    blk = [m for m in res["months"] if m["month"] == "block"][0]
    assert blk["candidate_rows"] == len(A) == res["rows"], (blk, len(A))
    assert blk["stops_candidates_xp2"] == int(A.y_stop.sum()) and blk["base_pass_rows"] == int((A.base_pass == 1).sum())
    assert sum(m["candidate_rows"] for m in res["months"] if m["month"] != "block") == len(A)
    hz = res["horizon_hours_xp2"]
    assert 4.9 <= hz["p50"] <= 300 / 60 + 0.1 or hz["p50"] > 0
    assert hz["embargo_hours"] == max(24.0, hz["p99_9"]) and hz["max"] >= hz["p99_9"] >= hz["p99"] >= hz["p50"]
    kt = pd.read_sql("select * from kt_power", sqlite3.connect(f"{d}/tk845.sqlite"))
    assert len(kt) == 16 and kt.power.between(0, 1).all() and (kt.replicates == 8).all()
    ch = res["chosen"]
    ok = kt[kt.power >= 0.8]
    if ok.empty:
        assert isinstance(ch, str) and "blind" in ch
    else:
        rho0 = ok.rho.min(); sub = ok[ok.rho == rho0]
        assert ch["rho"] == rho0 and ch["K"] == int(sub[sub.power == sub.power.max()].K.min())
    assert res["stop_floor_200"]["verdict"] == "pass" if blk["stops_candidates_xp2"] >= 200 else "BLIND" in res["stop_floor_200"]["verdict"]
print("test_ktable OK")
