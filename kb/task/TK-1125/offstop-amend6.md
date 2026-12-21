# TK-1125 offstop amendment 6 = PS-1458: the MACD references at rule P (executor notes, 21.12.2026)

Branch `t3/tk1125-offstop-rule-p-amend6` = master 486660778 + `t3/tk1125-macd-offstop-prereg` @ c26692929 (merge; conflicts only in `src/bin/alpha-wickentry.rs` and the card `kb/task/TK-1125.md`, both kept from both sides; the OffstopTables variant, arm and import were re-applied on master's file). The main task card has no edit of mine.

## Owner words and decision

«нет неправильно. выход должжен был быть как только тренд зеленых прервется.» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход». Decision В-354 (branch `t3/tk1125-macd-01s-exit-rule-p`): «трейл макди» = peak rule P (`mr=P`), not T, not G. PS-1454 (amendment 5) named G and left the point open; PS-1458 closes it.

## What PS-1458 says (text: `kb/task/TK-1125/macd-exit/offstop-amend-6.md`, immutable in the Chronicle, amends PS-1454)

- C2G / C4G void (nothing of PS-1454 was run; G adds 0 rows, 0 comparisons). C2P / C4P: `mr=P`, modes 1 / 2, best and default, no stop.
- **Counts unchanged by the swap: 148 rows a pass, 1 184 cell-phases, 296 strings (256 new), 40 views, 1 920 comparisons (240 a host and cost row), primary 8** (4 P references × 2 hosts at c1 on S*). `offstop.md` must print pairs 960 per host (off 144, macd 768, twin 16, off_stop 16, s_star 16).
- P `best` = (6, 52, 21) on both hosts and modes: stage B has 0 P cells, so PS-1454's rule cannot name it; the setting is the one of the owner's ATUSDT lot, = stage B's T best on 3 of 4 (host, mode) cells. Disclosed as T-selected, not P's own best. The setting string stays `best` (combos-tables reads `best` / `default`).
- MACD + stop rows stay on T (no P + stop rows).
- **Guard copied from PS-1457 R1**: the c1 routing label of a P reference counts only if the opposite label is not read on c2 or in S-coin (LYN, AKE out); a veto only; S-part stays printed, no veto (point for the critic); 0 counted labels changed.
- Dependency: the run needs rule P merged first (branch `t3/tk1125-macd-01s-exit-rule-p`, head cb89a2a2b; it is not on master); both branches change `combos_tables.rs`, so the merged head needs a new gate (test wickentry, clippy, fmt, kb check). Order with the 0.1-s run: if its decision «0.1 s above» is read before the launch, a further amendment names `mw=100` for these rows.

## Glue (edited, NOT run)

- `tools/p42/tk1125/offstop_cells.py`: `COMBOS` C2P / C4P, `BEST` with P (6, 52, 21), `check_keys` accepts `mr=P`, docstring. Generated into the scratchpad only: 148 rows a pass on both hosts, 40 views, 37 rows a view, 0 `mr=G` strings, 4 P rows a cost row with the 0 / 62 / 125 / 187 offsets.
- `tools/p42/tk1125/offstop_run.sh`: three guard lines (`'P' => RULE_P` in `run.rs`, `mx_brk_x_silent` in `macd.rs`, `p_brk_silent_pct` in `combos_tables.rs`), the REFUSED text names the rule-P branch; `bash -n` ok; the three patterns found on the rule-P branch and absent from this tree (the guard will refuse until the merge, as designed). The script was not executed (not even `DRY=1`).
- `offstop_srv.sh`: no change (the 40 views and the tables come from `views.txt`).

## Open / offers

- Offer: P + stop rows (swap the 4 MACD + stop rows from T to P best; counts unchanged at 148 / 1 920); needs a critic reading, not done.
- Cross-check, free after both runs exist: the P default rows at c0 – c2 here equal the 0.25-s (c) P rows of PS-1455 (same keys, same books).
- The Chronicle printed «раздел Конфига не проставлен» (optional, `chron.py sections fill` later); PS-1458 shows section «other», as PS-1454 does.

## Next

1. Critic re-check 3 of PS-1458 (and of PS-1453 / PS-1454 history), record branch `t3/tk1125-offstop-prereg-critic` @ b7b59188b. 2. Verifier LAND of the rule-P branch, then merge it into this branch and re-gate (test wickentry, clippy, fmt). 3. `DRY=1 bash tools/p42/tk1125/offstop_run.sh` on the merged head: guard 0 missing, 148 rows, 40 views. 4. Only then the run, after the 0.1-s order question of PS-1458 § 5 is settled.
