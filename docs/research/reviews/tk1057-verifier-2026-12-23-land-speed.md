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

## Re-check: head `df0e59b88676247f7b5648279bf91a853654adb0` (one file since `58516b648`, the function only). Verdict: RETURN - my own cure was not good enough

**Blocking.** `tools/tests/test_slaywf_export.py`, `Export.test_bash_32_constructs_in_the_exported_shell_files`: **red on this head**, «bin/land_lib.sh:27 shopt globstar / lastpipe / nocasematch (bash 4)». The landing map runs that file for any change under `tools/portable-workflow/`, so the landing would be refused. The repository has two scans for bash 4: `test_hook_launch.py` lets `nocasematch` pass, this one does not. I tried my cure on the first only and did not look for a second. As far as I know the option exists since bash 3.1, so the scan is stricter than the Mac; no bash 3.2 here to prove it, so I would not loosen the scan for this.

**A cure tried on both scans:** one `tr` for all the names together.

```bash
land_clean_run() {
  local cmd=$1 i k
  shift
  local keep=()
  local names=($(compgen -e))
  local ups=($(printf '%s\n' "${names[@]}" | tr 'a-z' 'A-Z'))   # one `tr` for all the names: two processes per name made one call 47 s on a busy PC (no upper-case expansion: bash 3.2 of a Mac)
  for i in "${!names[@]}"; do
    k=${names[$i]}
    case "$LAND_ENV_WHITELIST" in *" ${ups[$i]} "*) keep+=("$k=${!k}");; esac
  done
  env -i "${keep[@]}" "$@" bash -c "$cmd"
}
```

| check | `df0e59b88` | the cure above |
|---|---|---|
| old function = new, names and values, this PC (97 names) | yes, 36.4 s to 0.69 s | yes, 32.0 s to 1.26 s |
| the same, made-up environment (29 / 32 names) | yes | yes, also with variables called `names`, `ups`, `i`, `k` |
| `Portability` of `test_hook_launch.py` | 8 of 8 | 8 of 8 |
| `Export` of `test_slaywf_export.py` | **22 passed, 1 failed** | 23 passed |
| `test_portable_land.py` | 117 passed | 2 passed (clean environment, chosen interpreter), the rest not run |
| `test_land.py` | 45 passed, 0 failed, then I stopped it | 3 passed (hostile environment, green merged tree, differing tree), the rest not run |

- **`nocasematch` does not leak** on this head: called straight in a shell, after a success and after a failure, the option is off, `case` and `[[ ]]` tell `ABC` from `abc`, the exit code comes back (0, 7); the command itself runs with it off, also when the caller exports `BASHOPTS`. Both scripts call the function only inside `$( … )`. The cure above sets no option at all.
- `test_hook_launch.py` whole on this head: 44 passed or skipped, 1 failed, the cap test already red with the old library in my Cyrillic path.
- GC and Quality: success on `df0e59b88` (no Python test runs there).

Not run on either: `Proof` of `test_slaywf_export.py`, `test_alpha_hooks.py`, `test_workflow_hooks.py`, `test_child_limit.py` and the other files the landing map names.

Scope vs owner words: n/a in the brief (one function changed by my own record); the change is exactly the cure I gave.
Speed first: one pool of 4 workers, stopped when the red test decided the verdict; the cure was tried on both scans and the callers in 3 minutes.

RETURN t3/tk1057-land-speed df0e59b88676247f7b5648279bf91a853654adb0

## Re-check: head `4f4c15dbaff3990c0deb0739ee9f3133944115d4` (`land_clean_run` only). Verdict: LAND

Run in a clone of its own with HEAD on this commit, because the export scan reads HEAD, not the files.

1. **The diff** `df0e59b88..4f4c15dba`: one file, the function only. The whole `land_lib.sh` is the text I tried, line for line; outside the function nothing changed.
2. **Tests on this SHA:**

| part | result |
|---|---|
| `test_hook_launch.py`, `Portability` | 8 passed |
| `test_slaywf_export.py`, whole | 25 passed, 1 skipped (the full proof, which runs only with `SLAYWF_FULL=1`) |
| `test_land.py`, the ten classes that start `land.sh` | 112 of 112 passed (49 in the first run, which I stopped to use the free worker, the other 63 in the second) |

3. **The names:** on this PC (97 exported) the command gets the same names and values as with the function of `557df660a`; one call 37.5 s to 1.4 s with the tests running beside it. Lower and mixed case still match: `temp`, `Lc_All`, `tz` pass; `sYsTeMrOoT_x`, `windir2`, `term_secret` do not.
4. **GC and Quality:** success on this SHA, both. The merge with master `8629d71f8` has no text conflict.

Correction for the commit message: «both scans green» was not true of the run made before the commit (it read `df0e59b88`); it is true of this SHA, measured here.

Stands from `df0e59b88`: `test_portable_land.py` 117 passed (with the function before this one; of this text its clean-environment and interpreter tests passed). Not run: bash 3.2 itself; `test_alpha_hooks.py`, `test_workflow_hooks.py`, `test_child_limit.py` and the other files the landing map names, which the landing runs.

Scope vs owner words: «а зачем проверять код на сервере? этим же занимается гитхаб» - nothing ran on srv or Sofia; the change only makes the landing on this PC faster.
Speed first: two lanes, 4 workers together, the slowest part 18 minutes for 63 tests on a PC at 100 % CPU; nothing passed before was repeated.

LAND t3/tk1057-land-speed 4f4c15dbaff3990c0deb0739ee9f3133944115d4
