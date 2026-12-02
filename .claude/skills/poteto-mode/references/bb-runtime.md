# pstack in bb (alpha)

Project rules: `AGENTS.md` in the root. The owner's standing orders: `.claude/preferences.md`. They rank above the skills' rules.

## Launching an executor or a verifier

1. Write the brief (the template is in `SKILL.md`) to a file in `$BB_THREAD_STORAGE` (not in the repo).
2. Launch:
   ```
   bb thread spawn --parent-self --project "$BB_PROJECT_ID" \
     --new-environment worktree --base-branch <branch>   # a writing executor: its own worktree
     # or --environment "$BB_ENVIRONMENT_ID"           # read-only / non-overlapping files
     --provider claude-code --model <model> --reasoning-level <level> \
     --title "<short name>" --prompt-file <brief>
   ```
   The thread title — strictly per п. 17 of `.claude/preferences.md` (`<role> · TK-<NNN> · <topic> · v<N>`; topic — one kebab-case name for the whole work, `v<N>` is the same for the executor and its verifier). Example: `исп · TK-725 · stack-compress · v1`.
   Provider, model and level — the role's line from `models.md`. Do not widen the permission mode.
3. Right after the launch: `bb thread update <id> --parent-notifications stuck` — the turns «жду» (waiting) and the intermediate approvals do not wake the coordinator (owner 22.11: «А нахуй ты весь этот мусор пишешь? Приказ же ксть»). The brief must say: until the result the thread is silent — not a line of text between tool calls (owner 27.11; hook `child_silence.py`); the result with numbers (≤ 5 lines), a failure with lost time or data, a needed decision — `bb thread tell <coordinator id>`; send nothing else. The result: `bb thread output <id>`; check it against files, the diff and the check output. The executor's report is not proof in itself.
4. Account for every launched thread before reporting to the owner. The list: `bb thread list --parent-thread "$BB_THREAD_ID"`.


## Machines

Runs and collectors — on the servers over ssh (`AGENTS.md`, section «Machines»). Long processes on a server — only `systemd-run`, not a hanging ssh session. Waiting for a long unit — not polling in a loop but one check of the counter on the machine.

## Schedules

Regular checks (`bb automation`, `/loop`) — only on the owner's direct request. The interval — no more often than the state really changes.
