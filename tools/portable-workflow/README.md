# Portable workflow (TK-1027, В-294)

The generic half of the alpha workflow, kept at the user level so a new project gets it too. alpha-research, RULEBOOK, VESSELS, kb and the Chronicle stay in alpha.

    python tools/portable-workflow/install.py [--home DIR] [--dry-run]
    python tools/portable-workflow/install.py --check     # writes nothing; exit 1 when ~/.claude differs from this folder
    python tools/portable-workflow/install.py --repo DIR   # also the trunk guard (below) into the git repository at DIR; with --check it is compared too

| source | installed to | what |
|---|---|---|
| `agents/*.md` | `~/.claude/agents/` | executor, verifier, critic, turbo-critic, reader, light (same model and effort as `.claude/agents/`) |
| `skills/poteto-portable/` | `~/.claude/skills/poteto-portable/` | poteto-mode without alpha paths (named differently on purpose: a user-level skill beats a project one of the same name) |
| `hooks/workflow_hooks.py` | `~/.claude/hooks/` | answer length 5/1/10, go-question, agree-opener, child report ≤ 5 lines in English, child title, handoff at 400k (main chat; children 265k); spawn gate (agent-file role, owner words, Split, effort, brief size, Replan from v3, T3 spawn tools, children do not spawn); force-push of the default branch; artifact only on request; SubagentStop: item parity, record lines, reader 15 / light 3 |
| `hooks/shared_checks.py`, `child_limit.py`, `owner_lexicon.py` | `~/.claude/hooks/` | shared with the alpha hook: numbered items of a brief, the six record lines, the shell parser / default branch; the child limit; first line, hashes, dead-end words, /clear, event-turn silence |
| `hooks/launch.py` | `~/.claude/hooks/` | the launcher every hook command goes through (TK-1099): `python -S launch.py <hook.py>` runs the hook from its cached bytecode and a cached regex table (`~/.claude/hook-regex-cache.marshal`, `HOOK_RX_CACHE=off` switches it off) instead of compiling it on every tool call; the installed command first reads the project-hook marker (below) with shell builtins, so a project whose marker names its existing hook starts no Python at all |
| — | `~/.claude/workflow-source` | one line: the absolute path of THIS folder (forward slashes), written by every install; `--check` compares it (missing, a folder that no longer holds the installer, or another repository's copy = a difference; a linked worktree of the same repository counts as the same source); a landing in a project that carries no copy of this folder finds the installer through it |
| `CLAUDE.md` | `~/.claude/CLAUDE.md` | the core owner rules, between two marker lines; the rest of the file is kept |
| — | `~/.claude/settings.json` | one hook entry per event `install.py` names in `EVENTS` (SessionStart, UserPromptSubmit, Stop, SubagentStop, PreToolUse, PostToolUse; the PreToolUse / PostToolUse matchers are in the installer) plus the SubagentStart entry of `subagent_start.py`, and the native child cap in `env`; every other entry kept |

Every overwritten file is first copied to `~/.claude/backups/workflow-portable-<time>/`; a second run changes nothing. The hook is silent where the project declares a hook of its own (the marker below), where `<project>/.claude/no-workflow-hooks` exists, or with `WORKFLOW_HOOKS=off`. Tests: `python -m pytest tools/tests/test_workflow_hooks.py`.

## New project (TK-1101, В-321)

Where it lives (В-321): the published home of the workflow is the private repository `slayfactory/slaywf` (filled 15.12): a new machine installs from a clone of it. It is edited and tested in alpha's `tools/portable-workflow/`, under alpha's landing gate; alpha's `tools/slaywf_export.py DEST` writes the export tree and `python tools/slaywf_export.py --check <clone of slaywf>` (exit 1, one line per file) shows where the published copy has drifted from alpha. The export refuses (exit 2, nothing written) a forbidden string in any letter case.
A new machine (the Mac, any other computer) takes two commands, then a new empty folder takes one (Python 3 and git; Windows, macOS, Linux; no shell script). On macOS and Linux the interpreter is `python3`; on Windows `python` or `py`:

    python3 tools/portable-workflow/install.py                                      # once per machine: the workflow into ~/.claude (agents, skills, hooks, bin/land.sh)
    python3 tools/portable-workflow/new_project.py ~/work/shop --name Shop          # per project (Windows: python ... or py ... with a Windows path)

`new_project.py DIR` makes DIR a project that works by the workflow from the first prompt, one line per action, a second run changes nothing, no existing file is overwritten:
`git init` when DIR has no `.git` (trunk `main`; an existing repository keeps the branch its HEAD names), `.claude/land-check` = `no check` (land.sh refuses a repository whose trunk has no such file;
put the project's one check command there when it has tests), a short `AGENTS.md` (name, a TODO line, where the handoff lives, where the workflow lives) and `CLAUDE.md` (`@AGENTS.md`),
the lines `.claude/handoff*.md` and `.claude/worktrees/` in `.gitignore` (added when missing), then ONE commit of exactly these files (`git commit -- <paths>`: the owner's other changes, staged or not, are never touched),
then `install.py --repo DIR` (the user level again, unchanged files stay as they are, and the trunk guard). The guard comes after the commit on purpose: it refuses every move of the trunk but a landing.
In a repository that already has commits the commit is made when HEAD is the trunk and nothing is staged; otherwise the guard is NOT installed, the line `skip` says what to commit on the trunk, the exit code is 3: commit those files on the trunk, run the command again.
A `.gitignore` rule that hides `.claude/` (or another of the files) is reported with git's rule line before anything is written (exit 1). Without a git identity the commit fails with the two `git config --global` lines to run (exit 1);
any other git failure is shown as git says it and leaves nothing staged. Exit 2 = install.py refused the guard (`core.hooksPath` set, another `reference-transaction` hook).
Then, in the project: work on a topic branch, a verifier says `LAND <branch> <sha>`, `bash ~/.claude/bin/land.sh <branch>` from the main checkout. Proof: `tools/tests/test_new_project.py` lands a branch with one commit
through the installed land.sh in a project the command made (a new folder, and a repository that already had commits).

**The first landing needs pytest.** `land.sh` picks the first of `python`, `python3`, `py` on PATH that can `import pytest` (bin/land_lib.sh `land_pick_python`), even for a project whose check is `no check`; none = one refusal that lists what it tried.
Homebrew's Python refuses a plain `pip install` (PEP 668): make a venv and put it first on PATH - `python3 -m venv ~/.venvs/wf && ~/.venvs/wf/bin/pip install pytest`, then `export PATH="$HOME/.venvs/wf/bin:$PATH"` in the shell the Claude Code session starts from.

**Project contract (TK-1102).** This folder knows no project name. A project talks to it through three files and nothing else:
- `<project>/.claude/workflow-project-hook` - the project runs a hook of its own (its settings.json entry, typically one that imports `hooks/workflow_hooks.py` and adds checks): the marker is exactly one line: the repo-relative path of that hook file, which must exist inside the project. Then the installed hook stays silent in that project (the shell stops before any Python start), so nothing fires twice. A wrong marker silences nothing, so a project that lost its own hook is not left with none: no marker, an empty one, blank lines only, several lines, an absolute path (a drive or a leading slash / backslash too), a `..` component, a file that is not there, a directory - the installed hook runs. A project that has no hook of its own writes no marker (`new_project.py` writes none). (`.claude/no-workflow-hooks` and `WORKFLOW_HOOKS=off` still switch it off without a hook of the project's own.)
- `~/.claude/workflow-source` (written by `install.py`, above) - where the installed copy came from.
- Optional project extension: a repo that carries `tools/land_remote.py` may hand the test run of a landing to another machine - the landing wrapper of that repo sets `LAND_REMOTE=<path of land_remote.py>` for `bin/land_pytest.py`, which then passes the same arguments to it and returns its last line and exit code (3 = the remote machine refused). A repo without that file runs the tests locally; nothing else in this folder looks for it.

**Installed copy gate (TK-1091, TK-1102).** Every mechanism here acts only as an installed copy. The source is a workflow tree: a folder that holds `install.py` with `bin/land_lib.sh` next to it (the marker of the tree, never a fixed path). `land.sh` asks, in this order: the tree the repo itself carries; else the tree `~/.claude/workflow-source` names (while it still holds the marker); else nothing - one loud line `land.sh: no workflow tree to compare ...` and the install step is skipped, the landing itself goes on. With a tree found, `land.sh` refuses (one line, the cure named) while
`install.py --check --repo <root>` differs. Only the repo's own tree can change in its own diff: a landing whose diff touches that tree or `.claude/{hooks,agents,bin}/` runs `install.py --repo <root>` as its last step and checks it (a failure
is `land.sh INSTALL FAILED after landing`, exit 1: the trunk has moved, run the install by hand). A diff that touches the source skips that gate (the landing installs the whole merged source itself) and is gated before the trunk moves instead: the MERGED tree's `install.py` runs into a throw-away home and a throw-away clone and must check itself in sync, else the landing is refused with the trunk where it was (a source the installer cannot render never lands). A repo that carries no tree and has no recorded one is not asked (the loud line above). A passing check prints `land.sh: check wall N s - land_pytest: PASS - <count> (wall N.N s)`.

**Trunk guard (TK-1085; measured as a prototype in TK-1080).** `hooks/reference-transaction.sh` is installed by `install.py --repo DIR` as git's `reference-transaction` hook in the repo's hooks dir (shared by every
linked worktree), with the repo's trunk name filled in. It refuses every move of the trunk ref that does not carry the landing token: `land.sh` writes `<old> <new>` into `<git-common-dir>/land-token` just before its one
fast-forward and removes it after (an EXIT trap covers every failure); the hook accepts exactly that pair, once, and only for a two-parent merge commit whose first parent is the old trunk. It sees git's own `<old> <new> <ref>`,
not the command text, so the spelling of a command cannot dodge it; it is the SECOND layer behind `land_gate.py` (which stops the commands that would damage the work tree before the ref is refused: merge, `reset --hard`, `checkout -B`).
It cannot stop: a forged token (a plain file; hand-made merge commit + token + `update-ref` passes), a merge commit whose tree is not the merge of its parents (the shape is checked, not the tree), a push to a remote's trunk,
and anything that never runs git hooks (`git -c core.hooksPath=...`, `GIT_CONFIG_*`, deleting the hook, writing `.git/refs` by hand, libgit2). The owner's own terminal has no PreToolUse gate: `git -c core.hooksPath=/dev/null <command>`
is the loud, deliberate way past it. `install.py --repo` refuses (exit 2, nothing written) when `core.hooksPath` is set or another `reference-transaction` hook is there; re-run it when the repo's trunk changes (`--check --repo DIR` says so).

**Sync rule (preferences 51):** a change to a generic workflow rule in alpha is mirrored here and installed in the same commit; run `--check` before a commit that touches either side; the slaywf repository is re-exported from alpha after the change (`tools/slaywf_export.py --check <clone>` names the drift). The installed copy cannot silently fall behind: `--check` names every missing or differing file, the `CLAUDE.md` block and every hook entry `install.py` writes.
