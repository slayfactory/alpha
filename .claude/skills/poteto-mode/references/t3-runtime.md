# Children in T3 Code (alpha)

Runtime: T3 Code (the same Claude Code harness; native Agent children work). Project rules: `AGENTS.md`; the owner's standing orders: `.claude/preferences.md` (the coordinator's; children get their part from the agent file).

## Roles = agent files

The model and the effort of each role live only in the frontmatter of `.claude/agents/<agent>.md` (owner 11.12, В-281: «проверяющий это опус 55 хай критий опус 55 хай и турбо критик это файбл 5.2 хай турбо критик только по запросу»); the table below lists roles only. A model change = one line there. No fast tier. В-316 (14.12) amends the last part: the coordinator calls the turbo-critic itself when a heavy review is needed.

| role | agent | when |
|---|---|---|
| исп | `executor` | code, a run, an analysis: > ~15 min or its own branch |
| пров | `verifier` | LAND / RETURN on branch + SHA |
| крит | `critic` | a protocol before a run, a reading or a claim before the owner |
| турбо-крит | `turbo-critic` | a heavy review: a plan or result that changes the direction, a re-review after a wave of fixes (В-316 amends В-281) |
| чит | `reader` | long logs, outputs, reports → ≤ 15 lines |
| — | `light` | a trivial edit or lookup |
| коорд | the main chat | — |

## Launch (default: a native agent)

Agent tool: `subagent_type` = the agent, `description` = the child title (its format: the spawn gate in `.claude/hooks/alpha_hooks.py`), `run_in_background: true`, `isolation: "worktree"` for an executor that writes code (it creates a branch `worktree-agent-<id>`; the executor keeps the given branch name, or reports the new name in its final report — the notification's branch name may be stale). Then end the turn: the completion arrives as a task notification — no polling, no «waiting» lines to the owner.

- The brief (template in `SKILL.md`): file pointers, never pasted files (the owner's quote: spawn gate); an executor brief carries `Type: read | edit | run` (the effort and the report lines follow it, TK-1067), `Split:` and `Speed:`, `Thesis:` for run; preferences items by number only beyond what the agent file already says. Do not paste `.claude/preferences.md` (≈ 6k tokens a child).
- The owner's new input while children run (В-310): SendMessage the live children in the same turn, or end with «Исполнителям: не касается — <причина>»; the UserPromptSubmit hook lists them, Stop refuses a turn with neither.
- Fix after RETURN or a follow-up: SendMessage to the same agent (its context stays); a new task = a new agent.
- At most 4 children at once, a 5th only if the PC has ≥ 4 GB free RAM and CPU < 70 % over a 3 s sample right before the spawn (Core 23, В-302). PowerShell sample: `$f=[math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB,1); $c=(1..3|%{(Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime;Start-Sleep 1}|Measure-Object -Average).Average; "$f GB free, CPU $c %"` (not `Get-Counter`: its names are localized).
- A small task (one file, ≈ 3–5 min) may go to 2 executors (`Split: 2 of 2 by <unit>`) when the load is low: ≤ 2 live children, the count the child-limit hook keeps; optional, never forced (В-306).
- The answer to the owner goes through `mcp__t3-code__send_to_user` (hook: PreToolUse checks its `message` with the Stop hook's reply checks BEFORE he sees it; a refusal duplicates nothing); the closing plain text of that turn is one line of at most 60 characters, still checked by the content rules; markers («Не решение: …», «Owner decision: …», «Исполнителям: не касается — …», «Verifier later: …», «Итог: …») in the sent message count for the whole reply. A turn without the tool call works as before (Stop checks the reply).
- The coordinator's model and effort are the owner's dynamic choice, not a fixed setting (now Opus 5.5 high); do not hard-code or re-open it as a question (В-308).
- A child's report is not proof: read the diff, the file, the counter on the machine.
- Children cannot start children: their files disallow `Agent` and the T3 spawn tools `mcp__t3-code__delegate_task`, `t3_thread_launch`, `create_threads`. Their final report is checked by the SubagentStop hook (`AGENTS.md`, «Child agents»).

## `delegate_task` (the exception)

Native Agent is the default child. `delegate_task` (T3) only when the child must run on another provider / model, the owner asked for specific settings, or it needs an isolated checkout. Pass the brief as a file pointer; the brief starts with «Read `.claude/agents/executor.md` (or verifier / critic) and follow it» — a `delegate_task` child does not load agent frontmatter, so model and effort repeat its line. Then end the turn and wait for the result; never poll.

New top-level threads (`t3_thread_launch`, `create_threads`) — only on the owner's request. Outside T3 (a plain Claude Code session: CLI, headless) these tools, `t3_thread_handoff`, `schedule_task` and `t3_environment_link` are absent: use the native Agent (+ `isolation: "worktree"`); the rest is not available. `t3_thread_handoff` — to move a long coordinator thread, with the handoff file.

## Machines and schedules

Runs and collectors — on the servers over ssh (`AGENTS.md`, «Machines»); long processes — `systemd-run`; waiting — one background `tools/srv-wait.sh`, not a loop. Schedules (`schedule_task`, `/loop`) and a remote machine as a T3 environment (`t3_environment_link`) — only on the owner's direct request; the servers themselves stay plain ssh / systemd.
