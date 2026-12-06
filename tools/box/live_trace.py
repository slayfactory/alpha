#!/usr/bin/env python3
"""TK-902: which /data dirs can running things reach by name. Liveness by tracing, not by grep of everything
(srv holds many repo copies whose historical scripts name every old dir).

Entry points: ExecStart / Environment of every running service and of every timer's service, the bot's
forward-day chain, TK-903's own run dir. From each code file: every literal /data/<path>; an existing code
file it names is traced too; code files in the directory of a
traced file / of a named directory are traced only when the file names them (`x.py`, `x.sh`, `import x`) —
covers $HERE / $C relative calls and Python imports without pulling whole repo copies.
usage: live_trace.py OUT_NAMES OUT_EDGES
"""
import os, re, subprocess, sys

PATH = re.compile(r"/data/[A-Za-z0-9_.+/-]+")
CODE = (".sh", ".py", ".json", ".toml", ".conf", ".env", ".txt")
out_names, out_edges = sys.argv[1:3]


def units():
    run = subprocess.run(["systemctl", "list-units", "--type=service", "--state=running", "--no-legend", "--plain"],
                         capture_output=True, text=True).stdout.split()
    svc = {w for w in run if w.endswith(".service")}
    tim = subprocess.run(["systemctl", "list-timers", "--all", "--no-legend", "--plain"], capture_output=True, text=True).stdout
    svc |= set(re.findall(r"(\S+\.service)", tim))
    return sorted(svc)


seeds, text = [], []
for u in units():
    t = subprocess.run(["systemctl", "cat", u], capture_output=True, text=True).stdout
    text.append((f"unit:{u}", t))
seeds += ["/data/tk855/code/tk855_fwdbot.py", "/data/p42-tk803/code/tk803_day.sh", "/data/p42-tk803/code/tk794_n2_prep.sh"]
for d in ("/data/tk903/run", "/data/tk903/code"):
    if os.path.isdir(d):
        for root, _, files in os.walk(d):
            seeds += [os.path.join(root, f) for f in files if f.endswith(CODE)]

names, edges, seen, queue = set(), [], set(), list(seeds)


SCRIPT = re.compile(r"([A-Za-z0-9_.-]+\.(?:py|sh))")
IMPORT = re.compile(r"^\s*(?:from|import)\s+([A-Za-z0-9_]+)", re.M)


def take(src, t):
    ctx = {os.path.dirname(src)} if src.startswith("/") else set()
    for p in set(PATH.findall(t)):
        p = p.rstrip("/.")
        name = p[6:].split("/")[0]
        if not name:
            continue
        names.add(name)
        edges.append((src, p))
        if os.path.isfile(p) and p.endswith(CODE) and os.path.getsize(p) < (4 << 20):
            queue.append(p)
        elif os.path.isdir(p):
            ctx.add(p)
    toks = set(SCRIPT.findall(t)) | {m + ".py" for m in IMPORT.findall(t)}
    for d in ctx:
        for x in toks:
            f = os.path.join(d, x)
            if os.path.isfile(f):
                queue.append(f)


for src, t in text:
    take(src, t)
while queue:
    f = queue.pop()
    if f in seen:
        continue
    seen.add(f)
    try:
        t = open(f, errors="replace").read()
    except OSError:
        continue
    take(f, t)

open(out_names, "w").write("".join(f"{n}\n" for n in sorted(names)))
with open(out_edges, "w") as fe:
    for s, p in edges:
        fe.write(f"{s}\t{p}\n")
print(f"traced_files={len(seen)} names={len(names)}")
