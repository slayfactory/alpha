#!/usr/bin/env python3
"""TK-952: decode the sample-coin rows copied by ours_extract.sh into per-symbol arrays (our Binance collector, bookTicker + aggTrade).

Input line: "<rx ns since file start>\t<raw collector line>" (docs/collector-ws-format.md); the first line "#BASE\t<abs rx ns>".
Per-symbol deltas (du, da, f) restart in every file (first row of a symbol in a file is absolute), so each file is decoded alone.
Output per day: <out>/<sym>.npz with
  b_rx, b_E, b_T, b_u, b_bid, b_bq, b_ask, b_aq, b_file      (bookTicker rows, file order inside a file)
  t_rx, t_E, t_T, t_a, t_p, t_q, t_f, t_l, t_m, t_file       (aggTrade rows)
  r_a, r_T, r_p, r_q, r_f, r_l                               (REST backfill rows of lost aggTrades)
and <out>/_conn.json — c rows (connected / subscribed / closed) per file with abs rx ms.
"""
import glob
import io
import json
import os
import sys
from collections import defaultdict

import numpy as np
import zstandard


def lines(path):
    with open(path, "rb") as fh:
        r = zstandard.ZstdDecompressor().stream_reader(fh, read_across_frames=True)
        yield from io.TextIOWrapper(r, encoding="utf-8", errors="replace")


def decode_file(it, fid, acc, conn, keep_b=None):
    """Decode one extracted file (iterator of lines) into acc[sym][kind] lists; c rows -> conn list.
    keep_b {sym: set of UTC hours}: bookTicker rows of those symbols are kept only in these hours (BTC / ETH / ZEC: memory)."""
    base = None
    last_u, last_a, last_l = {}, {}, {}
    for ln in it:
        ln = ln.rstrip("\n")
        if not ln:
            continue
        c = ln.split("\t")
        if c[0] == "#BASE":
            base = int(c[1])
            continue
        if c[1] == "rt":  # backfill: rt, ts_ms, sym, a, T, p, q, f, l, m, ...
            s = c[3]
            acc[s]["r"].append((int(c[4]), int(c[5]), float(c[6]), float(c[7]), int(c[8]), int(c[9])))
            continue
        if base is None:
            continue
        rx = base + int(c[0])
        rms = rx // 1_000_000
        k = c[1]
        if k == "b":
            s = c[5]
            E = rms - int(c[3])
            u = last_u.get(s, 0) + int(c[6])
            last_u[s] = u
            if keep_b is not None and s in keep_b and (E // 3600_000) % 24 not in keep_b[s]:
                continue
            acc[s]["b"].append((rx, E, E - int(c[4]), u, float(c[7]), float(c[8]), float(c[9]), float(c[10]), fid))
        elif k == "t":
            s = c[5]
            E = rms - int(c[3])
            a = last_a.get(s, 0) + int(c[6])
            first = last_l.get(s, 0) + int(c[10])
            last_a[s] = a + 1
            lst = first + int(c[9])
            last_l[s] = lst + 1
            acc[s]["t"].append((rx, E, E - int(c[4]), a, float(c[7]), float(c[8]), first, lst, c[11] == "1", fid))
        elif k == "c":
            conn.append({"file": fid, "rx_ms": rms, "what": c[3], "detail": c[4] if len(c) > 4 else ""})


BK = ("rx", "E", "T", "u", "bid", "bq", "ask", "aq", "file")
TK = ("rx", "E", "T", "a", "p", "q", "f", "l", "m", "file")
RK = ("a", "T", "p", "q", "f", "l")


KEYS = (("b", BK), ("t", TK), ("r", RK))
CHUNK = 500_000  # rows per symbol and kind held as Python tuples before conversion to numpy (memory: tuples ≈ 10 × numpy)


def _dt(k):
    return np.float64 if k in ("bid", "bq", "ask", "aq", "p", "q") else (np.bool_ if k == "m" else np.int64)


def flush(acc, chunks, force=False):
    """move per-symbol tuple lists longer than CHUNK (all if force) into numpy column chunks."""
    for s, a in acc.items():
        for kind, keys in KEYS:
            rows = a.get(kind)
            if rows and (force or len(rows) >= CHUNK):
                cols = list(zip(*rows))
                chunks[s][kind].append({k: np.array(c, dtype=_dt(k)) for k, c in zip(keys, cols)})
                a[kind] = []


def to_arrays(ch_s):
    out = {}
    for kind, keys in KEYS:
        parts = ch_s.get(kind, [])
        for k in keys:
            out[f"{kind}_{k}"] = np.concatenate([p[k] for p in parts]) if parts else np.zeros(0, dtype=_dt(k))
    return out


def main(src, out, keep=None):
    keep_b = {k: set(v) for k, v in json.loads(keep).items()} if keep else None
    os.makedirs(out, exist_ok=True)
    acc = defaultdict(lambda: defaultdict(list))
    conn = []
    files = sorted(glob.glob(os.path.join(src, "*.txt.zst")))
    names = [os.path.basename(f)[: -len(".txt.zst")] for f in files]
    chunks = defaultdict(lambda: defaultdict(list))

    def gen(f):
        for n, ln in enumerate(lines(f)):
            if n % CHUNK == CHUNK - 1:
                flush(acc, chunks)
            yield ln

    for i, f in enumerate(files):
        decode_file(gen(f), i, acc, conn, keep_b)
        flush(acc, chunks, force=True)
    for s in list(chunks):
        A = to_arrays(chunks.pop(s))  # free each symbol's chunks as it is saved (peak memory)
        np.savez(os.path.join(out, f"{s}.npz"), **A)
        print(s, len(A["b_u"]), len(A["t_a"]), len(A["r_a"]), flush=True)
    json.dump({"files": names, "conn": conn}, open(os.path.join(out, "_conn.json"), "w"))


if __name__ == "__main__":
    main(*sys.argv[1:])
