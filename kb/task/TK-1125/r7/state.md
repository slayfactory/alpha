# TK-1125 R7 month B run: state (executor, 18.12.2026)

Branch `t3/tk1125-r7-month-b-prereg-run`. Protocol: PS-1418 + PS-1419 (`kb/task/TK-1125/r7-prereg.md`).
Done: capital-count branch merged (969f38259; conflicts in `alpha-wick.rs`, `wickwalk/tests.rs` resolved, both test sets kept); `alpha-wick reading` (the a / b / c and L0-L4 by code, cross-checked against the null's row); `alpha-wickentry run --cut-end` (prereg blocker 2); driver `tools/p42/tk1125/run_wick_r7b.sh`.
Gates on srv (tree d2136a92c): `vps-check all wickwalk` exit 0 (1 249 passed, 0 failed), lint budget 8 against 8, fmt clean.
Binaries (srv `/data/tk1125/r7-month-b/bin/`): alpha-wickentry md5 1691a6d037b51059d19099c745703069, alpha-wick md5 06bfedfb68ceb7633c04547353cc902f.
Next (on srv, `/data/tk1125/r7-month-b/`, one stage per call through `systemd-run --working-directory=... bash run_wick_r7b.sh <stage>`): check (base month through the same binaries) -> entries1 -> capital -> entries -> walk -> null -> reading -> README + Chronicle entry. The engine lock `/data/p42-engine.lock` was held by another child's run when the check started.
