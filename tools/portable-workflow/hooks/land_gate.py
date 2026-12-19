"""Portable land gate (any git repo): the default branch moves only via `~/.claude/bin/land.sh <branch>` after a verifier's LAND.
Loaded by workflow_hooks.py (PreToolUse: `pretool`; SubagentStop: `record_verdict`) and called by land.sh (CLI: `trunk`, `verify`).
Silent where the project declares its own hook (the `.claude/workflow-project-hook` marker, workflow_hooks.silent) — such a project keeps its own land gate.

Default branch of a repo: $LAND_TRUNK, else `origin/HEAD`, else the existing one of master / main (both exist: the checked-out one, else master).
Blocked while the default branch is checked out (or named): `git merge`, any `git pull` (a merge or rebase into the trunk), `git reset --hard|--keep|--merge <anything but HEAD>`,
`git fetch --update-head-ok` / `-u` (the fetch moves the checked-out ref under the work tree), `git update-ref refs/heads/<trunk>`,
`git branch -f <trunk> …`, `git checkout -B / switch -C <trunk> …`, `git push <remote> <topic>:<trunk>`, `git cherry-pick`, `git am`, any `git rebase` (on the trunk or onto it) —
also behind `-C dir`, VAR=x / env / sudo prefixes, `bash -c '…'` / `sh -c` / `eval` / `powershell -Command` wrappers, `cd dir &&`, `git checkout <trunk> &&`, any case of `git`.
Also `git commit` / `revert` while the default branch is checked out: the trunk gets commits only from land.sh (its own merge commit runs inside the script, not in the tool call).
Passes: a merge while another branch is checked out (trunk INTO a topic), `--abort / --continue / --quit`. No escape phrase: text typed into the command unlocks nothing.
Evidence: SubagentStop of a `verifier` whose report has a line `LAND <branch> <sha>` -> the hook appends {verdict, repo, branch, sha, agent_id, time} to RECORDS
(`~/.claude/land-records.jsonl`, fixed path, no override); land.sh trusts only that file (`verify`: the LAST row of repo + branch + head decides, a later RETURN voids).
Any shell command or Write / Edit that names the records file, or sets HOME / USERPROFILE / LAND_RECORDS for land.sh, is refused - TK-1092 v2: except a PLAIN READ (`shared_checks.read_only_command`, an allow-list of one shape: a single
`cat / head / tail / grep / wc / Get-Content / git log / git show` with flags and paths, piped only into `head / tail / grep / wc`; no redirect of any kind, no `$(` / backtick / `<<` / `(` / `;` / `&&`),
which passes though it names the file or the token. Every other command that names them is refused (`ls`, `sed`, `find` reads too).
Same for the landing token (`<git-common-dir>/land-token`, TK-1085): land.sh writes it just before its one fast-forward and the git `reference-transaction` hook (hooks/reference-transaction.sh,
installed per repo by `install.py --repo`) refuses every other move of the trunk ref; no command or file edit may name it. That hook is the second layer: it holds the REF, this gate stops the
commands that would damage the tree before the hook refuses (merge, reset --hard, checkout -B ...).
Not covered (named): a script file running the git command inside, a command assembling the path from pieces, an edit of the installed hook / settings.json,
a verifier report that says LAND without a real check, a `git -c core.hooksPath=...` / GIT_CONFIG_* / hook-file edit (the hook is a guard against slips, not against a deliberate act).
Any failure of the gate itself = pass."""
import json
import os
import re
import subprocess
import sys
import time

MSG = "The default branch moves only via `bash ~/.claude/bin/land.sh <branch> > <log> 2>&1` after a verifier LAND - no raw merge / pull / cherry-pick / rebase / reset / update-ref / push onto it."
NO_MERGE = ("--abort", "--continue", "--quit")
WRAP = {"sudo", "time", "nohup", "exec", "env", "command", "builtin", "nice", "then", "do", "else", "{", "(", "!", "&"}
GIT_ARG2 = ("-c", "--git-dir", "--work-tree", "--namespace", "--exec-path")
SHELL_C = re.compile(r"(?:^|[\s;&|(])(?:bash|sh|zsh|dash|ksh|pwsh|powershell)(?:\.exe)?(?:\s+-[\w-]+)*?\s+-(?:\w*c|command)\s+"
                     r"(\"(?:\\.|[^\"\\])*\"|'[^']*')|(?:^|[\s;&|(])eval\s+(\"(?:\\.|[^\"\\])*\"|'[^']*')", re.I)
