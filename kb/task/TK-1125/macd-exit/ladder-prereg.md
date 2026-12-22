# TK-1125: depth and density of the ladder under the MACD exit - pre-registration, draft for the critic (22.12.2026)

Owner words. «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA» · «а я правильно понимаю что вся прибыль сидит в сетке до 5 лимиток? а дальше просто лавинообразная хуйня в ад?» · «с 5 до 10 вообще пиздец самый ужас» · «500 одна лимитка» · «мне кажется лонги надо отделить от шортов».

## 1. Thesis
Positions of 6 and more fills are one blow through the ladder: in 65 % of the positions that reach four fills the first four come within 0.05 s, so nothing can be decided between them; only the standing ladder decides. A first rung further from the centre skips the ordinary noise and starts nearer the bottom of a blow.
Against: the deeper ladder only trades less, its loss and its gain fall together.

## 2. Seen (all on these days)
- Book 4034, $ a phase (`two-set/lots.py`): 1 - 5 fills +5 780 (2 008 positions), 6+ -3 502 (70); inside the 6+ positions fills 1 - 5 give -3 492 and the later ones -10; a cap of 5 fills gives +2 288 against +2 278. So a cap is not run.
- `two-set/avalanche.py`: no feature known at the first fill separates 6+ (best AUC 0.60, none in November). Avalanches start 302 bps from the centre, the rest 353.
- Runs K and L of the retune (another exit, stop off, same three months): deeper first rung up to 0.35 - 0.6 and denser spacing 1.2 - 1.25 were better, wider 1.4 - 2 worse. The MACD exit never met another ladder.

## 3. Cells
Base = stored cell 4030 (rule P 6/52/21, re-entry on a new impulse, stop 0.1 % beyond the wick, `fc=100`, LYNUSDT out). `ls` 0.25 / 0.35 / 0.45 / 0.6 x `lr` stored list / 1.2 / 1.3 / 1.5; `lk` 2, `ln` 10 as in the base: 16 cells, 4 phases, one of them = stored 4030 (gate, lot for lot). Existing binary, existing keys.

## 4. Reading, written before the run
- Per cell, all / long / short: positions, fills, $ a phase, bps a fill, win rate, months, phases, largest drawdown of the daily net, peak open dollars; MPP / MPU of the position against its average entry (mean, worst 5 % and 1 %).
- Avalanche table: net and count of positions by number of fills 1 - 2 / 3 - 4 / 5 / 6+. Because a denser ladder makes more fills of the same blow, the same table by the depth of the blow: positions whose price went beyond 2 % / 4 % / 8 % of the first fill.
- Against the base: difference in $ a phase and in $ per 1 000 $ of peak open, band 2.5 - 97.5 % over 3-day blocks with all phases inside.
- «The ladder helps»: band of the $ difference above 0, and the loss of 6+ positions smaller per 1 000 $ traded, and both `ls` neighbours of the same sign. The band is widened for 15 looks (max statistic over the 15 cells in the same resamples). Otherwise «not visible», with the smallest visible size (2.8 SE).
- «Only trades less»: loss and gain fall by the same share within 10 points.
- 500 $ deposit, one order at a time (В-364), four phases side by side, for the base and the best cell only.
Seen days: this is a direction, not a proof. One setting for both sides; no pick per side.

## 5. Cost
16 cells x 4 phases, about 3 min by the last run's rate (0.75 s a cell a pass + 36 s).

## 6. Drop basis
As PS-1461 § 7: LYNUSDT (his), re-entry only on a new impulse (his), fills not above the traded volume (tape). Nothing else is dropped.
