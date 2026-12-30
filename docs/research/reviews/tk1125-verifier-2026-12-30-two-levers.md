# TK-1125 verifier: two levers on C that did not pay (H-644, H-643), 30.12

**RETURN t3/tk1125-two-levers bfc66a16e419eb9576ff989d7684b77827ec1785.** «C stays» stands for both levers. H-643 can land as it is. H-644's reason and its ceiling are false: the page does not see 46 | 38 % of the sticks' stops. Repair = text and numbers in the page, the card and L-1225.

Scope vs owner words: «выясни как удвоить прибыль без просадки или с малой просадкой», «ну давай ещзе поищешь взлом для сокращения риска» -> one lever for $, one for the fall. No code in the diff.
Speed first: my own replay on two stored tables and the archived lots (box, 138 MB), 0.4 s a run on the PC; nothing run on srv.
All: 4 ms, judged at the send, February - July | 1 October - 18 December 2026, lots a grid.

## H-644: the count of fired stops (the cause)

The page infers a stop from the lot's table: the limit rested, or the sale at once lost 0.75 % or more. The engine's own exit reason (`fills.tsv`, `how` = 4) and trigger (`mx_stop_gap_ms`) are in `tk1125-double-set-lots.tar.zst`. My replay by the page's rule gives C, C3, C4 and C5 as printed; then with the engine's word:

| | page's rule | engine's word |
|---|---|---|
| sticks stopped | 501 \| 209 | **927.5 \| 336.25** (the same as `stick-wait.md` on this branch) |
| version 4 refused while the holding stick's stop had fired | 25 \| 20 (mine 24 \| 20) | **69 \| 35** of 292 \| 112 |
| C3, $ against C | -0.2 \| +1.0 % | -0.1 \| +0.9 % |
| C4 | +0.1 \| +4.5 % | **+1.5 \| +7.4 %** |
| C5 | +0.4 \| +4.5 % | **+2.3 \| +11.0 %** |
| largest fall, C3 - C5 (C 7.17 \| 5.88) | 7.61 \| 5.80 - 5.93 | 7.61 \| 5.80 |

- The unseen stops are those where the price came back during the flight: half of them were sold at a gain.
- **The word holds:** on February - July no row reaches the 5 % asked. Counting every other exit of a stick as a fired stop too changes nothing (+2.3 % at most).
- **False on the page:** «only 25 | 20 lots»; C4 and C5 lacking the 5 % «on both ranges» (they pass it on October - December). In the card: «+ 0.4 | + 4.5 % $ at most». L-1225 has the same count.
- **To do:** put the right column beside the page's, name February - July as the range that fails, correct the card and add an amendment to L-1225. No new run is needed for the word; bad case, stresses and other roads by the engine's word are not counted.

## H-643: the wait (stands)

- The lots walked are exactly the sticks whose limit rested: 1 568 | 703 in four grids, all stops by the engine; no version 4 lot among them. Later sales fall on the walk's ms in 402 of 402.
- My rebuild: 0 ms 7 658.6 | 1 302.4 $, equal; 20 ms 8 068 | 1 686 against 8 101 | 1 702. I price a partly filled limit as unfilled, so mine is lower; the fall is 7.15 | 5.88 against 7.09 | 5.88.
- By the rule: the bad case on October - December is deeper (5.92 against 5.88), nothing is 0.5 point smaller, both stresses on February - July are under C. Not better: right.

## The rest

- Rules before numbers (CI push times, UTC): H-644 16:09, numbers 16:34; H-643 16:51, numbers 18:01. No line of either rule changed since.
- Pages against their tsv by script: `stop-frees.md` 686 of 686, `stick-wait.md` 118 of 118. The refusal table of H-644 has no stored file.
- Both tags are on origin at 0d645f513 and 26d91c138, hold the code, rows and glue the pages name, and carry the same tables. `kb.py check`: 0 errors.

**Not checked:** the 3 / 6 / 8 ms and as-in-life rows by my replay; the «0.75 | 1 lot not walked» and the 22 896 / 66 792 equal sales (no stored log).
