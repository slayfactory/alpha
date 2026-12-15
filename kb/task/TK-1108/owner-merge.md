# TK-1108 — owner merge of the Windows build fix

Status: DONE — the fix landed through `tools/land.sh` as merge `3f77cde97` on master (cherry-pick `386fc6c7b`); the owner's command block below was not needed and is kept as the record of the deadlock workaround.

Why by hand: master CI `GC (windows-latest)` has been red since `000abdcd4` (run 49468340525: unix-only mmap code in `src/breakout/xgrid/out.rs`), and `tools/land.sh` gate 2 refuses every landing while master is red, so the fix cannot land through `land.sh`.

Branch: `worktree-agent-aff943196294ab400` (fix `386fc6c7b`, card line `4fbba546f`, this file on top). Diff against master: `src/breakout/xgrid/out.rs` (+105 −22), the TK-1108 card, this file. Branch CI: on `4fbba546f` GC run 49491973584 and Quality run 49491973545 success; on the head `7fd6ada45` GC run 49492444281 and Quality run 49492444294 success (GC jobs: ubuntu-latest, windows-latest, one-worker). srv: `test xgrid` 58 passed, clippy `-D warnings` clean, lint budget 8 / 8.

Run from the main checkout (`C:\visual projects\alpha`), on `master`, nothing staged:

```bash
cd "C:/visual projects/alpha"
git branch --show-current            # must print: master
git fetch origin && git status -sb | head -3   # master must not be behind origin/master
git -c core.hooksPath=/dev/null merge --no-ff worktree-agent-aff943196294ab400 -m "Merge worktree-agent-aff943196294ab400 (TK-1108): Windows build fix, merged by the owner (land.sh gate 2 deadlock)"
git -c core.hooksPath=/dev/null push origin master
```

After the push: `gh run list --branch master --limit 3` — the new master `GC (windows-latest)` run should be green; then `tools/land.sh` landings work again.
