#!/usr/bin/env python3
"""land_weight.py - the shared core of the two landing scripts (the project's tools/land.sh and the portable land.sh); stdlib only.

  land_weight.py weight <rev-a> <rev-b> [--merge-base]   exit 0 = DOCS WEIGHT, one line why; exit 1 = not, one line why
  land_weight.py docs-only <rev-a> <rev-b> [--merge-base] exit 0 = every changed path is under a docs dir (the diff holds no code)
  land_weight.py record <branch> (--records FILE | --gate land_gate.py) [--root DIR]
                                                          exit 0 + the row = the last record for the branch is a LAND whose sha is the head, or an
                                                          ancestor with only docs weight after it; exit 1 + the reason
  Env: LAND_DOCS_DIRS (space-separated, default "docs"), LAND_DOCS_MAX_LINES (default 40), LAND_TASK_DIR (regex of the directories whose NEW files
  keep the verifier, e.g. a report directory; default none).

DOCS WEIGHT (owner 14.12, «делай» to the plan): every changed path under a docs dir, <= 40 changed lines, and no new file under LAND_TASK_DIR
(a report / table keeps the verifier). The rule files (the .claude directory, tools/, AGENTS.md, CLAUDE.md) are never docs weight, whatever LAND_DOCS_DIRS says.
"""
import importlib.util
import json
import os
import re
import subprocess
import sys

RULE_FILES = re.compile(r"^(\.claude/|tools/|AGENTS\.md$|CLAUDE\.md$)")


def git(root, *a):
    r = subprocess.run(["git", *a], cwd=root, capture_output=True, text=True, encoding="utf-8", errors="replace")
    return r.stdout if r.returncode == 0 else None


def docs_dirs():
    return [d.strip("/") + "/" for d in os.environ.get("LAND_DOCS_DIRS", "docs").split() if d.strip("/")]


def diff_args(a, b, merge_base):
    return ["%s...%s" % (a, b)] if merge_base else [a, b]


def changes(root, a, b, merge_base=False):
    """[(status, path, added, deleted)] of the diff a..b (no rename detection: a rename = a delete + an add); None when git fails. Binary: lines = None."""
    da = diff_args(a, b, merge_base)
    st = git(root, "diff", "--no-renames", "--name-status", "-z", *da)
    ns = git(root, "diff", "--no-renames", "--numstat", "-z", *da)
    if st is None or ns is None:
        return None
    parts = st.split("\0")
    status = {}
    for i in range(0, len(parts) - 1, 2):
        status[parts[i + 1]] = parts[i][:1]
    out = []
    for rec in ns.split("\0"):
        if not rec:
            continue
        add, dele, path = rec.split("\t", 2)
        bin_ = add == "-"
        out.append((status.get(path, "M"), path, None if bin_ else int(add), None if bin_ else int(dele)))
    return out


def is_docs_path(p):
    return not RULE_FILES.match(p) and any(p.startswith(d) for d in docs_dirs())


def docs_only(ch):
    return bool(ch) and all(is_docs_path(p) for _, p, _, _ in ch)


def docs_weight(ch):
    """(ok, why)."""
    if not ch:
        return False, "empty diff"
    bad = [p for _, p, _, _ in ch if not is_docs_path(p)]
    if bad:
        return False, "code or rule file in the diff: %s" % bad[0]
    if any(a is None for _, _, a, _ in ch):
        return False, "binary file in the diff"
    lines = sum(a + d for _, _, a, d in ch)
    cap = int(os.environ.get("LAND_DOCS_MAX_LINES", "40"))
    if lines > cap:
        return False, "%d changed lines > %d" % (lines, cap)
    td = os.environ.get("LAND_TASK_DIR", "")
    new = [p for s, p, _, _ in ch if td and s == "A" and re.match(td, p)]
    if new:
        return False, "adds a task report file (%s): the verifier reads reports and tables" % new[0]
    return True, "docs weight: %d file(s), %d changed line(s)" % (len(ch), lines)


def load_gate(path):
    spec = importlib.util.spec_from_file_location("land_gate_for_weight", path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def record(root, branch, records, repo_key=None):
    """(ok, text): the LAST row for the branch whose sha is the head, or an ancestor of it with only docs weight after it; it must be a LAND."""
    head = (git(root, "rev-parse", "-q", "--verify", "refs/heads/%s^{commit}" % branch) or "").strip()
    if not head:
        return False, "no local branch %s" % branch
    try:
        lines = open(records, encoding="utf-8").read().splitlines()
    except OSError:
        lines = []
    last, via = None, ""
    for line in lines:
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if not isinstance(r, dict) or r.get("branch") != branch or (repo_key and r.get("repo") and r.get("repo") != repo_key):
            continue
        sha = str(r.get("sha") or "")
        if len(sha) < 9:
            continue
        v = (git(root, "rev-parse", "-q", "--verify", sha + "^{commit}") or "").strip()
        if not v:
            continue
        if v == head:
            last, via = r, ""
            continue
        anc = subprocess.run(["git", "merge-base", "--is-ancestor", v, head], cwd=root, capture_output=True).returncode == 0
        if not anc:
            continue
        ok, why = docs_weight(changes(root, v, head) or [])
        if ok:
            last, via = r, " (record sha %s + %s)" % (v[:9], why)
    if not last or last.get("verdict") != "LAND":
        return False, "no verifier LAND record for %s @ %s - the verifier's final report must carry `LAND %s <head sha>` (the hook records it; a code commit voids it)" % (branch, head[:9], branch)
    return True, "LAND %s @ %s (agent %s, %s)%s" % (branch, head[:9], last.get("agent_id") or "?", last.get("time") or "?", via)


def main(argv):
    if len(argv) >= 4 and argv[1] in ("weight", "docs-only"):
        root = os.getcwd()
        ch = changes(root, argv[2], argv[3], "--merge-base" in argv)
        if ch is None:
            print("git diff failed")
            return 2
        if argv[1] == "weight":
            ok, why = docs_weight(ch)
            print(why)
            return 0 if ok else 1
        ok = docs_only(ch)
        print("docs only" if ok else "holds code or rule files")
        return 0 if ok else 1
    if len(argv) >= 4 and argv[1] == "record":
        a = argv[2:]
        root = a[a.index("--root") + 1] if "--root" in a else os.getcwd()
        if "--records" in a:
            ok, text = record(root, a[0], a[a.index("--records") + 1])
        elif "--gate" in a:
            g = load_gate(a[a.index("--gate") + 1])
            key = g.common_dir(root)
            ok, text = record(root, a[0], g.RECORDS, key)
        else:
            print("record needs --records FILE or --gate land_gate.py")
            return 2
        print(text)
        return 0 if ok else 1
    print(__doc__.split("\n\n")[0], file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
