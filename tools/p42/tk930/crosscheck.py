#!/usr/bin/env python3
"""TK-930 cross-checks of the reconstructed book against independent sources (outcome-blind).

  python3 crosscheck.py <run meta.jsonl> <zipdir> <out bd.jsonl> [n=120]

Sample: every k-th extracted event with status ok (sorted by t), n events. For each:
  bookDepth — Binance archive bookDepth of the event day (TK-927 reader `tk927/book.py`): every 30-s snapshot inside [t − 60 s, t + 60 s]
              -> {sym, t_in, t_ref = t, snaps [[dt_s, a02, a1, b02, b1], ...]} (report.py compares my Σ within 1 % at the same ms);
  touch time — for touches: the ms of the lowest trade in the pivot minute from our tick store (`tk911/tick.py`) vs the CHFT trades one.
The zips are deleted after reading.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk927"))
sys.path.insert(0, os.path.join(HERE, "..", "tk911"))
sys.path.insert(0, os.path.join(HERE, ".."))
import book as b927  # noqa: E402


def main(meta, zipdir, out, n=120):
    ms = [json.loads(x) for x in open(meta)]
    ms = sorted([m for m in ms if m["status"] == "ok"], key=lambda m: m["t"])
    k = max(1, len(ms) // n)
    pick = ms[::k][:n]
    os.makedirs(zipdir, exist_ok=True)
    import urllib.request

    res, tdiff = [], []
    for m in pick:
        s, t = m["sym"], m["t"]
        d = b927.day_of(t)
        p = f"{zipdir}/{s}-bookDepth-{d}.zip"
        try:
            if not os.path.exists(p):
                with urllib.request.urlopen(b927.URL.format(s=s, d=d), timeout=60) as r:
                    open(p, "wb").write(r.read())
            snaps = b927.read_zip(p)
        except Exception as ex:  # noqa: BLE001 — counted
            res.append(dict(sym=s, t_in=m["t_in"], t_ref=t, err=str(ex)))
            continue
        rows = []
        for ts in sorted(snaps):
            if t - 60_000 <= ts <= t + 60_000:
                bd = b927.bands(snaps[ts])
                if bd is not None:
                    rows.append([round((ts - t) / 1000, 3), *bd])
        res.append(dict(sym=s, t_in=m["t_in"], t_ref=t, snaps=rows))
        if m["ev"] == "touch":
            try:
                import tick

                x = tick.Tape("fut", s).span(m["t_in"], m["t_in"] + 60_000)
                if x is not None and len(x[0]):
                    tdiff.append(int(x[0][int(np.argmin(x[1]))]) - t)
            except Exception:  # noqa: BLE001
                pass
        os.remove(p)
    with open(out, "w") as f:
        for r in res:
            f.write(json.dumps(r) + "\n")
    td = np.abs(np.array(tdiff)) if tdiff else np.zeros(0)
    print(f"{len(pick)} events, bookDepth with snaps {sum(1 for r in res if r.get('snaps'))}, errors {sum(1 for r in res if 'err' in r)}; "
          f"touch time vs tick store: n {len(td)}, equal {int((td == 0).sum())}, <= 10 ms {int((td <= 10).sum())}, <= 1 s {int((td <= 1000).sum())}")


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], a[3], int(a[4]) if len(a) > 4 else 120)
