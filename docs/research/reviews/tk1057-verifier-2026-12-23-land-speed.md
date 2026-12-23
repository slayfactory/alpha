# TK-1057 verifier: `t3/tk1057-land-speed` (23.12.2026)

Head `58516b6487f374da7b94b7c21392219c8ce4e3df`, built on `557df660a` (my LAND of today), 4 files, +59 −3. GC and Quality: success on the head SHA (they run no Python test). **Verdict: RETURN - one line, one test: a test that is green on `557df660a` is red here, and the landing itself runs it.**

## Blocking
`tools/portable-workflow/bin/land_lib.sh:28`, `up=${k^^[a-z]}`, is bash 4. `tools/tests/test_hook_launch.py`, `Portability.test_no_shipped_shell_file_uses_a_bash_4_construct`: **1 failed on this head, 8 of 8 passed with the `land_lib.sh` of `557df660a`.**
- The rule is not a formality: the MacBook runs bash 3.2.57 (card TK-1103), the README names the Mac as a target, and this is the only bash 4 construct in the shipped `land.sh` + `land_lib.sh`. There the line is a "bad substitution": I expect every landing on the Mac to be refused (from the bash documentation, not run: no bash 3.2 here).
- The landing map names `test_hook_launch.py` for `tools/portable-workflow/bin/`, so the landing would be refused, late. The executor ran only `test_land.py`.
- **A cure with the same speed, tried:** drop the `up=` line, compare with `*" $k "*` and put `shopt -s nocasematch` before the loop, `shopt -u nocasematch` after it (bash 3.1+). One call 233 ms, the same names and values as the old function on both environments below; `Portability`: 8 of 8. The landing suites were not run on it.

## 1. `land_clean_run`
Compared: the whole environment the command gets, old function against new, names and values; only names were printed.

| environment | exported names | old = new | old, one call | new, one call |
|---|---|---|---|---|
| this PC, as it is | 97 | yes | 12.2 s | 0.22 s |
| made up | 29 | yes | 5.4 s | 0.22 s |

- Made up: `temp`, `SystemRoot`, `Lc_All`, `Term` (lower and mixed case) pass as before; a value with line breaks and an empty value arrive unchanged.
- Dropped before and now: `PATHS`, `XPATH`, `_PATH`, `PATH_TOKEN`, `USER_PASSWORD`, `OS_AUTH_TOKEN`, `BYBIT_API_KEY`, `term_secret`, `LC_`, `PYTEST_ADDOPTS`, `GIT_DIR`, and variables called like the function's own (`k`, `up`, `keep`, `cmd`).
- On this PC no name holding KEY, TOKEN, SECRET, PASS, LAND, PYTEST, PYTHON or GIT_ passes.

## 2. The pinned commit
- The merge takes `$SHA`. The message is given by `commit -m`, so its text, the records (branch + SHA), the tag (already `$SHA`) and the session-start list do not change; the new tests check the subject and the second parent.
- **A late commit made on this PC is not lost:** it does not land, `git branch -d` keeps the branch, also when the branch has an upstream and the remote one is gone (tried). The message says only «branch … kept», not that a commit came late.
- **A late push from another clone is lost on the remote, silently.** The executor is right, and it is older than this branch: master's script (`063ac39d3`) does the same in my test. The landing deletes the remote branch without looking; the commit then lives only in the clone that made it. Weight: small. Executors work in worktrees of this repository, where the local branch keeps the commit; the case needs a push from srv or another computer during a landing. Cure in the same line: delete under a lease on `$SHA`, as `chk_drop` does. Not blocking.
- The portable `bin/land.sh:81` still merges by name. It has no remote step, but the same gap between the pin and the merge.

## 3. The tests
- `MergedTree` and `TrunkCommands` on this head: 23 passed.

| line broken by hand | noticed |
|---|---|
| the comparison of the real tree with the checked one | yes, `…differs_from_the_checked_tree…` |
| the merge by name again | yes, both new tests |
| the loud line of point 4 | yes |
| `land_clean_run` lets every name pass | yes, one test in `test_land.py`, one in `test_portable_land.py` |

- **The staged file is the right check.** It reaches the same line. My hook case can no longer reach it: the merge now takes the pinned commit, so a moved branch gives the checked tree and lands without the late commit. The executor turned that case into the second pinned-commit test, which is what it now shows.

## 4. The loud line
With the remote gone after the push there is exactly one line, it names the check branch and the command to delete it, exit 1, master as it was. No false line when the push itself was refused. My cases of the first round pass on this head too: TERM during the wait, two branches at once, one branch twice.

## 5. The portable copy
There is one `land_lib.sh`, both scripts source it. `test_portable_land.py`, the clean environment, the chosen interpreter and the interrupted landing: 3 passed; the first of them notices a leaking environment. What did not hold is the test of the shell version, see Blocking.

`test_hook_launch.py` whole: 42 passed, 1 skipped, 2 failed. The second, `Prefilter.test_the_cap_is_exact…`, is red with the old `land_lib.sh` too, in my folder with Cyrillic letters in its path; not this branch's.

The real landing records were only read: the count of test rows is 2 before and after.

Not checked: the rest of the 24 test files the landing map names for the two branches together; bash 3.2 itself; the executor's 1 024 s.

Scope vs owner words: «у нас же скорость аксиома?» - met in substance: 12.2 s to 0.22 s for one call, two or three calls in every landing; one more round for one line.
Speed first: only the touched tests, in up to three lanes and at most 4 workers; the red test was looked for first (6 s).

RETURN t3/tk1057-land-speed 58516b6487f374da7b94b7c21392219c8ce4e3df
