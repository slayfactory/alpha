# TK-1129 verifier: the stop further out and the repaired base, second reading (2.01.2027)

RETURN t3/tk1129-maker-exit f9947dddcc66332ae36e493dfb95ca03c09d0e81 - one clock in the code moves the year's base; two gaps in tests and text. H-662's answer (rule not met) stands.

## Repairs
1. **The stop stands from +12 ms, not +9, on the exact 11 ms pass.** `late.rs:284,392` add `STAND_MS` to `e.send`, and that pass stamps its send 3 ms after the signal (`anchor.rs:43` corrects it, `late.rs` does not). 42 lots a year, in version 4 and in C, change their exit. Dealt again with the signal's clock (fall % / R:R / $): **version 4 11.66 / 1.75 / 2904 -> 13.83 / 1.74 / 2842**, February - July 13.83 / 1.73 / 2170, October - 18 December 10.29 / 1.55 / 211; **C 10.84 / 1.70 / 5879 -> 10.92 / 1.68 / 5802**. My deal of the unchanged tables gives the page's 2903.6 | 5878.8. C half, the 0.25 % and 1 % cells were not dealt; the 0.5 % lots do not change (February - June). Replace the base on `stop-further.md`, in the card, in the three pointers, L-1246 and H-662.
2. **The silent line is silent only for our own sale of a touch.** Where the exchange's stop limit did not fill, `stop_at` (`late.rs:244`) still sells the rest by our market order after 100 ms. That is 80 lots a year at the level (-460 $), 67 at 0.5 % with 10 s. With the rest silent too, version 4, 10 s: lots under -20 $ 11 -> 15 at the level, 15 -> 18 at 0.5 %; C 17 -> 22 and 19 -> 24; the worst of these lots -21 -> -49 $. With repair 1 the level's worst lot at 10 s is -63 $, not -43, the same as at 0.5 %: the page's gap between the two goes. Count it or name it. «The $ rise with silence» is false for no stop at 10 s (3484 -> 3072).
3. **Tests.** One line broken at a time: 8 of 13 go red (the bounce paid, the flag lost, the anchor's two marks, silence lost, the far stop after our own sale, the gap's two splits). Green on a wrong rule: the stop stands from 0 or from 60 ms; a far stop is not refused when the price is already through it; the far distance halved; the anchor on `ctl-lim-c`, last round's own error. Add a tape for each, one of them with a send stamped 3 ms late.
4. **Old rows without a mark.** `live-door.md:9-10` (the page's answer: «the year stays 4 615 $ | 8 334 $») and `:63`. On the same bounce and not in the brief: `late-exits.md:3` (5 540 | 5 517 $) and `TK-1129.md:34` (5 537 against 5 065 $, the sign is now the other way).
5. Comments with the old anchor: `exit-gap.sh:3-4,39`, `money.rs:395`. `maker-exit.md` «Next: split the engine's difference» is done.

## What holds
- Asked before, in: anchor on `ctl-walk-c`, the 1 % skip gone; the stop on the exchange pays its level, never the print behind it; names «by 9A»; stops split limit against limit; `maker-exit.md`, `exit-gap.md` (all seven cells), `money-by-ms.md`, `queue-exact.md`, `live-door.md:101`.
- No look ahead: every sale starts after the touch; the far stop is compared with our own sale by event time; the deal reads `limit`, so the marks in `market.t` cannot reach the money.
- Tables: all cells of the year, both spans and 6 ms equal `rows.tsv`; months of four arms add up to the year and its lots; the gap page equals `sum.tsv`, its parts add up to 0.2 $. Worst lots and counts repeat by my own anchor over rebuilt tables (25 447 sends, -23.5 | -17.9 | -21.6 bps).
- PS-1583 registered 13:16, the run began 13:23 (+04). L-1246 says what the page says. CI of this head green: GC 53281941431, Quality 53281941603. `kb.py check` 0 errors; `chron.py check` 6 errors, none of this branch.

## Not checked
The live BANUSDT lot and the «295 lots | -136 $» against the critic have no stored row. Whether a stop limit at the level pays the maker's fee is the critic's. Scripts and rows: srv `/root/tk1129-verify-sf` (`few.sh`, `cmpfew.py`, `swap.sh`, `dead.py`).

Scope vs owner words: «меня интересует всегда просадка и риск ревард» - the fall is the number repair 1 moves; nothing beyond the question is built.
Speed first: no year re-run; the month tables another unit rebuilt with the same binary, the affected coins only (1 - 37 a month), two threads, 2 - 134 s a month.
