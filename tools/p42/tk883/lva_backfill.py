#!/usr/bin/env python3
"""TK-883: the REST backfill file of one collector day (`backfill-binance-*.tsv.zst`, rows `rt`: lost ids the collector filled from REST) -> per-coin arrays of transact_time offsets (uint32 ms from the day start).
The paper bot's `follow()` ignores this file ("lost ids are not backfilled"). srv only.
  python3 lva_backfill.py <day> <out dir> <symbols.csv-list file>
Writes <out>/<day>/<SYM>.bf.npy (sorted by time) and <out>/<day>/bf-stats.json.
"""
import datetime
import glob
import json
import os
import subprocess
import sys

import numpy as np

DAY = 86_400_000
BOX = "u677479@u677479.your-storagebox.de"


def main(day, out, symfile):
    d0 = int(datetime.datetime.fromisoformat(day).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)
    want = set(open(symfile).read().strip().split(","))
    od = os.path.join(out, day)
    tmp = os.path.join(out, "_box", day)
    os.makedirs(od, exist_ok=True)
    os.makedirs(tmp, exist_ok=True)
    ssh = "ssh -p 23 -i /root/.ssh/id_box -o BatchMode=yes -o StrictHostKeyChecking=accept-new"
    subprocess.run(["rsync", "-a", "-e", ssh, "--include=backfill-*.tsv.zst", "--exclude=*", f"{BOX}:alpha/collect/binance/{day}/", tmp + "/"], check=True)
    cols, rows, kept, other = {}, 0, 0, {}
    for p in sorted(glob.glob(os.path.join(tmp, "backfill-*.tsv.zst"))):
        proc = subprocess.Popen(["zstd", "-dcq", p], stdout=subprocess.PIPE, text=True, encoding="utf-8")
        for ln in proc.stdout:
            f = ln.rstrip("\n").split("\t")
            other[f[0]] = other.get(f[0], 0) + 1
            if f[0] != "rt" or f[2] not in want:
                continue
            rows += 1
            t = int(f[4])
            if d0 <= t < d0 + DAY:
                cols.setdefault(f[2], []).append(t - d0)
                kept += 1
        proc.wait()
        os.remove(p)
    for s, v in cols.items():
        np.save(os.path.join(od, f"{s}.bf.npy"), np.sort(np.asarray(v, dtype=np.uint32)))
    json.dump({"day": day, "rt_rows_want": rows, "rows_in_day": kept, "coins": len(cols), "line_kinds": other}, open(os.path.join(od, "bf-stats.json"), "w"), indent=1)
    print(day, "bf rows in day", kept, "coins", len(cols), other, flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:4])