FORCE_NEW = ("-B", "-C", "--force-create")
RESET_HARD = ("--hard", "--keep", "--merge")
QUOTED = re.compile(r"\"[^\"]*\"|'[^']*'")
SHELL_TOOLS = ("Bash", "PowerShell")
FILE_TOOLS = ("Write", "Edit", "MultiEdit", "NotebookEdit")

RECORDS = os.path.join(os.path.expanduser("~"), ".claude", "land-records.jsonl")   # fixed: no environment override (tests patch this attribute)
REPORT_LINE = re.compile(r"^[\s>*_`#-]*(LAND|RETURN)[\s*_`:]+([^\s*_`:]+)[\s*_`:]+([0-9a-f]{9,40})\b", re.M)
RECORDS_NAME = re.compile(r"land[-_]records|LAND_REC|land[-_][\w-]*[*?\[]|\.claude[/\\]\*|delegate[-_]child|delegate[-_][\w-]*[*?\[]", re.I)  # TK-1120: the role records of delegated children (`~/.claude/delegate-children/`) decide who may write a LAND row: same refusal
RECORDS_ENV = re.compile(r"(?:^|[\s;&|(])(?:export\s+|set\s+|\$env:)?(?:HOME|USERPROFILE|LAND_RECORDS)\s*=", re.I)
RECORDS_MSG = "The LAND records file and the delegate-children role records are written only by the hooks - no file edit and no command may name it (only a plain read passes: one cat / head / tail / grep / wc / Get-Content / git log / git show, no redirect), nor set HOME / LAND_RECORDS for land.sh."
TOKEN_NAME = re.compile(r"land[-_]token", re.I)   # the landing token file (<git-common-dir>/land-token): written by land.sh only
TOKEN_MSG = "The landing token is written only by land.sh - no file edit and no command may name it (only a plain read passes: one cat / head / tail / grep / wc / Get-Content / git log / git show, no redirect)."


# ---------- git helpers ----------

def _git(path, *a):
    try:
        r = subprocess.run(["git", "-C", path or ".", *a], capture_output=True, text=True, timeout=10)
        return r.stdout.strip() if r.returncode == 0 else None
    except Exception:
        return None


def branch_of(path):
    return _git(path, "branch", "--show-current")


def is_branch(path, name):
    return _git(path, "show-ref", "--verify", "--quiet", "refs/heads/" + name) is not None


def common_dir(path):
    """The repo's key: the absolute common .git dir (one for the main checkout and every worktree), normalised."""
    p = _git(path, "rev-parse", "--path-format=absolute", "--git-common-dir")
    if p is None:
        p = _git(path, "rev-parse", "--git-common-dir")
        if p is not None:
            p = os.path.join(path or ".", p)
    return os.path.normcase(os.path.realpath(p)) if p else ""


def default_branch(path):
    """-> the default branch name of the repo at `path`, or ''."""
    env = (os.environ.get("LAND_TRUNK") or "").strip()
    if env:
        return env.split(",")[0]
    head = _git(path, "symbolic-ref", "-q", "refs/remotes/origin/HEAD")
    if head:
        return head.split("/", 3)[-1]
    have = [b for b in ("master", "main") if is_branch(path, b)]
    if len(have) == 1:
        return have[0]
    if have:
        return branch_of(path) if branch_of(path) in have else "master"
    return ""


def trunks(path):
    """The names the gate protects in the repo at `path`: the default branch (+ the other of master / main when no origin/HEAD says which)."""
    env = [x.strip() for x in (os.environ.get("LAND_TRUNK") or "").split(",") if x.strip()]
    if env:
        return tuple(env)
    d = default_branch(path)
    if _git(path, "symbolic-ref", "-q", "refs/remotes/origin/HEAD"):
        return (d,)
    have = tuple(b for b in ("master", "main") if is_branch(path, b))
    return have or ("master", "main")


# ---------- the shell-line scan ----------

