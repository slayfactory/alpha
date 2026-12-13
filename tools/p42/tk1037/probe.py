#!/usr/bin/env python3
"""TK-1037 event-driven retests: sensor probe and label marginals over the TK-1029 rows (`retests.csv`). Label-blind by construction: `sensors` never reads an outcome column,
`labels` writes a separate file keyed by row id and is never joined with the sensor file before the preregs of TK-1036 / TK-1037 are in the Chronicle.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python probe.py rows    <retests.csv> <outdir>             -> rows_retest.csv, rows_K.csv, rows_Kprime.csv
       PYTHONPATH=...                                                    probe.py sensors <rows.csv> <out.csv> [spot]      -> one line per row, decision time D, reference time R
       PYTHONPATH=...                                                    probe.py labels  <rows.csv> <out.csv>             -> FALL4 / FP4 from the decision price (path to D + 4 h)
Row file columns: id, period, sym, D (decision time ms), R (reference time ms: t_break for retests, `ent` for the rt exits), plus `ext`, `kind` where known.
Decision time: arm A / stage A = t_in; arm K = min(t_in, rt trigger) for rt exits (t_in for trail rows); arm K' (every rt exit, 441) = rt trigger = ext - 4 ms (fill = trigger + the 4 ms headline delay; the run reads the trigger from the engine order log).
Every window ends at D inclusive (the span is cut at D + 1 ms): the last 10-s bin of the wave peak holds only prints with T <= D. Reader: tools/p42/tk985/ev_tape.py (srv copy /data/tk985/code-s1b-a3), tick store as TK-1029, days >= 14.11.2026 never opened.
"""
import csv
import os
import sys
import time
import datetime as dt

import numpy as np

import ev_tape as T

DELAY = 4
SPOT = "/data/spot/tick-store"
MAP = "/data/spot/list/map.tsv"
H4 = 4 * 3_600_000
LIQ2 = os.environ.get("TK1037_LIQ2", "/data/tk1037/liq/all")


def last_before(t, p, x):
    i = int(np.searchsorted(t, x, "right")) - 1
    return (int(p[i]), int(t[i])) if i >= 0 else (0, 0)


def make_rows(src, outdir):
    R = list(csv.DictReader(open(src)))
    ret = [r for r in R if r["cls"] in ("held", "failed")]
    trig = lambda r: int(r["ext"]) - DELAY
    sets = {
        "rows_retest.csv": [(r, int(r["t_in"]), int(r["t_break"])) for r in ret],
        "rows_K.csv": [(r, min(int(r["t_in"]), trig(r)) if r["kind"] == "rt" else int(r["t_in"]), int(r["t_break"])) for r in ret if int(r["t_in"]) < int(r["ext"])],
        "rows_Kprime.csv": [(r, trig(r), int(r["ent"])) for r in R if r["kind"] == "rt"],
    }
    for name, rows in sets.items():
        rows.sort(key=lambda x: x[1])
        with open(os.path.join(outdir, name), "w", newline="") as f:
            w = csv.writer(f); w.writerow(["id", "period", "sym", "D", "R", "t_in", "ext", "kind"])
            for r, d, ref in rows:
                w.writerow([f'{r["sym"]}_{r["ent"]}', r["period"], r["sym"], d, ref, r.get("t_in", ""), r["ext"], r["kind"]])
        print(name, len(rows))


def liq(sym, a, b):
    ok, nb, ns, nbn, n = True, 0, 0, 0.0, 0
    h = a // 3_600_000 * 3_600_000
    while h <= b:
        name = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc).strftime('%Y-%m-%d_%H') + ".parquet"
        path = next((q for q in (f"{T.LIQ_ROOT}/{name}", f"{LIQ2}/{name}") if os.path.exists(q)), None)   # LIQ2 = the hour files fetched for this task (gate 0 e)
        if path is None:
            ok = False
        else:
            rows, d = T.read_liq_hour(path, sym)
            if rows == 0:
                ok = False
            elif d:
                for s, tt, nt in zip(d["side"], d["event_time"], d["notional"]):
                    if a < tt <= b:
                        n += 1
                        if s == "SELL":
                            ns += 1
                        else:
                            nb += 1; nbn += nt
        h += 3_600_000
    return ok, n, nb, ns, nbn


