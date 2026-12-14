# Children (portable, T3 Code)

## Roles = agent files

The model and the effort of each role live only in the frontmatter of `~/.claude/agents/<agent>.md` (a project `.claude/agents/<agent>.md` of the same name overrides it). A model change = one line there. No fast tier.

| role | agent | when |
|---|---|---|
| исп | `executor` | code, a run, an analysis: > ~15 min or its own branch |
| пров | `verifier` | LAND / RETURN on branch + SHA; a different model than the executor |
| крит | `critic` | a plan or protocol before a run, a result or a claim before the owner |
| турбо-крит | `turbo-critic` | a heavy review: a plan or result that changes the direction, a re-review after a wave of fixes |
| чит | `reader` | long logs, outputs, reports → ≤ 15 lines |
| — | `light` | a trivial edit or lookup |
| коорд | the main chat | — |

## Launch (default: a native agent)

Agent tool: `subagent_type` = the agent, `description` = the child title «<роль> · [ID · ]<topic-kebab> · v<N>», `run_in_background: true`, `isolation: "worktree"` for an executor that writes code (it creates a branch `worktree-agent-<id>`; the executor keeps the given branch name, or reports the new name in its final report). Then end the turn: the completion arrives as a notification.

- The brief: file pointers, never pasted files; the owner's words verbatim in «…».
- Fix after RETURN or a follow-up: SendMessage to the same agent (its context stays); a new task = a new agent.
- At most 4 children at once, a 5th only if the PC has ≥ 4 GB free RAM and CPU < 70 % over a 3 s sample right before the spawn (В-302). PowerShell sample: `$f=[math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB,1); $c=(1..3|%{(Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime;Start-Sleep 1}|Measure-Object -Average).Average; "$f GB free, CPU $c %"` (not `Get-Counter`: its names are localized).
- A child's report is not proof: read the diff, the file, the counter on the machine.
- Children cannot start children: their files disallow `Agent` and the T3 spawn tools `mcp__t3-code__delegate_task`, `t3_thread_launch`, `create_threads`. Their final report is checked by the SubagentStop hook.

## `delegate_task` (the exception)

Native Agent is the default child. `delegate_task` (T3) only when the child must run on another provider / model, the owner asked for specific settings, or it needs an isolated checkout. Pass the brief as a file pointer; the brief starts with «Read `~/.claude/agents/executor.md` (or verifier / critic) and follow it» — a `delegate_task` child does not load agent frontmatter, so model and effort repeat its line. Then end the turn and wait for the result; never poll.

New top-level threads — only on the owner's request. Outside T3 (a plain Claude Code session: CLI, headless) the T3 tools (`delegate_task`, `t3_thread_launch`, `create_threads`, `t3_thread_handoff`, `schedule_task`) are absent: use the native Agent (+ `isolation: "worktree"`); the rest is not available.