def split_segments(cmd):
    """Split a command line at unquoted ; | & and newlines (quoted text stays inside its segment)."""
    segs, cur, q, i = [], [], None, 0
    while i < len(cmd):
        c = cmd[i]
        if q:
            cur.append(c)
            if c == "\\" and q == '"' and i + 1 < len(cmd):
                i += 1
                cur.append(cmd[i])
            elif c == q:
                q = None
        elif c in "\"'":
            q = c
            cur.append(c)
        elif c in ";|&\n":
            segs.append("".join(cur))
            cur = []
        else:
            cur.append(c)
        i += 1
    segs.append("".join(cur))
    return [s.strip() for s in segs if s.strip()]


def unquote_words(sg):
    """Quoted strings of one word lose their quotes (`"+main"` is a refspec); quoted text with spaces (a message) is blanked."""
    return QUOTED.sub(lambda m: m.group(0)[1:-1] if " " not in m.group(0) else '""', sg)


def trunkish(x, T):
    """main, origin/main, refs/heads/main, main~2, HEAD, HEAD~1, ORIG_HEAD, @{u}: a target that is not a topic's work."""
    x = re.sub(r"^refs/(?:heads|remotes/[^/]+)/", "", x.lstrip("+"))
    x = re.sub(r"^[\w.-]+/(?=[^/]+$)", "", x) if re.match(r"^[\w.-]+/(%s)(?:[~^@].*)?$" % "|".join(map(re.escape, T)), x) else x
    base = re.split(r"[~^@]", x, 1)[0]
    return base in T or base in ("HEAD", "ORIG_HEAD", "") or x.startswith("@{")


def update_head_ok(a):
    """`git fetch -u` / `-fu` / `--update-head-ok` or an unambiguous abbreviation (`--update-h` ...): lets the fetch overwrite the checked-out branch."""
    if a.startswith("--"):
        w = a.split("=", 1)[0]
        return len(w) >= len("--update-h") and "--update-head-ok".startswith(w)
    return a.startswith("-") and "u" in a[1:]


def norm(toks):
    """Drop `(`/`{`, VAR=x, sudo / time / env [-opts] / command ...; -> the tokens from the program on."""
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


_SHARED = []


def read_only(cmd):
    """shared_checks.read_only_command (the file next to this one, loaded on the first name hit only). A missing / broken file or any failure = False: the name guard refuses, as before."""
    try:
        if not _SHARED:
            import importlib.util
            spec = importlib.util.spec_from_file_location("shared_checks_for_land_gate", os.path.join(os.path.dirname(os.path.abspath(__file__)), "shared_checks.py"))
            mod = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(mod)
            _SHARED.append(mod)
        return bool(_SHARED[0].read_only_command(cmd))
    except Exception:
        return False


def named_hit(cmd):
    """[(id, message)] when the command names the records file / the landing token and is not a PLAIN READ (TK-1092 v2: an allow-list, see the module text)."""
    if RECORDS_NAME.search(cmd) or (RECORDS_ENV.search(cmd) and "land" in cmd.lower()):
        hit = [("land-records", RECORDS_MSG)]
    elif TOKEN_NAME.search(cmd):
        hit = [("land-token", TOKEN_MSG)]
    else:
        return []
    return [] if read_only(cmd) else hit


