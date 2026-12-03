#!/usr/bin/env python3
"""TK-847 (PS-1145): checks of the engine key `nc24` against an independent count. Runs on srv (stdlib + pandas); the engine and alpha-feat run as systemd units, one engine at a time.

  python3 sigcheck.py trades <batch-root>      # the 547 R2 trades: per-signal count of `alpha-feat tcount` (the 1 440 closed minutes before the signal minute - the engine's window)
                                               # vs ncoin.csv n24 (L-680, ms-exact at entry): max / mean relative difference, missing days (m24)
  python3 sigcheck.py ftab <batch-root> <win> ...  # the existing fa=n24 fo=lo fv=T route (ftab from tcount) == the in-engine nc24 = T lines, trades byte for byte
  python3 sigcheck.py ftabcmp <batch-root> <win> ...  # the same comparison restricted to the owned days (entry_day <= hi - lo): the engine run goes past `hi` where the ftab table has no rows
  python3 sigcheck.py sets <win> [<win> ...]   # engine signals (P42_SIGSX_ONLY dump) with nc24 = 0 and with nc24 = T, T in 150k / 225k / 300k:
                                               # the set with T must equal {s of the set with 0 : tcount n24(s) >= T}, exactly (sets of (sym, sig_ms))
Results are printed and written to /data/p42-tk847/sigcheck.json.
"""
import csv
import datetime as dt
import json
import os
import subprocess
import sys

import pandas as pd

BIN = os.environ.get("BIN", "/data/p42-tk847/bin/alpha-nc24")
FEAT = os.environ.get("FEAT", "/data/p42-tk638/bin/alpha-feat")
STORE = "/data/p42-tk599/tick-store"
T = "/data/p42-tk621"
OUT = "/data/p42-tk847/sigcheck"
R2 = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
WIN = {  # T0, owned first / last entry day, symbols file
    "m01": ("2025-12-12", "2026-01-01", "2026-01-31", "/data/p42-tk700/universe/m01.txt"), "m02": ("2026-01-12", "2026-02-01", "2026-02-28", "/data/p42-tk700/universe/m02.txt"),
    "m03": ("2026-02-09", "2026-03-01", "2026-03-31", "/data/p42-tk700/universe/m03.txt"), "m04": ("2026-03-12", "2026-04-01", "2026-04-30", "/data/p42-tk700/universe/m04.txt"),
    "m05": ("2026-04-11", "2026-05-01", "2026-05-31", "/data/p42-tk700/universe/m05.txt"), "m06": ("2026-05-12", "2026-06-01", "2026-06-30", "/data/p42-tk700/universe/m06.txt"),
    "wa": ("2026-06-17", "2026-07-01", "2026-08-25", f"{T}/wa/symbols-crypto.txt"), "wb": ("2026-07-25", "2026-08-26", "2026-09-24", f"{T}/wb/symbols-crypto.txt"),
    "wc": ("2026-09-01", "2026-09-25", "2026-11-13", "/data/p42-tk790/syms-wc.txt"), "n1": ("2026-10-25", "2026-11-14", "2026-11-24", "/data/p42-tk790/syms-n1.txt"),
}


def tcount(w, eps, out):
    t0 = WIN[w][0]
    r = subprocess.run([FEAT, "tcount", "--eps", eps, "--out", out, "--base-date", t0, "--trades", f"{T}/{w}/aggtrades", "--store", STORE, "--threads", "4"], capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"tcount {w}: {r.stderr[-500:]}")
    return pd.read_csv(out)


