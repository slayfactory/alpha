# Models of pstack (alpha)

Line format: `role: provider model level`. `inherit-parent` = the model of the current thread. Speed is always standard:
`--service-tier fast` only when a person is waiting for the result right now (fast eats the limit faster).
Codex is not used (owner 12.11: «кодекса нет и не будет»), all threads are Claude. The owner assigned the roles on 12.11: the coordinator and the verifier (formerly the Judge) — Opus 5.5 medium; all executors — Sonnet 5.5 xhigh; reading and analysis — Sonnet 5.5 medium; small edits — Haiku 5.5 high. The executor is always Sonnet, the verifier always Opus.
Levels — as below, no improvising.

coordinator: claude-code claude-opus-5-5 medium
feature, refactoring: claude-code claude-sonnet-5-5 xhigh
bug-fix: claude-code claude-sonnet-5-5 xhigh
perf-issue: claude-code claude-sonnet-5-5 xhigh
hillclimb: claude-code claude-sonnet-5-5 xhigh
hardest tasks: claude-code claude-sonnet-5-5 xhigh
judgment and prose: claude-code claude-opus-5-5 medium
review and verdicts: claude-code claude-opus-5-5 medium
trivial edits and lookups: claude-code claude-haiku-5-5 high
simple tasks: claude-code claude-sonnet-5-5 medium
