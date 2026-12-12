#!/usr/bin/env python3
"""TK-1024 gate G0(b): the chain to L-757. Reads the stored TK-903 gate cell `c5n` (K5N, e 0,3; 01.01–04.12.2026, 500 $ margin, lev 5, p = 3) and a fresh re-run of the same key line
with the frozen binary; prints n, Σ $ (= engine net x 5), and whether every window is byte-equal (`fwd`: the stored file is a byte prefix).  L-757: 334 trades, Σ +1 014,5 $.

  python3 g0b.py <fresh root with <w>/c5n/short-trades.csv>        (srv; stdlib + /data/tk985/code-s1b-a3/ev_tape for the window table)
"""
import csv
import sys

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

FRESH = sys.argv[1]
STORED = "/data/tk903/gate"
WINS = ["m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc", "n1", "fwd"]


def read(path, w):
    t0, lo, hi = T.WINDOWS[w]
    b = T.ms_of(t0)
    n, tot = 0, 0.0
    for r in csv.DictReader(open(path, encoding="utf-8")):
        d = T.day_str(b + int(r["entry_ms"]))
        if not (lo <= d <= hi):
            continue
        if w == "fwd" and d > T.FWD_FORCED_AFTER and r["kind"] == "forced":
            continue
        n += 1
        tot += float(r["net"]) * 5
    return n, tot


def main():
    tot = {"stored": [0, 0.0], "fresh": [0, 0.0]}
    for w in WINS:
        sp = f"{STORED}/{'fwd' if w == 'fwd' else 'hist/' + w}/c5n/short-trades.csv"
        fp = f"{FRESH}/{w}/c5n/short-trades.csv"
        a, b = open(sp, "rb").read(), open(fp, "rb").read()
        eq = (a == b) if w != "fwd" else b.startswith(a)
        ns, ts = read(sp, w)
        nf, tf = read(fp, w)
        tot["stored"][0] += ns; tot["stored"][1] += ts; tot["fresh"][0] += nf; tot["fresh"][1] += tf
        print(f"{w}: stored {ns} trades {ts:+.2f} $ | fresh {nf} trades {tf:+.2f} $ | byte-equal {'yes' if eq else 'NO'}")
    for k, (n, t) in tot.items():
        print(f"TOTAL {k}: {n} trades, Σ {t:+.1f} $   (L-757: 334 trades, +1 014,5 $)")


main()
