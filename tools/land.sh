#!/usr/bin/env bash
# tools/land.sh — the one way a topic branch lands on the trunk (playbooks/landing.md; the gate on a raw `git merge` is .claude/hooks/land_gate.py).
#   tools/land.sh <branch> [TK-NNNN]      checks, merge --no-ff, kb check, commit, push, tag archive/<branch>, remove its worktree (kept only for a tracked change / a live child) + branch
#   tools/land.sh --check <branch> [TK-NNNN]   only the preconditions (nothing is changed); prints the tests the landing would run
#   tools/land.sh --full <branch> [TK-NNNN]    the whole suite instead of the selected test files (combines with --check)
#   tools/land.sh --srv <branch> [TK-NNNN]    the landing's python suite on srv through tools/land_remote.py (manual, never the default: В-355); srv down or busy with an engine = a refusal naming this flag.
#                                         The default is THIS PC; --local is the same thing, kept as a no-op. The Rust gate (fmt, clippy, tests) is never run here: it is GitHub CI (see CI GATE).
#   tools/land.sh --cleanup [--apply] [--tag]   branches already merged into the trunk that carry an archive/<name> tag; --tag tags the
#                                         untagged merged ones first (dry-run unless --apply)
#   tools/land.sh --sweep [--apply]       merged local branches and their idle worktrees (dry-run prints counts, names and the reason a worktree is kept;
#                                         --apply tags archive/<branch> when missing, removes the worktree, deletes the branch). A worktree goes only when ALL hold:
#                                         its branch is merged into the trunk, it is not the current / main / locked / a live child's worktree, its last commit and its newest
#                                         file are older than 24 h, no tracked modification (untracked / ignored files are dropped with it, their count is printed)
# CI GATE (В-355, owner 21.12: «а зачем проверять код на сервере? этим же занимается гитхаб»): a diff that touches Rust / Cargo / the toolchain / .github needs every workflow of CI_NEEDS (GC, Quality)
#   completed with success on the HEAD SHA of the branch (`gh run list --branch <b>`, runs on every branch push). Red, still running, missing (the branch was not pushed) or gh unreachable = a refusal naming the cure.
#   A diff with no Rust (hooks, rules, python tools, docs) needs no CI: the landing's own suite is its check. No environment variable changes this gate.
#   Two false waits are gone (audit tk1125-critic-2026-12-21-speed-levers-process.md, levers 6a and 8): (a) a head that adds only paths under docs/research/reviews/ or kb/task/ to a first-parent ancestor whose
#   GC + Quality are green inherits that result (nothing is waited for; an own red run is never inherited); (b) a head whose CI is still RUNNING does not refuse: the merge, the kb check and the suite run NOW on the
#   pinned head SHA, the landing then waits for CI (poll 5 s, at most 20 min) and moves the trunk only after it is green (red / timeout / a gh failure = a refusal, nothing moved; the temporary worktree is dropped).
# MERGED TREE (TK-1057): two green Rust branches can merge without a text conflict and not compile. When the diff has Rust (the test of the CI gate) AND the trunk carries Rust / Cargo / toolchain
#   changes the branch does not have, the landing builds the merged tree with git alone (merge-tree + commit-tree, no worktree), pushes it at once to land-check/<branch, / as -> (never the trunk;
#   a leftover ref of that name is deleted, nothing is forced over), runs its local checks beside that CI, waits for GC + Quality of THAT commit (same poll and limit; a run not listed yet is waited
#   for 2 min) and moves the trunk only when they are green, the trunk (local and remote) has not moved and the real merge has the checked tree. Anything else = a refusal, nothing moved. The check
#   branch is deleted on every exit. No push possible (LAND_NO_PUSH=1, no remote) = a refusal: merge the trunk into the branch instead. No such trunk changes = no push, no extra wait.
# DOCS WEIGHT (tools/portable-workflow/bin/land_weight.py; constants in code, NO environment variable changes the rule): every changed path is a task card
#   kb/task/TK-N.md (the card file, not its directory) or a handoff file (*handoff*.md) in docs/plan/, nothing deleted, <= 40 changed lines. Then no verifier LAND is needed (a record for
#   an older head stays valid over such a tail) and the kb check replaces the suite. Every other kb/ docs/ file (decision, rule, protocol, runbook, source,
#   research ...) and every rule file keeps the verifier. A diff with no code (only kb/ docs/) skips gates 3-5.
# The python of every script step is the first of `python python3 py` that can import pytest (land_lib.sh); none = a refusal naming the candidates.
# Refuses (exit 1, one line «land.sh REFUSED: …») on any missing precondition.
# Env read by this script: LAND_TRUNK (master), LAND_REMOTE (origin), LAND_NO_PUSH=1 (no remote steps), LAND_LIVE_DAYS (--cleanup only), LAND_CI_POLLS (only LOWERS the CI wait of 240 polls), HOME (the LAND records path). NO environment variable replaces, skips or loosens a check: the commands are files committed on the TRUNK
# (read with `git show <trunk>:.claude/<file>`, never from the working tree, the branch being landed or the environment; the first non-comment line is run with bash -c):
#   .claude/land-card         the kb card gate (before the merge and the suite)        .claude/land-kb      the kb check on the merged tree
#   .claude/land-check        the suite on the merged tree (land_pytest.py: -n auto + the `serial` group) over $LAND_TESTS, default the whole of tools/tests/
#   .claude/land-test-map     (TK-1078) path regex => test files: the landing runs only the test files of the touched modules (land_select.py: the diff trunk...branch);
#                             an unmapped code path refuses; test infrastructure (conftest.py, the selector, land_pytest.py, .claude/land-* but not the map) or --full forces the whole suite; a map edit runs its added rows' tests + the map's guard tests (TK-1096); only docs / kb /
#                             `-` rows = no suite (the kb check stays). The map comes from the trunk commit, like the commands.
#   .claude/land-check-allow  (optional) node ids that may fail, one per line; a failed id outside it, an ERROR row or no FAILED row refuses
# INSTALLED WORKFLOW (TK-1091, land_lib.sh): `python tools/portable-workflow/install.py --check --repo .` must be in sync (~/.claude + the trunk guard of this repo) or the landing refuses with one line naming the cure;
#   a landing whose diff touches tools/portable-workflow/ or .claude/{hooks,agents,bin}/ runs install.py (home + --repo) as its LAST step, after the trunk move, and checks it; a failure is loud and exit 1.
# TEST STEP: one entry point (land_suite_step, land_lib.sh); on a pass the log gets «land.sh: check wall N s - land_pytest: PASS - <count> (wall N.N s)».
# The three commands are required (a missing one is a refusal). They run in a CLEAN environment (land_lib.sh: `env -i` + a whitelist; no LAND_ / PYTEST_ / PYTHON* / GIT_ variable
# of the caller gets in) with LAND_PYTHON (the chosen interpreter), LAND_PYTEST, LAND_TRUNK, LAND_BRANCH set by this script; land_pytest.py passes only on a COUNT (see its header).
set -u
TRUNK=${LAND_TRUNK:-master}
REMOTE=${LAND_REMOTE:-origin}
GH=gh   # a constant: no environment variable replaces the CI query
# no environment marker: land.sh's git calls are not tool calls, land_gate.py never sees them (a marker would only be a bypass)

