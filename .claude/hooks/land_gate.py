"""PreToolUse gate on every way a shell command can move the trunk onto a topic branch's work (hooks-pack-b; inventory rows #4, #7:
«что держится только на правиле хуйня»). Called from alpha_hooks.py (`hits`). The one way onto master is `bash tools/land.sh <branch> [TK-N]`
(a committed verifier LAND for the head SHA, --no-ff, kb check, tag archive/<name>, cleanup).
Blocked while the trunk is checked out (or named): `git merge`, any `git pull` (a merge or rebase into the trunk), `git reset --hard|--keep|--merge <anything but HEAD>`,
`git fetch --update-head-ok` / `-u` (the fetch moves the checked-out ref under the work tree), `git update-ref refs/heads/master`,
`git branch -f master …`, `git checkout -B / switch -C master …`, `git push <remote> <topic>:master` — also behind `-C dir`, VAR=x / env / sudo prefixes,
`bash -c '…'` / `sh -c` / `eval` / `powershell -Command` wrappers, `cd dir &&`, `git checkout master &&`.
Also while the trunk is the checked-out branch: `git commit`, `cherry-pick`, `revert`, `am`, and any `git rebase` (on the trunk or onto it) — the trunk gets commits only from
land.sh's merge (whose git calls the hook never sees). Verifier evidence: on SubagentStop of a `verifier` the hook itself appends `{verdict, branch, sha,
agent_id, time}` to RECORDS (outside git, `~/.claude/alpha-land-records.jsonl`) from a report line `LAND <branch> <sha>`; land.sh trusts only that file, and
this gate refuses any shell command or Write / Edit that names it (a command assembling the path from pieces, or a script file, is not seen). TK-1092 v2: the one exception is a
PLAIN READ (`shared_checks.read_only_command`, an allow-list of one shape: a single `cat / head / tail / grep / wc / Get-Content / git log / git show` with flags and paths, piped only into `head / tail / grep / wc`;
no redirect of any kind, no `$(` / backtick / `<<` / `(` / `;` / `&&`): it passes though it names the file or the token. Every other command that names them is refused (`ls`, `sed`, `find` reads too).
Same for the landing token (`<git-common-dir>/land-token`, TK-1085): land.sh writes it just before its one fast-forward and the git `reference-transaction` hook
(tools/portable-workflow/hooks/reference-transaction.sh, installed by `install.py --repo`) refuses every other move of master; no command or file edit may name the token.
That hook is the second layer: it holds the REF, this gate stops what would damage the tree before the hook refuses (merge, reset --hard, checkout -B ...).
Passes: a merge while another branch is checked out (master INTO a feature branch), `--abort / --continue / --quit`, nothing else. NO escape phrase: text typed into the command (`# Owner decision: …`) is the agent's own and unlocks nothing; the owner merges in his own terminal.
There is NO environment marker: land.sh's own git calls are not tool calls, the hook never sees them, so nothing for a shell command to set.
Not covered (named, not hidden): a script file that runs the git command inside (`bash x.sh`), a command built from variables or assembled path pieces,
a plain `git push` of a master moved by a shell outside the hook, a `git -c core.hooksPath=...` / GIT_CONFIG_* / hook-file edit (the git hook is a guard against slips, not against a deliberate act).
Any failure of the gate itself = pass."""
import json
import os
import re
import subprocess
import time

TRUNKS = tuple((os.environ.get("LAND_TRUNK") or "master").split(","))
MSG = "Master moves only via `bash tools/land.sh <branch> [TK-N] > <log> 2>&1` (LAND check, tag, cleanup) — no raw merge / pull / reset / update-ref / push onto it."
NO_MERGE = ("--abort", "--continue", "--quit")
WRAP = {"sudo", "time", "nohup", "exec", "env", "command", "builtin", "nice", "then", "do", "else", "{", "(", "!", "&"}
GIT_ARG2 = ("-c", "--git-dir", "--work-tree", "--namespace", "--exec-path")
SHELL_C = re.compile(r"(?:^|[\s;&|(])(?:bash|sh|zsh|dash|ksh|pwsh|powershell)(?:\.exe)?(?:\s+-[\w-]+)*?\s+-(?:\w*c|command)\s+"
                     r"(\"(?:\\.|[^\"\\])*\"|'[^']*')|(?:^|[\s;&|(])eval\s+(\"(?:\\.|[^\"\\])*\"|'[^']*')", re.I)
FORCE_NEW = ("-B", "-C", "--force-create")
RESET_HARD = ("--hard", "--keep", "--merge")


