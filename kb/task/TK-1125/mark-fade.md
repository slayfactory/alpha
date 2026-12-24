# TK-1125 / H-548: against the mark's wave, the closed half once

Owner, 24.12.2026: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование». Page: `mark-fade-draft.md` (PS-1555). The closed half was read once, 24.12 21:12 UTC, and once more 24.12 22:16 UTC for the mended zero only, the lots unchanged.

## Result (closed half; % a lot; measured on others' prints, a model of our fill)

| rule | word | mean [95 %] | lots |
|---|---|---|---|
| 1, the lot against the wave, after 0.07 | **not decidable, sees 0.35 %** | **+0.156 [-0.107; +0.387]** | 4 013 |
| 1, less its zero (the row against a quiet second) | above 0 | +0.257 [+0.042; +0.462] | 4 013 |
| 2, «the push is the row's and is given back», less its zero, no fee | **not decidable, sees 0.09 %** | **+0.033 [-0.029; +0.102]** | 15 900 |

The first reading of 24.12 took its quiet seconds only from 45 s round a row of 1 % and from inside 5 % blows, a choice made with hindsight: +0.135 [+0.068; +0.210] for rule 2 and +0.409 for rule 1. The verifier found it (`docs/research/reviews/tk1125-verifier-2026-12-25-mark-fade.md`, his count +0.033 [-0.030; +0.106] and +0.257). Mended 25.12: every quiet second of the half; the lots are byte-equal to the first run (37 932 rows, every column but the zero's).

- Rule 1: the page's word is «not decidable», not «no»: the mean after fees is above 0, its band crosses 0 (p 0.26; the largest p of the six bands is 0.40). Against a quiet second the lot is +0.26 better.
- Without the largest coin +0.142 [-0.164; +0.383], without the largest day +0.133 [-0.127; +0.376]. Open half: +0.350 [+0.269; +0.454].
- Rule 2 is a fact about the mechanics, not money: before fees the same lots make +0.039 [-0.051; +0.127].
- The blind model said the closed half would see 0.14 %; its band is 2.5 times wider (0.35 %).

## Rule 1 and 2 by the way of our lot and by the price step (closed / open)

| | closed, after fees | closed, less zero | open, after fees |
|---|---|---|---|
| rule 1, buy | +0.124 [-0.155; +0.456] | +0.220 | +0.317 |
| rule 1, sell | +0.195 [-0.040; +0.399] | +0.303 | +0.388 |
| rule 1, step under 0.01 % | **+0.438 [+0.284; +0.592]** (1 294) | +0.522 | +0.551 |
| rule 1, the rest | +0.022 [-0.264; +0.347] (2 719) | +0.131 | +0.231 |
| rule 2, step under 0.01 % (gross / less zero) | +0.145 | +0.110 | +0.232 gross |
| rule 2, the rest | -0.001 | +0.004 | +0.088 gross |

The step is the day before's, by the live rule (`blowlist::grid_step`), against the price of our way in. The fine-step row is a row without a word: it was not a frozen rule, and it is a candidate for new days only. 190 of the 193 lots of the minute 4.12 22:47 are coins of the rest; without it (seen after the read) the rest makes +0.143 [-0.043; +0.362].

## Rows without a word (rule 1, all lots, after 0.07; full table with buy / sell / step: `mark-fade/read.txt`)

| row | open | closed |
|---|---|---|
| in at + 300 / 500 / 750 ms | +0.316 / +0.220 / +0.192 | +0.120 / +0.038 / +0.027 |
| out at + 1 / 5 / 30 / 60 s | +0.128 / +0.282 / +0.334 / +0.334 | +0.017 / +0.091 / +0.232 / +0.368 |
| push 0.3 - 0.5 / 0.5 - 1 / 1 % and more | +0.206 / +0.383 / +0.620 | +0.123 / +0.233 / +0.083 |
| row 1 - 2 / 2 + not cap / cap | +0.286 / +0.635 / +0.400 | +0.183 / +0.330 / -0.379 |
| 1 000 $ / 2 000 $ | +0.347 / +0.336 | +0.155 / +0.157 |
| October / November / December | +0.361 / +0.394 / +0.278 | +0.347 / +0.365 / **-0.238** |
| one vote a coin-day | +0.450 | +0.165 [-0.012; +0.373] |
| coins the open half did not have | - | +0.267 [+0.025; +0.531] (321) |
| a live lot of the same side there by our way in | +0.656 (316) | -0.061 [-0.748; +0.765] (344) |
| a live lot only after our way in (hindsight) | -2.443 (95) | -4.359 (103) |
| no live lot beside (hindsight: none within 10 s after either) | +0.401 | +0.308 [+0.142; +0.465] |
| a 2.5 % blow over within the hour before | +0.364 | +0.304 [+0.140; +0.459] (2 790) |
| inside a blow by the list (known after), none before | +0.402 | -0.317 [-0.884; +0.390] (896) |
| no blow within an hour either side | +0.258 | +0.264 [+0.114; +0.402] (184) |
| the zero itself (quiet seconds, after 0.07) | +0.011 | -0.103 |

Blocks of 3 days: open 14 of 14 above zero; closed 12 of 13 above zero, **block 22 (3 - 5 December) -0.495 [-0.991; -0.133] on 919 lots**.

## Beside (rule 1, closed / open; 500 $ a lot, a model)

| | open | closed |
|---|---|---|
| lots a day | 94 | 103 |
| ms until 500 $ are there, in / out, median | 37 / 111 | 42 / 122 |
| MAE % 10 / 50 / 90 of 100, worst | 0.13 / 0.82 / 3.80, 27.6 | 0.15 / 0.95 / 4.44, 37.0 |
| MFE % 10 / 50 / 90 of 100 | 0.34 / 1.34 / 3.52 | 0.36 / 1.36 / 3.77 |
| worst lot | -26.0 % | -36.0 % |
| worst day, summed over lots | -16.4 % (16.10) | **-282.5 % (4.12)** |
| open at once, most (coins) | 29 (29) | **71 (71)** |
| $ one lot of 500 $ at a time: total / furthest fall | +5 973 / 309 | +4 569 / **894** |
| $ every lot: total / furthest fall | +6 588 / 348 | +3 134 / 2 436 |

No stop is in it. A fall of 894 $ from the peak is more than the 500 $ deposit: begun on 4 December, the form loses the deposit; begun earlier, it gives back what it had made.

## What stands against it

- The mean clears the two fees (+0.156 after them), its band does not. The loss of 4 and 5 December (845 lots, -441 %) is two events: the minute 4.12 22:47 UTC (193 lots in 122 coins, -309 %) and BULLAUSDT 5.12 05:59 - 06:02 (14 lots, -132 %). Real prints, equal to the exchange's candles.
- Late costs 0.12 - 0.13 by + 500 ms: +0.038 [-0.195; +0.245] closed, +0.220 [+0.153; +0.302] open.
- The rows that pay on the closed half (fine step, a blow over within the hour, out at 60 s) were seen after the read; each needs new days.

## The push of the row, recounted with every quiet second (open half; % less its quiet twins)

The critic's anatomy numbers rest on the same reader's quiet seconds. His `ext` and `ana` rerun reproduce +0.270 and +0.010; the recount (`mark-fade/anatomy-zero/`, outputs `ana.txt`, `zero.txt`) keeps his treated rows and changes only the pool: every quiet second of the half (25 315 684), matched on the five things every second has (speed 1 s / 250 / 100 ms, gap, $ of the last second).

| rows | pool of quiet seconds | + 250 ms | + 1 s | + 5 s | step + 250 ms to + 5 s | raw path + 250 ms / + 5 s |
|---|---|---|---|---|---|---|
| 1 % and more in a blow, 6 403 | his: of blow windows, seven things | +0.270 [+0.209; +0.344] | +0.175 | +0.010 [-0.069; +0.099] | -0.260 [-0.344; -0.172] | +0.261 / +0.087 |
| | his pool, five things | +0.256 [+0.195; +0.329] | +0.152 | -0.009 [-0.085; +0.076] | -0.266 [-0.348; -0.177] | |
| | every quiet second | +0.265 [+0.207; +0.336] | +0.171 | +0.087 [+0.016; +0.166] | -0.178 [-0.257; -0.097] | |
| outside blows, 1 - 2.9 %, 16 987 | his: within 45 s of a big row | +0.116 [+0.095; +0.140] | +0.047 | -0.081 [-0.105; -0.060] | -0.198 [-0.224; -0.167] | +0.120 / -0.015 |
| | every quiet second | +0.122 [+0.101; +0.147] | +0.064 | -0.013 [-0.033; +0.007] | -0.135 [-0.161; -0.107] | |

- **The push at + 250 ms stands** in blows and outside them.
- **Outside blows the hindsight was in his control:** the move past the start at + 5 s (-0.081) is gone with every quiet second; the push is given back to where it began, not beyond. The step back is -0.135, not -0.198.
- **In blows his pool already held every quiet second of the blow windows** (no 45 s choice there). Against any quiet second +0.087 is left at + 5 s: it is the blow's own drift (quiet seconds inside blows go +0.097 the row's way in 5 s), not the row's. «Given back whole in 5 s» holds against the blow's own quiet seconds only.

