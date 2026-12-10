# Models of pstack (alpha)

Line format: `role: provider model level`. `inherit-parent` = the model of the current thread. Speed is always standard:
no `--service-tier fast` anywhere (owner 11.12: «вырубай фаст мод»).
Codex is not used (owner 12.11: «кодекса нет и не будет»), all threads are Claude. Roles (owner 11.12: «исполнителей опять переводи в соннет иксхай. проверяльщик и критик фейбл»): all executors — Sonnet 5.5 xhigh; the verifier and the critic — Fable 5.2 high; reading and analysis — Sonnet 5.5 medium; small edits — Haiku 5.5 high. The executor is always Sonnet, the verifier and the critic always Fable. The coordinator line below is the 12.11 assignment; the 11.12 order does not name the coordinator.
Levels — as below, no improvising.

coordinator: claude-code claude-opus-5-5 medium
feature, refactoring: claude-code claude-sonnet-5-5 xhigh
bug-fix: claude-code claude-sonnet-5-5 xhigh
perf-issue: claude-code claude-sonnet-5-5 xhigh
hillclimb: claude-code claude-sonnet-5-5 xhigh
hardest tasks: claude-code claude-sonnet-5-5 xhigh
judgment and prose: claude-code claude-opus-5-5 medium
verifier (review and verdicts): claude-code claude-fable-5-2 high
critic: claude-code claude-fable-5-2 high
trivial edits and lookups: claude-code claude-haiku-5-5 high
simple tasks: claude-code claude-sonnet-5-5 medium
