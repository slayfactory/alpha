# Children in Orca (alpha)

Since 11.12.2026 (В-279, TK-1005; replaces the bb runtime, archived in `docs/archive/skills/`). Project rules: `AGENTS.md`; the owner's standing orders: `.claude/preferences.md` (the coordinator's; children get their part from the agent file).

## Roles = agent files

The model and the effort of each role live only in the frontmatter of `.claude/agents/<agent>.md` (owner 11.12, В-281: «проверяющий это опус 55 хай критий опус 55 хай и турбо критик это файбл 5.2 хай турбо критик только по запросу»). A model change = one line there. No fast tier.

| role | agent | model | when |
|---|---|---|---|
| исп | `executor` | Sonnet 5.5 xhigh | code, a run, an analysis: > ~15 min or its own branch |
| пров | `verifier` | Opus 5.5 high | LAND / RETURN on branch + SHA |
| крит | `critic` | Opus 5.5 high | a protocol before a run, a reading or a claim before the owner |
| турбо-крит | `turbo-critic` | Fable 5.2 high | ONLY on the owner's request (В-281) |
| чит | `reader` | Sonnet 5.5 medium | long logs, outputs, reports → ≤ 15 lines |
| — | `light` | Haiku 5.5 high | a trivial edit or lookup |
| коорд | the main chat | Opus 5.5 medium | — |

## Launch (default: a native agent)

Agent tool: `subagent_type` = the agent, `description` = `<role> · TK-NNN · <topic> · v<N>` (preferences 17), `run_in_background: true`, `isolation: "worktree"` for an executor that writes code. Then end the turn: the completion arrives as a task notification — no polling, no «waiting» lines to the owner.

- The brief (template in `SKILL.md`): file pointers, never pasted files; the owner's words verbatim; preferences items by number only beyond what the agent file already says. Do not paste `.claude/preferences.md` (≈ 6k tokens a child).
- Fix after RETURN or a follow-up: SendMessage to the same agent (its context stays); a new task = a new agent.
- At most 3 children at once (the PC has 16 GB; me + 3).
- A child's report is not proof: read the diff, the file, the counter on the machine.
- Children cannot start children (no Agent tool in their files). Their final report is checked by the SubagentStop hook (English, ≤ 5 lines).

## Orca worker (the exception)

Only when the work outlives one context, the owner wants its own chat to watch, or it needs a separate workspace with setup:

```
orca orchestration worker-start --environment local --worktree new-child --name tk-NNN-<topic> \
  --agent claude --model claude-sonnet-5-5 --effort xhigh \
  --task-title "исп · TK-NNN · <topic> · v1" --spec-file <brief file>
```

The brief starts with «Read `.claude/agents/executor.md` (or verifier / critic) and follow it» — a worker session does not load agent frontmatter, so `--model` / `--effort` repeat its line. Then end the turn; Orca wakes the coordinator on `worker_done`. Steer: `orca orchestration send --to dispatch:<id>`; read: `orca orchestration worker-read --dispatch <id>`. Never poll, never read its terminal. The Stop hook treats a worker session as a child (English, ≤ 5 lines).

## Machines and schedules

Runs and collectors — on the servers over ssh (`AGENTS.md`, «Machines»); long processes — `systemd-run`; waiting — one background `tools/srv-wait.sh`, not a loop. Schedules (`orca automations`, `/loop`) — only on the owner's direct request.
