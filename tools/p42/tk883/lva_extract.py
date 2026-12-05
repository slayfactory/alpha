#!/usr/bin/env python3
"""TK-883: collector trade shards of one closed UTC day -> per-coin arrays of transact_time offsets (uint32 ms from the day start), the way the paper bot's `follow()` (`tools/p42/tk855/tk855_fwdbot.py`) reads them:
rows of the day's own shards only, `d0 <= T < d0 + 1 day`, aggregate id strictly increasing per coin (dedup), lost ids not backfilled, rows of the day that landed in the NEXT day's shard are not seen (known gap).
srv only (zstd CLI, Storage Box key /root/.ssh/id_box).

  python3 lva_extract.py <day YYYY-MM-DD> <out dir> <symbols.csv-list file> [workers]
Writes <out>/<day>/<SYM>.npy (uint32, sorted by read order) and <out>/<day>/stats.json (rows per shard / coin, max reorder, rows outside the day).
"""
import datetime
import json
import os
import subprocess
import sys
import glob
from concurrent.futures import ProcessPoolExecutor

import numpy as np

DAY = 86_400_000
BOX = "u677479@u677479.your-storagebox.de"


def day_ms(d):
    return int(datetime.datetime.fromisoformat(d).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)


def decode_shard(args):
    path, day, want = args
    d0 = day_ms(day)
    proc = subprocess.Popen(["zstd", "-dcq", path], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    ns, la, ll, last = 0, {}, {}, {}
    cols, before, after, dup, rows = {}, 0, 0, 0, 0
    for raw in proc.stdout:
        if not raw.endswith(b"\n"):
            break
        ln = raw.decode()
        f = ln.rstrip("\n").split("\t", 2) if ln[0] == "r" else ln.rstrip("\n").split("\t")
        ns2 = ns + int(f[1])
        if f[0] == "t":
            s = f[4]
            E = ns2 // 1_000_000 - int(f[2])
            T = E - int(f[3])
            a = la.get(s, 0) + int(f[5])
            first = ll.get(s, 0) + int(f[9])
            la[s], ll[s] = a + 1, first + int(f[8]) + 1
            if s in want:
                rows += 1
                if T < d0:
                    before += 1
                elif T >= d0 + DAY:
                    after += 1
                elif a > last.get(s, -1):
                    cols.setdefault(s, []).append(T - d0)
                    last[s] = a
                else:
                    dup += 1
        ns = ns2
    proc.kill()
    proc.wait()
    return os.path.basename(path), {s: np.asarray(v, dtype=np.uint32) for s, v in cols.items()}, {"rows_want": rows, "before_day": before, "after_day": after, "dup_or_old_id": dup}


def main(day, out, symfile, workers="4"):
    want = set(open(symfile).read().strip().split(","))
    od = os.path.join(out, day)
    os.makedirs(od, exist_ok=True)
    tmp = os.path.join(out, "_box", day)
    os.makedirs(tmp, exist_ok=True)
    ssh = "ssh -p 23 -i /root/.ssh/id_box -o BatchMode=yes -o StrictHostKeyChecking=accept-new"
    subprocess.run(["rsync", "-a", "-e", ssh, "--include=trade*.tsv.zst", "--exclude=*", f"{BOX}:alpha/collect/binance/{day}/", tmp + "/"], check=True)
    shards = sorted(glob.glob(os.path.join(tmp, "trade*.tsv.zst")))
    stats = {"day": day, "shards": {}}
    seen = {}
    with ProcessPoolExecutor(int(workers)) as ex:
        for name, cols, st in ex.map(decode_shard, [(p, day, want) for p in shards]):
            stats["shards"][name] = {**st, "coins": len(cols), "rows_kept": int(sum(len(v) for v in cols.values()))}
            for s, v in cols.items():
                if s in seen:
                    stats.setdefault("coin_in_two_shards", []).append(s)
                    v = np.concatenate([np.load(os.path.join(od, f"{s}.npy")), v])
                np.save(os.path.join(od, f"{s}.npy"), v)
                seen[s] = len(v)
    for p in shards:
        os.remove(p)
    stats["coins"] = len(seen)
    stats["rows"] = int(sum(seen.values()))
    json.dump(stats, open(os.path.join(od, "stats.json"), "w"), indent=1)
    print(day, "coins", len(seen), "rows", stats["rows"], flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
