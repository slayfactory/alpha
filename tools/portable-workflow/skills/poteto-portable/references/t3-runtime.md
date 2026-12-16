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

## Launch (default: `delegate_task`)

`mcp__t3-code__delegate_task` is the default way to start a child (В-328, owner 16.12: «а если у них аздача на сутки?» · «видимо мне подходят только делегейты» · «делай ставь в ворфлоу»): a delegate child lives in its own thread and survives the coordinator's /clear; a native Agent child dies with it. Parameters: `isolation: "worktree"` for an executor that writes code (T3 creates its own checkout `~/.t3/worktrees/<project>/t3-<hex>-<hex>` on a branch `t3/<hex>`, not `worktree-agent-<id>`; the executor reports its branch in the final report), `mode: "async"` (the default), `title` = the child title («<роль> · [ID · ]<topic-kebab> · v<N>»), `target.model` = the role's model from the frontmatter of `~/.claude/agents/<role>.md`, `target.options.effort` = the role's effort (the executor's `Type:` rule in `SKILL.md`: the frontmatter value by default, `high` only where the rule allows). The brief: its FIRST line `Child: <role>` (the hooks read the role from it), the second «Read `~/.claude/agents/<role>.md` and follow it» (a delegate child does not load agent frontmatter, so model and effort travel in the parameters). Optional parameters (the tool schema): `role` = `implementation` (executor) / `review` (verifier, critic, turbo-critic) / `research` (reader) — also `design`, `test`, `general`; `target.providerInstanceId` — the provider defaults to the parent's (`claudeAgent`), set it only for another provider. Then end the turn: the completion arrives as a plain message `Delegated task <id> (<title>) [completed]: …` — no polling, no «waiting» lines to the owner.

- The brief: file pointers, never pasted files; the owner's words verbatim in «…».
- Fix after RETURN or a follow-up on the same brief: `t3_thread_send` to the child's thread (its context stays); a new task or a new review = a new delegate.
- At most 4 children at once, a 5th only if the PC has ≥ 4 GB free RAM and CPU < 70 % over a 3 s sample right before the spawn (В-302). PowerShell sample: `$f=[math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB,1); $c=(1..3|%{(Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime;Start-Sleep 1}|Measure-Object -Average).Average; "$f GB free, CPU $c %"` (not `Get-Counter`: its names are localized).
- A child's report is not proof: read the diff, the file, the counter on the machine.
- Children cannot start children: their files disallow `Agent` and the T3 spawn tools `mcp__t3-code__delegate_task`, `t3_thread_launch`, `create_threads`. Their final report is checked by the SubagentStop hook.

## Native Agent (fallback outside T3)

The native Agent tool (`subagent_type` = the agent, `description` = the child title, `run_in_background: true`, `isolation: "worktree"` for an executor that writes code, the `effort` parameter by the same `Type:` rule) is the fallback only where `delegate_task` does not exist: a plain Claude Code session (CLI, headless). A native child dies with the coordinator's /clear, so inside T3 it is not used. Its completion arrives as a task notification; a fix after RETURN is `SendMessage` to the same agent.

New top-level threads — only on the owner's request. Outside T3 (a plain Claude Code session: CLI, headless) the T3 tools (`delegate_task`, `t3_thread_send`, `t3_thread_launch`, `create_threads`, `t3_thread_handoff`, `schedule_task`) are absent: use the native Agent (+ `isolation: "worktree"`); the rest is not available.
