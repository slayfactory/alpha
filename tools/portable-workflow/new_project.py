"""Make a folder a project that works by the owner's workflow from the first prompt (TK-1101, В-321). Idempotent; never overwrites a file; one line per action.

    python3 tools/portable-workflow/new_project.py DIR [--name NAME] [--home DIR]      (Windows: python or py)

What it does, in this order (each step is skipped, and said so, when it is already done):
  1. makes DIR when it is missing; `git init` when DIR has no .git (the trunk is `main`; an existing repository keeps the branch its HEAD names);
  2. `.claude/land-check` = `no check` (bin/land.sh refuses a repository whose trunk has no such file; write the project's one check command there when it has tests);
  3. a starter `AGENTS.md` (the project name, a TODO line, where the handoff lives, where the workflow lives) and `CLAUDE.md` (`@AGENTS.md`);
  4. the lines `.claude/handoff*.md` and `.claude/worktrees/` in `.gitignore` (added when missing; the rest of the file is kept);
  5. the commit of exactly these files (git `commit -- <paths>`: nothing else is staged or committed, the owner's other changes stay as they are): the first commit of a repository
     with none; in a repository with commits, the files this run created (and `.claude/land-check` when the trunk lacks it) when HEAD is the trunk and nothing is staged;
  6. `install.py --repo DIR` as a subprocess: the user-level workflow into `<home>/.claude` (same files as `install.py`: a second run changes nothing) and the trunk guard of DIR.
The guard comes after the commit on purpose: it refuses every move of the trunk ref but a landing, so it would refuse this very commit. When the commit is impossible (HEAD is not the
trunk, something is staged, a merge is running) the guard is NOT installed (the user level is) and the line «skip» says what to commit on the trunk; run the command again after that.
It writes no `.claude/workflow-project-hook`: that marker declares a hook of the project's own, and a new project has none, so the installed portable hook runs there from the first prompt.
A file that is ignored by a .gitignore rule is reported before anything is written (git's own rule line); a failed git step leaves nothing staged.
Exit 0 = done; 1 = a step failed (git identity missing, an ignored path, a file in the way); 2 = install.py refused the trunk guard (core.hooksPath set, another
reference-transaction hook); 3 = not finished, the trunk guard waits for a commit of yours (line «skip»).
Windows, macOS and Linux: Python 3 and git only, no shell."""
import argparse
import importlib.util
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
INSTALL = os.path.join(HERE, "install.py")
TRUNK = "main"
IGNORE = (".claude/handoff*.md", ".claude/worktrees/")
CHECK = ".claude/land-check"
MANAGED = (CHECK, "AGENTS.md", "CLAUDE.md", ".gitignore")
UNFINISHED = 3
IDENTITY = re.compile(r"(?i)tell me who you are|empty ident|auto-detect|unable to auto|user\.(name|email)")
AGENTS = """# {name}

TODO: one line - what this project is and who it is for.

## Workflow

The owner's workflow (executor / verifier / critic agents, answer length and report rules, the landing gate) comes from the user level: `~/.claude/` on each machine.
It lives in the workflow repository `slayfactory/slaywf` (its README says how to install it on a new machine); nothing of it is copied into this repository, rules of this project go here.

- Work on a topic branch in its own worktree; land it from the main checkout with `bash ~/.claude/bin/land.sh <branch>` (the trunk moves only that way).
- The check that runs on landing is the one line in `.claude/land-check` (now `no check`: replace it with the test command once the project has tests).
- Handoff: when a session gets long, write the state (done, running, open items, next step) to `.claude/handoff.md`. It is git-ignored: it stays on this machine.
"""


def say(verb, text):
    print("%-8s%s" % (verb, text))


def git(repo, *args):
    """-> (exit code, stdout, stderr) of `git -C repo ...`."""
    r = subprocess.run(["git", "-C", repo] + list(args), stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True)
    return r.returncode, r.stdout.strip(), r.stderr.strip()


def write_new(root, rel, text):
    """Create `rel` below `root` with `text` unless it exists (never overwrites). True = created."""
    path = os.path.join(root, *rel.split("/"))
    if os.path.exists(path):
        say("same", rel + " (kept as it is)")
        return False
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    say("write", rel)
    return True