def cmd_trades(root):
    nc = pd.read_csv("/data/p42-ncoin/ncoin.csv")
    os.makedirs(OUT, exist_ok=True)
    parts = []
    for w in WIN:
        tr = pd.read_csv(f"{root}/{w}/x4_t0_p3/short-trades.csv")
        eps = f"{OUT}/eps-{w}.csv"
        tr[["sym", "sig_ms"]].drop_duplicates().to_csv(eps, index=False)
        c = tcount(w, eps, f"{OUT}/tc-{w}.csv")
        j = tr.merge(c, on=["sym", "sig_ms"], how="left")
        j["win"] = w
        parts.append(j)
    j = pd.concat(parts, ignore_index=True)
    m = j.merge(nc[["win", "sym", "entry_ms", "n24"]], on=["win", "sym", "entry_ms"], how="inner", suffixes=("_tc", "_nc"))
    m["rel"] = (m.n24_tc - m.n24_nc).abs() / m.n24_nc.clip(lower=1)
    m["diff"] = m.n24_tc - m.n24_nc
    res = {"trades_control": int(len(j)), "matched_with_ncoin": int(len(m)), "ncoin_rows": int(len(nc)), "max_rel": float(m.rel.max()), "mean_rel": float(m.rel.mean()),
           "p99_rel": float(m.rel.quantile(0.99)), "max_abs_diff": float(m["diff"].abs().max()), "tc_minus_nc_min": float(m["diff"].min()), "tc_minus_nc_max": float(m["diff"].max()),
           "m24_flagged": int(j.m24.sum()), "m60_flagged": int(j.m60.sum()), "n24_tc_below_225k": int((m.n24_tc < 225000).sum()), "n24_nc_below_225k": int((m.n24_nc < 225000).sum()),
           "disagree_at_225k": int(((m.n24_tc < 225000) != (m.n24_nc < 225000)).sum())}
    worst = m.sort_values("rel", ascending=False).head(5)[["win", "sym", "sig_ms", "entry_ms", "n24_tc", "n24_nc", "rel"]]
    print(json.dumps(res, indent=1))
    print(worst.to_string(index=False))
    upd(res, "trades")


def upd(res, key):
    p = "/data/p42-tk847/sigcheck.json"
    d = json.load(open(p)) if os.path.exists(p) else {}
    d[key] = res
    json.dump(d, open(p, "w"), indent=1)


def engine_dump(w, thr, name):
    """Engine signals (P42_SIGSX_ONLY) of the window's owned days for the variants given -> {variant: set of (sym, sig_ms)}."""
    t0, lo, hi, symf = WIN[w]
    a = 0   # the whole grid from T0: signals of the warm-up days take portfolio slots too, the filter table must cover them
    b = (dt.date.fromisoformat(hi) - dt.date.fromisoformat(t0)).days + 1
    odir = f"{OUT}/{name}/{w}"
    os.makedirs(odir, exist_ok=True)
    vf = f"{odir}/variants.txt"
    with open(vf, "w") as f:
        for t in thr:
            f.write(f"s{t // 1000} {R2}" + (f" nc24={t}" if t else "") + "\n")
    syms = open(symf).read().strip()
    cmd = f"P42_T0={t0} P42_SIDES=short P42_SIGSX_ONLY=1 P42_SIGSX={a}:{b} {BIN} breakout tick --cache {T}/{w}/cache --trades {T}/{w}/aggtrades --variants {vf} --out {odir}/o --symbols '{syms}' --threads 6 --cap-gb 20 --tick-store {STORE} --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph {GRAPH} > {odir}/run.log 2>&1"
    sh = f"{odir}/job.sh"
    open(sh, "w").write("#!/bin/bash\n" + cmd + "\n")
    os.chmod(sh, 0o755)
    subprocess.run(["systemd-run", f"--unit=tk847-sig-{w}", "-p", "MemoryMax=40G", "-p", "CPUQuota=600%", "-p", "Nice=15", "--wait", "--collect", "--quiet", sh], check=False)
    out = {}
    for t in thr:
        p = f"{odir}/o/s{t // 1000}/short-sigsx.csv"
        if not os.path.exists(p):
            raise SystemExit(f"no dump {p}; see {odir}/run.log")
        rows = list(csv.DictReader(open(p)))
        out[t] = {(r["sym"], int(r["sig_ms"])) for r in rows}
    return out