die() { echo "land.sh REFUSED: $*" >&2; exit 1; }
warn() { echo "land.sh warning: $*" >&2; }
LW=$(cd "$(dirname "$0")" && pwd)/portable-workflow/bin   # the shared core: land_weight.py, land_pytest.py
DOCSALLOW=(--allow '^kb/task/TK-[0-9]+\.md$')   # alpha's docs-weight allowlist (the helper adds the docs/plan/ handoff files); a constant, never environment
TAILFREE=(--tail-free '^(docs/research/reviews|kb/task)/')   # record-only follow-up: a LAND on an ancestor holds over a tail that touches only these paths (the rule anchored_line applies to Equiv lines); a constant, never environment
[ -f "$LW/land_lib.sh" ] || die "land_lib.sh missing ($LW)"
. "$LW/land_lib.sh"   # land_pick_python: PY = the first of python python3 py that can import pytest (the suite runner needs it), else one refusal naming the candidates
trunk_file() { git show "$TRUNK:.claude/$1" 2>/dev/null | tr -d '\r'; }   # a committed file of the trunk, never the working tree
trunk_cmd() { trunk_file "$1" | grep -v '^[[:space:]]*\(#\|$\)' | head -1; }   # its first non-comment line ('' = missing or empty)
has_remote() { [ -z "${LAND_NO_PUSH:-}" ] && git remote get-url "$REMOTE" >/dev/null 2>&1; }

# ---- the cleanup of branches already merged (row #7: 84 merged, undeleted) ----
# Deletable = fully merged into the trunk (its commits stay in the trunk) AND tagged archive/<name>; --tag also tags the untagged merged ones first.
# Never touched: a branch checked out in ANY worktree (local or its origin twin: a live task branch), a branch whose tip or reflog is newer than
# LAND_LIVE_DAYS (7), a branch with a commit not in the trunk. --apply runs `git fetch --prune` first so the lists are current.
if [ "${1:-}" = "--cleanup" ]; then
  shift; apply=0; tagmissing=0
  for f in "$@"; do case "$f" in --apply) apply=1;; --tag) tagmissing=1;; *) die "--cleanup takes --apply and --tag, got «$f»";; esac; done
  [ $apply = 1 ] && has_remote && { git fetch -q --prune "$REMOTE" || die "git fetch --prune $REMOTE failed — no cleanup on stale refs"; }
  held=$(git worktree list --porcelain | sed -n 's|^branch refs/heads/||p')
  cutoff=$(( $(date +%s) - ${LAND_LIVE_DAYS:-7} * 86400 ))
  n_local=0; n_remote=0; n_held=0; n_untagged=0; n_live=0
  # live = the tip commit (one table for all refs) or, for a local branch, its own reflog moved within LAND_LIVE_DAYS
  dates=$(git for-each-ref --format='%(refname:short) %(committerdate:unix)' refs/heads "refs/remotes/$REMOTE")
  is_live() { local t r; t=$(echo "$dates" | awk -v n="$1" '$1==n{print $2; exit}'); [ "${t:-0}" -ge "$cutoff" ] && return 0
              r=$(git reflog show --format=%ct "$1" 2>/dev/null | head -1); [ "${r:-0}" -ge "$cutoff" ]; }
  tags=$(git tag -l 'archive/*')
  for b in $(git branch --merged "$TRUNK" --format='%(refname:short)' | grep -vx "$TRUNK"); do
    if echo "$held" | grep -qxF "$b"; then n_held=$((n_held+1)); continue; fi
    if is_live "$b"; then n_live=$((n_live+1)); continue; fi
    if ! echo "$tags" | grep -qxF "archive/$b"; then
      [ $tagmissing = 1 ] || { n_untagged=$((n_untagged+1)); continue; }
      [ $apply = 1 ] && git tag "archive/$b" "$b"
    fi
    n_local=$((n_local+1))
    if [ $apply = 1 ]; then git branch -d "$b" >/dev/null && echo "deleted local $b"; else echo "would delete local $b"; fi
  done
  if has_remote; then
    for r in $(git branch -r --merged "$TRUNK" --format='%(refname:short)' | sed "s|^$REMOTE/||" | grep -vxE "$TRUNK|HEAD|$REMOTE|origin/HEAD.*"); do
      if echo "$held" | grep -qxF "$r"; then n_held=$((n_held+1)); continue; fi
      if is_live "$REMOTE/$r"; then n_live=$((n_live+1)); continue; fi
      if ! echo "$tags" | grep -qxF "archive/$r"; then
        [ $tagmissing = 1 ] || { n_untagged=$((n_untagged+1)); continue; }
        [ $apply = 1 ] && git tag "archive/$r" "$REMOTE/$r"
      fi
      n_remote=$((n_remote+1))
      if [ $apply = 1 ]; then git push "$REMOTE" --delete "$r" >/dev/null 2>&1 && echo "deleted $REMOTE/$r"; else echo "would delete $REMOTE/$r"; fi
    done
  fi
  mode=dry-run; [ $apply = 1 ] && mode=APPLIED
  echo "cleanup ($mode): local $n_local, $REMOTE $n_remote; held by a worktree (skipped) $n_held; live < ${LAND_LIVE_DAYS:-7} d (skipped) $n_live; merged but untagged (kept, use --tag) $n_untagged"
  exit 0
