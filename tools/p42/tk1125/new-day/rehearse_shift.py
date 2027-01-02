"""Glue: TK-1125 new-day chain, the rehearsal's download (`rehearse.sh`): the aggTrades zips of one day written again under the
name of another, every `transact_time` moved by the days between; nothing else of a row is touched.
usage: python3 -I rehearse_shift.py <src dir> <dest dir> <source day> <target day> <pairs.txt> <log>"""
import csv
import datetime
import hashlib
import io
import os
import sys
import zipfile
from concurrent.futures import ProcessPoolExecutor

SRC, DST, DAY, AS, PAIRS, LOG = sys.argv[1:7]
MOVE = (datetime.date.fromisoformat(AS) - datetime.date.fromisoformat(DAY)).days * 86_400_000


def one(sym):
    head = f"{SRC}/{sym}/{sym}-aggTrades-{DAY}.zip"
    with zipfile.ZipFile(head) as z:
        text = z.read(z.namelist()[0]).decode("utf-8")
    out = []
    for line in text.splitlines():
        c = line.split(",")
        if c[5].isdigit():
            c[5] = str(int(c[5]) + MOVE)
        out.append(",".join(c))
    os.makedirs(f"{DST}/{sym}", exist_ok=True)
    name = f"{sym}-aggTrades-{AS}"
    path = f"{DST}/{sym}/{name}.zip"
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=1) as z:
        z.writestr(f"{name}.csv", "\n".join(out) + "\n")
    with open(path, "rb") as f:
        digest = hashlib.sha256(f.read()).hexdigest()
    with open(path + ".sha256", "w", encoding="utf-8") as f:
        f.write(f"{digest}  {name}.zip\n")
    return sym


if __name__ == "__main__":
    with open(PAIRS, encoding="utf-8") as f:
        syms = [ln.split()[0] for ln in f if ln.strip()]
    with ProcessPoolExecutor(6) as pool, open(LOG, "a", encoding="utf-8") as log:
        for sym in pool.map(one, syms):
            log.write(f"OK {sym} {AS}\n")