def cmd_ftab(root, wins):
    """The existing route (§13.21): ftab column n24 (alpha-feat tcount over the nc24 = 0 signals) + `fa=n24 fo=lo fv=T`; trades must equal the in-engine nc24 = T line byte for byte."""
    res = {}
    for w in wins:
        t0, lo, hi, symf = WIN[w]
        sets = engine_dump(w, [0], "ftab")
        s0 = sorted(sets[0])
        odir = f"{OUT}/ftab/{w}"
        pd.DataFrame(s0, columns=["sym", "sig_ms"]).to_csv(f"{odir}/eps0.csv", index=False)
        c = tcount(w, f"{odir}/eps0.csv", f"{odir}/tc0.csv")
        c[["sym", "sig_ms", "n24"]].to_csv(f"{odir}/ftab.csv", index=False)
        with open(f"{odir}/var2.txt", "w") as f:
            for t in (150000, 190000, 225000, 260000, 300000):
                f.write(f"f{t // 1000} {R2} fa=n24 fo=lo fv={t}" + chr(10))
        syms = open(symf).read().strip()
        cmd = f"P42_T0={t0} P42_SIDES=short {BIN} breakout tick --cache {T}/{w}/cache --trades {T}/{w}/aggtrades --variants {odir}/var2.txt --out {odir}/o2 --symbols '{syms}' --threads 6 --cap-gb 20 --tick-store {STORE} --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph {GRAPH} --ftab {odir}/ftab.csv > {odir}/run2.log 2>&1"
        sh = f"{odir}/job2.sh"
        open(sh, "w").write("#!/bin/bash" + chr(10) + cmd + chr(10))
        os.chmod(sh, 0o755)
        subprocess.run(["systemd-run", f"--unit=tk847-ftab-{w}", "-p", "MemoryMax=40G", "-p", "CPUQuota=600%", "-p", "Nice=15", "--wait", "--collect", "--quiet", sh], check=False)
        r = {"signals_t0": len(s0), "m24_flagged": int(c.m24.sum())}
        for t in (150, 190, 225, 260, 300):
            a = open(f"{odir}/o2/f{t}/short-trades.csv", "rb").read()
            b = open(f"{root}/{w}/x4_t{t}_p3/short-trades.csv", "rb").read()
            r[f"T{t}k_equal_to_nc24"] = a == b
        res[w] = r
        print(w, json.dumps(r))
    upd(res, "ftab_route")


def cmd_ftabcmp(root, wins):
    """ftab route vs in-engine nc24 = T lines, owned days only: the engine runs on past `hi` (trailing days of the window data), where `ftab.csv` (signals of the owned days) has no rows, so the route lets those trades through."""
    res = {}
    for w in wins:
        t0, lo, hi, symf = WIN[w]
        last = (dt.date.fromisoformat(hi) - dt.date.fromisoformat(lo)).days
        r = {"owned_last_day": last}
        for t in (150, 190, 225, 260, 300):
            a = list(csv.DictReader(open(f"{OUT}/ftab/{w}/o2/f{t}/short-trades.csv")))
            b = list(csv.DictReader(open(f"{root}/{w}/x4_t{t}_p3/short-trades.csv")))
            ao = [x for x in a if int(x["entry_day"]) <= last]
            bo = [x for x in b if int(x["entry_day"]) <= last]
            r[f"T{t}k"] = {"owned_equal": ao == bo, "n_owned": len(bo), "extra_beyond_hi_ftab": len(a) - len(ao), "extra_beyond_hi_nc24": len(b) - len(bo)}
        res[w] = r
        print(w, json.dumps(r))
    upd(res, "ftab_route_owned_days")


def cmd_sets(wins):
    thr = [0, 150000, 225000, 300000]
    res = {}
    for w in wins:
        sets = engine_dump(w, thr, "sets")
        s0 = sorted(sets[0])
        eps = f"{OUT}/sets/{w}/eps0.csv"
        pd.DataFrame(s0, columns=["sym", "sig_ms"]).to_csv(eps, index=False)
        c = tcount(w, eps, f"{OUT}/sets/{w}/tc0.csv").set_index(["sym", "sig_ms"])
        r = {"signals_t0": len(s0), "m24_flagged": int(c.m24.sum())}
        for t in thr[1:]:
            want = {k for k in s0 if int(c.loc[k, "n24"]) >= t}
            got = sets[t]
            r[f"T{t}"] = {"engine": len(got), "expected": len(want), "only_engine": len(got - want), "only_expected": len(want - got), "equal": got == want}
        res[w] = r
        print(w, json.dumps(r))
    upd(res, "sets")


if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "trades":
        cmd_trades(sys.argv[2])
    elif len(sys.argv) >= 4 and sys.argv[1] == "ftab":
        cmd_ftab(sys.argv[2], sys.argv[3:])
    elif len(sys.argv) >= 4 and sys.argv[1] == "ftabcmp":
        cmd_ftabcmp(sys.argv[2], sys.argv[3:])
    elif len(sys.argv) >= 3 and sys.argv[1] == "sets":
        cmd_sets(sys.argv[2:])
    else:
        raise SystemExit(__doc__)