def hits(cmd, cwd, depth=0):
    """[(id, message)] - a segment that would move the default branch by a path other than land.sh."""
    if not cmd:
        return []
    if depth == 0:
        named = named_hit(cmd)
        if named:
            return named
    if "git" not in cmd.lower():
        return []
    cur, switched = cwd, None   # the checkout dir (a `cd` / `-C`); a branch a previous `git checkout|switch` moved to
    for sg in split_segments(cmd):
        if depth < 3:   # `bash -c '...'` / eval: the inner text is scanned as a command line
            for m in SHELL_C.finditer(sg):
                inner = m.group(1) or m.group(2)
                got = hits(inner[1:-1].replace('\\"', '"'), cur, depth + 1)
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
        d, i = cur, 1   # global options of git: -C dir, -c k=v, --git-dir=...
        while i < len(toks) and toks[i].startswith("-"):
            if toks[i] == "-C" and i + 1 < len(toks):
                t = toks[i + 1].strip("\"'")
                d = t if os.path.isabs(t) else os.path.join(d or "", t)
                i += 2
            else:
                i += 2 if toks[i] in GIT_ARG2 else 1
        if i >= len(toks):
            continue
        sub, args = toks[i].lower(), [a.strip("\"'") for a in toks[i + 1:]]
        if sub not in ("merge", "pull", "fetch", "reset", "update-ref", "branch", "checkout", "switch", "push", "cherry-pick", "am", "rebase", "commit", "revert"):
            continue
        T = trunks(d)
        pos = [a for a in args if not a.startswith("-")]
        on_trunk = (switched or branch_of(d)) in T
        if sub in ("checkout", "switch") and not any(a in FORCE_NEW for a in args):
            switched = pos[0] if pos and (any(a in ("-b", "-c", "--create") for a in args) or pos[0] in T or is_branch(d, pos[0])) else switched
        elif sub in ("checkout", "switch"):
            if pos and pos[0] in T and (len(pos) > 1 and not trunkish(pos[1], T) or len(pos) == 1 and not on_trunk):
                return [("trunk-move", MSG)]
        elif sub == "merge" and not any(a in NO_MERGE for a in args):
            if on_trunk:
                return [("raw-merge-on-trunk", MSG)]
        elif sub in ("commit", "cherry-pick", "revert", "am"):   # these put commits on the checked-out branch
            if on_trunk and not any(a in ("--abort", "--quit", "--skip", "--continue") for a in args) and is_branch(d, switched or branch_of(d)):  # the first commit of an empty repo creates the default branch: nothing to protect yet
                return [("trunk-move", MSG)]
        elif sub == "rebase":
            if not any(a in ("--abort", "--quit") for a in args) and (on_trunk or any(re.sub(r"^(?:refs/(?:heads|remotes/[^/]+)/|[\w.-]+/)", "", p) in T for p in pos)):
                return [("trunk-move", MSG)]
        elif sub == "pull":   # a fetch + a merge / rebase into the checked-out trunk: `pull <remote> <trunk>` and the bare forms move it as well as `pull . <topic>`
            if on_trunk:
                return [("raw-merge-on-trunk", MSG)]
        elif sub == "fetch":
            if on_trunk and any(update_head_ok(a) for a in args):
                return [("trunk-move", MSG)]
        elif sub == "reset":   # --hard to anything but HEAD moves the ref AND rewrites the tree: a refusal of the ref alone (the git hook) would come after the tree is wiped
            if on_trunk and any(a in RESET_HARD for a in args) and any(p not in ("HEAD", "@") for p in pos):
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
            if words and words[0].startswith("refs/heads/") and words[0][len("refs/heads/"):] in T:
                return [("trunk-move", MSG)]
        elif sub == "branch":
            if any(a in ("-f", "--force", "-M") for a in args) and pos and pos[0] in T and not (len(pos) > 1 and trunkish(pos[1], T)):
                return [("trunk-move", MSG)]
        elif sub == "push":
            for ref in pos[1:]:   # refspecs after the remote
                src, _, dst = ref.lstrip("+").partition(":")
                if re.sub(r"^refs/heads/", "", dst) in T and not (src and trunkish(src, T) and (src != "HEAD" or on_trunk)):
                    return [("trunk-move", MSG)]
    return []


def file_hits(tool, inp):
    """Write / Edit of the records file or of the landing token."""
    path = str(inp.get("file_path") or inp.get("notebook_path") or "")
    if tool in FILE_TOOLS and RECORDS_NAME.search(path):
        return [("land-records", RECORDS_MSG)]
    if tool in FILE_TOOLS and TOKEN_NAME.search(path):
        return [("land-token", TOKEN_MSG)]
    return []


def pretool(d):
    """[(id, message)] for a PreToolUse payload: a shell line or a file edit that moves the default branch / touches the records. A failure = []."""
    try:
        return _pretool(d)
    except Exception:
        return []


