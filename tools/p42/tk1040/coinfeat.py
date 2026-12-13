#!/usr/bin/env python3
"""TK-1040 stage 1, step R1: the per-coin feature table by month (protocol §6.2), known BEFORE each month (windows end strictly before the 1st, UTC).

Per (month, coin): liq30 · vol30 · vol90 · ratio = vol30 / vol90 · s2 = share of hourly starts whose next-24 h max minute-high >= 1.10 x the open · s3 = p95 of the same rolling 24 h rise ·
age (days since the coin's first bar) · valid flags (>= 10 / >= 30 / >= 30 valid days; S2 / S3 >= 30 of the last 60 days with >= 60 minute bars) · in_pool (the coin is in the symbol list of a
window that owns entries of the month). Reuses `tools/p42/tk1003/feat.py` (`Coin`: day / dsum / span over `/data/bars/m42` + the window cache) — no second reader.
Gate G1 (masked rebuild): every bar of the month start on is zeroed and the table is rebuilt; the diff must be 0 (`--mask`). `--hind` writes the SAME-month look-ahead table (windows end at the month end;
the hindsight reference cell, printed, never a result).

  srv: PYTHONPATH=/data/tk1040/code /data/tk592/venv/bin/python -I coinfeat.py <out.csv> [--mask] [--hind] [--syms N] [--smoke]
"""
import csv
import datetime as dt
import os
import re
import sys

import numpy as np

sys.path.insert(1, "/data/tk1040/code")
sys.path.insert(1, "/data/tk985/code-s1b-a3")
sys.path.insert(1, "/data/tk1001/code")
import feat as F  # noqa: E402  (tools/p42/tk1003/feat.py copied beside)
import ev_tape as T  # noqa: E402

EPOCH = dt.date(1970, 1, 1)
MONTHS = [f"2025-{m:02d}" for m in range(8, 13)] + [f"2026-{m:02d}" for m in range(1, 12)]
SYMS = {  # P42_SYMS of /data/tk957/code/windows.sh (the engine's symbol list of each window)
    **{f"y{m:02d}": f"/data/tk904/w/y{m:02d}/symbols.txt" for m in range(8, 13)},
    **{f"m0{m}": f"/data/p42-tk700/universe/m0{m}.txt" for m in range(1, 7)},
    "wa": "/data/p42-tk621/wa/symbols-crypto.txt", "wb": "/data/p42-tk621/wb/symbols-crypto.txt", "wc": "/data/p42-tk790/syms-wc.txt",
}
LAST = dt.date(2026, 11, 13)


def eday(s):
    return (dt.date.fromisoformat(s) - EPOCH).days


def pool_by_month():
    """month -> set of symbols of every window that owns an entry day of the month."""
    out = {m: set() for m in MONTHS}
    for w, p in SYMS.items():
        t0, lo, hi = T.WINDOWS[w]
        syms = set(x for x in re.split(r"[\s,]+", open(p).read().strip()) if x)
        for m in MONTHS:
            a, b = f"{m}-01", f"{m}-31"
            if lo <= b and hi >= a:
                out[m] |= syms
    return out


class MCoin(F.Coin):
    mask = None

    def day(self, d):
        if self.mask is not None and d >= self.mask:
            return np.zeros((5, 1440), np.int64)
        return super().day(d)


def month_feats(co, d0):
    """features at 00:00 UTC of epoch day d0 from days < d0 only."""
    o = {}
    S30 = [s for s in (co.dsum(x) for x in range(d0 - 30, d0)) if s]
    S90 = [s for s in (co.dsum(x) for x in range(d0 - 90, d0)) if s]
    S60 = [s for s in (co.dsum(x) for x in range(d0 - 60, d0)) if s]
    med = lambda v: float(np.median(v)) if len(v) else float("nan")
    ok30 = len(S30) >= 10
    o["liq30"] = med([s[0] for s in S30]) if ok30 else float("nan")
    o["vol30"] = med([(s[2] - s[3]) / s[1] * 100 for s in S30]) if ok30 else float("nan")
    o["vol90"] = med([(s[2] - s[3]) / s[1] * 100 for s in S90]) if len(S90) >= 30 else float("nan")
    o["ratio"] = o["vol30"] / o["vol90"] if o["vol90"] == o["vol90"] and o["vol90"] > 0 and ok30 else float("nan")
    o["s2"] = o["s3"] = float("nan")
    if len(S60) >= 30:
        a = co.span((d0 - 60) * 1440, d0 * 1440 - 1)
        op, hi = a[0], a[1]
        n = len(op)
        if n >= 1440 * 2:
            w = np.lib.stride_tricks.sliding_window_view(hi, 1440)[::60]
            cnt = np.lib.stride_tricks.sliding_window_view((hi > 0).astype(np.int32), 1440)[::60].sum(1)
            st = op[: len(w) * 60 : 60]
            m = (st > 0) & (cnt >= 720)
            if m.sum() >= 24 * 10:
                rise = w.max(1)[m] / st[m] - 1.0
                o["s2"] = float((rise >= 0.10).mean())
                o["s3"] = float(np.percentile(rise, 95))
    o["age"] = d0 - co.first
    o["nv30"], o["nv60"], o["nv90"] = len(S30), len(S60), len(S90)
    return o


def main():
    out = sys.argv[1]
    mask, hind, smoke = "--mask" in sys.argv, "--hind" in sys.argv, "--smoke" in sys.argv
    pools = pool_by_month()
    months = MONTHS[:2] if smoke else MONTHS
    syms = sorted(set().union(*[pools[m] for m in months]))
    if smoke:
        syms = syms[:40]
    rows = []
    for k, sym in enumerate(syms):
        co = MCoin(sym)
        if not co.idx and not co.cn:
            continue
        for m in months:
            y, mo = int(m[:4]), int(m[5:])
            ny, nm = (y + 1, 1) if mo == 12 else (y, mo + 1)
            d0 = eday(f"{ny}-{nm:02d}-01") if hind else eday(f"{m}-01")
            if hind:
                d0 = min(d0, (LAST - EPOCH).days + 1)
            co.mask = d0 if mask else None
            if mask:
                co.sm, co.mem = {}, {}
            f = month_feats(co, d0)
            f.update(month=m, sym=sym, in_pool=int(sym in pools[m]))
            rows.append(f)
        if (k + 1) % 50 == 0:
            print(f"{k + 1}/{len(syms)} coins", file=sys.stderr, flush=True)
    keys = ["month", "sym", "in_pool", "liq30", "vol30", "vol90", "ratio", "s2", "s3", "age", "nv30", "nv60", "nv90"]
    with open(out, "w", newline="") as fh:
        w = csv.DictWriter(fh, keys)
        w.writeheader()
        for r in rows:
            w.writerow({k: (f"{r[k]:.8g}" if isinstance(r[k], float) else r[k]) for k in keys})
    print(f"wrote {out}: {len(rows)} rows, {len(syms)} coins, {len(months)} months", file=sys.stderr)


if __name__ == "__main__":
    main()
