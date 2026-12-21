# TK-1125 MACD exit combos: turbo-critic reading of the grid result (21.12.2026)

Object: branch `t3/macd-exit-combos-risk-2` @ eb5612a43, card `kb/task/TK-1125/macd-exit.md` § 8, `macd-exit/combos/` (tables, `result-summary.md`), Chronicle PS-1441, PS-1442 (post hoc), L-1065 / L-1066. Pre-registration record: `tk1125-critic-2026-12-21-macd-combos-prereg.md`.

Owner words: «по макди со стопом скорее всего будет более реалистичная стата в отличие от нашей предыдущей версии которая пересиживала на весь объём. и у которой более двух ликвидаций на полный депозит. Так что то что у макди страты меньше денег ни о чем не говорит. в процентах, просадке и перехаях речь тут» · «взлом системы надо искать не в расширении стопа».

**Verdict on the reading: FIX (text of the reading only; the labels «not» / «partly» stand by the pre-registered rule; no rerun needed for the fix).** «All 8 tie» must not reach the owner as written: it reads as «equal», and it hides three measured facts (one day, equal-risk lines, the stop never armed).

Scope vs owner words: the grid meets his four combos and his stop levels; his axes (%, drawdown, new highs) are in the tables, but the reading folds them into one ratio whose band cannot separate them; the equal-risk column the executor computed (`ret_at_off_dd_pct`) is not in the card. «макди + стоп» was in fact tested as MACD alone (item 3).
Speed first: n/a for the result (nothing rerun); this review read 16 × `risk-days.tsv` and `margin.tsv` from srv (two archives, < 1 MB each) and ran three analysis scripts on the PC, 2 – 40 s each.

