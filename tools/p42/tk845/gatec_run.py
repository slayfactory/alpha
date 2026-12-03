#!/usr/bin/env python3
"""TK-845 gate c (PS-1142 step 2): feature time <= decision time. For each of the 200 random rows (gatec/picks.csv) every Rust feature (f12, all = flow+deriv, tcount, tsize, tox) is
recomputed from raw ticks of the row's coin CUT at the signal tick (aggTrades zip of the signal day: trades with transact_time <= T0 + sig_ms; the previous day whole) and from the minute
bars of coin, BTCUSDT, ETHUSDT with every minute >= the signal minute emptied (o = 0 = no data; the bar of the signal minute is not known at the signal tick).
  A = cut inputs; B = control, the same two-day roots uncut; both via the zip route (no --store, one thread, one cold process per builder). Compared with the row of the full run (feat/*.csv).
  python3 gatec_run.py <root> [n_rows] [workers]      -> gatec/result.json, gatec/rows.json
"""
import concurrent.futures as cf, datetime as dt, json, math, os, shutil, struct, subprocess, sys, time, zipfile
import numpy as np, pandas as pd
ROOT = sys.argv[1]; NR = int(sys.argv[2]) if len(sys.argv) > 2 else 200; WK = int(sys.argv[3]) if len(sys.argv) > 3 else 6
G, FEAT = f"{ROOT}/gatec", f"{ROOT}/feat"
BIN = f"{ROOT}/bin/alpha-feat"
T0 = dt.datetime(2026, 1, 12, tzinfo=dt.timezone.utc); T0MS = int(T0.timestamp() * 1000)
CACHE = "/data/p42-tk621/m02/cache"; NMIN = 80 * 1440
ENV = dict(os.environ, TK594_METRICS="/data/p42-tk600/metrics-all", TK594_PREMIUM="/data/p42-tk600/premium-all", TK594_FUNDING_M="/data/p42-tk600/fund-all")
FULL = {k: pd.read_csv(f"{FEAT}/{k}.csv") for k in ("f12", "all", "tcount", "tsize", "tox")}
KEY = pd.read_csv(f"{FEAT}/eps-key.csv"); POS = {int(r): i for i, r in enumerate(KEY.row_id)}
SIG = pd.read_csv(f"{FEAT}/sigsx.csv", keep_default_na=False)
SUF = os.environ.get("SUF", "")
SKIP = set(filter(None, os.environ.get("SKIP", "").split(",")))  # dropped columns (not compared)
PICKS = pd.read_csv(f"{G}/{os.environ.get('PICKS', 'picks.csv')}").head(NR)
# f12.csv (and all.csv, one row per f12 row) is in (sym, level, sig_ms) order, NOT in eps-key order: join by key
F12POS = {(a, int(b), int(c)): i for i, (a, b, c) in enumerate(zip(FULL["f12"].sym, FULL["f12"].level, FULL["f12"].sig_ms))}


def cut_zip(src, dst, cut_ms):
    with zipfile.ZipFile(src) as z:
        nm = z.namelist()[0]
        with z.open(nm) as f, zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as o, o.open(nm, "w") as w:
            w.write(f.readline())
            kept = 0
            for ln in f:
                t = int(ln.split(b",")[5])
                if t > cut_ms:
                    break
                w.write(ln)
                kept += 1
    return kept


def cut_b42(src, dst, m_sig):
    b = bytearray(open(src, "rb").read())
    n = struct.unpack("<I", b[4:8])[0]
    assert n == NMIN, n
    for k in range(5):
        a = 8 + k * n * 8
        b[a + m_sig * 8:a + n * 8] = bytes((n - m_sig) * 8)
    open(dst, "wb").write(b)


def run(cmd, cwd):
    t = time.time()
    r = subprocess.run(cmd, cwd=cwd, env=dict(ENV, TK594_TRADES=cwd + "/trades"), capture_output=True, text=True)
    return time.time() - t, r.returncode, (r.stderr or "")[-300:]


def cmp(full_row, new_row):
    bad = []
    for c in new_row.index:
        if c == "ep_id" or c in SKIP or c not in full_row.index:
            continue
        a, b = full_row[c], new_row[c]
        try:
            fa, fb = float(a), float(b)
        except (TypeError, ValueError):
            if str(a) != str(b):
                bad.append((c, str(a), str(b)))
            continue
        na, nb = math.isnan(fa), math.isnan(fb)
        if na and nb:
            continue
        if na != nb:
            bad.append((c, a, b))
            continue
        if fa != fb and abs(fa - fb) / max(abs(fa), abs(fb), 1e-300) > 1e-9:
            bad.append((c, a, b))
    return bad


