# Glue: TK-1125, the books exported into a scratch page (`srv.sh export` with PAGE=<scratch>) moved onto the live page where the
# disk is small. Computes nothing. Plain tick files are gzipped in place (lossless, `gzip`; every page reads `<name>.json.gz` when
# `<name>.json` is absent): those of the new books' trades and those over 8 MB. Then the new tick files, the books' sets and
# trades, and the page. usage: python3 publish.py <scratch page> <live page> <new index.html> [--dry]
import gzip
import os
import re
import shutil
import subprocess
import sys

SRC, DST, INDEX = sys.argv[1:4]
DRY = "--dry" in sys.argv
BIG = 8 << 20
MARGIN = 40 << 20
SBOOK, DBOOK = os.path.join(SRC, "data", "book"), os.path.join(DST, "data", "book")
RUNS = ["wk-v4", "wk-v3", "wk-v2", "wk-v1"]


def free():
    s = os.statvfs(DST)
    return s.f_bavail * s.f_frsize


def size(d):
    return sum(os.path.getsize(os.path.join(r, f)) + 4095 & ~4095 for r, _, fs in os.walk(d) for f in fs) if os.path.isdir(d) else 0


def window(path):
    """(lo, hi) of a tick file from its first bytes, as the exporter reads it."""
    with (gzip.open if path.endswith(".gz") else open)(path, "rb") as fh:
        head = fh.read(400).decode("utf-8", "replace")
    lo, hi = re.search(r'"lo":(\d+)', head), re.search(r'"hi":(\d+)', head)
    return (int(lo.group(1)), int(hi.group(1))) if lo and hi else None


def covered(name):
    """whether the live page's file of this name already holds the new one's window (the file the page reads first)."""
    plain = os.path.join(DBOOK, name[:-3])
    have = plain if os.path.exists(plain) else os.path.join(DBOOK, name)
    if not os.path.exists(have):
        return False
    w, n = window(have), window(os.path.join(SBOOK, name))
    return bool(w and n and w[0] <= n[0] and w[1] >= n[1])


names = sorted(os.listdir(SBOOK))
assert all(n.endswith(".json.gz") for n in names), "scratch tick files must be .json.gz"
fresh = [n for n in names if not covered(n)]
squeeze = {n[:-3] for n in names if n not in fresh and os.path.exists(os.path.join(DBOOK, n[:-3]))}
squeeze |= {f for f in os.listdir(DBOOK) if f.endswith(".json") and os.path.getsize(os.path.join(DBOOK, f)) > BIG}
squeeze = sorted(f for f in squeeze if not os.path.exists(os.path.join(DBOOK, f + ".gz")))
plain_bytes = sum(os.path.getsize(os.path.join(DBOOK, f)) for f in squeeze)
ticks = sum(os.path.getsize(os.path.join(SBOOK, n)) + 4095 & ~4095 for n in fresh)
books = {r: (size(os.path.join(SRC, "data", "runs", r)), size(os.path.join(DST, "data", "runs", r))) for r in RUNS}
grow = ticks + sum(a - b for a, b in books.values())
print(f"tick files: {len(names)} of the books, {len(fresh)} to add ({ticks >> 20} MB); to gzip {len(squeeze)} ({plain_bytes >> 20} MB plain)")
print(f"books: {' '.join(f'{r} {b >> 20}->{a >> 20} MB' for r, (a, b) in books.items())}; growth {grow >> 20} MB, free {free() >> 20} MB")
if DRY:
    sys.exit(0)

for i in range(0, len(squeeze), 50):
    subprocess.run(["gzip", "-6", "--"] + [os.path.join(DBOOK, f) for f in squeeze[i : i + 50]], check=True)
print(f"gzipped {len(squeeze)} files, free {free() >> 20} MB")
if free() < grow + MARGIN:
    sys.exit(f"refused: {free() >> 20} MB free, the upload grows by {grow >> 20} MB; nothing of the books changed")
kept = 0
for n in fresh:
    tmp = os.path.join(DBOOK, n + ".tmp")
    shutil.copyfile(os.path.join(SBOOK, n), tmp)
    os.chmod(tmp, 0o644)
    os.replace(tmp, os.path.join(DBOOK, n))
    # a plain file of the same name is read first: gone when the new window holds all of it, else it stays (another page's trade)
    old = os.path.join(DBOOK, n[:-3])
    if os.path.exists(old):
        w, x = window(old), window(os.path.join(DBOOK, n))
        if w and x and x[0] <= w[0] and x[1] >= w[1]:
            os.remove(old)
        else:
            kept += 1
print(f"added {len(fresh)} tick files, {kept} stay behind a plain file of another window, free {free() >> 20} MB")
back = os.path.join(DST, "index.html.pre-final")
if not os.path.exists(back):
    shutil.copyfile(os.path.join(DST, "index.html"), back)
# the books that shrink or grow least first, so the freed room is there for the rest
for r in sorted(RUNS, key=lambda r: books[r][0] - books[r][1]):
    s, d = os.path.join(SRC, "data", "runs", r), os.path.join(DST, "data", "runs", r)
    for part in ("sets", "trades"):
        shutil.rmtree(os.path.join(d, part), ignore_errors=True)
        shutil.copytree(os.path.join(s, part), os.path.join(d, part))
    shutil.copyfile(os.path.join(s, "volumes.json"), os.path.join(d, "volumes.json"))
    print(f"{r} up, free {free() >> 20} MB")
shutil.copyfile(INDEX, os.path.join(DST, "index.html"))
print(f"page up, way back {back}, free {free() >> 20} MB")