fi

# ---- --sweep: merged branches + their idle worktrees (owner 14.12: 25 worktrees, 160 branches, 94 merged; verifier RETURN: a seconds-old worktree with its data/ was deleted) ----
# A local branch merged into the trunk is deleted after archive/<branch> is tagged (as the landing does; tags are never deleted). A worktree is removed ONLY when ALL hold:
#   merged; not the current branch, the main / a locked worktree, or a live child's (a `live` agent id of ~/.claude/children-*.json in its path or branch; an unreadable state
#   file protects every worktree); last commit AND newest file (caches pruned) older than 24 h; NO TRACKED modification (untracked / ignored logs, results and data do not keep it: owner
#   «После вливания надо удалять нахуя склад то этот»; the tag + the merge hold the history; the count of dropped files is printed). Otherwise it stays with its branch and the reason is
#   printed + counted. The 24 h is a constant: no variable changes this gate. Local branches only.
if [ "${1:-}" = "--sweep" ]; then
  shift; apply=0
  for f in "$@"; do case "$f" in --apply) apply=1;; *) die "--sweep takes --apply, got «$f»";; esac; done
  land_pick_python
  cur=$(git branch --show-current); porc=$(git worktree list --porcelain); main_wt=$(echo "$porc" | sed -n '1s|^worktree ||p')
  cutoff=$(( $(date +%s) - 86400 ))
  live=$(land_live_ids)
  n_wt=$(echo "$porc" | grep -c '^worktree '); n_br=$(git for-each-ref --format=x refs/heads | wc -l)
  n_merged=0; n_del=0; n_wtdel=0; n_cur=0; declare -A kept
  is_live() { land_is_live "$live" "$1"; }
  keep() { kept[$1]=$(( ${kept[$1]:-0} + 1 )); echo "keep worktree $wt ($b): $1"; }
  for b in $(git branch --merged "$TRUNK" --format='%(refname:short)' | grep -vx "$TRUNK"); do
    n_merged=$((n_merged+1))
    if [ "$b" = "$cur" ]; then n_cur=$((n_cur+1)); continue; fi
    wt=$(echo "$porc" | awk -v b="refs/heads/$b" '/^worktree /{p=substr($0,10)} $0=="branch " b {print p}')
    if [ -n "$wt" ]; then
      if [ "$wt" = "$main_wt" ]; then keep "main worktree"; continue; fi
      if echo "$porc" | awk -v p="$wt" '/^worktree /{c=(substr($0,10)==p)} c&&/^locked/{f=1} END{exit !f}'; then keep "locked"; continue; fi
      if is_live "$wt/$b"; then keep "live child"; continue; fi
      ct=$(git -C "$wt" log -1 --format=%ct HEAD 2>/dev/null); if [ "${ct:-0}" -ge "$cutoff" ]; then keep "last commit < 24 h"; continue; fi
      st=$(git -C "$wt" status --porcelain --untracked-files=no 2>/dev/null) || { keep "git status failed"; continue; }   # a failed status is NOT a clean tree
      if [ -n "$st" ]; then keep "tracked changes"; continue; fi
      if [ -n "$(find "$wt" \( -name .git -o -name __pycache__ -o -name .pytest_cache -o -name target -o -name node_modules \) -prune -o -type f -mmin -1440 -print -quit 2>/dev/null)" ]; then keep "file newer than 24 h"; continue; fi
      n_wtdel=$((n_wtdel+1))
      if [ $apply = 1 ]; then land_wt_force_remove "$wt" || { n_wtdel=$((n_wtdel-1)); keep "git refused to remove it"; continue; }
      else echo "would remove worktree $wt ($(land_wt_untracked "$wt") untracked files dropped)"; fi
    fi
    n_del=$((n_del+1))
    if [ $apply = 1 ]; then
      git rev-parse -q --verify "refs/tags/archive/$b" >/dev/null || git tag "archive/$b" "$b"
      git branch -D "$b" >/dev/null && echo "deleted $b (tag archive/$b keeps it)"
    else echo "would delete $b (tag archive/$b kept or made)"; fi
  done
  mode=dry-run; [ $apply = 1 ] && mode=APPLIED
  ks=""; for r in "${!kept[@]}"; do ks="$ks; ${kept[$r]} $r"; done
  echo "sweep ($mode): worktrees $n_wt, branches $n_br, merged $n_merged; branches deleted $n_del, worktrees removed $n_wtdel; kept: current $n_cur$ks"
  exit 0
fi

only_check=0; FULLSUITE=0; SRV=0
while [ "${1:-}" = "--check" ] || [ "${1:-}" = "--full" ] || [ "${1:-}" = "--local" ] || [ "${1:-}" = "--srv" ]; do
  case "$1" in --check) only_check=1;; --full) FULLSUITE=1;; --local) SRV=0;; --srv) SRV=1;; esac; shift
done
B=${1:-}; TK=${2:-}
[ -n "$B" ] || die "usage: tools/land.sh [--check] [--full] [--srv] <branch> [TK-NNNN] | --cleanup [--apply] | --sweep [--apply]"
[ -z "$TK" ] || echo "$TK" | grep -qE '^TK-[0-9]+$' || die "second argument is a card id TK-NNNN, got «$TK»"

