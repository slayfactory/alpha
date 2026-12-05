#!/usr/bin/env python3
"""TK-895: prune closed days of our Binance collector on srv (owner 06.12: «записанный коллектором бинанс тоже можно удалять»).

Replaces collector-day-upload + collector-offload-delete (no more Storage Box copies). The only reader of the collector's Binance
shards is the paper bot `p42-fwdbot` (`tk855_fwdbot.py::follow()`): it reads a day only while the day is newer than the last archive
day of the newest forward tree `/data/p42-tk803/w-<D>` (the archive zip replaces it). So a day dir `/data/collect/binance/data/<day>`
is deleted when day <= last archive day AND day < yesterday UTC (today + yesterday are always kept).
  python3 prune_binance.py [--go]      # dry run without --go
"""
import argparse
import datetime
import glob
import os
import shutil

ROOT = "/data/collect/binance/data"
FWD = "/data/p42-tk803"

ap = argparse.ArgumentParser()
ap.add_argument("--go", action="store_true")
a = ap.parse_args()
last = None
for w in sorted(glob.glob(FWD + "/w-*"), reverse=True):
    if os.path.exists(os.path.join(w, "universe", "symbols-crypto.txt")) and os.path.isdir(os.path.join(w, "n2", "tree")):
        last = os.path.basename(w)[2:]
        break
if last is None:
    raise SystemExit("no forward tree - nothing deleted")
yesterday = (datetime.datetime.now(datetime.timezone.utc).date() - datetime.timedelta(days=1)).isoformat()
for d in sorted(os.listdir(ROOT)):
    p = os.path.join(ROOT, d)
    if len(d) == 10 and d[4] == "-" and os.path.isdir(p) and d <= last and d < yesterday:
        print(("delete " if a.go else "would delete ") + p, flush=True)
        if a.go:
            shutil.rmtree(p)
print(f"last archive day {last}, yesterday {yesterday}", flush=True)
