# TK-1125 volatility cut-off study: amendment to PS-1433 — FINE NATR bins at step 0.25 % of the price (owner's order), registered BEFORE the fine-bin money is read

Tune months only (Oct 1-31, Nov 1-30, Dec 1-18 2026); Feb - Jul not read; no verdict; no engine run; no rule, cell or window set changes. Branch `t3/tk1125-vol-cut`.

**Owner words (his notion, the step of the cut):** «надо изменить шаг отсечек. видишь больше 1 и больше 2 огромные минусы. надо понять где» · «по 025 считай». The 0.1 step the coordinator first relayed was REPLACED by his «по 025 считай»; no money of any 0.1 bin was computed or read.

**What was read before this entry:** step-0 counts (no money, L-1052); the 9-bin money tables (Table 2 of the README: run-H best, classes i and open, bins 0.18 / 0.25 / 0.35 / 0.5 / 0.71 / 1 / 1.5 / 2); the 44-form results (L-1053); in the one-moment headline the shares of positions and of net $ above 1 % (3 centres, classes i and open, 4 phases). **NOT read:** the money of any bin of the fine grid below, and any cumulative line from the top bin down.

**The fine bins (fixed now, in % of the price, lower edge excluded, upper included; never merged, never moved, every bin printed even if empty): 13 bins + unknown.**
<= 0.25 | (0.25, 0.5] | (0.5, 0.75] | (0.75, 1] | (1, 1.25] | (1.25, 1.5] | (1.5, 1.75] | (1.75, 2] | (2, 2.25] | (2.25, 2.5] | (2.5, 2.75] | (2.75, 3] | > 3 | unknown (NaN, the coin had fewer than 180 candles).
NATR = NATR3, the mean true range of the last 180 one-minute candles (3 h) in % of the price, read at the decision second of the position's FIRST FILL (the `natr3_pct` column of the positions dump); the ruler is ours, the edges and the 0.25 step are his.

**Cells (no engine; the existing positions dumps `/data/tk1125/vol-cut/l-i/positions.tsv` and `l-open/positions.tsv`):** 3 centres (run-H best = cell 1000, run-H rank 7 = cell 2000, live R2 `ctrl:1` = cell 3000) × 2 window sets (class i, the whole open set) × 3 calendar months (Oct, Nov, Dec 1-18; the month = the block of the position, as in the label tables) × 4 phases (0, 250, 500, 750). Every cell prints the median over the 4 phases and the min - max band.

**Per bin and month:** positions; net $; net in % of D0 (10 000 $) per 30 days (the block days 31 / 30 / 18); net $ per position; win rate (% of positions with net > 0); the worst position $; the number of coin-days (coin × UTC day of the ENTRY); the coin-day with the largest |net| in the bin, its net $ and its net as % of the bin's net (can exceed 100 % or be negative; n/a when |bin net| < 1 $). A bin whose median phase has fewer than 10 positions is marked «thin».

**Cumulative lines, one per (centre, class, month):** for each threshold X = 3, 2.75, 2.5, ... 0.25 the number of positions and the net $ of ALL positions with NATR3 > X (what a cut «> X» would throw; a positive net = the cut loses that money), median over the 4 phases [min - max], from the top bin down. This shows where the money of «> X» sits; it is a count, not a proposed cut.

**Reading rule (registered now):** a label table only. No bin is merged, dropped, re-edged or hidden because of its money; no cut is proposed, ranked or run by this entry; a threshold the table suggests is a NEW hypothesis and needs its own registered cell and window set outside this entry. A bin with a thin median is said to be thin. Three months are tune months: no sentence says «works» or «does not work»; the months and the phase band are quoted together, never one month alone.

**Trial counter:** no engine cell is added; the fine grid is a partition of positions already dumped (13 bins × 3 centres × 2 window sets × 3 months, a table, not a search); the counter of distinct base strings is unchanged.

**Execution:** glue `tools/p42/tk1125/volcut/volcut_finebins.py` (Python reads the dumps; no engine arithmetic); output on srv `/data/tk1125/vol-cut/fine/` and in `kb/task/TK-1125/retune/result/vol-cut/fine/`; README section «NATR money per fine bin».

## Drop basis: none
This amendment removes 0 positions, 0 cells, 0 rules and 0 window sets; every position of the dumps is in exactly one bin (the counts of the bins add to the book's positions, printed as a check). Label only.
