# TK-1125 offstop amendments 6 and 7 = PS-1458 and PS-1459: the MACD references and the MACD + stop rows at rule P (executor notes, 21.12.2026)

Branch `t3/tk1125-offstop-rule-p-amend6` = master 486660778 + `t3/tk1125-macd-offstop-prereg` @ c26692929 (merge; conflicts only in `src/bin/alpha-wickentry.rs` and the card `kb/task/TK-1125.md`, both kept from both sides; the OffstopTables variant, arm and import were re-applied on master's file). The main task card has no edit of mine.

## Owner words and decision

«нет неправильно. выход должжен был быть как только тренд зеленых прервется.» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход». Decision В-354 (branch `t3/tk1125-macd-01s-exit-rule-p`): «трейл макди» = peak rule P (`mr=P`), not T, not G. PS-1454 (amendment 5) named G and left the point open; PS-1458 closes it.

## What PS-1458 says (text: `kb/task/TK-1125/macd-exit/offstop-amend-6.md`, immutable in the Chronicle, amends PS-1454)

- C2G / C4G void (nothing of PS-1454 was run; G adds 0 rows, 0 comparisons). C2P / C4P: `mr=P`, modes 1 / 2, best and default, no stop.
- **Counts unchanged by the swap: 148 rows a pass, 1 184 cell-phases, 296 strings (256 new), 40 views, 1 920 comparisons (240 a host and cost row), primary 8** (4 P references × 2 hosts at c1 on S*). `offstop.md` must print pairs 960 per host (off 144, macd 768, twin 16, off_stop 16, s_star 16).
- P `best` = (6, 52, 21) on both hosts and modes: stage B has 0 P cells, so PS-1454's rule cannot name it; the setting is the one of the owner's ATUSDT lot, = stage B's T best on 3 of 4 (host, mode) cells. Disclosed as T-selected, not P's own best. The setting string stays `best` (combos-tables reads `best` / `default`).
- MACD + stop rows stay on T (no P + stop rows). **Superseded by PS-1459 § 1 (below): they are P + stop rows.**
- **Guard copied from PS-1457 R1**: the c1 routing label of a P reference counts only if the opposite label is not read on c2 or in S-coin (LYN, AKE out); a veto only; S-part stays printed, no veto (point for the critic); 0 counted labels changed. **Superseded by PS-1459 § 3: S-part vetoes.**
- Dependency: the run needs rule P merged first (branch `t3/tk1125-macd-01s-exit-rule-p`, head cb89a2a2b; it is not on master); both branches change `combos_tables.rs`, so the merged head needs a new gate (test wickentry, clippy, fmt, kb check). Order with the 0.1-s run: if its decision «0.1 s above» is read before the launch, a further amendment names `mw=100` for these rows.

## Glue (edited, NOT run)

- `tools/p42/tk1125/offstop_cells.py`: `COMBOS` C2P / C4P, `BEST` with P (6, 52, 21), `check_keys` accepts `mr=P`, docstring. Generated into the scratchpad only: 148 rows a pass on both hosts, 40 views, 37 rows a view, 0 `mr=G` strings, 4 P rows a cost row with the 0 / 62 / 125 / 187 offsets.
- `tools/p42/tk1125/offstop_run.sh`: three guard lines (`'P' => RULE_P` in `run.rs`, `mx_brk_x_silent` in `macd.rs`, `p_brk_silent_pct` in `combos_tables.rs`), the REFUSED text names the rule-P branch; `bash -n` ok; the three patterns found on the rule-P branch and absent from this tree (the guard will refuse until the merge, as designed). The script was not executed (not even `DRY=1`).
- `offstop_srv.sh`: no change (the 40 views and the tables come from `views.txt`).

## Open / offers

- Offer P + stop rows: taken, as PS-1459 § 1 (critic F1); counts unchanged at 148 / 1 920.
- Cross-check, free after both runs exist: the P default rows at c0 – c2 here equal the 0.25-s (c) P rows of PS-1455 (same keys, same books).
- The Chronicle printed «раздел Конфига не проставлен» (optional, `chron.py sections fill` later); PS-1458 shows section «other», as PS-1454 does.

## Amendment 7 = PS-1459 (critic re-check 3, FIX F1 – F3 and R5; registered 21.12.2026 19:34 +04, before any run)

Branch `t3/tk1125-macd-offstop-amend7` = `t3/tk1125-offstop-rule-p-amend6` @ 7d0f1b0c1 + the critic record branch `t3/tk1125-offstop-prereg-critic-3` @ f029c195e (merge, no conflict). Text (the Chronicle copy, amends PS-1458): `kb/task/TK-1125/macd-exit/offstop-amend-7.md`. The main task card has no edit of mine.

- **F1 (the MACD + stop rows to P):** the 4 rows a cost row are C2P / C4P best (6, 52, 21) + `ihs=0.1|0.3;sg=5`; the T + stop rows are void (never run). N2's add-on and the twin / OFF + stop / S* labels read the P rows. **Counts (measured, `DRY=1` generator, both hosts): 148 rows a pass, 1 184 cell-phases, 296 strings, 40 views, 1 920 comparisons, primary 8; a cost row: 8 rows on `mr=P` (4 + 4 stop), 4 on `mr=T`, 0 `mr=G`. The c0 repeats of the combos grid: 38 as before** (19 a host = 15 OFF + stop tails at G 10 / 30 / 60 + 4 T twins; 2 OFF rows equal run J, apart), checked against `combos-cells-H-J/H-H.tsv`: the T + stop rows (G 5 s) were 0 of 4 a cost row among them, so 256 new.
- **F2 (order with the 0.1-s run):** the launch waits for a Chronicle `result` entry titled `OFFSTOP-BAR-ORDER` with one line `P-BAR: 250` or `P-BAR: 100a` (the value is copied from the 0.1-s run's decision, never chosen here). `100a` = `;mw=100`, `mo` 0 / 25 / 50 / 75, (a)'s periods on the 8 P rows a cost row (default 2 / 39 / 15 is (a)'s row; `best` 6 / 52 / 21 is the same numbers, untested at 0.1 s, disclosed); T rows, OFF and the stop tails stay 0.25 s; every count is the same under both values (dry: `P_BAR 250` 0 rows with `mw`, `100a` 8 a cost row = 32 a pass). `100b` is not a value: PS-1456 A4 routes no switch for (b) alone, and any other routing needs a further amendment.
- **F3 (S-part):** the guard reads three labels (c2, S-coin, S-part), valid only after the PS-1452 / PS-1453 R3 filter checks and the participation list; else «S-part: не посчитано», no veto.
- **R5:** «best = the chart setting (6, 52, 21), T-selected, not tuned on P» beside every C2P / C4P best label and P + stop row; the generator prints it.
- **Glue (edited, NOT run on srv):** `offstop_cells.py` (`STOP_COMBOS` = P, third argument `P_BAR` with no default, `mw` in `check_keys`, `MO` per bar, c0 repeat count and the note printed); `offstop_run.sh` (guard line: reads `chron.py find OFFSTOP-BAR-ORDER --kind result`, skips an entry that a later one corrects, takes the one `P-BAR` line; with no entry the item is missing and a real launch is refused; `DRY=1 P_BAR=250|100a` is the offline dry check). The guard was stub-tested on a fake `chron.py` (CRLF output; a corrected entry skipped; `100a` taken; a bad value, two lines and no entry all count as missing). On this tree the real guard says 3 missing (the rule-P lines, as designed: the rule-P branch is not merged here) and, without `P_BAR`, a fourth: no bar-order entry yet.
- **Gate:** GitHub CI on the head SHA of this branch (owner 21.12: «ну так пусть гитхаб делает своё грязное дело, сервер пусть своё»); no srv vps-check. `kb check`: 0 errors. No Rust change; no srv run.
- **Deviations / not done:** R6 (print the run ids of the P default rows beside PS-1455's) is left out: it is a recommendation, not an item of the brief. The entry title `OFFSTOP-BAR-ORDER` and the `P-BAR:` line are mine (the brief named a «named Chronicle entry»): the coordinator or the 0.1-s run's owner writes that entry after the reading. The Chronicle printed «раздел Конфига не проставлен» for PS-1459 (optional).

## Next

1. Critic re-check 4 of PS-1459 (record `docs/research/reviews/tk1125-critic-2026-12-21-offstop-prereg.md`, a new section). 2. The 0.1-s run (rule-P branch) reads, then the entry `OFFSTOP-BAR-ORDER` is recorded. 3. Verifier LAND of the rule-P branch, merge into this branch, GitHub CI green on the merged head SHA. 4. `DRY=1 bash tools/p42/tk1125/offstop_run.sh` on the merged head: guard 0 missing, 148 rows, 40 views. 5. Only then the run.
