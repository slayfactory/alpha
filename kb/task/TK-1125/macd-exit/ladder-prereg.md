# TK-1125: depth and density of the ladder under the MACD exit - pre-registration (22.12.2026)

Critic: FIX, 10 items (`docs/research/reviews/tk1125-critic-2026-12-22-ladder-prereg.md`), all applied here with the critic's text; group (f) is added after it.
Owner words. «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA» · «а я правильно понимаю что вся прибыль сидит в сетке до 5 лимиток? а дальше просто лавинообразная хуйня в ад?» · «в общем то как то нам нужно убрать сделки типа этой ake 28 числа и power» · «тут надо конкретно разобраться как убрать лавины» · «500 одна лимитка».

## 1. Thesis
The avalanche fills the whole standing ladder at once (AKE 28 Nov: 10 limits in 24 ms; POWER 12 Dec: 10 limits in 1 ms), so nothing can be decided between the fills; only the standing ladder decides. A first rung further from the centre (the floor, `ls`) skips ordinary noise; a denser ladder with the same reach puts more of the money near the bottom of the blow. On these days the direction is known from run M-MACD; the question is whether it survives rule P, the new-impulse re-entry and the volume cap.
Against: the net per 1 000 $ traded does not rise.

## 2. Seen (all on these days)
- Run M-MACD (PS-1443, L-1068, L-1070) already ran 84 ladders under four MACD exits on these days. Under MACD-only 2/39/15 with LYNUSDT out 80 of 80 geometric ladders made more than the ladder of our base, 56 with the band widened for 80 looks; no single one is separable from the best. New here: rule P 6/52/21, re-entry on a new impulse, the volume cap.
- Book 4030, $ a phase: 1 - 5 fills +4 532 (1 666 positions), 6+ -2 288 (55); inside 6+ fills 1 - 5 give -2 371, the later ones +84; a cap of 5 fills gives 2 161 against 2 245. At the same depth beyond the first fill a lot of a 6+ position loses no more than a lot of a 3 - 5 position: 6+ is a mark of a deep blow, known afterwards.
- No feature known at the first fill separates 6+ (best AUC 0.60, none in November).
- The ranges of `ls` and `lr` come from runs K, L, M and M-MACD on the same three months (family above 51 000 trials).

## 3. Cells
Rung i = multiple x unit beyond the 120-s extreme; `lr` replaces the stored list by `LAD_WIDE[lk]` x `ls` x `lr`^i. `lk` 2. (a) stored list, `ln` 10, `ls` 0.25 (= stored 4030, cap 10, gate lot for lot) / 0.35 / 0.45 / 0.6; (b) the same four `ls` x `lr` 1.2 with `ln` 16, 1.3 with 13, 1.5 with 9 (reach held near the stored one); (c) stored list `ls` 0.25 with the floor 3.0 and 3.5 % instead of 2.5; (d) bridges to M-MACD, `lk` 1: `ls` 0.6, `ln` 11, `lr` 1.2 and `ls` 0.7, `ln` 15, `lr` 1.1; (e) the base without the cap; (f) exit 12/104/42 alone with the base ladder, the floor 3.5 % and the bridge `ls` 0.7 / `lr` 1.1. All cells but the gate run without the same-side cap and are compared with (e). 24 cells, 4 phases; `tools/p42/tk1125/ladder_cells.py`, existing binary.

## 4. Reading, written before the run (`tools/p42/tk1125/ladder_read.py`)
- Per cell: positions, fills, $ a phase, months, long / short, phases, net per 1 000 $ traded, largest drawdown, peak open $ (printed only), MPP / MPU of the position in $ (mean, worst 1 %), positions of -100 $ and worse (count, sum, worst), gain and loss apart.
- Fills table 1 - 2 / 3 - 4 / 5 / 6+: printed, decides nothing. Blow table: a blow = fills of one coin and side less than 60 s apart over all cells and phases; depth = from the live centre at its first fill to the furthest price seen in any cell; classes to 4 / 4 - 8 / 8 - 12 / over 12 %; the same blow has the same class in every cell. A table seen afterwards, not a rule.
- The two trades he named (AKE 28 Nov, POWER 12 Dec): fills and $ in every cell and phase. Label only.
- Against (e): difference in $ a phase and in net $ per 1 000 $ traded, band 2.5 - 97.5 % over 3-day blocks with all phases inside.
- One label a cell, in this order. «Repeats the known direction»: both bands above 0, widened for 22 looks (the cells without the gate and (e)) (max statistic), and every existing one-step neighbour on `ls` and on `lr` has the same sign; a cell at the end of an axis adds «edge, not bracketed». «Only trades less»: money traded falls and the band of the net per 1 000 $ traded crosses 0. «More money at risk, not a better ladder»: $ above 0, per 1 000 $ traded not above 0. Otherwise «not visible», with 2.8 SE of that cell.
- 500 $ deposit, one order at a time, four phases side by side: cells (a), (c), (e), (f). It takes only the first fill of a position, so it reads the first rung and the floor and says nothing about density.
Seen days: a direction, not a proof. One setting for both sides; no pick per side.

## 5. Cost
24 cells x 4 phases, about 4 min by the last run's rate.

## 6. Drop basis
As PS-1461 § 7: LYNUSDT (his), re-entry only on a new impulse (his), fills not above the traded volume (tape). Floor 2.5 % from the centre: ours, not checked as a detector; it removes the nearest rungs, 26 % of positions have no fill on rung 1; two cells move it. Same-side cap 10: ours, not checked, reached about twice a phase in the base; off in all cells but the gate.