def chain(rid, tag, sym, sig, cut_ms, m_sig, cut):
    """one cold process per builder on this one row; returns {builder: (wall_s, rc, err, df)}"""
    w = f"{G}/work/{rid}/{tag}"
    shutil.rmtree(w, ignore_errors=True)
    os.makedirs(f"{w}/trades/{sym}")
    os.makedirs(f"{w}/cache")
    day = (T0 + dt.timedelta(milliseconds=sig)).date()
    prev = day - dt.timedelta(days=1)
    for dd in (prev, day):
        s = f"{G}/zips/{sym}/{sym}-aggTrades-{dd}.zip"
        t = f"{w}/trades/{sym}/{sym}-aggTrades-{dd}.zip"
        if cut and dd == day:
            cut_zip(s, t, cut_ms)
        else:
            os.symlink(s, t)
    for c in {sym, "BTCUSDT", "ETHUSDT"}:
        if cut:
            cut_b42(f"{CACHE}/{c}.b42", f"{w}/cache/{c}.b42", m_sig)
        else:
            os.symlink(f"{CACHE}/{c}.b42", f"{w}/cache/{c}.b42")
    pd.DataFrame([SIG.iloc[POS[rid]]]).to_csv(f"{w}/sigsx.csv", index=False)
    out = {}
    base = ["--base-date", "2026-01-12", "--trades", f"{w}/trades", "--threads", "1"]
    t, rc, er = run([BIN, "f12", "--sigsx", "sigsx.csv", "--side", "short", "--out", "f12.csv", "--cache", f"{w}/cache", "--days", "80", "--tf-min", "30"] + base, w)
    out["f12"] = (t, rc, er, pd.read_csv(f"{w}/f12.csv") if rc == 0 else None)
    if rc != 0:
        return out
    f = out["f12"][3]
    pd.DataFrame({"ep_id": ["e0"], "sym": f.sym, "side": f.side, "sig_ms": f.sig_ms, "turn24h": f.turn24h}).to_csv(f"{w}/eps-flow.csv", index=False)
    pd.DataFrame({"sym": f.sym, "sig_ms": f.sig_ms}).to_csv(f"{w}/eps-ts.csv", index=False)
    pd.DataFrame({"sym": f.sym, "sig_ms": f.sig_ms, "side": f.side}).to_csv(f"{w}/eps-tox.csv", index=False)
    for name, eps in (("all", "eps-flow.csv"), ("tcount", "eps-ts.csv"), ("tsize", "eps-ts.csv"), ("tox", "eps-tox.csv")):
        t, rc, er = run([BIN, name, "--eps", eps, "--out", f"{name}.csv"] + base, w)
        out[name] = (t, rc, er, pd.read_csv(f"{w}/{name}.csv") if rc == 0 else None)
    return out


def one(x):
    rid, sym, lev, sig = x
    cut_ms = T0MS + sig
    m_sig = sig // 60000
    res = {"row_id": rid, "sym": sym, "sig_ms": sig, "errors": [], "diff": {}, "lat": {}}
    try:
        oa = None
        for tag, cut in (("A", True), ("B", False)):
            o = chain(rid, tag, sym, sig, cut_ms, m_sig, cut)
            if tag == "A":
                oa = o
            for k, (t, rc, er, df) in o.items():
                if tag == "B" and rc == 0 and oa.get(k) is not None and oa[k][3] is not None:
                    res["diff"]["AB." + k] = [c for c, *_ in cmp(df.iloc[0], oa[k][3].iloc[0])]  # direct: cut run vs uncut control
                res["lat"][f"{tag}.{k}"] = round(t * 1000)
                if rc != 0:
                    res["errors"].append(f"{tag}.{k} rc={rc} {er}")
                    continue
                ix = F12POS[(sym, lev, sig)] if k in ("f12", "all") else POS[rid]
                res["diff"][f"{tag}.{k}"] = [c for c, *_ in cmp(FULL[k].iloc[ix], df.iloc[0])]
    except Exception as e:
        res["errors"].append(repr(e)[:300])
    shutil.rmtree(f"{G}/work/{rid}", ignore_errors=True)
    return res


if __name__ == "__main__":
    t0 = time.time()
    rows = [(int(r.row_id), r.sym, int(r.level), int(r.sig_ms)) for r in PICKS.itertuples()]
    with cf.ThreadPoolExecutor(WK) as ex:
        res = list(ex.map(one, rows))
    agg = {}
    for r in res:
        for k, cols in r["diff"].items():
            a = agg.setdefault(k, {"rows": 0, "rows_with_diff": 0, "cols": {}})
            a["rows"] += 1
            if cols:
                a["rows_with_diff"] += 1
            for c in cols:
                a["cols"][c] = a["cols"].get(c, 0) + 1
    lat = {}
    for r in res:
        for k, v in r["lat"].items():
            lat.setdefault(k, []).append(v)
    latq = {k: {"p50": float(np.percentile(v, 50)), "p90": float(np.percentile(v, 90)), "max": max(v), "n": len(v)} for k, v in lat.items()}
    json.dump({"n_rows": len(res), "wall_s": time.time() - t0, "agg": agg, "lat_ms": latq, "errors": [(r["row_id"], r["errors"]) for r in res if r["errors"]][:20],
               "n_err_rows": sum(1 for r in res if r["errors"])}, open(f"{G}/result{SUF}.json", "w"), indent=1)
    json.dump(res, open(f"{G}/rows{SUF}.json", "w"))
    print(json.dumps({"agg": agg, "err_rows": sum(1 for r in res if r["errors"])}, indent=1)[:3000])
