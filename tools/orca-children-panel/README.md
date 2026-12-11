# Дети координатора — Orca sidebar panel (TK-1009)

Live list of the coordinator's running child agents: **Роль | Задача | Модель | Идёт**, and below it «закончили сегодня: N (последний HH:MM, итог)». 0 model tokens: nothing here calls a model.

- Data: `.claude/hooks/alpha_hooks.py` handles `SubagentStart` / `SubagentStop` and keeps `~/.alpha/children.json` (override: `ALPHA_CHILDREN_FILE`). Title and model come from the child's `meta.json` that Claude Code writes beside its transcript.
- `src/worker.ts` reads that file every 3 s, pushes a change to open panels and to the status bar item «дети: N» (the item also keeps the worker alive).
- `src/panel.tsx` draws the table; the «Идёт» cell ticks by itself. A running child with no stop for 12 h is shown as lost (hidden).
- Colours: one accent (the running count); no badges.

```sh
orca plugin test tools/orca-children-panel
orca plugin check tools/orca-children-panel
orca plugin install tools/orca-children-panel          # prints the fingerprint; re-run with --approve <fingerprint>
orca plugin shot local.children-panel --scenario demo  # needs the Orca window hidden or minimized
```

The id is `children-panel` (ids starting with `orca-` are reserved by Orca); the folder name stays `orca-children-panel`.
