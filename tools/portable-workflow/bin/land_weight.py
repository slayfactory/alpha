#!/usr/bin/env python3
"""land_weight.py - the shared core of the two landing scripts (the project's tools/land.sh and the portable land.sh); stdlib only.

  land_weight.py weight <rev-a> <rev-b> [--merge-base] [--allow REGEX]...   exit 0 = DOCS WEIGHT, one line why; exit 1 = not, one line why
  land_weight.py docs-only <rev-a> <rev-b> [--merge-base]                    exit 0 = every changed path is under docs/ or kb/ (the diff holds no code)
  land_weight.py record <branch> (--records FILE | --gate land_gate.py) [--root DIR] [--allow REGEX]... [--tail-free REGEX]...
                                                          exit 0 + the row = the last record for the branch is a LAND whose sha is the head, or an
                                                          ancestor with only docs weight after it, or (with --tail-free) an ancestor with every
                                                          path after it matching a --tail-free regex (any size, a record-only follow-up); exit 1 + the reason

DOCS WEIGHT (owner 14.12, «делай» to the plan; verifier RETURN: the gate is code, never environment): every changed path is on the ALLOWLIST (constants
here; the calling script adds its own with --allow), nothing is deleted, <= 40 changed lines (add + delete), no binary. Default allowlist: handoff files
(*handoff*.md, e.g. coord-handoff.md) directly in docs/plan/; any other file there (a frozen plan such as BUSINESS-TASK.md) needs the verifier. A rule document (decision, rule, protocol, runbook, source, research, any other docs/ file) is never on it. The rule files (the .claude
directory, tools/, AGENTS.md, CLAUDE.md) are never docs weight either. NO environment variable changes any of this.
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


ALLOW = (r"^docs/plan/[^/]*handoff[^/]*\.md$",)   # the default allowlist: handoff files in docs/plan/ (coord-handoff.md ...); the rest of docs/plan/ keeps the verifier; a script adds patterns with --allow (code, not environment)
DOCS_ROOTS = ("docs/", "kb/")      # a diff entirely below these holds no code (gates 3-5 skip it)
MAX_LINES = 40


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


def docs_only(ch):
    return bool(ch) and all(p.startswith(DOCS_ROOTS) and not RULE_FILES.match(p) for _, p, _, _ in ch)


def docs_weight(ch, allow=ALLOW, max_lines=MAX_LINES):
    """(ok, why). allow = regexes of the allowed paths (a function argument; the callers pass constants)."""
    if not ch:
        return False, "empty diff"
    bad = [p for _, p, _, _ in ch if RULE_FILES.match(p) or not any(re.match(r, p) for r in allow)]
    if bad:
        return False, "not on the docs-weight allowlist: %s" % bad[0]
    gone = [p for s, p, _, _ in ch if s == "D"]
    if gone:
        return False, "deletes %s" % gone[0]
    if any(a is None for _, _, a, _ in ch):
        return False, "binary file in the diff"
    lines = sum(a + d for _, _, a, d in ch)
    if lines > max_lines:
        return False, "%d changed lines > %d" % (lines, max_lines)
    return True, "docs weight: %d file(s), %d changed line(s)" % (len(ch), lines)


def load_gate(path):
    spec = importlib.util.spec_from_file_location("land_gate_for_weight", path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def tail_free(ch, patterns):
    """(ok, why): every path changed after the LAND matches a --tail-free regex (alpha: docs/research/reviews/ and kb/task/, the rule anchored_line applies to Equiv lines). An empty diff counts (same tree)."""
    if not patterns:
        return False, "no --tail-free pattern"
    bad = [p for _, p, _, _ in ch if not any(re.match(r, p) for r in patterns)]
    if bad:
        return False, "not a record-only path: %s" % bad[0]
    return True, "record-only tail: %d file(s)" % len(ch)


def record(root, branch, records, repo_key=None, allow=ALLOW, free=()):
    """(ok, text): the LAST row for the branch whose sha is the head, or an ancestor of it with only docs weight (or only `free` record-only paths) after it; it must be a LAND."""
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
        ch = changes(root, v, head)
        ok, why = docs_weight(ch or [], allow)
        if not ok and free and ch is not None:
            ok, why = tail_free(ch, free)
        if ok:
            last, via = r, " (record sha %s + %s)" % (v[:9], why)
    if not last or last.get("verdict") != "LAND":
        return False, "no verifier LAND record for %s @ %s - the verifier's final report must carry `LAND %s <head sha>` (the hook records it; a code commit voids it)" % (branch, head[:9], branch)
    return True, "LAND %s @ %s (agent %s, %s)%s" % (branch, head[:9], last.get("agent_id") or "?", last.get("time") or "?", via)


def free_args(a):
    return tuple(a[i + 1] for i, x in enumerate(a) if x == "--tail-free" and i + 1 < len(a))


def allow_args(a):
    return ALLOW + tuple(a[i + 1] for i, x in enumerate(a) if x == "--allow" and i + 1 < len(a))


def main(argv):
    if len(argv) >= 4 and argv[1] in ("weight", "docs-only"):
        root = os.getcwd()
        ch = changes(root, argv[2], argv[3], "--merge-base" in argv)
        if ch is None:
            print("git diff failed")
            return 2
        if argv[1] == "weight":
            ok, why = docs_weight(ch, allow_args(argv))
            print(why)
            return 0 if ok else 1
        ok = docs_only(ch)
        print("docs only" if ok else "holds code or rule files")
        return 0 if ok else 1
    if len(argv) >= 4 and argv[1] == "record":
        a = argv[2:]
        root = a[a.index("--root") + 1] if "--root" in a else os.getcwd()
        if "--records" in a:
            ok, text = record(root, a[0], a[a.index("--records") + 1], None, allow_args(a), free_args(a))
        elif "--gate" in a:
            g = load_gate(a[a.index("--gate") + 1])
            key = g.common_dir(root)
            ok, text = record(root, a[0], g.RECORDS, key, allow_args(a), free_args(a))
        else:
            print("record needs --records FILE or --gate land_gate.py")
            return 2
        print(text)
        return 0 if ok else 1
    print(__doc__.split("\n\n")[0], file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
