# TK-1125: entry on the turn after the blow (exploratory scan, no verdict)

Owner words: «а что если макди привязать к импульсу и смену тренда как заход» · «ну или мену динамики роста свечи» · «короче покрути по всякому необязательно заходить прям на сведующей свече где все уже кончилось можно на этой заходить когда откат пошел».

Data: the 2 077 blows a phase (8 308 over 4 phases) on which the ladder of the stored book was filled (cell 4034, free re-entry; on the blows of cell 4000 the main row below gives +440 $), Oct 1 - Dec 18 2026. One taker order of 500 $ a blow, $ = sum of 4 phases / 4, cost 7 bps + twice the ladder's measured exit slip (mean 13.5 bps; with own-side prints only the main row gives +817 $). For scale: ladder under rule P +2 278 $, +9.3 bps a lot, 4 911 lots.

| entry | exit | stop | bps | $ a phase [3-day block band] | Oct / Nov / Dec | long / short | MPP / MPU, bps |
|---|---|---|---|---|---|---|---|
| MACD 1/67/28 on 0.05 s, first weaker bar | 12/104/42 | 0.1 % at once | -10.0 | -1 036 [-1 497..-605] | -231 -519 -287 | -321 / -715 | 78 / -68 |
| market order about 100 ms after the first ladder fill (trigger «10 % of the blow back», which fires within 5 ms on 88 % of the blows) | 12/104/42 | 0.1 % at once | -4.8 | -497 [-1 003..-14] | -7 -309 -181 | -125 / -372 | 87 / -66 |
| same | 12/104/42 | the book's: 0.1 %, live after 10 s | +8.8 | +916 [+280..+1 588] | +613 +92 +212 | +478 / +438 | 121 / -122 |
| same | 6/52/21 | the book's | +1.4 | +144 [-419..+738] | +25 -120 +240 | +187 / -42 | 96 / -100 |
| same | 24/208/84 | the book's | +10.7 | +1 108 [+213..+2 097] | +1 023 +117 -33 | +691 / +417 | 151 / -139 |
| same | 12/104/42 | none (control) | +10.0 | +1 034 [+333..+1 726] | +727 +108 +198 | +480 / +554 | 121 / -128 |

## Corrected by the critic (`docs/research/reviews/tk1125-critic-2026-12-22-turn-entry.md`)

- The main row (+916 $) is NOT an entry on a pullback: without any trigger +698 $, with 200 ms of latency +316 $. It is not a proposal (В-363 item 1): trades that went deeper than 1 % against us and came back give +1 712 $. The stop awake at once -497 $, 1 s -279, 3 s +126, 5 s +397, 7 s +707, 10 s +916, never +1 034.
- It is mostly the ladder's trade again: correlation by blow 0.54 (cell 4000), 0.71 (4005); $ per 1 000 $ traded 0.44 against 0.49 / 1.17.

A real pullback (`real.py`, exit 12/104/42, order 100 ms after the trigger, stop 0.1 % beyond the extreme awake N s after this entry), $ a phase:

| trigger | events | at once | 1 s | 3 s | 10 s |
|---|---|---|---|---|---|
| rebound 50 bps | 2 066 | -395 | -95 | +267 [-354..+881] | +1 012 |
| rebound 100 bps | 1 942 | -303 | +6 | +414 [-197..+1 024] | +1 028 |
| 30 % of the blow back | 2 063 | -484 | -164 | +148 [-455..+739] | +922 |
| no new extreme for 250 ms | 2 077 | -1 098 | -1 045 | -559 | +157 |

Known limits: picked out of many cells (13 triggers x 4 latencies x 4 exits x 10 stops looked at); blows with 6+ ladder fills lose (-272 $); worst 1 % of trades -792 bps; the 0 ms rows of `tik.out` leave on a stale bar and are not to be used; the stop is live 10 s after the FIRST LADDER FILL, not after this entry; MACDs slower than 12/104/42 have a 30-s warm-up only.

Run order: `g50.py` (grid) -> `imp.py`, `tik.py` -> `late.py`, `stops.py`, `real.py`. All of them are Python passes against В-339, out of this branch: git tag `archive/tk1125-python-scans-20261222`, srv `/data/tk1125/top-loss/`; the prints stay here.
