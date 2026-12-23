# Glue: TK-1125 PS-1510 C, a copy of the contexts whose ticks.tsv gives every UTC day the price step of the day BEFORE (the day's own where
# there is no day before: 1 October, a coin's first day); windows.tsv and the rest are links. Computes nothing else.
import os
import sys

src, dst = sys.argv[1], sys.argv[2]
blocks = ["2026-10", "2026-11", "2026-12"]
step, rows = {}, {}
for b in blocks:
    with open(os.path.join(src, b, "ticks.tsv")) as f:
        rows[b] = [line.rstrip("\n").split("\t") for line in f if line.strip()]
    for sym, day, s in rows[b]:
        step[(sym, int(day))] = s
for b in blocks:
    os.makedirs(os.path.join(dst, b), exist_ok=True)
    for name in os.listdir(os.path.join(src, b)):
        link = os.path.join(dst, b, name)
        if name != "ticks.tsv" and not os.path.lexists(link):
            os.symlink(os.path.join(src, b, name), link)
    own = changed = 0
    with open(os.path.join(dst, b, "ticks.tsv"), "w") as f:
        for sym, day, s in rows[b]:
            before = step.get((sym, int(day) - 1))
            own += before is None
            changed += before is not None and before != s
            f.write(f"{sym}\t{day}\t{before if before is not None else s}\n")
    print(b, "rows", len(rows[b]), "own day", own, "another step the day before", changed)