def add_ignore_lines(root):
    """The missing lines of IGNORE appended to .gitignore (the file is created when absent). True = the file changed."""
    path = os.path.join(root, ".gitignore")
    old = ""
    if os.path.exists(path):
        with open(path, encoding="utf-8", errors="replace", newline="") as f:
            old = f.read()
    have = set(line.strip() for line in old.splitlines())
    missing = [x for x in IGNORE if x not in have]
    if not missing:
        say("same", ".gitignore (has " + ", ".join(IGNORE) + ")")
        return False
    eol = "\r\n" if "\r\n" in old else "\n"
    new = old + ("" if not old or old.endswith("\n") else eol) + eol.join(missing) + eol
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    say("append" if old else "write", ".gitignore: " + ", ".join(missing))
    return True


def git_lines(err, n=4):
    """git's own words of a failure: the warnings (CRLF notices) and the hints dropped, the last n lines."""
    lines = [x for x in err.splitlines() if x.strip() and not x.startswith(("warning:", "hint:"))]
    return lines[-n:] or ["(git printed nothing)"]


def in_ref(root, ref, rel):
    return git(root, "cat-file", "-e", ref + ":" + rel)[0] == 0


def trunk_names(root):
    """The branches the trunk guard protects in this repository (land_gate.trunks, the same call install.py makes)."""
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("land_gate_for_new_project", os.path.join(HERE, "hooks", "land_gate.py"))
    lg = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(lg)
    return list(lg.trunks(root))


def ignored_files(root):
    """[(path, "source:line:pattern")] of the managed files a .gitignore rule hides (git would refuse to add them)."""
    out = []
    for rel in MANAGED:
        rc, text, _ = git(root, "check-ignore", "-v", "--", rel)
        if rc == 0:
            out.append((rel, text.split("\t")[0]))
    return out


def commit_blocker(root, has_commit, trunks):
    """Why this command may not commit now (None = it may): HEAD must be the trunk, the index must be empty."""
    if has_commit:
        head = git(root, "symbolic-ref", "-q", "--short", "HEAD")[1]
        if not head:
            return "HEAD is detached"
        if head not in trunks:
            return "HEAD is %s, not the trunk (%s)" % (head, " / ".join(trunks))
        if git(root, "diff", "--cached", "--quiet")[0] != 0:
            return "something is already staged (this command commits only its own files)"
    elif git(root, "ls-files")[1]:
        return "something is already staged (this command commits only its own files)"
    return None


