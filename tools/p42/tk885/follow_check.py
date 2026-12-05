#!/usr/bin/env python3
"""TK-885 data fix check: the bot's own `follow()` (tools/p42/tk855/tk855_fwdbot.py, with the REST backfill rows `rt`) run on a closed collector day, rows kept as uint32 transact-time offsets (a sink instead of the
.csv files), against the TK-883 arrays of the same day: `<SYM>.npy` (websocket rows as the old `follow()` read them) + `<SYM>.bf.npy` (the `rt` rows of the day's backfill file). Per coin the sorted offsets must be equal.
Then the n60 / nc24 / h3 feature on the new offsets is compared with the archive zips by the TK-883 `lva_compare.py` machinery (run that separately: `lva_compare.py <work> ...`, scenario `cb`).
srv only; the day's shards are fetched from the Storage Box into BOT_COL/<day>/ and removed.

  BOT_ROOT=/data/tk885/chk BOT_COL=/data/tk885/col python3 follow_check.py <day> <TK-883 work dir> <symbols.csv-list file> <out dir>
Writes <out>/<day>.json and the per-coin arrays <out>/<day>/<SYM>.new.npy (for lva_compare).
"""
import array
import datetime
import json
import os
import subprocess
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk855"))
import tk855_fwdbot as B  # noqa: E402

BOX = "u677479@u677479.your-storagebox.de"
DAY = 86_400_000


def fetch(day):
    d = os.path.join(B.COL, day)
    os.makedirs(d, exist_ok=True)
    ssh = "ssh -p 23 -i /root/.ssh/id_box -o BatchMode=yes -o StrictHostKeyChecking=accept-new"
    subprocess.run(["rsync", "-a", "-e", ssh, "--include=trade*.tsv.zst", "--include=backfill-*.tsv.zst", "--exclude=*", f"{BOX}:alpha/collect/binance/{day}/", d + "/"], check=True)
    return d


def main(day, work, symfile, out):
    d0 = int(datetime.datetime.fromisoformat(day).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)
    syms = open(symfile).read().strip().split(",")
    os.makedirs(os.path.join(B.ROOT, "state"), exist_ok=True)
    stp = os.path.join(B.ROOT, "state", f"follow-{day}.json")
    if os.path.exists(stp):
        os.remove(stp)
    cold = fetch(day)
    sinks = {}

    class Sink:
        def __init__(self):
            self.a = array.array("I")

        def write(self, line):
            self.a.append(int(line.split(",")[5]) - d0)

    B.follow(day, d0 + DAY, syms, sink=lambda s: sinks.setdefault(s, Sink()))
    os.makedirs(os.path.join(out, day), exist_ok=True)
    res = {"day": day, "coins": 0, "rows_new": 0, "rows_old_ws": 0, "rows_bf": 0, "coins_differing": 0, "rows_only_new": 0, "rows_only_ref": 0, "examples": []}
    for s in syms:
        new = np.sort(np.frombuffer(sinks[s].a, dtype=np.uint32)) if s in sinks else np.zeros(0, np.uint32)
        p, pb = os.path.join(work, day, f"{s}.npy"), os.path.join(work, day, f"{s}.bf.npy")
        ws = np.load(p) if os.path.exists(p) else np.zeros(0, np.uint32)
        bf = np.load(pb) if os.path.exists(pb) else np.zeros(0, np.uint32)
        ref = np.sort(np.concatenate([ws, bf]))
        res["coins"] += 1
        res["rows_new"] += len(new)
        res["rows_old_ws"] += len(ws)
        res["rows_bf"] += len(bf)
        if len(new) != len(ref) or not np.array_equal(new, ref):
            res["coins_differing"] += 1
            u = np.setdiff1d(new, ref)
            v = np.setdiff1d(ref, new)
            res["rows_only_new"] += abs(len(new) - len(ref)) if not len(u) and not len(v) else len(u)
            res["rows_only_ref"] += len(v)
            if len(res["examples"]) < 10:
                res["examples"].append({"sym": s, "new": len(new), "ref": len(ref)})
        np.save(os.path.join(out, day, f"{s}.new.npy"), new)
    json.dump(res, open(os.path.join(out, f"{day}.json"), "w"), indent=1)
    print(json.dumps(res))
    subprocess.run(["rm", "-rf", cold])


if __name__ == "__main__":
    main(*sys.argv[1:5])
