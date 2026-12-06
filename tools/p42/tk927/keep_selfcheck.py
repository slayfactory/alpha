#!/usr/bin/env python3
"""TK-927 self-check of keep_book.py on one real collector day: every kept window vs an independent full Python decode of the day's book shards
(zstandard stream reader, no awk, all rows of the coin), compared row by row after the same «drop equal consecutive states» rule.

  python3 keep_selfcheck.py <collector day dir> <keep day dir> [sym ...]
"""
import glob
import io
import json
import os
import sys

import zstandard


def decode(path, syms):
    """(T ms, bid, bsz, ask, asz) of the coins in `syms` from one shard; T = rx − lag − ET (docs/collector-ws-format.md)."""
    out = {s: [] for s in syms}
    with open(path, "rb") as f:
        r = io.TextIOWrapper(zstandard.ZstdDecompressor(max_window_size=1 << 27).stream_reader(f, read_across_frames=True), encoding="utf-8")
        rx = None
        for line in r:
            c = line.rstrip("\n").split("\t")
            if len(c) < 2:
                continue
            try:
                d = int(c[1])
            except ValueError:
                continue
            rx = d if rx is None else rx + d
            if c[0] == "b" and c[4] in out:
                out[c[4]].append([rx // 1_000_000 - int(c[2] or 0) - int(c[3] or 0), c[6], c[7], c[8], c[9]])
    return out


def holds(path, syms, n=2_000_000):
    """Does the shard carry any of `syms` (first n lines; a coin sits on one shard per session)?"""
    with open(path, "rb") as f:
        r = io.TextIOWrapper(zstandard.ZstdDecompressor(max_window_size=1 << 27).stream_reader(f, read_across_frames=True), encoding="utf-8")
        for i, line in enumerate(r):
            if i >= n:
                return False
            c = line.split("\t", 5)
            if len(c) > 4 and c[0] == "b" and c[4] in syms:
                return True
    return False


def main(day, keep, syms):
    kept = [json.load(open(p)) for p in sorted(glob.glob(os.path.join(keep, "*.json")))]
    if syms:
        kept = [k for k in kept if k["sym"] in syms]
    want = sorted({k["sym"] for k in kept})
    rows = {s: [] for s in want}
    for f in sorted(glob.glob(os.path.join(day, "book*.tsv.zst"))):
        if not holds(f, set(want)):
            continue
        print(f"decode {os.path.basename(f)}", flush=True)
        for s, v in decode(f, want).items():
            rows[s] += v
    bad = 0
    for k in kept:
        allr = sorted(rows[k["sym"]], key=lambda r: r[0])
        before = [r for r in allr if r[0] < k["lo"] and r[0] >= k["lo"] - 600_000]
        ref, prev = [], None
        if before:
            ref.append([k["lo"]] + before[-1][1:])
            prev = before[-1][1:]
        for r in allr:
            if k["lo"] <= r[0] <= k["hi"] and r[1:] != prev:
                ref.append(r)
                prev = r[1:]
        ok = ref == k["rows"]
        bad += not ok
        print(f"{k['sym']} {k['ev']} {k['t']}: kept {len(k['rows'])} rows, independent {len(ref)} — {'EQUAL' if ok else 'DIFF'}")
    print(f"{len(kept) - bad} of {len(kept)} windows equal")
    return bad


if __name__ == "__main__":
    sys.exit(1 if main(sys.argv[1], sys.argv[2], sys.argv[3:]) else 0)
