#!/usr/bin/env python3
"""TK-874: hot-last-hour skip flags h1 / h2 for the engine candidate table (`breakout tick --ftab`), added to an existing TK-867 ftab (keeps its columns).

  python3 ftab_h.py <ftab in.csv> <T0 yyyy-mm-dd of the window> <ftab out.csv>        (srv, venv python with numpy / numba / pandas; reads tape.py of TK-864 and the tick store)

One row per candidate (sym, sig_ms relative to the window T0 = P42_T0). abs = T0 ms + sig_ms. Everything causal: only prints with t < abs signal ms.
  nc24, qv24   prints / quote volume ($ = price x qty) in [abs - 24 h, abs);   n60, qv60  the same in [abs - 60 min, abs)
  l685_n = n60 / (nc24 / 24),  l685_qv = qv60 / (qv24 / 24)          (the TK-874 definitions, `tk874_feat.py`)
  h1 = 1 if l685_n >= 1.25 AND natr30 <= 3      (H1 HOT-N-Q, cells C1 / C2)
  h2 = 1 if l685_qv >= 1.0 AND natr30 <= 3      (H2 HOT-QV-Q, cell C3)
natr30 above 3 -> 0 whatever the tape; natr30 undefined or no print in the 24 h -> empty (the engine lets the candidate pass). 1 = skip.
Tape sources: tick store (proven) -> aggTrades zip of the window trees -> the bot tree (/data/tk855/bot/tree/aggtrades, zip or plain csv: days of the forward window).
"""
import csv
import datetime as dt
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/tk864/code")
import tape as TP  # noqa: E402

DAY, HOUR = 86_400_000, 3_600_000
BOT = "/data/tk855/bot/tree/aggtrades"
HOT_N, HOT_QV, NATR_CUT = 1.25, 1.0, 3.0
NEW = ["n60", "nc24", "qv60", "qv24", "l685_n", "l685_qv", "h1", "h2"]


_ZIP_WINDOWS = TP.read_day_zip


def read_day_zip2(sym, d):
    """TP.read_day_zip + the bot tree (zip or the plain csv of the last days)."""
    r = _ZIP_WINDOWS(sym, d)
    if r is not None:
        return r
    date = TP.day_date(d)
    zp, cp = f"{BOT}/{sym}/{sym}-aggTrades-{date}.zip", f"{BOT}/{sym}/{sym}-aggTrades-{date}.csv"
    use = dict(usecols=["price", "quantity", "transact_time", "is_buyer_maker"], dtype={"price": np.float64, "quantity": np.float64, "transact_time": np.int64})
    if os.path.exists(zp):
        import zipfile
        with zipfile.ZipFile(zp) as zf, zf.open(f"{sym}-aggTrades-{date}.csv") as fh:
            df = pd.read_csv(fh, **use)
    elif os.path.exists(cp):
        df = pd.read_csv(cp, **use)
    else:
        return None
    t = df["transact_time"].to_numpy()
    p = np.rint(df["price"].to_numpy() * 1e8).astype(np.int64)
    q = df["quantity"].to_numpy()
    col = df["is_buyer_maker"]
    bm = col.to_numpy() if col.dtype == bool else col.astype(str).str.lower().eq("true").to_numpy()
    if len(t) > 1 and np.any(np.diff(t) < 0):
        o = np.argsort(t, kind="stable")
        t, p, q, bm = t[o], p[o], q[o], bm[o]
    return t, p, q, bm


TP.read_day_zip = read_day_zip2


def feats(tape, sig):
    """-> dict of NEW (floats) or None if there is no print in [sig - 24 h, sig)."""
    t, p, q, _ = tape.span(sig - DAY, sig - 1)
    if len(t) == 0:
        return None
    notional = p.astype(np.float64) * q / 1e8
    k = int(np.searchsorted(t, sig - HOUR, "left"))
    n24, n60 = float(len(t)), float(len(t) - k)
    qv24, qv60 = float(notional.sum()), float(notional[k:].sum())
    return {"n60": n60, "nc24": n24, "qv60": qv60, "qv24": qv24, "l685_n": n60 / (n24 / 24), "l685_qv": qv60 / (qv24 / 24) if qv24 else float("nan")}


def main(fin, t0, fout):
    base = int(dt.datetime.strptime(t0, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    rows = list(csv.DictReader(open(fin)))
    cols = list(rows[0].keys()) if rows else ["sym", "sig_ms", "natr30"]
    by = {}
    for i, r in enumerate(rows):
        by.setdefault(r["sym"], []).append(i)
    out = [None] * len(rows)
    undefined = 0
    for sym, idx in by.items():
        tape = TP.Tape(sym, keep=4)
        for i in idx:
            r = rows[i]
            nat = float(r["natr30"]) if r.get("natr30", "") != "" else None
            f = feats(tape, base + int(r["sig_ms"])) if nat is not None and nat <= NATR_CUT else None
            o = {c: "" for c in NEW}
            if nat is not None and nat > NATR_CUT:
                o["h1"] = o["h2"] = "0"
            elif nat is not None and f is not None:
                o.update({c: f"{f[c]:.10g}" for c in ("n60", "nc24", "qv60", "qv24", "l685_n", "l685_qv")})
                o["h1"] = str(int(f["l685_n"] >= HOT_N))
                o["h2"] = str(int(f["l685_qv"] >= HOT_QV)) if np.isfinite(f["l685_qv"]) else ""
            else:
                undefined += 1
            out[i] = o
    with open(fout, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(cols + NEW)
        for r, o in zip(rows, out):
            w.writerow([r[c] for c in cols] + [o[c] for c in NEW])
    n1 = sum(1 for o in out if o["h1"] == "1")
    n2 = sum(1 for o in out if o["h2"] == "1")
    sys.stderr.write(f"ftab_h: {len(rows)} candidates, h1 = 1: {n1}, h2 = 1: {n2}, undefined (natr30 <= 3 without tape or natr30 empty): {undefined} -> {fout}\n")


if __name__ == "__main__":
    main(*sys.argv[1:4])