RECORDS = os.path.join(os.path.expanduser("~"), ".claude", "alpha-land-records.jsonl")   # fixed: no environment override (tests patch this attribute)
REPORT_LINE = re.compile(r"^[\s>*_`#-]*(LAND|RETURN)[\s*_`:]+([^\s*_`:]+)[\s*_`:]+([0-9a-f]{9,40})\b", re.M)
RECORDS_NAME = re.compile(r"alpha[-_]land[-_]rec|ALPHA_LAND_REC|alpha[-_][\w-]*[*?\[]|\.claude[/\\]\*|delegate[-_]child|delegate[-_][\w-]*[*?\[]", re.I)  # TK-1120: the role records of delegated children (`~/.claude/delegate-children/`) decide who may write a LAND row: same refusal
RECORDS_ENV = re.compile(r"(?:^|[\s;&|(])(?:export\s+|set\s+|\$env:)?(?:HOME|USERPROFILE|ALPHA_LAND_RECORDS)\s*=", re.I)
RECORDS_MSG = "The LAND records file and the delegate-children role records are written only by the hooks — no file edit and no command may name it (only a plain read passes: one cat / head / tail / grep / wc / Get-Content / git log / git show, no redirect), nor set HOME / ALPHA_LAND_RECORDS for land.sh."
TOKEN_NAME = re.compile(r"land[-_]token", re.I)   # the landing token file (<git-common-dir>/land-token): written by land.sh only
TOKEN_MSG = "The landing token is written only by land.sh — no file edit and no command may name it (only a plain read passes: one cat / head / tail / grep / wc / Get-Content / git log / git show, no redirect)."
FILE_TOOLS = ("Write", "Edit", "MultiEdit", "NotebookEdit")


def record_verdict(d):
    """SubagentStop of a `verifier`: a final-report line `LAND <branch> <sha>` (or RETURN) is appended to RECORDS by the hook. -> the rows written."""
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
    rows = [{"verdict": v, "branch": b, "sha": sha, "agent_id": d.get("agent_id") or d.get("session_id") or "",
             "time": time.strftime("%Y-%m-%dT%H:%M:%S%z")} for v, b, sha in REPORT_LINE.findall(text or "")]
    if rows:
        os.makedirs(os.path.dirname(RECORDS), exist_ok=True)
        with open(RECORDS, "a", encoding="utf-8") as f:
            for r in rows:
                f.write(json.dumps(r, separators=(",", ":")) + "\n")
    return rows


def file_hits(tool, inp):
    """Write / Edit of the records file or of the landing token."""
    path = str(inp.get("file_path") or inp.get("notebook_path") or "")
    if tool in FILE_TOOLS and RECORDS_NAME.search(path):
        return [("land-records", RECORDS_MSG)]
    if tool in FILE_TOOLS and TOKEN_NAME.search(path):
        return [("land-token", TOKEN_MSG)]
    return []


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


def update_head_ok(a):
    """`git fetch -u` / `-fu` / `--update-head-ok` or an unambiguous abbreviation (`--update-h` ...): lets the fetch overwrite the checked-out branch."""
    if a.startswith("--"):
        w = a.split("=", 1)[0]
        return len(w) >= len("--update-h") and "--update-head-ok".startswith(w)
    return a.startswith("-") and "u" in a[1:]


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


def named_hit(cmd, read_only=None):
    """[(id, message)] when the command names the records file / the landing token and is not a PLAIN READ (TK-1092 v2: an allow-list, see the module text).
    `read_only(cmd)` = shared_checks.read_only_command, handed in by alpha_hooks.py; None, or a failure of it = «not a plain read» = the guard refuses, as before."""
    if RECORDS_NAME.search(cmd) or (RECORDS_ENV.search(cmd) and "land" in cmd):
        hit = [("land-records", RECORDS_MSG)]
    elif TOKEN_NAME.search(cmd):
        hit = [("land-token", TOKEN_MSG)]
    else:
        return []
    try:
        return [] if read_only and read_only(cmd) else hit
    except Exception:
        return hit


def hits(cmd, cwd, split_segments, git_sub, unquote_words, depth=0, read_only=None):
    """[(id, message)] — a segment that would move the trunk by a path other than land.sh."""
    if not cmd:
        return []
    if depth == 0:
        named = named_hit(cmd, read_only)
        if named:
            return named
    if "git" not in cmd.lower():
        return []
    cur, switched = cwd, None   # the checkout dir (a `cd` / `-C`); a branch a previous `git checkout|switch` moved to
    for sg in split_segments(cmd):
        if depth < 3:   # `bash -c '…'` / eval: the inner text is scanned as a command line
            for m in SHELL_C.finditer(sg):
                inner = m.group(1) or m.group(2)
                got = hits(inner[1:-1].replace('\\"', '"'), cur, split_segments, git_sub, unquote_words, depth + 1, read_only)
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
        elif sub in ("commit", "cherry-pick", "revert", "am"):   # these put commits on the checked-out branch
            if on_trunk and not any(a in ("--abort", "--quit") for a in args):
                return [("trunk-move", MSG)]
        elif sub == "rebase":
            if not any(a in ("--abort", "--quit") for a in args) and (on_trunk or any(re.sub(r"^(?:refs/(?:heads|remotes/[^/]+)/|[\w.-]+/)", "", p) in TRUNKS for p in pos)):
                return [("trunk-move", MSG)]
        elif sub == "pull":   # a fetch + a merge / rebase into the checked-out trunk: `pull <remote> master` and the bare forms move it as well as `pull . <topic>`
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
