"""PreToolUse gate on every way a shell command can move the trunk onto a topic branch's work (hooks-pack-b; inventory rows #4, #7:
«что держится только на правиле хуйня»). Called from alpha_hooks.py (`hits`). The one way onto master is `bash tools/land.sh <branch> [TK-N]`
(a committed verifier LAND for the head SHA, --no-ff, kb check, tag archive/<name>, cleanup).
Blocked while the trunk is checked out (or named): `git merge`, `git pull <remote|.> <topic>`, `git reset --hard <topic>`, `git update-ref refs/heads/master`,
`git branch -f master …`, `git checkout -B / switch -C master …`, `git push <remote> <topic>:master` — also behind `-C dir`, VAR=x / env / sudo prefixes,
`bash -c '…'` / `sh -c` / `eval` / `powershell -Command` wrappers, `cd dir &&`, `git checkout master &&`.
Passes: a merge while another branch is checked out (master INTO a feature branch), `--abort / --continue / --quit`, `Owner decision: …` in the command.
There is NO environment marker: land.sh's own git calls are not tool calls, the hook never sees them, so nothing for a shell command to set.
Not covered (named, not hidden): a script file that runs the git command inside (`bash x.sh`), `git cherry-pick` / `rebase` onto master, a command
built from variables, a plain `git push` of a master that was moved by one of those. A git-level `reference-transaction` hook would close them.
Any failure of the gate itself = pass."""
import os
import re
import subprocess

TRUNKS = tuple((os.environ.get("LAND_TRUNK") or "master").split(","))
MSG = "Master moves only via `bash tools/land.sh <branch> [TK-N]` (LAND check, tag, cleanup) — no raw merge / pull / reset / update-ref / push onto it."
NO_MERGE = ("--abort", "--continue", "--quit")
ESCAPE = re.compile(r"Owner decision\s*:\s*\S", re.I)
WRAP = {"sudo", "time", "nohup", "exec", "env", "command", "builtin", "nice", "then", "do", "else", "{", "(", "!", "&"}
GIT_ARG2 = ("-c", "--git-dir", "--work-tree", "--namespace", "--exec-path")
SHELL_C = re.compile(r"(?:^|[\s;&|(])(?:bash|sh|zsh|dash|ksh|pwsh|powershell)(?:\.exe)?(?:\s+-[\w-]+)*?\s+-(?:\w*c|command)\s+"
                     r"(\"(?:\\.|[^\"\\])*\"|'[^']*')|(?:^|[\s;&|(])eval\s+(\"(?:\\.|[^\"\\])*\"|'[^']*')", re.I)
FORCE_NEW = ("-B", "-C", "--force-create")
RESET_HARD = ("--hard", "--keep", "--merge")


def branch_of(path):
    try:
        r = subprocess.run(["git", "-C", path or ".", "branch", "--show-current"], capture_output=True, text=True, timeout=5)
        return r.stdout.strip() if r.returncode == 0 else None
    except Exception:
        return None


def is_branch(path, name):
    try:
        return subprocess.run(["git", "-C", path or ".", "show-ref", "--verify", "--quiet", "refs/heads/" + name], timeout=5).returncode == 0
    except Exception:
        return False


def trunkish(x):
    """master, origin/master, refs/heads/master, master~2, HEAD, HEAD~1, ORIG_HEAD, @{u}: a target that is not a topic's work."""
    x = re.sub(r"^refs/(?:heads|remotes/[^/]+)/", "", x.lstrip("+"))
    x = re.sub(r"^[\w.-]+/(?=[^/]+$)", "", x) if re.match(r"^[\w.-]+/(%s)(?:[~^@].*)?$" % "|".join(map(re.escape, TRUNKS)), x) else x
    base = re.split(r"[~^@]", x, 1)[0]
    return base in TRUNKS or base in ("HEAD", "ORIG_HEAD", "") or x.startswith("@{")


def norm(toks):
    """Drop `(`/`{`, VAR=x, sudo / time / env [-opts] / command …; -> the tokens from the program on."""
    i = 0
    while i < len(toks):
        t = toks[i]
        s = t.lstrip("({!")
        if not s:
            i += 1
        elif re.fullmatch(r"\w+=\S*", s) or s.lower() in WRAP:
            i += 1
            if s == "env":
                while i < len(toks) and (toks[i].startswith("-") or re.fullmatch(r"\w+=\S*", toks[i])):
                    i += 2 if toks[i] in ("-u", "-C", "-S") else 1
        elif s == "timeout" and i + 1 < len(toks):
            i += 2
        else:
            toks = toks[:i] + [s] + toks[i + 1:]
            break
    return toks[i:]


