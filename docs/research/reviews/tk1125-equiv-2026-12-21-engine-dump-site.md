# TK-1125 Equiv record: `t3/engine-dump-site-parallel` (land.sh speed gate)

Equiv: f3a842044 d7055c554560d1785ad399056506235b

Copied from `kb/task/TK-1125/engine-speed-dumpsite.md` § Equiv (the executor's measurement on srv, 21.12.2026), because land.sh reads Equiv lines only in this directory or the main card. Head f3a842044 (binary `new2`) against master e1d0d37ae (binary `old`): three probes j / stop / macd (1 thread, 12 coins, 4 phases, `--marks`) 8 of 8 engine files byte-equal each; the 39-cell dump pass (8 threads, `--dump-fills`) 16 of 16 files byte-equal. Commits after f3a842044 touch only `kb/task/`. Verifier LAND on c1e521254 (21.12.2026).