def sensors(src, out, with_spot):
    rows = list(csv.DictReader(open(src)))
    S = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
    B = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
    sp_map = {}
    if with_spot:
        for ln in open(MAP):
            a = ln.rstrip("\n").split("\t")
            if len(a) >= 3 and a[1] != "-":
                sp_map[a[0]] = a[1]
        SP = T.Store(SPOT, SPOT)
    res, t0 = [], time.time()
    for k, r in enumerate(rows):
        per, sym, d, ref = r["period"], r["sym"], int(r["D"]), int(r["R"])
        o = dict(id=r["id"], period=per, sym=sym, D=d, R=ref, lag_ref_s=(d - ref) / 1000.0)
        t, p, v, b, okd = S[per].span(sym, min(d, ref) - 3_600_000, d + 1)
        o["tape_ok"] = int(len(okd) > 0 and all(okd.values()))
        for w in (10, 60):
            i = int(np.searchsorted(t, d - w * 1000, "right"))            # (D - w, D]
            o[f"n{w}"], o[f"v{w}"], o[f"buy{w}"] = int(len(t) - i), float(v[i:].sum()), float(v[i:][b[i:]].sum())
        i0, i00 = int(np.searchsorted(t, ref - 60_000, "left")), int(np.searchsorted(t, ref - 3_600_000, "left"))
        o["base10"] = float(v[i00:i0].sum()) / 354.0 if i0 > i00 else 0.0
        o["n_hour"] = int(i0 - i00)
        if i0 > i00:
            pp = p[i00:i0].astype(float); o["range_pre_bps"] = (pp.max() - pp.min()) / pp[-1] * 1e4
        wa = int(np.searchsorted(t, ref - 60_000, "left"))
        if len(t) > wa:
            kk = ((t[wa:] - (ref - 60_000)) // 10_000).astype(np.int64)
            o["wave_peak10"] = float(np.bincount(kk, weights=v[wa:]).max())
        pa, _ = last_before(t, p, d - 10_000); pb_, _ = last_before(t, p, d - 300_000); pc, _ = last_before(t, p, d)
        o["ret10_bps"] = (pc / pa - 1) * 1e4 if pa else float("nan")
        o["own_ret300_bps"] = (pc / pb_ - 1) * 1e4 if pb_ else float("nan")
        if sym != "BTCUSDT":
            bt, bp, _bv, _bb, bokd = B[per].span("BTCUSDT", d - 900_000, d + 1)
            p1, _ = last_before(bt, bp, d); p0, _ = last_before(bt, bp, d - 300_000)
            o["btc_ok"] = int(len(bokd) > 0 and all(bokd.values()))
            o["btc_ret300_bps"] = (p1 / p0 - 1) * 1e4 if p0 and p1 else float("nan")
        ok, n, nb, ns, nbn = liq(sym, d - 300_000, d)
        o.update(liq_ok=int(ok), liq_n300=n, liq_short300=nb, liq_long300=ns, liq_shortusd300=nbn)
        if with_spot:
            ssym = sp_map.get(sym); o["spot_sym"] = ssym or ""
            if ssym:
                st, sp, _a, _b, sokd = SP.span(ssym, d - 120_000, d + 1)
                o["spot_ok"] = int(len(sokd) > 0 and all(sokd.values()))
                o["spot_n10"] = int(len(st) - np.searchsorted(st, d - 10_000, "right")); o["spot_n60"] = int(len(st) - np.searchsorted(st, d - 60_000, "right"))
                ps, ts = last_before(st, sp, d)
                if ps:
                    o["spot_age_ms"] = int(d - ts); o["basis_bps"] = (pc / ps - 1) * 1e4
                    ps2, ts2 = last_before(st, sp, d - 60_000); pf2, tf2 = last_before(t, p, d - 60_000)
                    o["basis60_bps"] = (pf2 / ps2 - 1) * 1e4 if ps2 and tf2 and ts2 > d - 70_000 else float("nan")
        res.append(o)
        if k % 80 == 0:
            print(k, len(rows), round(time.time() - t0), flush=True)
    keys = sorted({k for o in res for k in o}, key=lambda s: (s not in ("id", "period", "sym", "D", "R"), s))
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys); w.writeheader(); w.writerows(res)
    print("done", len(res), round(time.time() - t0))


def labels(src, out):
    rows = list(csv.DictReader(open(src)))
    S = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
    res, ages = [], []
    for r in rows:
        d = int(r["D"])
        t, p, _v, _b, okd = S[r["period"]].span(r["sym"], d - 900_000, d + H4 + 1)   # critic re-check item 1: a 1-ms span gave p0 = 0 and forced «+2,5 % first»
        full = int(d + H4 < T.LAST_MS and len(okd) > 0 and all(okd.values()))
        p0, t0 = last_before(t, p, d)
        assert p0 > 0, f"no print in the 900 s before D for {r['id']}"
        ages.append(d - t0)
        i = int(np.searchsorted(t, d, "right"))
        q = p[i:].astype(float)
        dn = np.nonzero(q <= p0 * 0.95)[0]; up = np.nonzero(q >= p0 * 1.025)[0]
        jd, ju = (int(dn[0]) if len(dn) else None), (int(up[0]) if len(up) else None)
        down_first = int(jd is not None and (ju is None or jd < ju))
        up_first = int(ju is not None and (jd is None or ju <= jd))
        res.append(dict(id=r["id"], win_full=full, fall4=int(jd is not None), fp4=down_first, up_first=up_first, neither=int(not down_first and not up_first)))
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(res[0])); w.writeheader(); w.writerows(res)
    ag = np.array(ages)
    print("done", len(res), "age of the last print before D, ms: median", int(np.median(ag)), "p90", int(np.quantile(ag, .9)), "max", int(ag.max()), "rows with age > 1 s:", int((ag > 1000).sum()))


if __name__ == "__main__":
    m = sys.argv[1]
    if m == "rows":
        make_rows(sys.argv[2], sys.argv[3])
    elif m == "sensors":
        sensors(sys.argv[2], sys.argv[3], len(sys.argv) > 4 and sys.argv[4] == "spot")
    elif m == "labels":
        labels(sys.argv[2], sys.argv[3])
