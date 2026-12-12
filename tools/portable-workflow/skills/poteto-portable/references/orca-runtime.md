# Children (portable)

## Roles = agent files

The model and the effort of each role live only in the frontmatter of `~/.claude/agents/<agent>.md` (a project `.claude/agents/<agent>.md` of the same name overrides it). A model change = one line there. No fast tier.

| role | agent | when |
|---|---|---|
| исп | `executor` | code, a run, an analysis: > ~15 min or its own branch |
| пров | `verifier` | LAND / RETURN on branch + SHA; a different model than the executor |
| крит | `critic` | a plan or protocol before a run, a result or a claim before the owner |
| турбо-крит | `turbo-critic` | ONLY on the owner's request |
| чит | `reader` | long logs, outputs, reports → ≤ 15 lines |
| — | `light` | a trivial edit or lookup |
| коорд | the main chat | — |

## Launch (default: a native agent)

Agent tool: `subagent_type` = the agent, `description` = the child title «<роль> · [ID · ]<topic-kebab> · v<N>», `run_in_background: true`, `isolation: "worktree"` for an executor that writes code. Then end the turn: the completion arrives as a notification.

- The brief: file pointers, never pasted files; the owner's words verbatim in «…».
- Fix after RETURN or a follow-up: SendMessage to the same agent (its context stays); a new task = a new agent.
- At most 3 children at once.
- A child's report is not proof: read the diff, the file, the counter on the machine.
- Children cannot start children (no Agent tool in their files). Their final report is checked by the SubagentStop hook.

## Orca worker (the exception)

Only when the work outlives one context, the owner wants its own chat to watch, or it needs a separate workspace with setup:

```
orca orchestration worker-start --environment local --worktree new-child --name <task>-<topic> \
  --agent claude --model claude-sonnet-5-5 --effort xhigh \
  --task-title "<title>" --spec-file <brief file>
```

The brief starts with «Read `~/.claude/agents/executor.md` (or verifier / critic) and follow it» — a worker session does not load agent frontmatter, so `--model` / `--effort` repeat its line. Then end the turn; Orca wakes the coordinator on `worker_done`. Steer: `orca orchestration send --to dispatch:<id>`; read: `orca orchestration worker-read --dispatch <id>`. Never poll, never read its terminal. The Stop hook treats a worker session as a child.