def commit_files(root, paths, message):
    """Stage and commit exactly `paths` (`commit -- paths`: the rest of the index and of the work tree stays). None = done; else git's error text, with nothing left staged."""
    rc, _, err = git(root, "add", "--", *paths)
    if rc == 0:
        rc, _, err = git(root, "commit", "-q", "-m", message, "--", *paths)
    if rc:
        git(root, "reset", "-q", "--", *paths)
        return err or "git failed"
    return None


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("dir", metavar="DIR", help="the project folder (created when missing)")
    ap.add_argument("--name", help="the project name for AGENTS.md (default: the folder name)")
    ap.add_argument("--home", help="the user's home for install.py (default ~); its .claude is the target")
    a = ap.parse_args()
    for stream in (sys.stdout, sys.stderr):      # a path with letters the console code page lacks must not stop the run
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(errors="replace")
    root = os.path.abspath(a.dir)
    name = a.name or os.path.basename(root.rstrip("/\\")) or "project"
    if os.path.exists(root) and not os.path.isdir(root):
        print("new_project: %s is a file, not a folder" % root, file=sys.stderr)
        return 1
    if not os.path.isdir(root):
        os.makedirs(root)
        say("make", root)

    # 1. the repository
    if os.path.exists(os.path.join(root, ".git")):
        say("same", "git repository")
    else:
        rc, _, err = git(root, "init", "-q")
        if rc:
            print("new_project: git init failed: " + err, file=sys.stderr)
            return 1
        git(root, "symbolic-ref", "HEAD", "refs/heads/" + TRUNK)   # `git init -b` needs git 2.28; this works on every version (nothing is committed yet)
        say("init", "git repository, trunk " + TRUNK)
    has_commit = git(root, "rev-parse", "-q", "--verify", "HEAD")[0] == 0
    hidden = ignored_files(root)
    if hidden:
        for rel, rule in hidden:
            print("new_project: %s is ignored by %s" % (rel, rule), file=sys.stderr)
        print("new_project: the project needs these files tracked (land.sh reads %s from the trunk commit): change that rule, then run this command again. No file was written." % CHECK, file=sys.stderr)
        return 1

    # 2-4. the files
    gitignore_dirty = has_commit and in_ref(root, "HEAD", ".gitignore") and git(root, "diff", "--quiet", "HEAD", "--", ".gitignore")[0] != 0   # the owner's own uncommitted edit: never ours to commit
    made = []
    for rel, text in ((CHECK, "no check\n"), ("AGENTS.md", AGENTS.format(name=name)), ("CLAUDE.md", "@AGENTS.md\n")):
        if write_new(root, rel, text):
            made.append(rel)
    if add_ignore_lines(root):
        made.append(".gitignore")

    # 5. the commit of exactly these files
    if has_commit:
        pending = [r for r in made if not (r == ".gitignore" and gitignore_dirty)]
        if CHECK not in pending and not in_ref(root, "HEAD", CHECK):
            pending.append(CHECK)                    # an existing, never committed land-check: the trunk needs it
        message = "Add the workflow starter files (new_project.py)"
    else:
        pending = list(MANAGED)
        message = "Start the project with the workflow"
    blocker = None
    if pending:
        blocker = commit_blocker(root, has_commit, trunk_names(root))
        if blocker:
            say("skip", "commit: " + blocker)
        else:
            err = commit_files(root, pending, message)
            if err:
                print("new_project: git could not commit %s:" % ", ".join(pending), file=sys.stderr)
                for line in git_lines(err):
                    print("  " + line, file=sys.stderr)
                if IDENTITY.search(err):
                    print("new_project: git does not know who you are: run  git config --global user.name \"Your Name\"  and  git config --global user.email you@example.com  then run this command again"
                          " (the trunk guard is installed after the commit)", file=sys.stderr)
                return 1
            say("commit", "%son %s: %s (only these files; the rest is as you left it)" % ("first commit " if not has_commit else "", git(root, "symbolic-ref", "-q", "--short", "HEAD")[1], " ".join(pending)))
    else:
        say("same", "commit (nothing of the starter files is uncommitted)")

    # the guard needs .claude/land-check on every trunk branch: land.sh reads it from there, and the guard refuses the commit that would put it there
    names = [n for n in trunk_names(root) if git(root, "rev-parse", "-q", "--verify", "refs/heads/" + n)[0] == 0]
    lacking = [n for n in names if not in_ref(root, "refs/heads/" + n, CHECK)]
    guard_ok = bool(names) and not lacking
    if not guard_ok:
        files = " ".join(pending or [CHECK])
        where = (lacking or names or [git(root, "symbolic-ref", "-q", "--short", "HEAD")[1] or TRUNK])[0]
        reason = blocker or ("%s has no %s" % (where, CHECK) if names else "no trunk branch has a commit yet")
        say("skip", "trunk guard: %s - commit %s on %s, then run this command again" % (reason, files, where))
    elif has_commit:
        left = [r for r in MANAGED if os.path.exists(os.path.join(root, r)) and not in_ref(root, "HEAD", r)]
        if left:
            say("note", "not committed (yours to commit): " + " ".join(left))

    # 6. the user-level workflow and the trunk guard (install.py does both; idempotent). Its output is UTF-8 whatever the console code page is.
    cmd = [sys.executable, INSTALL] + (["--repo", root] if guard_ok else []) + (["--home", os.path.abspath(a.home)] if a.home else [])
    r = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=dict(os.environ, PYTHONIOENCODING="utf-8"))
    out = r.stdout.decode("utf-8", "replace").splitlines()
    err = r.stderr.decode("utf-8", "replace").splitlines()
    if r.returncode:
        for x in (err or out)[-3:]:
            print(x, file=sys.stderr)
        print("new_project: install.py failed (exit %d); everything above stays, run this command again once it is fixed" % r.returncode, file=sys.stderr)
        return 2 if r.returncode == 2 else 1
    guard = [x for x in out if "reference-transaction" in x]
    rest = [x for x in out if x.strip() and x not in guard]
    changed = [x for x in rest if x.split()[0] in ("copy", "write", "backup")]
    say("install", "%d user-level lines changed, %d unchanged (install.py)" % (len(changed), len([x for x in rest if x.startswith("same")])))
    if not guard_ok:
        say("guard", "NOT installed yet (see the skip line); the project is not finished")
        return UNFINISHED
    say("guard", (("written " if guard[0].startswith("write") else "in place ") + ".git/hooks/reference-transaction") if guard else "in place")
    say("ready", root)
    say("next", "open a Claude Code session there; land a topic branch from its main checkout with  bash ~/.claude/bin/land.sh <branch>")
    return 0


if __name__ == "__main__":
    sys.exit(main())