def _pretool(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if not isinstance(inp, dict):
        return []
    if tool in SHELL_TOOLS:
        return hits(inp.get("command") or "", d.get("cwd"))
    if tool in FILE_TOOLS:
        return file_hits(tool, inp)
    return []


# ---------- the verifier's record ----------

def record_verdict(d):
    """SubagentStop of a `verifier`: a final-report line `LAND <branch> <sha>` (or RETURN) is appended to RECORDS by the hook. -> the rows written (a failure = [])."""
    try:
        return _record_verdict(d)
    except Exception:
        return []


def _standing(repo):
    """{(branch, sha): the last verdict} of the rows of this repo that RECORDS already holds."""
    out = {}
    try:
        with open(RECORDS, encoding="utf-8") as f:
            for line in f:
                try:
                    r = json.loads(line)
                except ValueError:
                    continue
                if isinstance(r, dict) and r.get("repo") == repo:
                    out[(r.get("branch"), r.get("sha"))] = r.get("verdict")
    except OSError:
        pass
    return out


def _record_verdict(d):
    if d.get("agent_type") != "verifier":
        return []
    text = d.get("last_assistant_message")
    if not isinstance(text, str):
        path = d.get("agent_transcript_path")
        text = ""
        if path and os.path.exists(path):
            for line in open(path, encoding="utf-8", errors="replace"):
                try:
                    e = json.loads(line)
                except ValueError:
                    continue
                m = e.get("message") if isinstance(e, dict) else None
                if isinstance(m, dict) and m.get("role") == "assistant":
                    c = m.get("content")
                    t = c if isinstance(c, str) else "\n".join(b.get("text", "") for b in c or [] if isinstance(b, dict) and b.get("type") == "text")
                    text = t or text
    run = d.get("run_assistant_text")  # a delegated child: every assistant message of its final run (the last one may be a plain summary after the verdict line)
    if isinstance(run, str) and run:
        text = run + "\n" + (text or "")
    repo = common_dir(d.get("cwd") or os.environ.get("CLAUDE_PROJECT_DIR") or ".")
    # what verify() reads is the LAST verdict of a (branch, sha): the run is reduced to that, and a row is written only when it changes what the file already says
    # (every Stop of one run re-reads the run: no duplicate rows)
    last = {}
    for v, b, sha in REPORT_LINE.findall(text or ""):
        last.pop((b, sha), None)
        last[(b, sha)] = v
    standing = _standing(repo)
    rows = [{"verdict": v, "repo": repo, "branch": b, "sha": sha, "agent_id": d.get("agent_id") or d.get("session_id") or "",
             "time": time.strftime("%Y-%m-%dT%H:%M:%S%z")} for (b, sha), v in last.items() if standing.get((b, sha)) != v]
    if rows:
        os.makedirs(os.path.dirname(RECORDS), exist_ok=True)
        with open(RECORDS, "a", encoding="utf-8") as f:
            for r in rows:
                f.write(json.dumps(r, separators=(",", ":")) + "\n")
    return rows


def verify(path, branch):
    """(ok, text): the LAST record of this repo + branch whose sha resolves to the branch head must be LAND. A row without a repo counts by branch + sha alone."""
    head = _git(path, "rev-parse", "-q", "--verify", "refs/heads/%s^{commit}" % branch)
    if not head:
        return False, "no local branch %s" % branch
    key, last = common_dir(path), None
    try:
        lines = open(RECORDS, encoding="utf-8").read().splitlines()
    except OSError:
        lines = []
    for line in lines:
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if not isinstance(r, dict) or r.get("branch") != branch or (r.get("repo") and r.get("repo") != key):
            continue
        sha = str(r.get("sha") or "")
        if len(sha) < 9 or _git(path, "rev-parse", "-q", "--verify", sha + "^{commit}") != head:
            continue
        last = r
    if not last or last.get("verdict") != "LAND":
        return False, "no verifier LAND record for %s @ %s - the verifier's final report must carry `LAND %s <head sha>` (the hook records it; a new commit voids it)" % (branch, head[:9], branch)
    return True, "LAND %s @ %s (agent %s, %s)" % (branch, head[:9], last.get("agent_id") or "?", last.get("time") or "?")


def main(argv):
    """land.sh: `trunk [dir]` -> the default branch; `verify <branch> [dir]` -> exit 0 + one line, or exit 1 + the reason."""
    if len(argv) >= 2 and argv[1] == "trunk":
        t = default_branch(argv[2] if len(argv) > 2 else ".")
        print(t)
        return 0 if t else 1
    if len(argv) >= 3 and argv[1] == "verify":
        ok, text = verify(argv[3] if len(argv) > 3 else ".", argv[2])
        print(text)
        return 0 if ok else 1
    print("usage: land_gate.py trunk [dir] | verify <branch> [dir]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
