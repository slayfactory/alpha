"""PreToolUse gate on a raw `git merge` into the trunk (hooks-pack-b; inventory rows #4, #7: «что держится только на правиле хуйня»).
Called from alpha_hooks.py (`hits`). The one way onto master is `bash tools/land.sh <branch> [TK-N]` (verifier LAND for the head SHA,
--no-ff, kb check, tag archive/<name>, cleanup). Passes: a merge while another branch is checked out (master INTO a feature branch),
`--abort / --continue / --quit`, `ALPHA_LAND=1` in the hook's environment (land.sh's own marker), and `Owner decision: …` in the command.
Any failure of the gate itself = pass."""
import os
import re
import subprocess

TRUNKS = tuple((os.environ.get("LAND_TRUNK") or "master").split(","))
MSG = "A merge into %s goes through `bash tools/land.sh <branch> [TK-N]` (LAND check, tag, cleanup), not a raw git merge." % "/".join(TRUNKS)
NO_MERGE = ("--abort", "--continue", "--quit")
ESCAPE = re.compile(r"Owner decision\s*:\s*\S", re.I)


def branch_of(path):
    try:
        r = subprocess.run(["git", "-C", path or ".", "branch", "--show-current"], capture_output=True, text=True, timeout=5)
        return r.stdout.strip() if r.returncode == 0 else None
    except Exception:
        return None


def hits(cmd, cwd, split_segments, git_sub, unquote_words):
    """[(id, message)] — a segment `git [-C dir] merge …` that would merge into a trunk branch."""
    if os.environ.get("ALPHA_LAND") == "1" or "merge" not in cmd or ESCAPE.search(cmd):
        return []
    cur, switched = cwd, None   # the checkout dir (a `cd` / `-C`); a branch a previous `git checkout|switch` moved to
    for sg in split_segments(cmd):
        plain = unquote_words(sg)
        toks = plain.split()
        if not toks:
            continue
        if toks[0] == "cd" and len(toks) > 1:
            cur, switched = toks[1].strip("\"'") if os.path.isabs(toks[1].strip("\"'")) else os.path.join(cur or "", toks[1].strip("\"'")), None
            continue
        if toks[0] != "git":
            continue
        sub, rest = git_sub(plain)
        d = cur
        if "-C" in toks[:-1]:
            d = toks[toks.index("-C") + 1].strip("\"'")
            d = d if os.path.isabs(d) else os.path.join(cur or "", d)
        if sub in ("checkout", "switch"):
            words = [w for w in rest.split() if not w.startswith("-")]
            switched = words[0] if words else None
            continue
        if sub != "merge" or any(f in rest.split() for f in NO_MERGE):
            continue
        target = switched or branch_of(d)
        if target in TRUNKS:
            return [("raw-merge-on-trunk", MSG)]
    return []
