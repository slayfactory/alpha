# TK-1057 verifier: `t3/tk1057-land-merged-tree` (23.12.2026)

Head `557df660a22075c5ec67e79557b18fd15ff0fc67`, 4 files, +205 −5. Merge base `bfeda3f6c`; master `063ac39d3` is two landings further, the merge is clean and touches only these four files. GC and Quality: success on the head SHA. **Verdict: LAND.** No failure I could make moved master to a tree CI had not seen.

## 1. The path to master
- **The landed tree is the tree CI saw.** `tools/land.sh` compares the tree of the real merge with the pushed one before the move. On the last 60 real landings `git merge-tree` gives the landed tree 60 times of 60.
- **The case behind the task would be caught.** Next-extreme `816133d43` over new-highs `ae73fe299`: both green in GC and Quality, no text conflict, 8 and 15 Rust paths, so the check starts. The tree it would push is byte for byte the one of `ae9be3c00`, which needed the repair `9f2a25379` in `newhighs/entries.rs`. That tree has no CI run of its own and I did not compile it.
- **Correction to the brief:** that pair did not break master. The verifier caught it before the landing (so says the card), and the landing `5db68fa40` is green.
- **Failures tried on throwaway repositories (mine, besides the executor's eleven).** Each ends with one refusal line, exit 1 (the kill: exit 130, no line), and leaves master as it was:

| case | what the script says |
|---|---|
| push of the check branch refused by the remote | the push of the merged tree failed |
| CI cancelled | red: GC(cancelled) |
| CI never listed | missing, after 25 queries |
| `gh` dies during the wait | unknown, after three failures in a row |
| remote gone after the push | cannot read origin/master after the check |
| the branch gets a commit between the pin and the merge | the tree of the real merge is not the checked one |
| TERM during the wait | exit 130, check branch removed |
| two branches at once, both green at the same moment | one lands, the other cannot fast-forward |
| one branch landed twice at once | the second lands, the first is refused |

## 2. When the wait does not apply
- The LAND record, the green CI on the head, the card gate, the kb check and the suite are the same lines as before. The only addition is one `git diff --name-only`, and only for a branch with Rust.
- New refusal, by design: with no push possible (`LAND_NO_PUSH=1`, no remote) such a pair is refused, `--check` included.
- Of the last 300 landings 43 would have needed the check, of the last 150 it is 31.

## 3. The check branch
- The name always starts with `land-check/`. There is no plain force: a leftover is deleted under a lease on the commit just read, the new one is pushed without force, and the exit step deletes only its own commit. Tried by hand: a ref somebody else moved stays.
- No tag, no other branch and no other worktree is touched. The real remote has no `land-check/*` branch now.

## 4. The tests
- `MergedTree` with the change: 11 passed. With master's `land.sh`: 9 failed, 2 passed, as the executor counted.
- Lines broken by hand:

| broken line | noticed |
|---|---|
| the wait asks for the branch head instead of the merged commit | yes |
| the check branch is not deleted | yes, 2 tests |
| the check that origin/master has not moved | yes |
| **the comparison of the real tree with the checked one** | **no, all 11 pass** |

- With that last line removed, my case «the branch gets a commit between the pin and the merge» lands a file neither CI nor a verifier saw, exit 0. So the line works and matters, and only a test is missing.
- `CiGate` (the wait function and the Rust path test were edited): 17 passed.
- The executor's full run was on `89da7a230`; after it only the card changed (checked). I did not repeat it.

## 5. The junk row
It cannot let anything land. `land_weight.py record` takes a row only for a branch of exactly that name whose commit exists and is the head, or an ancestor with only record files after it. `d84b285aa` is no object in this repository and no `feat-r` branch exists. Tried with the exact row in a throwaway home: `feat/r` and `feat-r` are both refused for a missing record. Row 60 (`feat-x`, 14.12) is of the same kind. I only read the file.

## Not blocking, by weight
1. **The key line has no test** (`tools/land.sh`, «the tree of the real merge is not the checked one»). A test: a `post-receive` hook of the bare remote adds a commit to `feat/r` when `land-check/*` arrives; the landing must refuse.
2. **One silent failure.** If the remote does not answer when the script exits, the check branch stays there and nothing says so (`chk_drop` warns only when `ls-remote` answers). Master is not affected. The next checked landing of that branch clears it; `--cleanup` never does, because the check commit is not merged.
3. **Any landing during the wait voids it, a card-only one too.** GC takes 9.2 min in the median and 15.2 at most (148 green runs), under the limit of about 20. 37 of the last 149 gaps between landings are under 11 min. So nothing else should land while a checked landing waits.
4. A remote master that is already ahead is noticed only after the wait; it could be asked before the push.
5. Not seen by the path test: data files compiled into Rust tests (`tools/p42/engine_keys.json`, `catalog.json`, one tsv), `deny.toml`, and a Rust file renamed out of `src/`. None of the last 300 landings was missed by a rename or by a change of such a data file alone.
6. **Older than this branch, worth a task:** `land_clean_run` in `land_lib.sh` starts two processes per environment variable (`printf | tr`). On this busy PC one call takes 47 s with 95 variables; with `${k^^}` it takes 1.4 s and passes the same variable names. Every landing makes at least two such calls, and so does nearly every landing test.
7. **Older than this branch, read and not tried:** the merge takes the branch by name, not the pinned commit (`merge --no-ff --no-commit "$B"`). Where the new check does not apply, a commit added to the branch between the pin and the merge would land without a verifier. Cure: merge `$SHA`.

Not checked: a real `land-check/*` push on GitHub (both workflows start on every branch, `"**"`); the other test files of the landing map, which the landing runs.

Scope vs owner words: «а зачем проверять код на сервере? этим же занимается гитхаб» - met: the merged tree is built and tested by GitHub, nothing on srv or Sofia; the change is the script, its tests, one playbook sentence and the card.
Speed first: only `MergedTree`, `CiGate` and my ten cases, at most 4 workers, a small environment; a broken copy ran only the tests that reach its line, except the unnoticed one, which ran all eleven. The PC was at 90-100 % CPU, so the wall times here are not a measure of the tests.

LAND t3/tk1057-land-merged-tree 557df660a22075c5ec67e79557b18fd15ff0fc67