# ---- preconditions ----
land_pick_python
git rev-parse --show-toplevel >/dev/null 2>&1 || die "not a git repository"
ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT" || die "cannot enter $ROOT"
[ "$(git branch --show-current)" = "$TRUNK" ] || die "run it from the main checkout on $TRUNK (now: $(git branch --show-current))"
git diff --quiet HEAD -- || die "the trunk checkout has uncommitted changes to tracked files"
[ "$B" != "$TRUNK" ] || die "the branch is the trunk"
# every command below runs through run_check: a CLEAN environment (land_clean_run, a whitelist) + the interpreter chosen once and the script's own LAND_* values
# the landing's python suite runs on THIS PC by default (В-355 amends TK-1091 v2, owner 14.12 «почему на моём? сервер же есть»: srv is for engine runs and data passes, the code gate is GitHub CI). `--srv` is the one explicit
# way to the srv run: the trunk checkout's tools/land_remote.py (a trusted copy, never the branch's) takes the place of the PC run inside land_pytest.py (LAND_REMOTE below, same arguments, same last line, same exit code).
REMOTE_RUNNER=""
if [ $SRV = 1 ]; then [ -f "$ROOT/tools/land_remote.py" ] || die "--srv: tools/land_remote.py is missing on the trunk checkout"; REMOTE_RUNNER="$ROOT/tools/land_remote.py"; fi
run_check() { land_clean_run "$1" LAND_PYTHON="$PY" LAND_PYTEST="$LW/land_pytest.py" LAND_REMOTE="$REMOTE_RUNNER" LAND_TRUNK="$TRUNK" LAND_BRANCH="$B" LAND_TESTS="${LAND_TESTS:-}"; }
# the test selection (TK-1078): FULL | NONE | the test files of the touched modules; "" = no map on the trunk (the land-check default = the whole suite)
land_selection() { local a=(); [ $FULLSUITE = 1 ] && a+=(--full); [ -n "${1:-}" ] && a+=(--exists-in "$1"); "$PY" -S "$LW/land_select.py" "$TRUNK" "$B" ${a[@]+"${a[@]}"}; }
has_map() { git cat-file -e "$TRUNK:.claude/land-test-map" 2>/dev/null; }
CARDCMD=$(trunk_cmd land-card); KBCMD=$(trunk_cmd land-kb); SUITECMD=$(trunk_cmd land-check)
for n in card:"$CARDCMD" kb:"$KBCMD" check:"$SUITECMD"; do [ -n "${n#*:}" ] || die "no .claude/land-${n%%:*} (one command line) committed on $TRUNK - the check commands come only from the trunk"; done
git rev-parse -q --verify "refs/heads/$B" >/dev/null || die "no local branch «$B»"
AHEAD=$(git rev-list --count "$TRUNK..$B")
[ "$AHEAD" -gt 0 ] || die "$B has no commits beyond $TRUNK (nothing to land)"
SHA=$(git rev-parse "$B"); S9=${SHA:0:9}
TAG="archive/$B"
git rev-parse -q --verify "refs/tags/$TAG" >/dev/null && die "tag $TAG already exists"
land_install_check "$ROOT" "$TRUNK" "$B" || die "$INSTALL_WHY"   # TK-1091: the installed copy (~/.claude + the trunk guard) must equal tools/portable-workflow/ (a diff that touches it is gated by the install probe on the merged tree instead)
CARD=""; CARDTXT=""
if [ -n "$TK" ]; then   # the card as committed on the branch (it is written there), else on the trunk
  CARD="kb/task/$TK.md"
  CARDTXT=$(git show "$B:$CARD" 2>/dev/null || git show "$TRUNK:$CARD" 2>/dev/null) || die "no card $CARD on $B or $TRUNK"
fi

# 1. the verifier's LAND for exactly this head SHA (landing.md 4-5), or for an ancestor with only DOCS WEIGHT after it (a card line added after the LAND).
#    The evidence is a row the verifier-stop HOOK appended to the records file outside git (land_gate.py record_verdict: «LAND <branch> <sha>» in a
#    `verifier` agent's final report); nobody's shell writes it, the PreToolUse gate refuses any command naming it. The LAST row for this branch + head
#    wins (land_weight.py record). A committed review record in docs/research/reviews/ is documentation only.
#    A record-only follow-up keeps the LAND too: every path after the LAND sha is under docs/research/reviews/ or kb/task/ (TAILFREE, any size; the same rule anchored_line applies to Equiv lines). A commit with any other path voids it.
#    A diff of DOCS WEIGHT as a whole needs no verifier at all.
[ -n "$PY" ] && [ -f "$LW/land_weight.py" ] || die "land_weight.py or python missing ($LW)"
REC="$HOME/.claude/alpha-land-records.jsonl"   # fixed path, no override variable (an env-set file would be a forgery)
DOCSW=0; NOCODE=0
WHY=$("$PY" -S "$LW/land_weight.py" weight "$TRUNK" "$B" --merge-base "${DOCSALLOW[@]}") && DOCSW=1
"$PY" -S "$LW/land_weight.py" docs-only "$TRUNK" "$B" --merge-base >/dev/null && NOCODE=1
if [ $DOCSW = 1 ]; then LAND_LINES="no verifier needed: $WHY"
else LAND_LINES=$("$PY" -S "$LW/land_weight.py" record "$B" --records "$REC" "${DOCSALLOW[@]}" "${TAILFREE[@]}") || die "$LAND_LINES"; fi

# the committed-record helper stays for the «Equiv:» lines: a line whose sha is the head, or an ancestor with only review / card files after it
REV=docs/research/reviews
rec_lines() { { git grep -hE "$1" "$B" -- "$REV" 2>/dev/null; git grep -hE "$1" "$TRUNK" -- "$REV" 2>/dev/null; }; }
anchored_line() {
  local line tok V
  while IFS= read -r line; do
    for tok in $(echo "$line" | grep -oE '[0-9a-f]{9,40}'); do
      V=$(git rev-parse -q --verify "$tok^{commit}" 2>/dev/null) || continue
      if [ "$V" = "$SHA" ] || { git merge-base --is-ancestor "$V" "$SHA" && ! git diff --name-only "$V" "$SHA" | grep -qvE "^($REV|kb/task)/"; }; then echo "$line"; return 0; fi
    done
  done
  return 1
}

