# TK-1125 verifier: the ban in the spec, the wobble in the freeze, `tests.rs` in the landing guard @ 37f6e4f8b (25.12.2026)

Head `t3/tk1125-cards-25` @ 37f6e4f8be147a3b71f4964945d32dc90fd78464. **RETURN: two texts. The guard, the counts and the wobble are right.**

Scope vs owner words: «перепроверяй спеку» - the new paragraph reads as if the rule were at work and says no number moves; the engine does not know the rule, and the «every contract» numbers hold such trades. «чек спеки. калибровка» - the row for new days gives its seen number again from its own words only with the look-back taken from another file.
Speed first: counts and the row in seconds from stored rows; the 1 s moves read again from the prints, about a minute at 3 threads, two versions beside each other. No engine run, no book, no $ of a new day.

## 1. `tools/land.sh`, the test file of a fix

- Pattern `(^|/)tests\.rs$`, tried by hand on 20 names. Now taken: `src/foo/tests.rs`, `looks/src/markspot/tests.rs`, a bare `tests.rs`. Still refused: `src/tests.rs.md`, `src/contests.rs`, `src/foo/contests.rs`, `src/latests.rs`, `src/foo/my-tests.rs`, `src/foo/tests.rst`, `src/foo/mod.rs`, `src/testsuite.rs`.
- On the 36 files of the repository whose verdict changes, every one is a `tests.rs` under `src/` or `looks/`.
- The comment says what the code does.
- The whole file `python -m pytest tools/tests/test_land.py` on this PC: **135 passed**, 0 failed, 0 skipped, 33 min in one process.
- Not blocking: the test holds one look-alike (`src/foo_testsuite.rs`), which the old pattern refused too. A lost `$` or `(^|/)` would pass it. Add `src/contests.rs` and `src/tests.rs.md` to the refused names.

## 2. The exchange's ban

Counted again by own code. The hours come from the text of the 376 stored notices; the contracts from the tick store: those whose tape ends before 18 December. Twelve end there, LYNUSDT is out, the other eleven are the critic's eleven. No contract is missing.

| | paragraph | mine |
|---|---|---|
| blows of 5 % under the ban | 176 of 3 970 | 176 of 3 970 |
| of them in the last 30 minutes | (critic) 76 | 76 |
| lots of the four grids, cell 3404, fine step | 0 of 1 625 | 0 of 1 625 (409 / 407 / 405 / 404); no order arrives there, no lot is held into it |

- **The rule is told truly.** The notices say «not allowed to open new non-reduce only orders» from a named minute; closing stays allowed.
- **It does not say that the engine lacks it.** `src/wickentry` holds no word of a delisting, a settlement or a ban. «No order is sent» reads as done.
- **«No number above moves» is wrong.** It holds for the fine-step book. «Every contract 1 262 $ (252 %), drawdown 143 $» stands above it, and rows 2, 7, 9 and 13 lean on every contract. By the one-clock lots (`/data/tk1125/reject/read/walk.tsv`, cell 3404, one deposit of 500 $; my walk gives the page's 1 142 trades) **32.5 trades a grid stand under the ban**: BOB, EPIC, GUA, MITO, PNUT, PTB, PUMPBTC. In $ they are small, about -8 a grid. That is a size and not a number for the page: my sum is 1 449 $ and not 1 262, the page's exit prices are others. The drawdown was not read again. The old book `site-whole` (cell 504) has 21 of 1 460.
- **The source.** § 5 of the critic's record holds the counts alone. What a second reader needs, contracts, hours and files, is `kb/task/TK-1127/notice-trade-critic/ban.rs` with `ban.txt`; the paragraph should name it.

## 3. The stick's end at a mark row

- **The wobble is told exactly.** The seen number was made by `v1b.rs`: 57 moves of 1 s, from - 60 to - 3 s. Built and run again, with `v4.rs al`: its output equals the kept `e_al.txt` byte for byte, 62.5 against 57.2, +5.3 [+3.9; +6.6]. `looks/src/` has no wobble; the number is the verifier's, as the row says.
- **A trap beside it:** the same folder holds a later `v1c.rs`, 60 moves from - 63 to - 3 s, which writes the same file name. It gives 57.1 and +5.4 [+3.9; +6.7]. The rows with the wobble (`rows561b.tsv`) were not kept.
- **From the row's own words,** by a new script: 62.5 against 57.2, +5.3 on 24 071 rows. The tenths, the fifths by rank over all rows and the weights are told well enough.
- **What a stranger would have to ask:**

| the row does not say | if guessed otherwise |
|---|---|
| how far back the furthest print is looked for (60 s, up to + 200 ms) | 30 s: 57.8 / 52.5; 10 s: 52.1 / 46.3, +5.8 |
| where the distance is measured from (the last print at + 200 ms, % of it) | not tried |
| a row without a print in the stretch of S is left out (468 of 24 539) | taken as S = 0: 62.7 / 57.1, +5.6 |

  The first stands in `stick-end-turned.md` («Choices the page left open»), not in the row and not on H-561's page.
- «Rows and resets as `rec.rs`»: `rec.rs` also cuts the last 30 minutes before a settlement, the seen number does not. 11 rows of 24 071, the result is the same.
- The code lies on srv alone, outside git, with the open half's days written in it.

## Texts ready to put in

1. **`spec-v8-draft.md`, the whole paragraph:**
   «**A coin under the exchange's ban (25.12, the exchange's own rule, not a filter of ours; for the robot, NOT in the engine yet).** The robot sends no order that opens a position on a contract whose new positions the exchange has forbidden: from the time its notice names, and in the last 30 minutes before a settlement at delisting. Closing stays allowed. The engine does not know this rule. 176 of the 3 970 blows of 5 % stand there, 76 of them in the last 30 minutes; 0 of the 1 625 lots of the fine-step book on the four grids, so no number of that book moves. The numbers of **every contract** hold 32.5 such trades of 1 142 a grid (verifier) and were not read again without them. Contracts and hours: `kb/task/TK-1127/notice-trade-critic/ban.rs`, counts `ban.txt`, the critic's record of 25.12 (`tk1127-critic-2026-12-25-notice-trade.md`) § 5. A new count on blows drops them first.»
2. **`new-days-freeze.md`, after «turned = S under 0.3 %»:** «; a row without a print in that stretch is left out (468 of 24 539). The furthest print = the furthest trade price in the row's way from - 60 s to + 200 ms; its distance is taken from the last print at + 200 ms, in % of that print.»
3. **The same row, in place of «the code that gave the seen numbers lies on srv in …»:** «the price at a second = the last print at or before it; the code that gave the seen numbers: `v1b.rs` (rows and wobble; not `v1c.rs`, its 60 s begin at - 63) and `v4.rs al` (cells and band), srv `/data/tk1125/mark-fade/verify/h561/`».
4. Not blocking: bring `v1b.rs` and `v4.rs` into git beside the note (6 KB each); the two look-alikes of § 1.

## CI, merge, kb

GC and Quality: success on the head, read. Merge with origin/master 6540472ee: clean. `kb.py check`: 0 errors.

My scripts and the rows with the wobble: srv `/data/tk1125/cards25-verify/`.