def hits(cmd, cwd, split_segments, git_sub, unquote_words, depth=0):
    """[(id, message)] — a segment that would move the trunk by a path other than land.sh."""
    if not cmd or ESCAPE.search(cmd) or not any(w in cmd for w in ("merge", "pull", "reset", "update-ref", "branch", "checkout", "switch", "push")):
        return []
    cur, switched = cwd, None   # the checkout dir (a `cd` / `-C`); a branch a previous `git checkout|switch` moved to
    for sg in split_segments(cmd):
        if depth < 3:   # `bash -c '…'` / eval: the inner text is scanned as a command line
            for m in SHELL_C.finditer(sg):
                inner = m.group(1) or m.group(2)
                got = hits(inner[1:-1].replace('\\"', '"'), cur, split_segments, git_sub, unquote_words, depth + 1)
                if got:
                    return got
        toks = norm(unquote_words(sg).split())
        if not toks:
            continue
        if toks[0] in ("cd", "pushd", "Set-Location") and len(toks) > 1:
            t = toks[1].strip("\"'")
            cur, switched = (t if os.path.isabs(t) else os.path.join(cur or "", t)), None
            continue
        if re.sub(r"\.exe$", "", toks[0].replace("\\", "/").rsplit("/", 1)[-1].lower()) != "git":
            continue
        d, i = cur, 1   # global options of git: -C dir, -c k=v, --git-dir=…
        while i < len(toks) and toks[i].startswith("-"):
            if toks[i] == "-C" and i + 1 < len(toks):
                t = toks[i + 1].strip("\"'")
                d = t if os.path.isabs(t) else os.path.join(d or "", t)
                i += 2
            else:
                i += 2 if toks[i] in GIT_ARG2 else 1
        if i >= len(toks):
            continue
        sub, args = toks[i], [a.strip("\"'") for a in toks[i + 1:]]
        pos = [a for a in args if not a.startswith("-")]
        on_trunk = (switched or branch_of(d)) in TRUNKS
        if sub in ("checkout", "switch") and not any(a in FORCE_NEW for a in args):
            switched = pos[0] if pos and (any(a in ("-b", "-c", "--create") for a in args) or pos[0] in TRUNKS or is_branch(d, pos[0])) else switched
        elif sub in ("checkout", "switch"):
            if pos and pos[0] in TRUNKS and (len(pos) > 1 and not trunkish(pos[1]) or len(pos) == 1 and not on_trunk):
                return [("trunk-move", MSG)]
        elif sub == "merge" and not any(a in NO_MERGE for a in args):
            if on_trunk:
                return [("raw-merge-on-trunk", MSG)]
        elif sub == "pull":
            if on_trunk and len(pos) > 1 and any(not trunkish(r.split(":")[0]) for r in pos[1:]):   # remote + a topic refspec
                return [("raw-merge-on-trunk", MSG)]
        elif sub == "reset":
            if on_trunk and any(a in RESET_HARD for a in args) and any(not trunkish(p) for p in pos):
                return [("trunk-move", MSG)]
        elif sub == "update-ref":
            words, k = [], 0
            while k < len(args):
                if args[k] == "-m":
                    k += 2
                    continue
                if not args[k].startswith("-"):
                    words.append(args[k])
                k += 1
            if words and re.sub(r"^refs/heads/", "", words[0]) in TRUNKS and words[0].startswith("refs/heads/"):
                return [("trunk-move", MSG)]
        elif sub == "branch":
            if any(a in ("-f", "--force", "-M") for a in args) and pos and pos[0] in TRUNKS and not (len(pos) > 1 and trunkish(pos[1])):
                return [("trunk-move", MSG)]
        elif sub == "push":
            for ref in pos[1:]:   # refspecs after the remote
                src, _, dst = ref.lstrip("+").partition(":")
                if re.sub(r"^refs/heads/", "", dst) in TRUNKS and not (src and trunkish(src) and (src != "HEAD" or on_trunk)):
                    return [("trunk-move", MSG)]
    return []