# the CI of ONE head SHA (В-355): sets CI_STATE = green | pending | red | missing | unknown and CI_WHY (one line). Every workflow of CI_NEEDS must have its newest run on that SHA
# completed with success; the rows are `sha|workflow|status|conclusion` (gh lists the newest run first). No variable replaces the query or the names.
CI_NEEDS="GC Quality"   # the `name:` of .github/workflows/gc.yml and quality.yml
ci_fetch() {   # $1 branch: CI_ALL = the rows of its newest runs (sha|workflow|status|conclusion, newest first); returns 1 when gh failed
  CI_ALL=$("$GH" run list --branch "$1" --limit 60 --json headSha,workflowName,status,conclusion \
    -q '.[] | "\(.headSha)|\(.workflowName)|\(.status)|\(.conclusion)"' 2>/dev/null) || { CI_ALL=""; return 1; }
  CI_ALL=$(printf '%s\n' "$CI_ALL" | tr -d '\r')
}
ci_eval() {   # $1 sha: the state of that sha from CI_ALL
  local rows w line st co red="" pend="" miss=""
  rows=$(printf '%s\n' "$CI_ALL" | awk -F'|' -v s="$1" '$1==s && !seen[$2]++')
  for w in $CI_NEEDS; do
    line=$(printf '%s\n' "$rows" | awk -F'|' -v w="$w" '$2==w {print; exit}')
    if [ -z "$line" ]; then miss="$miss $w"; continue; fi
    st=$(printf '%s' "$line" | cut -d'|' -f3); co=$(printf '%s' "$line" | cut -d'|' -f4)
    if [ "$st" != completed ]; then pend="$pend $w($st)"; elif [ "$co" != success ]; then red="$red $w($co)"; fi
  done
  if [ -n "$red" ]; then CI_STATE=red; CI_WHY="not a success:$red"
  elif [ -n "$miss" ]; then CI_STATE=missing; CI_WHY="no run on the head of:$miss"
  elif [ -n "$pend" ]; then CI_STATE=pending; CI_WHY="not finished:$pend"
  else CI_STATE=green; CI_WHY="$CI_NEEDS"; fi
}
ci_state() {   # $1 branch, $2 head sha
  CI_STATE=unknown; CI_WHY="gh unavailable, not logged in, or the branch is unknown to GitHub"
  ci_fetch "$1" || return 0
  ci_eval "$2"
}
# a head whose own CI is missing / still running may inherit the green of a FIRST-PARENT ancestor of the branch when every path between them is under docs/research/reviews/ or kb/task/ (the anchored_line
# rule): nearest ancestor first; the first non-record path stops the walk (a code commit, a master merge or a CI file after it needs its own run). Uses CI_ALL of the last ci_fetch. Sets CI_INH.
ci_inherit() {   # $1 head sha
  local c names
  for c in $(git rev-list --first-parent --max-count=40 "$TRUNK..$1" | tail -n +2); do
    names=$(git diff --name-only "$c" "$1") || return 1
    if [ -n "$names" ] && printf '%s\n' "$names" | grep -qvE "^($REV|kb/task)/"; then return 1; fi
    ci_eval "$c"
    if [ "$CI_STATE" = green ]; then CI_INH=$c; return 0; fi
  done
  return 1
}
# the wait for a RUNNING CI after the local checks (item 8 of the audit): poll every 5 s, at most CI_POLLS polls (LAND_CI_POLLS can only lower it); 0 = green, 1 = a refusal reason in CI_WHY
CI_POLLS=240
CI_MISS_POLLS=24   # the merged-tree commit was pushed seconds ago: how many polls a run not listed yet is waited for
case "${LAND_CI_POLLS:-}" in ''|*[!0-9]*) ;; *) [ "$LAND_CI_POLLS" -ge "$CI_POLLS" ] || CI_POLLS=$LAND_CI_POLLS;; esac
ci_wait() {   # $1 branch, $2 head sha, [$3 = the polls a missing run is waited for, default 0]
  local n=0 unk=0 miss=${3:-0}
  while :; do
    ci_state "$1" "$2"
    case "$CI_STATE" in
      green) return 0;;
      pending) unk=0;;
      missing) [ $n -lt $miss ] || return 1; unk=0;;
      unknown) unk=$((unk+1)); [ $unk -lt 3 ] || return 1;;   # one failed gh call in the middle of a wait is not a verdict, three in a row is
      *) return 1;;
    esac
    n=$((n+1))
    [ $n -lt $CI_POLLS ] || { CI_STATE=timeout; CI_WHY="still not green after $n polls of 5 s: $CI_WHY"; return 1; }
    sleep 5
  done
}

# the merged tree of two Rust lines (TK-1057, see MERGED TREE above): chk_push publishes the commit, chk_drop (EXIT trap) removes it
CHK=0; CHKREF=""; CHKSHA=""
chk_drop() {   # deletes OUR commit only (the lease): a ref somebody else moved stays
  [ -n "$CHKREF" ] || return 0
  if ! git push -q --force-with-lease="$CHKREF:$CHKSHA" "$REMOTE" ":$CHKREF" >/dev/null 2>&1; then
    local left
    if ! left=$(git ls-remote "$REMOTE" "$CHKREF" 2>/dev/null); then warn "$REMOTE does not answer - the check branch $CHKNAME may still be there: git push $REMOTE --delete $CHKNAME"
    else case "$left" in "$CHKSHA"*) warn "the check branch $CHKNAME is still on $REMOTE - delete it: git push $REMOTE --delete $CHKNAME";; esac; fi
  fi
  CHKREF=""
}
chk_push() {
  local ref old
  CHKBASE=$(git rev-parse "refs/heads/$TRUNK")
  CHKTREE=$(git merge-tree --write-tree "$CHKBASE" "$SHA" 2>/dev/null) || die "merge of $B into $TRUNK has a text conflict (git merge-tree) - merge $TRUNK into the branch, push, re-verify; nothing moved"
  CHKSHA=$(git commit-tree "$CHKTREE" -p "$CHKBASE" -p "$SHA" -m "land check: $TRUNK ${CHKBASE:0:9} + $B $S9 (tools/land.sh; the branch is deleted after)") || die "git commit-tree of the merged tree failed - nothing moved"
  ref="refs/heads/$CHKNAME"   # always land-check/*: the only ref pattern this script deletes before writing
  old=$(git ls-remote "$REMOTE" "$ref" 2>/dev/null) || die "cannot read $REMOTE (git ls-remote) for the merged-tree check - nothing moved; land again when the remote answers"
  old=${old%%[[:space:]]*}
  [ -z "$old" ] || git push -q --force-with-lease="$ref:$old" "$REMOTE" ":$ref" >/dev/null 2>&1 || die "the leftover check branch $CHKNAME on $REMOTE could not be deleted - nothing moved; git push $REMOTE --delete $CHKNAME, land again"
  CHKREF=$ref
  git push -q "$REMOTE" "$CHKSHA:$ref" >/dev/null 2>&1 || die "the push of the merged tree to $CHKNAME failed - nothing moved; see git ls-remote $REMOTE $CHKNAME, land again"
  echo "land.sh: merged tree pushed to $CHKNAME @ ${CHKSHA:0:9}; its CI runs beside the local checks"
}

