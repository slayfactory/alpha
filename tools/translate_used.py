#!/usr/bin/env python3
"""What threads actually opened in the last N days (В-250): repo files, kb cards, chronicle nodes, tools run.

Source: Claude Code session logs (~/.claude/projects/*/*.jsonl), tool calls of the assistant only.
Output: TSV (kind, key, opens, sessions, chars, cyrillic) sorted by opens; summary to stdout.
Usage: python tools/translate_used.py [--days 7] [--out data/translate/used.tsv]
One process, streaming; lines without a tool call are skipped without JSON parsing.
"""
import argparse
import collections
import datetime
import glob
import json
import os
import re
import sys

CYR = re.compile("[Ѐ-ӿ]")
RE_FILE = re.compile(r'"file_path"\s*:\s*("(?:[^"\\]|\\.)*")')
RE_CMD = re.compile(r'"command"\s*:\s*("(?:[^"\\]|\\.)*")')
RE_TS = re.compile(r'"timestamp"\s*:\s*"(\d{4}-\d{2}-\d{2})')
RE_KB = re.compile(r"kb\.py\s+show\s+([^\s|;&\"'>]+)")
RE_CHRON = re.compile(r"chron\.py\s+(?:psec\s+)?show\s+([^\s|;&\"'>]+)")
RE_TOOL = re.compile(r"(?:python3?|bash|sh)\s+(?:-\S+\s+)*((?:tools|scripts)/[\w./\-]+\.(?:py|sh))")
RE_READ = re.compile(r"(?:\bcat|\bhead|\btail|\bsed|\bless|\bwc|Get-Content)\b[^|;&\n]*?((?:docs|kb|\.claude|tools|src|playbooks)/[^\s|;&\"'<>]+|AGENTS\.md|CLAUDE\.md)")
RE_SHOW = re.compile(r"git\s+show\s+[^\s:]+:([^\s|;&\"'<>]+)")


def rel(path, root_name):
    p = path.replace("\\", "/")
    i = p.rfind("/" + root_name + "/")
    if i >= 0:
        p = p[i + len(root_name) + 2:]
    return p.lstrip("./")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--days", type=int, default=7)
    ap.add_argument("--out", default="data/translate/used.tsv")
    ap.add_argument("--logs", default=os.path.expanduser("~/.claude/projects"))
    a = ap.parse_args()
    repo = os.getcwd()
    root_name = os.path.basename(repo)
    since = (datetime.date.today() - datetime.timedelta(days=a.days)).isoformat()
    cut = datetime.datetime.now().timestamp() - a.days * 86400
    opens = collections.Counter()
    sess = collections.defaultdict(set)

    def hit(kind, key, sid):
        opens[(kind, key)] += 1
        sess[(kind, key)].add(sid)

    files = [f for f in glob.glob(os.path.join(a.logs, "*", "*.jsonl")) if os.path.getmtime(f) >= cut]
    for n, f in enumerate(files):
        sid = os.path.basename(f)
        try:
            fh = open(f, encoding="utf-8", errors="replace")
        except OSError:
            continue
        with fh:
            for line in fh:
                if '"tool_use"' not in line:
                    continue
                m = RE_TS.search(line)
                if m and m.group(1) < since:
                    continue
                for s in RE_FILE.findall(line):
                    try:
                        hit("file", rel(json.loads(s), root_name), sid)
                    except ValueError:
                        pass
                for s in RE_CMD.findall(line):
                    try:
                        cmd = json.loads(s)
                    except ValueError:
                        continue
                    for x in RE_KB.findall(cmd):
                        hit("kb", x, sid)
                    for x in RE_CHRON.findall(cmd):
                        hit("chron", x, sid)
                    for x in RE_TOOL.findall(cmd):
                        hit("tool", x, sid)
                    for x in RE_READ.findall(cmd) + RE_SHOW.findall(cmd):
                        hit("file", rel(x, root_name), sid)

    rows = []
    for (kind, key), c in opens.items():
        chars = cyr = ""
        path = None
        if kind in ("file", "tool"):
            path = key
        elif kind == "kb":
            for d in ("decision", "task", "protocol", "runbook", "finding", "machine", "rule"):
                p = os.path.join("kb", d, key + ".md")
                if os.path.isfile(p):
                    path = p
                    break
        if path and os.path.isfile(path) and os.path.getsize(path) < 5_000_000:
            try:
                t = open(path, encoding="utf-8").read()
                chars, cyr = len(t), len(CYR.findall(t))
            except (OSError, UnicodeDecodeError):
                pass
        elif kind in ("file", "tool"):
            continue  # not a file of this repository (or gone)
        rows.append((kind, key, c, len(sess[(kind, key)]), chars, cyr))
    rows.sort(key=lambda r: (-r[2], r[1]))
    os.makedirs(os.path.dirname(a.out), exist_ok=True)
    with open(a.out, "w", encoding="utf-8", newline="\n") as o:
        o.write("kind\tkey\topens\tsessions\tchars\tcyrillic\n")
        for r in rows:
            o.write("\t".join(str(x) for x in r) + "\n")
    print(f"logs: {len(files)} files, since {since}; rows {len(rows)} -> {a.out}")
    for kind in ("file", "kb", "chron", "tool"):
        rs = [r for r in rows if r[0] == kind]
        withcyr = [r for r in rs if r[5] not in ("", 0)]
        print(f"{kind}: distinct {len(rs)}, opens {sum(r[2] for r in rs)}, with Cyrillic {len(withcyr)}, "
              f"chars {sum(r[4] or 0 for r in withcyr)}, cyrillic {sum(r[5] or 0 for r in withcyr)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
