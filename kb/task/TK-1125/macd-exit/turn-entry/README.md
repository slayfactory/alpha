# TK-1125: entry on the turn after the blow (exploratory scan, no verdict)

Owner words: «а что если макди привязать к импульсу и смену тренда как заход» · «ну или мену динамики роста свечи» · «короче покрути по всякому необязательно заходить прям на сведующей свече где все уже кончилось можно на этой заходить когда откат пошел».

Data: the 2 077 blows a phase (8 308 over 4 phases) on which the ladder of the stored book was filled, Oct 1 - Dec 18 2026. One taker order of 500 $ a blow, $ = sum of 4 phases / 4, cost 7 bps + 2 ticks a side pair (mean 13.5 bps). For scale: ladder under rule P +2 278 $, +9.3 bps a lot, 4 911 lots.

| entry | exit | stop | bps | $ a phase [3-day block band] | Oct / Nov / Dec | long / short | MPP / MPU, bps |
|---|---|---|---|---|---|---|---|
| MACD 1/67/28 on 0.05 s, first weaker bar | 12/104/42 | 0.1 % at once | -10.0 | -1 036 [-1 497..-605] | -231 -519 -287 | -321 / -715 | 78 / -68 |
| pullback 10 % of the blow, by ticks, order 100 ms later | 12/104/42 | 0.1 % at once | -4.8 | -497 [-1 003..-14] | -7 -309 -181 | -125 / -372 | 87 / -66 |
| same | 12/104/42 | the book's: 0.1 %, live after 10 s | +8.8 | +916 [+280..+1 588] | +613 +92 +212 | +478 / +438 | 121 / -122 |
| same | 6/52/21 | the book's | +1.4 | +144 [-419..+738] | +25 -120 +240 | +187 / -42 | 96 / -100 |
| same | 24/208/84 | the book's | +10.7 | +1 108 [+213..+2 097] | +1 023 +117 -33 | +691 / +417 | 151 / -139 |
| same | 12/104/42 | none (control) | +10.0 | +1 034 [+333..+1 726] | +727 +108 +198 | +480 / +554 | 121 / -128 |

Known limits: picked out of many cells (13 triggers x 4 latencies x 4 exits x 10 stops looked at); blows with 6+ ladder fills lose (-272 $); worst 1 % of trades -792 bps; the 0 ms rows of `tik.out` leave on a stale bar and are not to be used; the stop is live 10 s after the FIRST LADDER FILL, not after this entry; MACDs slower than 12/104/42 have a 30-s warm-up only.

Run order: `g50.py` (grid) -> `imp.py`, `tik.py` -> `late.py`, `stops.py` (srv `/data/tk1125/top-loss/`).
