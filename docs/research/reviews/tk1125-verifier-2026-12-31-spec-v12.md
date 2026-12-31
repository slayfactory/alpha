# TK-1125 verifier: spec v12 and the launch page beside it (`t3/tk1125-spec-v12` @ da23cb47e)

**LAND with the repairs of this commit (texts only).** The critic's 14 sentences and the second engine's eight are in the page, every number equal to its record. One line of substance was wrong, in `launch.md`, and is repaired: it dropped the 6 / 52 / 21 life altogether.

Read: `git diff master...da23cb47e` for `spec.md`, `launch.md`, the card and the pointers; both records of 31.12; `flight_fill`, `limit_sale`, `resting_sale`, `quals`. CI on da23cb47e: GC and Quality success. No Rust source in the diff (two `.rs.txt` records). Nothing was run; the critic's replay figures were compared with its table, not counted again.

## 1. The sentences

| what | found | done |
|---|---|---|
| **the life before the send** | `launch.md` said twice that the order life 6 / 52 / 21 drops out. The critic replaced it only after the send; before it, it still ends the wait for the bounce (12.1; `blow.rs:1220` breaks with or without an order sent) | both lines, row 5 of the table and 16A.9 say so |
| fills between the end of 12.1 and 1 s | the critic's replay reads stored lots and cannot add them | 16A.9: not counted |
| the take | 10.2 sends it at the news of the fill, 16A.10 when the entry has ended; 10.2 did not say so | pointer in 10.2; up to 1 s later on a part fill, not counted |
| one lot a coin and side | 7.2 allows ten, no pointer | pointer to 16A.6 |
| labels lost | «all seen», «arithmetic» (385 $), «old refusal rule» (12 and 16 ms), the brake's quarter (26, 32, 1, 0 lots), coins rounded down | put back |
| header | «version 4's text is v10's» | «with the second engine's eight sentences» |

The other differences from sections 1 - 14 are named in 16A or by a pointer (1.2, 5.2, 6.5, 9.4, 12.3, 13.1).

## 2. Dead links

None. Outside `docs/archive/` and the records `spec-v10` stands twice: a branch name (`TK-1125.md`) and a list of old file names (`TK-1128/used.md`).

## 3. Which way the stop's price is rounded

**Towards our fill price: up when a long is closed, down when a short is. The trigger stays the unrounded level.**

- **Why:** the engine's limit stands at the unrounded level and fills on a print at least a whole step past it (`quals`: print - level >= step). Prints lie on the grid, so these are exactly the prints past an order rounded towards the fill. Its price is never worse than the level charged.
- **The other way** (away, looser): fills one step earlier, sells one step worse. A different order from the one that was counted.
- **$:** a step of a list coin is under 0.01 % of the price, so at most 0.04 $ on the largest lot, 385 $ (arithmetic; where `tickSize` is the list's step, it differs in 31 and 23 % of the lots). Still coins and the change in fills: not counted.

## Not checked

- The critic's replay of the rows without the second send and with 1 s for all: still one reader.
- A part fill worth under 5 $: whether the exchange takes its closing order in hedge mode is not known (`launch.md` §3); the drill (a2) asks it.
- Section «C» beyond the changed row; `launch.md` beyond the changed lines and what 16A touches.

Scope vs owner words: «Сначала проверь спеку стратегии финальной.» · «Ну доделывай хули» - the four items of the brief, no threshold, size or coin moved.
Speed first: n/a - reading only, nothing ran.
