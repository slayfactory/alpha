"""Make a folder a project that works by the owner's workflow from the first prompt (TK-1101, В-321). Idempotent; never overwrites a file; one line per action.

    python tools/portable-workflow/new_project.py DIR [--name NAME] [--home DIR]

What it does, in this order (each step is skipped, and said so, when it is already done):
  1. makes DIR when it is missing; `git init` when DIR has no .git (the trunk is `main`; an existing repository keeps the branch its HEAD names);
  2. `.claude/land-check` = `no check` (bin/land.sh refuses a repository whose trunk has no such file; write the project's one check command there when it has tests);
  3. a starter `AGENTS.md` (the project name, a TODO line, where the handoff lives, that the workflow comes from the user level) and `CLAUDE.md` (`@AGENTS.md`);
  4. the lines `.claude/handoff*.md` and `.claude/worktrees/` in `.gitignore` (added when missing; the rest of the file is kept);
  5. the first commit, only when the repository has no commit at all (it takes just the four files above, never the rest of the folder);
  6. `install.py --repo DIR` as a subprocess: the user-level workflow into `<home>/.claude` (same files as `install.py`: a second run changes nothing) and the trunk guard of DIR.
The guard comes after the first commit on purpose: it refuses the creation of the trunk ref by anything but a landing.
An existing repository that already has commits gets the missing files but no commit: the line «note» names the files to commit on the trunk (land.sh reads `.claude/land-check` from there).
Exit 0 = done; 1 = a step failed (git identity missing, a file in the way); 2 = install.py refused the trunk guard (core.hooksPath set, another reference-transaction hook).
Windows, macOS and Linux: Python 3 and git only, no shell."""
import argparse
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
INSTALL = os.path.join(HERE, "install.py")
TRUNK = "main"
IGNORE = (".claude/handoff*.md", ".claude/worktrees/")
CHECK = ".claude/land-check"
AGENTS = """# {name}

TODO: one line - what this project is and who it is for.

## Workflow

The owner's workflow (executor / verifier / critic agents, answer length and report rules, the landing gate) comes from the user level: `~/.claude/`, installed by
`python tools/portable-workflow/install.py`. Nothing of it is copied into this repository; rules of this project go here.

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
    _, trunk, _ = git(root, "symbolic-ref", "-q", "--short", "HEAD")    # works on an unborn branch too; "" = detached HEAD
    has_commit = git(root, "rev-parse", "-q", "--verify", "HEAD")[0] == 0

    # 2-4. the files
    made = []
    for rel, text in ((CHECK, "no check\n"), ("AGENTS.md", AGENTS.format(name=name)), ("CLAUDE.md", "@AGENTS.md\n")):
        if write_new(root, rel, text):
            made.append(rel)
    if add_ignore_lines(root):
        made.append(".gitignore")

    # 5. the first commit
    if has_commit:
        say("same", "first commit (the repository has commits)")
        if made:
            say("note", "uncommitted: %s - commit them on %s (land.sh reads %s from the trunk commit)" % (" ".join(made), trunk or "the trunk", CHECK))
    else:
        rc, _, err = git(root, "add", "--", CHECK, "AGENTS.md", "CLAUDE.md", ".gitignore")
        if rc == 0:
            rc, out, err2 = git(root, "commit", "-q", "-m", "Start the project with the workflow", "--", CHECK, "AGENTS.md", "CLAUDE.md", ".gitignore")
            err = err2 or err
        if rc:
            print("new_project: the first commit failed: %s" % (err.splitlines() or ["?"])[-1], file=sys.stderr)
            print("new_project: if git does not know who you are, run  git config --global user.name \"Your Name\"  and  git config --global user.email you@example.com  then run this command again"
                  " (the trunk guard is installed after the first commit)", file=sys.stderr)
            return 1
        say("commit", "first commit on %s: %s" % (git(root, "symbolic-ref", "-q", "--short", "HEAD")[1], "land-check, AGENTS.md, CLAUDE.md, .gitignore"))

    # 6. the user-level workflow and the trunk guard (install.py does both; idempotent). Its output is UTF-8 whatever the console code page is.
    cmd = [sys.executable, INSTALL, "--repo", root] + (["--home", os.path.abspath(a.home)] if a.home else [])
    r = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=dict(os.environ, PYTHONIOENCODING="utf-8"))
    out = r.stdout.decode("utf-8", "replace").splitlines()
    err = r.stderr.decode("utf-8", "replace").splitlines()
    if r.returncode:
        for x in (err or out)[-3:]:
            print(x, file=sys.stderr)
        print("new_project: install.py --repo failed (exit %d); everything above stays, run this command again once it is fixed" % r.returncode, file=sys.stderr)
        return 2 if r.returncode == 2 else 1
    guard = [x for x in out if "reference-transaction" in x]
    rest = [x for x in out if x.strip() and x not in guard]
    changed = [x for x in rest if x.split()[0] in ("copy", "write", "backup")]
    say("install", "%d user-level lines changed, %d unchanged (install.py)" % (len(changed), len([x for x in rest if x.startswith("same")])))
    say("guard", (("written " if guard[0].startswith("write") else "in place ") + ".git/hooks/reference-transaction") if guard else "in place")
    say("ready", root)
    say("next", "open a Claude Code session there; land a topic branch from its main checkout with  bash ~/.claude/bin/land.sh <branch>")
    return 0


if __name__ == "__main__":
    sys.exit(main())