# 2. master CI (row #5): a red trunk run means a fix first
CI=$("$GH" run list --branch "$TRUNK" --limit 1 --json conclusion -q '.[0].conclusion' 2>/dev/null || echo "?")
case "$CI" in
  failure)
    # A red trunk takes only the branch that turns it green: every workflow's latest run on the
    # branch's own head is a success (18.12: the wick lint fix could not land while Quality was red).
    BH=$(git rev-parse "$B" 2>/dev/null || echo "")
    ci_state "$B" "$BH"
    [ "$CI_STATE" = green ] || die "$TRUNK CI is red — a fix first (landing.md 5); a fix branch lands when all its workflows are green on its head $BH"
    warn "$TRUNK CI is red; $B is green on its head $BH in every workflow — landing it as the fix";;
  "?"|"") warn "$TRUNK CI state unknown (gh unavailable) — check it by hand";;
esac

# 2a. the code gate is GitHub CI (В-355): a diff with Rust / Cargo / toolchain / .github files needs every workflow green on the head SHA of the branch (loud refusal: red, running, missing or unreachable)
CI_LINE="CI: not needed (no Rust / Cargo / .github path in the diff)"; CI_WAIT=0
RUST_RE='\.rs$|(^|/)Cargo\.(toml|lock)$|^src/|^looks/|^rust-toolchain|^\.cargo/|^\.github/|^(clippy|rustfmt)\.toml$'
if git diff --name-only "$TRUNK...$B" | grep -qE "$RUST_RE"; then
  ci_state "$B" "$SHA"
  if [ "$CI_STATE" = pending ] || [ "$CI_STATE" = missing ]; then   # an own red run is never inherited over; the own state is restored when nothing is inherited
    OWN_STATE=$CI_STATE; OWN_WHY=$CI_WHY
    if ci_inherit "$SHA"; then CI_STATE=inherited; else CI_STATE=$OWN_STATE; CI_WHY=$OWN_WHY; fi
  fi
  case "$CI_STATE" in
    green) CI_LINE="CI: green on $S9 ($CI_WHY)";;
    inherited) CI_LINE="CI: green on ${CI_INH:0:9} ($CI_NEEDS), inherited by $S9 (only docs/research/reviews/ and kb/task/ paths after it)";;
    red) die "CI is red on the head $S9 ($CI_WHY) - gh run list --branch $B --limit 4; gh run view <id> --log-failed | tail; fix, push, re-verify";;
    pending) CI_WAIT=1; CI_LINE="CI: running on $S9 ($CI_WHY) - the local checks run first, the landing then waits for it (poll 5 s, at most $CI_POLLS polls)";;
    missing) die "no CI result for the head $S9 ($CI_WHY) - push the branch (git push origin $B), then gh run list --branch $B --limit 4";;
    *) die "CI of the head $S9 is unknown ($CI_WHY) - read it by hand: gh run list --branch $B --limit 4";;
  esac
  # the trunk has Rust the branch never compiled against: the merged tree needs its own CI
  if git diff --name-only "$B...$TRUNK" | grep -qE "$RUST_RE"; then
    has_remote || die "$TRUNK has Rust / Cargo changes $B does not have, and the merged tree cannot be pushed (LAND_NO_PUSH=1 or no remote $REMOTE) - merge $TRUNK into the branch, push, wait for its CI, re-verify"
    CHK=1; CHKNAME="land-check/$(printf '%s' "$B" | tr '/' '-')"
    CI_LINE="$CI_LINE; merged tree: $TRUNK has Rust the branch lacks - GC + Quality run on $CHKNAME"
  fi
fi

SUBJ=$(git log --format=%s "$TRUNK..$B")
card_has() { [ -n "$CARDTXT" ] && echo "$CARDTXT" | grep -qE "$1"; }
if [ $NOCODE = 0 ]; then   # gates 3-5 read a diff that holds code; a card / doc diff has none (a «fixes» in a subject refused a read-only audit)
# 3. a speedup needs the byte-for-byte record for this SHA (row #58)
# a speedup = speed words AND engine code in the diff (Rust / Cargo / src): the byte-equal check means nothing for hooks or docs. The words are read from the branch name and from the subjects of the commits that
# THEMSELVES touch Rust / Cargo / src (a critic or notes commit that says «speed» but touches only docs / kb never arms the gate: 45 min lost on 21.12 to «record lines (scope, speed, FP / FN …)»)
# Rust under kb/ or docs/ is no engine code (26.12: a verifier's counting script kb/task/…/*.rs and «speed» in its record's subject refused t3/tk1125-enter-at-once)
SUBJ_ENG=$(git log --format=%s "$TRUNK..$B" -- '*.rs' 'Cargo.toml' 'Cargo.lock' '*/Cargo.toml' '*/Cargo.lock' 'src/' 'looks/' ':(exclude)kb/' ':(exclude)docs/')
if echo "$B
$SUBJ_ENG" | grep -qiE 'perf|speed|быстр|pgo' && git diff --name-only "$TRUNK...$B" -- . ':(exclude)kb/' ':(exclude)docs/' | grep -qE '\.rs$|(^|/)Cargo\.(toml|lock)$|^src/|^looks/'; then
  { rec_lines "Equiv:"; echo "$CARDTXT" | grep -E "Equiv:"; } | anchored_line >/dev/null \
    || die "a speedup (perf/speed/быстр/pgo in the branch name or in a commit that touches Rust / Cargo / src) needs a line «Equiv: <sha> <guard.py equiv digest>» in $REV/ or the card"