Check files (analysis only, no pass over the tape; inputs are the passes' own Rust tables on srv `/data/tk1125/retune-macd/{combos-grid,combos-grid2}/<host>-p<phase>/out/{risk-days,margin}.tsv`): `kb/task/TK-1125/macd-exit/combos-critic/` — `band.py`, `equal_risk.py`, `mean5.py` and their outputs per host. All numbers below are measured, median of the 4 phases, unless marked «model».

## 1. The band: built right, but the bar reads one day

- Mechanics are right. Resampled: UTC days (79), circular blocks of 5, the same days for the cell and OFF, the path rebuilt exactly from 4 numbers a day; not lots, not coins. My independent redraw gives the same band: C2 best H-J −1.56 .. 7.34 (card −1.6 .. 7.3), C1 best −5.60 .. 3.81 (card −5.5 .. 3.8).
- The statistic is not. `calmar` = return / ONE extreme of ONE path. OFF's whole max drawdown is a single UTC day on BOTH hosts: day index 22 (23 Oct), in-day worst-print fall 5 006 – 5 512 $ (H-J), 2 344 – 2 756 $ (H-H), in all 4 phases; the day's close is only −1 104 .. −1 705 $ (H-J). That day is in 66 % of the draws. With the day in the draw C2 best is above OFF in 100 % of the draws (H-J), without it in 61 %; overall 86 %. A 95 % bar on a quantity present in 66 % of the draws cannot say «better» for any cell whose gain is cutting that day. The 2.8× gap is real arithmetic and rests on n = 1 event.
- Drop that one day (not resampled, removed): OFF's R / DD 2.60 → 6.58 (H-J), 4.15 → 6.41 (H-H); C2 best stays 7.23 / 5.71, C4 best 7.27 / 6.21. Drop OFF's two worst days: OFF 9.89 / 10.07 against C2 best 9.02 / 6.21. So the whole R / DD excess of the best combos over OFF is the 23 Oct excursion.
- The parts are not ties. In the same draws the drawdown of OFF is 2.18 – 7.54× the drawdown of C2 best (H-J; 1.91 – 5.72× H-H), above 1 in 100 % of the draws for every best combo and 98 – 100 % for the defaults; the return is lower by 2.2× (C2 best H-J) to 2.9× (H-H) at the median. Only the RATIO is undetermined: C2 best 0.82× .. 4.38× of OFF's (H-J), 0.59× .. 2.43× (H-H).
- A measure that is not one extreme (return / mean of the 5 largest in-day drawdowns, `mean5.py`): C2 / C4 best 1.72× / 1.76× OFF on H-J (band 0.83 .. 3.30×, 0.69 .. 4.16×; above 1 in 85 % / 80 % of draws), 1.19× / 1.37× on H-H (67 % / 75 %); the defaults 0.76 – 0.86× on H-J, 0.79 – 1.17× on H-H (25 – 57 %). So with a bar that can see, the point gap shrinks from 2.8× to 1.7× and is still inside the noise of 79 days.
- **Right wording:** not «tie» but «drawdown lower in every draw (2 – 7×), return lower (2.2 – 2.9× on C2 best), their ratio not decided on 79 days: it leans to C2 / C4 best (80 – 86 % of draws H-J, 68 – 73 % H-H) and to OFF for the defaults (30 – 54 %); the whole lean is one day».

## 2. Equal risk: which side wins, by month

**(a) Equal max drawdown (the cell scaled to OFF's drawdown; the executor's own column `ret_at_off_dd_pct` gives the same whole-window numbers: 379 % against 134 % H-J, 138 % against 98.5 % H-H).** Return of the scaled cell as a multiple of OFF's:

| host | cell | Oct | Nov | Dec | whole window |
|---|---|---|---|---|---|
| H-J | C2 best | 2.91× | 0.94× | 1.04× | 2.75× |
| H-J | C4 best | 4.00× | 0.54× | 1.03× | 2.75× |
| H-J | C1 / C3 best | 1.46× / 2.84× | 0.29× / 0.20× | 1.07× / 1.10× | 1.49× / 1.54× |
| H-J | defaults C1 – C4 | 0.47 – 2.83× | 0.01 – 0.09× | 0.82 – 0.98× | 0.88 – 1.06× |
| H-J | OFF + stop X 0.1 %, G 10 s | 5.18× | 0.97× | 1.97× | 3.80× |
| H-H | C2 best | 1.45× | 0.76× | 0.65× | 1.37× |
| H-H | C4 best | 1.77× | 0.72× | 0.66× | 1.48× |
| H-H | C1 / C3 best | 1.77× / 3.52× | 0.42× / 0.39× | 0.94× / 0.84× | 1.30× / 1.44× |
| H-H | defaults C1 – C4 | 0.91 – 4.53× | 0.12 – 0.20× | 0.64 – 0.73× | 0.65 – 1.04× |
| H-H | OFF + stop X 0.1 %, G 60 s | 2.58× | 1.08× | 1.13× | 2.38× |

The combos win at equal drawdown in 1 month of 3 (October, the month of the one day), are level in December on H-J and below OFF in November on both hosts and in December on H-H. The whole-window multiple is not the mean of the months: one drawdown is divided into three months of return. The scale is a label: C2 best at OFF's drawdown means a lot of about 3 100 $ and a peak open of 46 344 $ (4.6× of `D0`) on H-J; fills and exit cost at that size are not measured.

**(b) Equal leverage, isolated liquidations costed (`margin.tsv`: the liquidated position's result replaced by its result at liquidation; same 500 $ lot).** OFF keeps of its own $: H-J 85.5 / 95.3 / 75.6 / 47.7 % at 2× / 3× / 5× / 10× (11 485 / 12 805 / 10 156 / 6 408 $), H-H 87.2 / 96.6 / 78.2 / 57.2 %. C2 best keeps 100 % at 2 – 5× and 85.0 % / 88.9 % at 10× (5 216 $ / 3 047 $). OFF stays above C2 best in $ at every leverage: 1.87× / 2.09× / 1.66× / 1.23× (H-J), 2.51× / 2.78× / 2.25× / 1.85× (H-H). The count gap (194 against 13 at 10×; 54 against 0 at 5×) is large, the $ gap is not: the positions OFF would lose to liquidation were mostly losers in the backtest already (H-J 5×: 55 positions, −15 692 $ at liquidation, only −3 277 $ worse than their backtest exit). Not computed: the drawdown of the path with liquidations enforced (the engine does not remove a liquidated position's later lots).

**(c) The account at 5× (deposit = the cell's own peak open / 5; lowest equity of the month below its start).** OFF's October low is 57 / 135 / 92 / 134 % of that deposit in the 4 phases on H-J (gone in 2 of 4: `wipe_5x`), 48 – 88 % on H-H (0 of 4; November 83 % in one phase). C2 best, its worst month: 10 – 37 % (H-J), 12 – 42 % (H-H). At 2× OFF's worst low is 54 % of the deposit (H-J). This line, not R / DD, is the owner's «ликвидаций на полный депозит»: it is on his side, at n = 1 month.

**Who wins at equal risk:** at equal drawdown the best combos (2.75× H-J, 1.4 – 1.5× H-H), carried by October alone; at equal leverage in $ OFF (1.7 – 2.8× at 2 – 5×); on survival of a 5× account the combos. The stop alone on OFF is above both at equal drawdown (3.80× / 2.38×) and not below OFF in any month on H-H.

## 3. What the stop does under MACD, and what selection is worth

- **The stop was not tested together with MACD.** Over 99 % of the C2 / C4 lots are closed by MACD before 30 s (held > 10 s: 55 – 66 %, > 30 s: 0.4 – 0.9 %, > 60 s: 0.09 %), 99.5 % of the C1 / C3 lots before 10 s. The stop arms G = 10 / 30 / 60 s after the position's last fill: every row that changes the book has G = 10 s; G 30 s and 60 s change 0 rows. So 165 / 180 of 216 «combo + stop» rows are the MACD exit alone, and the owner's «макди + стоп» is still an open cell for C1 / C3 at any tail.
- Where it fires (C2 best, G 10 s, H-J): X 0.1 % → 202 stop exits of about 5 100 lots (4 %), R / DD +0.13 over the twin (band −0.90 .. 1.51), drawdown 7.98 % → 6.86 %, return +1.2 points. All 8 firing tails: +0.13, −0.03, +0.23, +0.15, +0.09, **+1.18**, +0.65, 0.00. The card's «the cell where the stop moves R / DD (7.23 → 8.41)» is the largest of 8 with a median of +0.14 and 17 exits; on H-H the same tail gives +0.40 (band −0.08 .. 0.79). Print it as best of 8, not as an effect. C4 best with X 0.1 – 0.3 % is worse than its twin (−1.2 .. −1.3).
- **Selection.** «Best» is the corner of the stage-B lattice on both hosts: 6 / 52 / 21 for 7 of 8 (C4 H-J 6 / 39 / 21): fast, slow and signal all at their largest values. The optimum is not bracketed; the direction is «slower MACD, longer hold», i.e. toward OFF. The less-selected control (the owner's 2 / 39 / 15) gives R / DD 2.20 – 2.74 against OFF's 2.60 on H-J and 2.54 – 4.09 against 4.15 on H-H; at equal drawdown 0.88 – 1.06× and 0.65 – 1.04×; its November is 21 – 245 $ (H-J) against OFF's 4 430 $. So the excess of «best» over OFF on R / DD (+1.3 .. +4.6 units) is the size of the best − default step; both hosts carry the same setting and the same day, so «both hosts» is one draw, not two.
- **Cost of the exit (model, from the tables: net / lots / 500 $).** The MACD exits fill at the signal print with `mt` = 0, `ml` = 0. Net per lot: C1 best 14 bps, C2 best 24 bps (H-J), 29 / 36 bps (H-H); OFF 66 / 113 bps. C2 best's equal-drawdown lead is gone at an extra exit cost of about 15 bps a lot on H-J (0.64 × 24) and 10 bps on H-H (0.27 × 36). «Более реалистичная стата» is shown on the risk side (no sitting through, no liquidations at 2 – 5×) and not yet on the money side.

## 4. «Partly» for C2 on H-J: what moves it, and the next test

To «supports»: (1) the engine closes a liquidated position and drops its later lots at 2× / 3× / 5×, then return and drawdown of OFF and of C2 at the same leverage (2 b gives the $ side only); (2) a costs row on every exit (`mt` = 2, `ml` = 100 ms, the stop at the next print) keeps C2 above OFF at equal drawdown; (3) a second tail event: the same frozen settings on months not used for tuning (Feb – Jul are held back; one check month costs one pass), counted as «days on which OFF's in-day fall is above 2× the cell's» (now 1 day of 79); (4) the month rule: C2's month ratio is at OFF's level in November (2.82 against 2.88) and December (3.18 against 3.21) and above only in October; (5) the default or the cells around and beyond the corner give the same sign.
To «not»: C2's net per lot falls under the 15 bps break-even with costs, or the check month has no such day and C2's ratio is under OFF's.
Next tests, by what the numbers point to: (a) costs first (it decides every line above); (b) the stop measured so that it can coexist with MACD: a book-level / position-wide level set at the fill (no grace longer than the MACD hold), and the split reading (half by R, half by T or by the take) so that part of the lot lives past 30 s; (c) the lattice beyond the corner as a hold axis (fast 8 – 12, slow 78 – 104): it draws the line between C2 best and OFF; (d) run M-MACD (PS-1443) reads `calmar` «by more than the paired band» at the default setting: the same one-day bar; print beside it the drawdown-ratio band, return at equal drawdown by month and return / mean of the 5 worst days, or it will label every ladder «tie» for the same reason.

## Axes

False positive: C2 best's R / DD lead over OFF sits 100 % in one day (23 Oct): without it 7.23 against 6.58 (H-J) and 5.71 against 6.41 (H-H, OFF above); at equal drawdown October gives 2.91× and November / December 0.94× / 1.04×; C2 best's own return is 39.6 % October, 27.8 % November, 35.3 % December (the last quarter of the window), the five best coins hold 54.6 %; top-10 trades: not computed.
False negative: OFF + stop X 0.1 % (G 10 s H-J, G 60 s H-H) is steadier than every combo: 71 % / 83 % of OFF's return at 19 % / 34 % of its drawdown, months 3 500 / 2 459 / 3 477 $, zero liquidations at 2 – 5×, positive weeks 100 % (H-J); it carries the trigger-print fill on 2 040 of 3 840 lots (a 10 bps slip is about 11 % of its return, model). C1 / C3 (seconds-long holds) give 43 – 46 % less return than C2 at the same drawdown (H-J) and are the cells most exposed to exit cost. OFF itself stays the first on $ at every leverage of 2 b.
Drop basis: 7 conditions, 3 checked as detectors, 4 only label — checked: the B1 band (here: sees a drawdown cut that lives in one day in 0 of 2 hosts; it only labels), «same book as twin» (byte-exact), the `!5x` / `!10x` flag (arithmetic on the worst position); only label: the stop's reference and grace (ours; his «стопы 0.1 – 1 %» became a loss of 1.1 – 12.9 % of the entry price at the median, said in the card), T in place of R for «+ трейл макди» (ours, labelled), «best» = stage-B corner (ours), the median of 4 phases (ours). None removes a trade or a cell from the result.

## Framing (his / ours)

His: the four combos, the stop levels 0.1 – 1 %, the axes (%, drawdown, new highs), leverage 2 – 5×, 15 days without a high. Ours, decisive: return / ONE max drawdown as the first axis and its 5 – 95 % band as the gate of «supports» (item 1); the stop's reference at the window's adverse extreme and a grace of 10 – 60 s (item 3: it cannot meet a MACD hold under 30 s); the corner setting as «best». None changes the object of his words; each is to be printed beside his reading, not in place of it.

## FIX (text; `file:line → change`)

1. `kb/task/TK-1125/macd-exit.md:176`, `:178` and `macd-exit/combos/result-summary.md:9` → replace «tie» / «B1 is a TIE for all 8» by the wording of item 1 (drawdown lower in 100 % of draws by 2 – 7×, the ratio undecided, the share of draws above OFF per cell) and add: OFF's max drawdown is one day, 23 Oct, on both hosts; without it 6.58 / 6.41.
2. `macd-exit.md:162` (table) → add the column «return at OFF's drawdown» (already in `combos-cells-*.tsv`, column 36) with the month split of item 2 a, and the lines 2 b and 2 c.
3. `macd-exit.md:179`, `result-summary.md:13` → «the stop does not bind» → «the stop was not tested with MACD: over 99 % of the lots are closed before the stop can arm; G 30 / 60 s change 0 rows»; 7.23 → 8.41 marked «best of 8 firing tails, median +0.14».
4. `macd-exit.md:176` → «best» named as the lattice corner 6 / 52 / 21 on both hosts; the default's equal-drawdown line (0.88 – 1.06×, 0.65 – 1.04×) read first, as the pre-registration § 3 says.
5. `macd-exit.md:180` → add the net per lot (14 – 36 bps against 66 – 113 bps) and the break-even exit cost (model).
6. `src/wickentry/retune/combos_tables.rs:522` → no code change now; for the next run print beside «tie» the drawdown-ratio band and the share of draws above the reference (an amendment to the rule, post hoc, to be registered as such).

## Development

What works: a fast exit of any kind removes the one day (drawdown 5 244 $ → 849 $ with C2 best, → 996 $ with the tight stop on OFF; 0 liquidations at 2 – 5×; a 5× account survives October). Why: OFF's risk is one in-day excursion of held lots, not a slow bleed; its closed-trade drawdown is 15 – 18 % against 36 – 41 % marked. What it costs: 54 – 81 % of the return with MACD (17 – 29 % with the tight stop on OFF), and all of the November result on the default setting.
The owner's «взлом системы надо искать не в расширении стопа» agrees with the tables: widening X 0.1 % → 10 % at G 10 s raises the drawdown 6.4 % → 20 %; the lever is WHEN the lot leaves, not how far the stop is.
Variants to try, outsiders included: (1) OFF + tight stop with costs and a next-print fill: the strongest equal-risk line here, most exposed to the fill model; (2) MACD only on the lots OFF loses on (old or deep-against lots; card Next 2 a) so that November's take profits stay; (3) the hold axis beyond 6 / 52 / 21 toward OFF; (4) C1 / C3 as half of the lot (R for half, take for half): alive, weakest on cost; (5) the defaults stay as the less-selected control: their flat November is the thing to explain (which lots MACD closed that OFF's take would have paid); (6) a deposit line for the owner's decision: at 2× OFF survives with 46 % of the deposit left at the worst, at 5× it does not in 2 of 4 phases; the combos survive both.
