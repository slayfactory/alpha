#!/usr/bin/env python3
"""TK-902 step 2: link closure + references scan before deleting / moving /data dirs.

Walks ROOTS without following symlinks. Writes to OUT:
  links.tsv  — every symlink: path, raw target, resolved real path (chains resolved), exists 0/1
  refs.tsv   — text references "/data/<name>" in small text files (scripts, configs, lists):
               file, referenced top-level name
  hardlinks.tsv — files with link count > 1 under /data/klines and /data/aggtrades
  procs.tsv  — /data paths in running processes (cmdline, cwd, open fds)
"""
import os, re, sys

OUT = sys.argv[1]
ROOTS = ["/data", "/root", "/opt", "/etc/systemd", "/usr/local/bin", "/home", "/srv"]
SKIP = {"/data/box-cache", "/proc", "/sys", "/box"}
TEXT_EXT = {".sh", ".py", ".json", ".txt", ".toml", ".conf", ".service", ".timer", ".cfg", ".yaml",
            ".yml", ".env", ".ini", ".list", ".tsv", ".csv", ".md", ".rs", ".js", ".html"}
REF = re.compile(rb"/data/([A-Za-z0-9_.+-]+)")
MAXTXT = 4 << 20

os.makedirs(OUT, exist_ok=True)
fl = open(f"{OUT}/links.tsv", "w")
fr = open(f"{OUT}/refs.tsv", "w")
fh = open(f"{OUT}/hardlinks.tsv", "w")
nfiles = nlinks = ntext = 0


def walk(top):
    global nfiles, nlinks, ntext
    stack = [top]
    while stack:
        d = stack.pop()
        if d in SKIP:
            continue
        try:
            it = os.scandir(d)
        except OSError:
            continue
        with it:
            for e in it:
                p = e.path
                try:
                    if e.is_symlink():
                        nlinks += 1
                        raw = os.readlink(p)
                        real = os.path.realpath(p)
                        fl.write(f"{p}\t{raw}\t{real}\t{int(os.path.exists(real))}\n")
                    elif e.is_dir(follow_symlinks=False):
                        stack.append(p)
                    elif e.is_file(follow_symlinks=False):
                        nfiles += 1
                        st = e.stat(follow_symlinks=False)
                        if p.startswith(("/data/klines/", "/data/aggtrades/")) and st.st_nlink > 1:
                            fh.write(f"{p}\t{st.st_nlink}\t{st.st_ino}\n")
                        ext = os.path.splitext(e.name)[1].lower()
                        if (ext in TEXT_EXT or ext == "") and st.st_size <= MAXTXT and st.st_size > 0:
                            ntext += 1
                            try:
                                with open(p, "rb") as f:
                                    b = f.read()
                            except OSError:
                                continue
                            if b"\0" in b[:4096]:
                                continue
                            for name in {m.group(1).decode(errors="replace") for m in REF.finditer(b)}:
                                fr.write(f"{p}\t{name}\n")
                except OSError:
                    continue


for r in ROOTS:
    if os.path.isdir(r):
        walk(r)

with open(f"{OUT}/procs.tsv", "w") as fp:
    for pid in filter(str.isdigit, os.listdir("/proc")):
        base = f"/proc/{pid}"
        try:
            cmd = open(f"{base}/cmdline", "rb").read().replace(b"\0", b" ").decode(errors="replace")
        except OSError:
            continue
        paths = set(re.findall(r"/data/[A-Za-z0-9_.+-]+", cmd))
        for x in ["cwd"] + [f"fd/{n}" for n in (os.listdir(f"{base}/fd") if os.access(f"{base}/fd", os.R_OK) else [])]:
            try:
                t = os.readlink(f"{base}/{x}")
            except OSError:
                continue
            m = re.match(r"/data/[A-Za-z0-9_.+-]+", t)
            if m:
                paths.add(m.group(0))
        for q in sorted(paths):
            fp.write(f"{pid}\t{q}\t{cmd[:200]}\n")

print(f"files={nfiles} symlinks={nlinks} text_scanned={ntext}", file=open(f"{OUT}/DONE", "w"))