## How it was read

- Open half first: the lots equal the critic's one by one, **3 774 of 3 774 (rule 1) and 14 223 of 14 223 (rule 2), none differs**, the same means and bands (`mark-fade/open.txt`); his `ext` rerun on the refetched store gives the same 219 361 records and a byte-equal `against.txt`, so the 20 gate days missing from the first store change no lot of his.
- His 500 $ went in at + 254 and out at + 10 004; the page says + 250 and + 10 000, and the word uses the page (open +0.350 against his +0.348; closed +0.156 against +0.153).
- The word compares the lot and the zero by the same 500 $ fill (the critic's zero was the first print; the fill's choice does not turn the word).
- Blind count before the read: `mark-fade/blind.txt`. Lots without 500 $ in or out: 14 open, 21 closed, left out of the mean; they hold their coin.
- The verifier's six silent places (amendment to PS-1555, 24.12) were already the code's: no print in the second before or the day's first 11 s skipped and counted (698 open, 196 closed rows of 1 % and more); one lot a coin by the rows that pass both conditions; page's fill times; zero of any coin of the half, both ways; rule 2's zero without the push.
- Cut on the way, open / closed: rows reset by a gap 6 658 / 5 729, by a mark over 15 % off the index 157 183 / 196 047; rows of 1 % and more 24 634 / 28 687, of them in the last half hour before a delisting 75 / 90. Mark rows in 11 435 / 11 598 coin-hours: hours without them are not seen.
- Three lots of the closed half by hand from the tape, own Python reading, to the digit (`mark-fade/hand.txt`): BREVUSDT 11.12 -1.452 %, AIOTUSDT 8.11 +0.408 %, WLFIUSDT 6.11 +1.967 %.

## Not checked

- Our own 500 $ on the book: read since, `mark-fade-book.md`. How late the row and the prints reach us; a stop, a way out without a clock, the size (page of the traded form).
- Hours outside the store; whether it lasts (both halves are one autumn).
- No critic on this reading. The verifier read `t3/tk1125-mark-fade` and returned the zero and the live-lot split (mended here); the mended run is verified 25.12.
- The push's recount: no band for the difference of two pools; verified 25.12, the push at + 5 s by two smaller draws +0.066 and +0.080.

## Run

`alpha-look mark-fade --stage open | blind | read` (`looks/src/markevent/fade.rs`, `fade/`), glue `tools/p42/tk1125/mark-fade.sh`; reference lots `mark-fade-ref.sh`; the three lots `mark-fade-hand.py`. srv: `/data/tk1125/mark-fade/` (`out/lots.tsv`: every lot of both rules). The read: 82 s, 252 540 rows' records, 6 threads.
