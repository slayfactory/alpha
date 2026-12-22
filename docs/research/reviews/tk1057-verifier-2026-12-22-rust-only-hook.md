# TK-1057 verifier: `t3/rust-only-hook` (22.12.2026)

Head `4d1cd6be9a0c85a7a24d18ad342999bb70078955`, base master `0f54c1f2f`, 10 files, +113 −11. **Verdict: RETURN - a test that master passes is red on the branch, and the landing itself runs it.**

## Blocking
1. `tools/tests/test_alpha_hooks.py`, `CompileCount.test_user_prompt_submit_compiles_no_more_patterns_than_the_ceiling`: **153 compiled patterns against the ceiling of 150; master has 148.** The five new patterns (`PY_PASS`, `PY_CODE`, `PY_GLUE`, `PY_FREE_PATH`, `PY_INLINE`) are compiled at import, so every owner message pays for them. Reproduced in clean worktrees of both commits. `.claude/land-test-map:43` sends `.claude/hooks/` to this test file, so `tools/land.sh` would stop on it. GitHub CI is green because it runs no Python tests. Fix: compile them on the first use inside `python_pass_verdict` (at least three of five), not a higher ceiling.

## Not blocking
2. **Normal calls refused by mistake.** Replay of 109 637 stored calls (Bash, PowerShell, Write, Edit) of the local alpha transcripts: 911 refused (0.8 %). By my text classes: 129 are edits of a text or a source file by a small Python script, 11 have no import at all, only prose. My own cases, 6 of 18 normal calls refused:
   - a commit message by heredoc with a `.py` name, a tick-store word and a line starting with "from now on …" or "import of …";
   - a `.md` written by heredoc with such a line;
   - an inline edit of `orderbook.rs`, or of a document that names the tick store;
   - a comparison of two csv files under a path with `tick-store` in it.
   Passed as they should: grep, `kb.py find`, `chron.py add`, the engine started on the store, `git commit -m`, a Rust file, a document, a hook file, a test file, a file with the glue line.
   Cheap fix for the prose: `PY_CODE` asks for `import <name>` followed by the end, `,`, `;`, `#` or `as`, or `from <name> import`. The rest costs one repeat with the glue line.
3. **Passes that slip through.** Of the 65 archived files of the study the hook refuses 41 and lets 24 pass: they read through a module (`import storm`), or a stored table. My cases, 12 of 23 pass: `python -c "x=1; import numba"`, `python -Ic`, `ThreadPoolExecutor`, `joblib`, polars / duckdb over parquet, base64, a file without `.py`, `.pyw`, `scp` and run, a module that reads, a false glue line. Caught: a heredoc over ssh, `tee`, `cat <<E`, PowerShell here-strings, `python -c 'import numba'`, an edit that adds only the store path. The card says "or starts a worker pool": true for `multiprocessing` and `ProcessPool` only. The card already says the verifier judges the rest; that line is needed.
4. **Cost of the longer prefilter: none visible.** `hook_bench.py cell`, "pre Bash quiet", 15 runs, twice each, in turn: master 63 / 63 ms, branch 62 / 63 ms (CPU 47 ms in all four). The new words send 478 of the 109 637 calls to Python that did not go there before (0.4 %). The new check itself: at most 10 ms a call.

## In order
- `В-367`: 64 passes (37 + 27 files), 2 101 s for 2 347 coin-hours, 7 392 downloads for 2 361 distinct hours: all three found in the logs. Both owner quotes are in the coordinator's transcript, word for word.
- The rule lines in the three agent files and `AGENTS.md` say the same as the card. The three `PythonPass` tests pass.
- Merge with `origin/master` and with `t3/tk1125-distance-prereg` 740b054fc: clean, only the expected files; `kb.py check` on the tree of both: 0 errors. `В-367` is free in master. No secret, largest file 144 KB.
- GC and Quality: success on the head SHA.
- `test_hook_launch.py`, `test_the_cap_is_exact_and_a_huge_event_costs_no_match`: red in my worktrees on the branch **and on master**, so not this branch's. Probable cause, not checked: the Cyrillic letters of the path in the event.

Not run: the other test files of the landing map (`test_workflow_hooks`, `test_land` and so on); the landing runs them.

Scope vs owner words: «все долэно быть на раст за исключением мелких скриптов который не влияют ни на что» - met by the rule and the hook; the hook sees names of data and tools, not whether a result rests on the script.
Speed first: the check adds no measurable time to a normal call; the red test is the project's own speed guard for each owner message.

RETURN t3/rust-only-hook 4d1cd6be9a0c85a7a24d18ad342999bb70078955: 153 compiled patterns against the ceiling of 150 (master 148), the landing's own test is red

## Re-check: head `0393869a8f8d78dbc6d7dd7c49386afb2f3cb152` (delta to 4d1cd6be9, 3 files, +12 −10). Verdict: LAND

- **The red test is green:** the five patterns are plain strings, used through `re.search` on first need. `test_alpha_hooks.py` in a clean worktree of the head: 176 tests, OK.
- **Replay, old check against new on the same calls:** the 911 calls refused before are all refused now. Wider, all local transcripts (186 637 calls): old 1 302, new 1 302, none let go, none newly refused. The replay does tell the two versions apart: on my own cases they differ in 4 of 14.
- **Archived files:** 41 of 65 refused, the same 41; none let through.
- **Own cases:** the two commit messages in prose now pass; `python -c "x=1; import numba"` is now refused; `python -Ic "import numba"` still passes. New and rare: `import numba \` continued on the next line passes in a shell command (a written `.py` file needs no import line and is still refused).
- **Correction to my first record:** I counted 11 refused calls as "prose only". Read one by one, 9 are edits of `.py` code without an import line and 2 are `python -c "import …"` that my own pattern missed. So the stored calls hold no refusal of plain prose; that false refusal existed in my made-up cases only.
- `В-367` says what the hook cannot see (24 of 65) and names `multiprocessing` / `ProcessPool`: right.
- `test_hook_launch.py`: 45 tests, 1 failure, `test_the_cap_is_exact_and_a_huge_event_costs_no_match`, the one that fails on master too in my worktrees. The landing runs this file; in the trunk's own folder I have not run it.
- Merge with `origin/master` 0f54c1f2f and with the other branches of this queue: clean; `kb.py check`: 0 errors. GC and Quality: success on the head SHA.

Scope vs owner words: «все долэно быть на раст за исключением мелких скриптов который не влияют ни на что» - unchanged by the delta, met.
Speed first: an owner message pays for no pattern of this check again.

LAND t3/rust-only-hook 0393869a8f8d78dbc6d7dd7c49386afb2f3cb152
