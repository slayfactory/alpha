# Children in T3 Code (alpha)

Runtime: T3 Code (the same Claude Code harness; native Agent children work). Project rules: `AGENTS.md`; the owner's standing orders: `.claude/preferences.md` (the coordinator's; children get their part from the agent file).

## Roles = agent files

The model and the effort of each role live only in the frontmatter of `.claude/agents/<agent>.md` (owner 11.12, В-281: «проверяющий это опус 55 хай критий опус 55 хай и турбо критик это файбл 5.2 хай турбо критик только по запросу»); the table below lists roles only. A model change = one line there. No fast tier.

| role | agent | when |
|---|---|---|
| исп | `executor` | code, a run, an analysis: > ~15 min or its own branch |
| пров | `verifier` | LAND / RETURN on branch + SHA |
| крит | `critic` | a protocol before a run, a reading or a claim before the owner |
| турбо-крит | `turbo-critic` | ONLY on the owner's request (В-281) |
| чит | `reader` | long logs, outputs, reports → ≤ 15 lines |
| — | `light` | a trivial edit or lookup |
| коорд | the main chat | — |

## Launch (default: a native agent)

Agent tool: `subagent_type` = the agent, `description` = the child title (its format: the spawn gate in `.claude/hooks/alpha_hooks.py`), `run_in_background: true`, `isolation: "worktree"` for an executor that writes code. Then end the turn: the completion arrives as a task notification — no polling, no «waiting» lines to the owner.

- The brief (template in `SKILL.md`): file pointers, never pasted files (the owner's quote: spawn gate); preferences items by number only beyond what the agent file already says. Do not paste `.claude/preferences.md` (≈ 6k tokens a child).
- Fix after RETURN or a follow-up: SendMessage to the same agent (its context stays); a new task = a new agent.
- At most 4 children at once, a 5th only if the PC has ≥ 4 GB free RAM and CPU < 70 % right before the spawn (digest 23, В-302).
- A child's report is not proof: read the diff, the file, the counter on the machine.
- Children cannot start children (no Agent tool in their files). Their final report is checked by the SubagentStop hook (`AGENTS.md`, «Child agents»).

## `delegate_task` (the exception)

Native Agent is the default child. `delegate_task` (T3) only when the child must run on another provider / model, the owner asked for specific settings, or it needs an isolated checkout. Pass the brief as a file pointer; the brief starts with «Read `.claude/agents/executor.md` (or verifier / critic) and follow it» — a `delegate_task` child does not load agent frontmatter, so model and effort repeat its line. Then end the turn and wait for the result; never poll.

New top-level threads (`t3_thread_launch`, `create_threads`) — only on the owner's request. `t3_thread_handoff` — to move a long coordinator thread, with the handoff file.

## Machines and schedules

Runs and collectors — on the servers over ssh (`AGENTS.md`, «Machines»); long processes — `systemd-run`; waiting — one background `tools/srv-wait.sh`, not a loop. Schedules (`schedule_task`, `/loop`) and a remote machine as a T3 environment (`t3_environment_link`) — only on the owner's direct request; the servers themselves stay plain ssh / systemd.
