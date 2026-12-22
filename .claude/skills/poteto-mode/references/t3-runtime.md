# Children in T3 Code (alpha)

Runtime: T3 Code (the same Claude Code harness; children start by `delegate_task`, the native Agent is the fallback outside T3). Project rules: `AGENTS.md`; the owner's standing orders: `.claude/preferences.md` (the coordinator's; children get their part from the agent file).

## Roles = agent files

The model and the effort of each role live only in the frontmatter of `.claude/agents/<agent>.md` (owner 11.12, В-281: «проверяющий это опус 55 хай критий опус 55 хай и турбо критик это файбл 5.2 хай турбо критик только по запросу»); the table below lists roles only. Since В-357 (owner 21.12: «проверяльщики нак опус 56 хай») verifier and critic are `claude-opus-5-6`; since В-365 (owner 22.12) their effort is `xhigh`. A model change = one line there. No fast tier. В-316 (14.12) amends the last part: the coordinator calls the turbo-critic itself when a heavy review is needed.

| role | agent | when |
|---|---|---|
| исп | `executor` | code, a run, an analysis: > ~15 min or its own branch |
| пров | `verifier` | LAND / RETURN on branch + SHA |
| крит | `critic` | a protocol before a run, a reading or a claim before the owner |
| турбо-крит | `turbo-critic` | a heavy review: a plan or result that changes the direction, a re-review after a wave of fixes (В-316 amends В-281) |
| чит | `reader` | long logs, outputs, reports → ≤ 15 lines |
| — | `light` | a trivial edit or lookup |
| коорд | the main chat | — |

## Launch (default: `delegate_task`)

`mcp__t3-code__delegate_task` is the default way to start a child (В-328, owner 16.12: «а если у них аздача на сутки?» · «видимо мне подходят только делегейты» · «делай ставь в ворфлоу»): a delegate child lives in its own thread and survives the coordinator's /clear; a native Agent child dies with it. Parameters: `isolation: "worktree"` for an executor that writes code (T3 creates its own checkout `~/.t3/worktrees/<project>/t3-<hex>-<hex>` on a branch `t3/<hex>`, not `worktree-agent-<id>`; the executor reports its branch in the final report), `mode: "async"` (the default), `title` = the child title (its format: the spawn gate in `.claude/hooks/alpha_hooks.py`; the old description format), `target.model` = the role's model from the frontmatter of `.claude/agents/<role>.md`, `target.options.effort` = the role's effort (the executor's `Type:` rule in `SKILL.md`: the frontmatter value by default, `high` only where the rule allows). The brief: its FIRST line `Child: <role>` (the hooks read the role from it), the second «Read `.claude/agents/<role>.md` and follow it» (a delegate child does not load agent frontmatter, so model and effort travel in the parameters). Optional parameters (the tool schema): `role` = `implementation` (executor) / `review` (verifier, critic, turbo-critic) / `research` (reader) — also `design`, `test`, `general`; `target.providerInstanceId` — the provider defaults to the parent's (`claudeAgent`), set it only for another provider. Then end the turn: the completion arrives as a plain message `Delegated task <id> (<title>) [completed]: …` — no polling, no «waiting» lines to the owner.

- The brief (template in `SKILL.md`): file pointers, never pasted files (the owner's quote: spawn gate); an executor brief carries `Type: read | edit | run` (the effort and the report lines follow it, TK-1067), `Split:` and `Speed:` (a measured base for edit / run, В-319), `Thesis:` for run; preferences items by number only beyond what the agent file already says. Do not paste `.claude/preferences.md` (≈ 6k tokens a child).
- The owner's new input while children run (В-310): `t3_thread_send` to the live delegate children (SendMessage to a native one) in the same turn, or end with «Исполнителям: не касается — <причина>»; the UserPromptSubmit hook lists them, Stop refuses a turn with neither.
- Fix after RETURN or a follow-up on the same brief: `t3_thread_send` to the child's thread (its context stays); a new task or a new review = a new delegate.
- At most 4 children at once, a 5th only if the PC has ≥ 4 GB free RAM and CPU < 70 % over a 3 s sample right before the spawn (Core 23, В-302). PowerShell sample: `$f=[math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB,1); $c=(1..3|%{(Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime;Start-Sleep 1}|Measure-Object -Average).Average; "$f GB free, CPU $c %"` (not `Get-Counter`: its names are localized).
- Plain text is allowed (В-317); `mcp__t3-code__send_to_user` is the voluntary duplicate-free route (hook: PreToolUse checks its `message` with the Stop hook's reply checks BEFORE he sees it; a refusal duplicates nothing); a plain closing over one line / 60 characters is only counted in the block log, never refused, and is still checked by the content rules; markers («Не решение: …», «Owner decision: …», «Исполнителям: не касается — …», «Verifier later: …», «Итог: …») in the sent message count for the whole reply. A turn without the tool call works as before (Stop checks the reply).
- The coordinator runs `claude-opus-5-6` (В-357: «оркестратор теперь на опус 56»); its effort stays the owner's dynamic choice (В-308); do not re-open it as a question.
- A child's report is not proof: read the diff, the file, the counter on the machine.
- Children cannot start children: their files disallow `Agent` and the T3 spawn tools `mcp__t3-code__delegate_task`, `t3_thread_launch`, `create_threads`. Their final report is checked by the SubagentStop hook (`AGENTS.md`, «Child agents»).

## Native Agent (fallback outside T3)

The native Agent tool (`subagent_type` = the agent, `description` = the child title, `run_in_background: true`, `isolation: "worktree"` for an executor that writes code, the `effort` parameter by the same `Type:` rule) is the fallback only where `delegate_task` does not exist: a plain Claude Code session (CLI, headless). A native child dies with the coordinator's /clear, so inside T3 it is not used. Its completion arrives as a task notification; a fix after RETURN is `SendMessage` to the same agent.

New top-level threads (`t3_thread_launch`, `create_threads`) — only on the owner's request. Outside T3 these tools, `t3_thread_handoff`, `schedule_task` and `t3_environment_link` are absent: use the native Agent (+ `isolation: "worktree"`); the rest is not available. `t3_thread_handoff` — to move a long coordinator thread, with the handoff file.

## Machines and schedules

Runs and collectors — on the servers over ssh (`AGENTS.md`, «Machines»); long processes — `systemd-run`; waiting — one background `tools/srv-wait.sh`, not a loop. Schedules (`schedule_task`, `/loop`) and a remote machine as a T3 environment (`t3_environment_link`) — only on the owner's direct request; the servers themselves stay plain ssh / systemd.