fi
# 4. a fix has a failing test in the diff or a «Repro:» in the card (row #97); a test file is tests/, test_*, *_test.* and *_tests.* (Rust foo_tests.rs), a *_test/ or *_tests/ directory, *.test.*, <module>/tests.rs
if echo "$SUBJ" | grep -qiE '(^|[^a-z])fix'; then
  if ! git diff --name-only "$TRUNK...$B" | grep -qiE '(^|/)tests?/|(^|/)test_|_tests?[./]|\.test\.|/tests?[_-]|(^|/)tests\.rs$'; then
    card_has '^Repro:' || die "a fix with no test file in the diff needs a «Repro:» line in the card (pass TK-NNNN)"
  fi
fi
# 5. a refactor cuts code: «Lines: A → B», B < A, and the diff deletes more than it adds (row #109)
if echo "$B" | grep -qE '(^|/)refactor'; then
  [ -n "$CARD" ] || die "a refactor-* branch needs the card (pass TK-NNNN) with «Lines: A → B»"
  LN=$(echo "$CARDTXT" | grep -E '^Lines:' | head -1 | grep -oE '[0-9]+' | head -2 | tr '\n' ' ')
  A=${LN%% *}; Bn=$(echo "$LN" | awk '{print $2}')
  [ -n "$A" ] && [ -n "$Bn" ] || die "the card $CARD has no «Lines: A → B» line"
  [ "$Bn" -lt "$A" ] || die "refactor must cut code: Lines: $A → $Bn is not smaller"
  ST=$(git diff --shortstat "$TRUNK...$B")
  INS=$(echo "$ST" | grep -oE '[0-9]+ insertion' | grep -oE '[0-9]+'); DEL=$(echo "$ST" | grep -oE '[0-9]+ deletion' | grep -oE '[0-9]+')
  [ "${DEL:-0}" -gt "${INS:-0}" ] || die "refactor diff adds ${INS:-0} and deletes ${DEL:-0} lines: not a cut"
fi
fi

# 2b. the kb card gate BEFORE the merge and the suite (the same gaps `kb.py precommit` finds at the merge commit: a card that becomes done needs «State»,
#     «Algorithm:», «Weak points», the run metrics; a miss used to cost a whole suite run first). The command is .claude/land-card of the trunk.
CGOUT=$(run_check "$CARDCMD" 2>&1) || { echo "$CGOUT" | tail -8 >&2; die "kb card gate: a card of $B set to done lacks required parts (see above)"; }

if [ $DOCSW = 0 ]; then   # the selection is decided (and an unmapped code path refused) BEFORE the merge and the suite
  if has_map || [ $FULLSUITE = 1 ]; then SEL=$(land_selection "$B") || die "test selection refused (see above)"; else SEL=FULL; fi
  case "$SEL" in FULL) TESTS_LINE="tests: the whole suite";; NONE) TESTS_LINE="tests: none (no path a test reads)";; *) TESTS_LINE="tests: $SEL";; esac
else TESTS_LINE="tests: none (docs weight)"; fi
case "$TESTS_LINE" in "tests: none"*) ;; *) TESTS_LINE="$TESTS_LINE ($([ -n "$REMOTE_RUNNER" ] && echo "run on srv" || echo "run on this PC"))";; esac
echo "preconditions ok: $B @ $S9 ($AHEAD commits) — $LAND_LINES; $TESTS_LINE; $CI_LINE"
[ $only_check = 0 ] || exit 0

# ---- the land ----
# The merge, the kb check and the suite run in a TEMPORARY worktree of the trunk (land_lib.sh): an interrupted landing (a kill, a restart) leaves the trunk checkout untouched
# (no MERGE_HEAD, nothing staged). The trunk moves only with the final fast-forward to the merge commit made there.
land_wt_open "$TRUNK" "$B"
if [ $CHK = 1 ]; then trap 'chk_drop; land_exit' EXIT; chk_push; fi   # pushed at the very start: its CI runs beside the local checks
git -C "$LANDWT" merge --no-ff --no-commit "$SHA" >/dev/null 2>&1 || die "merge of $B into $TRUNK conflicts — merge $TRUNK into the branch first (a task for its worker)"
if ! KBOUT=$( (cd "$LANDWT" && run_check "$KBCMD") 2>&1); then echo "$KBOUT" | tail -5 >&2; die "kb check fails on the merged tree"; fi
LAND_TESTS=""
if [ $DOCSW = 0 ]; then   # the selection on the merged tree (the files must exist there); FULL / "" = the land-check default, the whole suite
  if has_map || [ $FULLSUITE = 1 ]; then SEL=$( (cd "$LANDWT" && land_selection "") ) || die "test selection refused (see above)"; else SEL=FULL; fi
  case "$SEL" in FULL) ;; NONE) ;; *) LAND_TESTS="$SEL";; esac
  [ "$SEL" != NONE ] || echo "land.sh: no test file is touched by this diff - the kb check is the check"
