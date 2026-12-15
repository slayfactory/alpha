#!/usr/bin/env python3
"""TK-1107: own link tree for a window whose aggTrades links went dead (TK-1035 moved /data/p42-past to the Storage Box on 14.12, after the TK-1055 run).

  python3 stubs1107.py <src tree .../fix-wX/aggtrades> <dst tree> <stub root> [--dry] [--max-day YYYY-MM-DD]

For every link `<SYM>/<SYM>-aggTrades-<day>.zip` of the source tree: a live target stays linked; a dead target gets a stub (sparse file, size and mtime ns read from the tick-store `.tk` header, the key of the store:
size + mtime of the zip, as tools/p42/tk1055/fixmeta.py) and the new link points to the stub. The engine reads such a coin-day from the proven tick store (a hit never opens the zip), as it does for the 2025 stubs of TK-901.
`--max-day` leaves every later day out of the new tree (the engine never sees it). Non-zip files (csv days of the bot tree) are linked as they are.
No coin-day without a store file is faked: it is counted and left out (the engine then reports it as a missing day, as before). Own directories only; nothing outside <dst> and <stub root> is written.
"""
import os
import struct
import sys

STORE = "/data/p42-tk599/tick-store"
src, dst, stubs = (os.path.abspath(a) for a in sys.argv[1:4])    # absolute: the links must not depend on the cwd
dry = "--dry" in sys.argv
maxday = sys.argv[sys.argv.index("--max-day") + 1] if "--max-day" in sys.argv else "9999-12-31"
live = dead = made = nostore = 0
for sym in sorted(os.listdir(src)):
    for z in sorted(os.listdir(f"{src}/{sym}")):
        if "-aggTrades-" not in z or not z.endswith((".zip", ".csv")):
            continue
        if z.rsplit("-aggTrades-", 1)[1][:10] > maxday:
            continue
        p = f"{src}/{sym}/{z}"
        if os.path.exists(p) or not z.endswith(".zip"):
            live += 1
            tgt = os.path.realpath(p)
        else:
            dead += 1
            date = z.rsplit("-aggTrades-", 1)[1][:-4]
            tk = f"{STORE}/{sym}/{sym}-{date}.tk"
            if not os.path.exists(tk):
                nostore += 1
                continue
            h = open(tk, "rb").read(32)
            size, ms, mns = struct.unpack_from("<Q", h, 8)[0], struct.unpack_from("<Q", h, 16)[0], struct.unpack_from("<I", h, 24)[0]
            tgt = f"{stubs}/{sym}/{z}"
            if not dry:
                os.makedirs(f"{stubs}/{sym}", exist_ok=True)
                with open(tgt, "wb") as f:
                    f.truncate(size)
                os.utime(tgt, ns=(ms * 1_000_000_000 + mns, ms * 1_000_000_000 + mns))
            made += 1
        if not dry:
            os.makedirs(f"{dst}/{sym}", exist_ok=True)
            lk = f"{dst}/{sym}/{z}"
            if os.path.lexists(lk):
                os.unlink(lk)
            os.symlink(tgt, lk)
print(f"live {live} dead {dead} stubs made {made} no store file {nostore}" + (" (dry run)" if dry else ""))
