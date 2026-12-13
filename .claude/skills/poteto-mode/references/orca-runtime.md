# Children in Orca (alpha)

Since 11.12.2026 (В-279, TK-1005; replaces the bb runtime, archived in `docs/archive/skills/`). Project rules: `AGENTS.md`; the owner's standing orders: `.claude/preferences.md` (the coordinator's; children get their part from the agent file).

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

## Orca worker (the exception)

Only when the work outlives one context, the owner wants its own chat to watch, or it needs a separate workspace with setup:

```
orca orchestration worker-start --environment local --worktree new-child --name tk-NNN-<topic> \
  --agent claude --model claude-sonnet-5-5 --effort xhigh \
  --task-title "<title>" --spec-file <brief file>
```

The brief starts with «Read `.claude/agents/executor.md` (or verifier / critic) and follow it» — a worker session does not load agent frontmatter, so `--model` / `--effort` repeat its line. Then end the turn; Orca wakes the coordinator on `worker_done`. Steer: `orca orchestration send --to dispatch:<id>`; read: `orca orchestration worker-read --dispatch <id>`. Never poll, never read its terminal. The Stop hook treats a worker session as a child.

## Machines and schedules

Runs and collectors — on the servers over ssh (`AGENTS.md`, «Machines»); long processes — `systemd-run`; waiting — one background `tools/srv-wait.sh`, not a loop. Schedules (`orca automations`, `/loop`) — only on the owner's direct request.