fi
if [ $DOCSW = 1 ] || [ "${SEL:-}" = NONE ]; then :   # docs weight / nothing a test reads: the kb check above is the check; no suite (a deleted file or docs/research is never docs weight, so no Chronicle check applies)
else
# the suite (the selected test files, or all of it): only here, after the kb check, on the merged tree; a failure refuses unless EVERY failed node id is allowlisted (no error rows, no other id)
ALLOW=$(trunk_file land-check-allow | grep -v '^[[:space:]]*\(#\|$\)')
if ! land_suite_step run_check "$SUITECMD"; then   # the ONE test entry point (land_lib.sh): TOUT, SUITE_RC, SUITE_WALL
  if [ -n "$REMOTE_RUNNER" ] && printf '%s\n' "$TOUT" | grep -q '^land_remote: REFUSED'; then   # srv down, busy with an engine, queue timeout or transport broke: not a test result
    die "the test run on srv was refused ($(printf '%s\n' "$TOUT" | tr -d '\r' | grep '^land_remote: REFUSED' | tail -1 | cut -c1-170)) - nothing landed; retry, or drop --srv (the default runs the suite on this PC): tools/land.sh $B"
  fi
  FAILED=$(echo "$TOUT" | grep -E '^FAILED ' | awk '{print $2}')
  BAD=""
  if [ -z "$FAILED" ] || echo "$TOUT" | grep -qE '^ERROR '; then BAD="no FAILED rows, or an ERROR row, or a refusal of the counted pass (see above)"
  else for id in $FAILED; do echo " $ALLOW " | tr '\n' ' ' | grep -qF " $id " || BAD="$BAD $id"; done; fi
  if [ -n "$BAD" ]; then echo "$TOUT" | tail -8 >&2; die "the full suite fails on the merged tree:$BAD"; fi
  warn "the full suite fails only on allowlisted ids: $FAILED"
fi
land_suite_report   # the count and the wall seconds into the log (TK-1091)
fi
if [ "$CI_WAIT" = 1 ]; then   # the checks above ran while CI ran on the same pinned head SHA; the trunk moves only after CI is green
  t_ci=$SECONDS
  ci_wait "$B" "$SHA" || die "CI did not go green on the head $S9 ($CI_STATE: $CI_WHY) - nothing moved; gh run list --branch $B --limit 4; gh run view <id> --log-failed | tail"
  echo "land.sh: CI went green on $S9 after the local checks (waited $((SECONDS - t_ci)) s more)"
fi
if [ $CHK = 1 ]; then
  t_ck=$SECONDS
  ci_wait "$CHKNAME" "$CHKSHA" $CI_MISS_POLLS || die "CI of the merged tree is not green ($CI_STATE: $CI_WHY) on $CHKNAME @ ${CHKSHA:0:9} - nothing moved; gh run list --branch $CHKNAME --limit 4; gh run view <id> --log-failed | tail; red = merge $TRUNK into the branch and fix, else land again"
  echo "land.sh: CI green on the merged tree $CHKNAME @ ${CHKSHA:0:9} (waited $((SECONDS - t_ck)) s more)"
fi
git -C "$LANDWT" commit -q -m "Merge $B${TK:+ ($TK)}: landed by tools/land.sh at $S9" || die "merge commit failed"
MERGE=$(git -C "$LANDWT" rev-parse HEAD)
land_install_probe "$LANDWT" "$ROOT" "$TRUNK" "$B" || die "$INSTALL_WHY - nothing moved, the trunk is where it was (TK-1091: a source the installer cannot render never lands)"
if [ $CHK = 1 ]; then   # only the checked tree reaches the trunk
  [ "$(git rev-parse "refs/heads/$TRUNK")" = "$CHKBASE" ] || die "$TRUNK moved while the merged tree was checked (was ${CHKBASE:0:9}) - nothing moved; land again"
  rt=$(git ls-remote "$REMOTE" "refs/heads/$TRUNK" 2>/dev/null) || die "cannot read $REMOTE/$TRUNK after the check - nothing moved; land again"
  rt=${rt%%[[:space:]]*}
  [ -z "$rt" ] || git merge-base --is-ancestor "$rt" "$CHKBASE" 2>/dev/null || die "$REMOTE/$TRUNK moved while the merged tree was checked - nothing moved; fetch, merge it into $TRUNK, land again"
  [ "$(git rev-parse "$MERGE^{tree}")" = "$CHKTREE" ] || die "the tree of the real merge is not the checked one - nothing moved; merge $TRUNK into the branch, push, re-verify"
fi
# the landing token (land_lib.sh): written just before the ONE fast-forward, bound to this old -> new pair, removed right after it and by the EXIT trap on any failure; the git
# `reference-transaction` hook of the repo (portable-workflow/install.py --repo) refuses every other move of the trunk ref
OLDTRUNK=$(git rev-parse "refs/heads/$TRUNK")
land_arm "$OLDTRUNK" "$MERGE"
git merge --ff-only -q "$MERGE" >/dev/null 2>&1 || die "the merge commit $MERGE is ready but the trunk could not fast-forward to it (the trunk moved, an untracked file is in the way, or the trunk guard refused it): nothing changed — land again"
land_disarm
land_wt_drop
git tag "$TAG" "$SHA"
if has_remote; then
  git push -q "$REMOTE" "$TRUNK" || die "merged locally as $MERGE but the push of $TRUNK failed — fetch, merge, push by hand; then tag and clean"
  git push -q "$REMOTE" "$TAG" || warn "tag $TAG not pushed"
  git ls-remote --exit-code --heads "$REMOTE" "$B" >/dev/null 2>&1 && { git push -q "$REMOTE" --delete "$B" || warn "remote branch $B not deleted"; }
fi
# worktree of the branch: removed unless it has a TRACKED modification (untracked / ignored logs and results do not keep it: the tag + the merge hold the history); the branch only after that
WT=$(git worktree list --porcelain | awk -v b="refs/heads/$B" '/^worktree /{p=substr($0,10)} $0=="branch " b {print p}')
if [ -n "$WT" ]; then
  land_wt_retire "$WT" "$B" || warn "worktree $WT kept ($LAND_WT_WHY), and branch $B kept with it"
fi
git branch -d "$B" >/dev/null 2>&1 && echo "branch $B deleted (tag $TAG keeps it)" || warn "branch $B kept"
echo "landed $B @ $S9 -> $MERGE; next: gh run list --branch $TRUNK --limit 2 (red = a fix task before more merges)"
# TK-1091: the LAST step. A diff that touches the hooks / bin / agents is installed (home + trunk guard) and checked; a failure is loud and non-zero (the trunk has moved: do not land again, run the install)
land_install_after "$ROOT" "$OLDTRUNK" "$MERGE" || { echo "land.sh INSTALL FAILED after landing (the trunk moved, nothing to undo): $INSTALL_WHY" >&2; exit 1; }
