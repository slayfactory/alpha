# TK-1125 MACD exit, stage B: attack of the reading before it reaches the owner (turbo-critic, 21.12.2026)

Owner words: «давай внедрять выход по макди … 0.25 … дефолт 2 39 15 … перебор … по виду гистограммы» · «попробовать разные варианты с новым приколом с макди» · «везде ли так. надо проверять».

Read: `kb/task/TK-1125/macd-exit/stage-b.md` and `stage-b/cells-*.tsv` on `t3/tk1125-macd-run-2` @ c4ee029a6, Chronicle L-1058 / L-1062, `src/wickentry/macd.rs` (the exit's fill), `src/wickentry/retune/macd_tables.rs` (the lot key), my two earlier records. Added: a one-off pairing of every cell's lots with the OFF lots of the same pass, from the `fills.tsv` of 4 of the 8 passes on srv (H-J and H-H, phases 0 and 500; 17 – 52 s a pass). Scripts and outputs: `kb/task/TK-1125/macd-exit/stage-b-critic/` (`pair.py`, `curve.py`, `coin.py`, `pair-*.tsv`, `curve.txt`, `coin-persistence.txt`). **These are a critic's Python counts, not pipeline numbers (В-339): before any of them is registered they are to be reproduced by `retune macd-tables` (Rust).**

**Verdict on the reading: it holds — FIX the wording in three places (F1 – F3 below). «No MACD cell reaches OFF» is not an artefact of costs, of slot turnover, of the 0.25-s clock or of the closed bar: it is on the same entries.** No word «works / does not» is given here: labels, the trial count, and the part that works.

Scope vs owner words: his words ask for the exit, the default, a grid, «по виду гистограммы», variants, «везде ли так». Stage B gave the grid and the default on two host books; «вид» (M1 – M4) was not printed; «везде» is two books of one tape and three tune months — not untuned months, not other tapes. § 5 gives variants, not a closure.

Speed first: the pairing reads one `fills.tsv` in 17 – 52 s (measured); it gives 98.7 % of what stage A (`mh`, not built) would give for the OFF question. Building `mh` for that question is not worth its wall; a split by the OFF lot's outcome in `macd-tables` is.

## 1. Is «MACD loses to OFF» an artefact? No (measured)

Same entries. The lot key (coin, side, entry print, rung) pairs 3 954 – 4 006 of OFF's 4 006 lots on H-J phase 0 (98.7 – 100 %), no duplicate key.

| H-J, phase 0, the lots both books took | lots | $ of the cell | $ of OFF on them | mean hold, s |
|---|---|---|---|---|
| OFF | 4 006 | 15 338 | 15 338 | 614 (median 480, 90 % under 1 401) |
| best MACD cell by net, T m1 closed 6 / 52 / 21 | 3 954 | 5 058 | 15 145 | 12.6 |
| default R m1 closed 2 / 39 / 15 | 3 954 | 2 692 | 15 145 | 2.4 |
| timer 10 s (k = 40) | 3 953 | 5 490 | 15 138 | 10.2 |
| timer 60 s (k = 240) | 3 940 | 8 699 | 14 992 | 60.0 |
| exit at once (k = 0) | 3 961 | 1 081 | 15 146 | 0.16 |
| target 2 % | 3 888 | 12 067 | 15 522 | 788 (median 75) |

The other three passes say the same (H-J phase 500: 5 747 against 13 543 for the best cell; H-H phase 0: 2 721 against 10 022; H-H phase 500: 3 526 against 10 196, from `pair-*.tsv`). The report's median-phase figure is the same thing: −8 084 $ on 4 006 common lots (H-J), −6 193 … −6 496 $ (H-H).

Each suspected artefact, by count:

- **Costs lean FOR the MACD exit, not against it.** The engine fills the signal exit at the first print of either side 4 ms after the decision, 0 ticks of slippage (`macd.rs:15-16`, `slip: 0`); the tape has no aggressor side, so no half-spread is paid. The only cost against it is the fee, taker 3.5 against maker 1.4 bps: 2.1 bps × 500 $ a lot × 5 066 signal lots ≈ 530 $, 7 % of the 7 297 $ gap. With the 11 – 23 bps of spread and delay I measured on one trade (first record § 3; a model from one trade) the best cell would lose another 2 800 – 5 800 $ and stand at 300 – 3 300 $, not 6 136 $.
- **Slot turnover adds money to the best cells.** New lots of the best cell: +994 $ on 1 066 lots (H-J), +203 … +263 $ (H-H); new lots are positive in 91 of 352 cells (H-J) and 244 of 352 (H-H). «More, worse positions» is true only for the fast G cells (G intrabar default: 5 830 new lots, −10 322 $). The loss of the best cells is on the common lots.
- **The clock and the closed bar.** The band over the 4 paired bucket offsets is 900 – 1 400 $ on the best cells against a gap of 7 300 $. Closed against intrabar changes R and T by ±100 – 500 $. Every later decision earns more: closed above intrabar, fast 6 above fast 2, 60 s above 10 s. That is the hold, § 2.
- **Per position** the report's figures stand: 2.93 against 8.66 $ (H-J), 3.56 against 11.33 $ (H-H).

Why, in the plain words of the trade: an exit at once after the fill earns 1 081 $ on 3 961 lots (0.27 $ a lot) — the fill's first markout only pays the fees. OFF's money is the return over minutes (median hold 8 minutes); the MACD on 0.25-s bars decides in 2 – 13 seconds and sells that return before it comes.

## 2. What part works (measured, the pairing; in-sample, one tape)

**2.1 The early exit keeps almost none of OFF's losses.** OFF's book is not «takes plus a small tail»:

| pass | OFF lots that end in profit | their $ | OFF lots that end in loss | their $ | best MACD cell on the winners | on the losers |
|---|---|---|---|---|---|---|
| H-J phase 0 | 2 924 | +42 915 | 1 082 | −27 576 | +7 927 | −2 869 |
| H-J phase 500 | 2 986 | +44 023 | 1 129 | −30 440 | +8 202 | −2 455 |
| H-H phase 0 | 1 256 | +19 960 | 425 | −9 829 | +4 132 | −1 412 |
| H-H phase 500 | 1 327 | +22 087 | 458 | −11 821 | +4 731 | −1 205 |

On H-J phase 0 the signal exit saves 24 707 $ on the 1 082 lots OFF loses on (1.6 × OFF's whole net) and gives up 34 988 $ on the 2 924 it wins on. The cell is better than OFF on 1 199 of 3 954 lots (30 %). The ceiling «the better of the two exits per lot» is 43 072 $ against 15 338 $ (2.8 ×; an oracle, not a rule). OFF's losers are the lots it holds 10 – 60 minutes (1 721 lots, −18 182 $; the 2 285 lots it closes inside 10 minutes earn +33 520 $) and the lots that went more than 1 000 bps against (519 lots, −19 532 $). The 10-s timer does the same as the MACD cell (−2 605 / +8 095): this part is «out early», not the histogram.

**2.2 Rule R is above a clock of its own hold; rule T — the «best cells» — is below.** Each MACD cell against the timer curve of its mode at the cell's mean hold, $ on common lots (`curve.txt`):

| pass | MACD cells above the clock | R closed | R intrabar | T closed | T intrabar | G closed | G intrabar |
|---|---|---|---|---|---|---|---|
| H-J phase 0 | 185 of 352 | 45 of 56 | 56 of 56 | 9 of 56 | 41 of 56 | 22 of 56 | 4 of 56 |
| H-H phase 0 | 126 of 352 | 34 of 56 | 53 of 56 | 0 of 56 | 21 of 56 | 12 of 56 | 0 of 56 |
| H-J phase 500 | 208 of 352 | 50 of 56 | 49 of 56 | 5 of 56 | 46 of 56 | 26 of 56 | 26 of 56 |
| H-H phase 500 | 204 of 352 | 56 of 56 | 50 of 56 | 0 of 56 | 40 of 56 | 32 of 56 | 22 of 56 |

R holds about 2 s and earns 2 700 – 3 100 $ on H-J where a 2-s clock earns 1 900 – 2 100 $ (+300 … +1 000 $; the owner's default R closed: +468, +67, +532, +374 over the four passes). T closed with fast 6, the top of the report's table, holds 9 – 13 s and is 1 200 – 2 600 $ BELOW a clock of that hold. Caveats: the match is by mean hold only; the timer curve itself is rough between 0.4 and 2.7 s (1 677 … 2 831 $ on H-J phase 0), so R's margin is of the size of that roughness — its sign over four passes is the evidence, not its size; R at its best is 18 – 25 % of OFF.

**2.3 Month, side, coin.** No month and no side where the best cell is above OFF on common lots (H-J phase 0: Oct 1 727 / Nov 1 473 / Dec 1 859 against 6 928 / 4 581 / 3 829; long 3 658 against 8 977, short 1 400 against 6 361). In December the short exits are above the 60-s timer (1 859 and 2 167 for the 10-s timer against 831), not above OFF. By coin the best cell is above OFF on 26 of 100 coins (11 of the 46 with ≥ 20 lots) — and it does not persist: the 13 coins that were better with it in Oct + Nov give 620 $ against OFF's 1 883 $ in December, 1 of 6 still better; a December book mixed by that choice is 2 479 against 3 742 $ (H-J phase 0), 4 520 against 4 607 $ (H-J phase 500), 2 039 against 2 157 $ (H-H phase 0). A per-coin choice of the exit is not the first variant to try.

## 3. The fixed target 2 % above OFF on H-J: worth a label «not above OFF»

- Paired by phase the +747 $ is not there: target minus OFF = −1 729, −169, +1 401, +1 468 $ (H-J; mean +243, 2 of 4 phases), and −2 348, −2 058, −292, −1 020 $ (H-H; 0 of 4). The report compares two medians over phases, not pairs.
- On the same lots it is below OFF: 12 067 against 15 522 $ (H-J phase 0); the book's plus comes from 502 new lots (+2 344 $ at the median phase) — slot turnover.
- It carries a tail four times OFF's: 550 end-of-tape lots, −19 676 $, against 142 lots, −3 664 $; end-of-tape exits are 136 % of its net; December is 1 770 $ against OFF's 4 069 $ (the tail lands at the end of the tape); per $ of open notional it is 0.825 of OFF (label h).
- Trials: 6 target cells × 2 hosts = 12 looks, the best at the edge of three levels, both hosts picked on the same three months.
- What it is worth: the direction «a farther take earns more per lot and holds a bigger tail» belongs to the host's own retune (the take and the stop of runs K / L), not to the MACD question. No finer target grid by this entry.

## 4. What stage A (frozen entries) would change

- **For «MACD against OFF»: nothing that matters.** The common lots are 4 006 of OFF's 4 054 (98.8 %, median phase); the 52 lots a mode-1 book loses are worth +141 $ in OFF. The frozen-entry Z of the best cell is therefore −8 084 $ give or take a few hundred; it cannot change sign or order. The cost rows of stage A can only lower the MACD cells (§ 1).
- **For «MACD against a clock»** stage A's re-deal (X-b) and X-c are the proper test; § 2.2 is its cheap stand-in and already splits the rules (R above, T closed below).
- **Recommendation:** do not build `mh` for this grid. Add to `retune macd-tables` the pairing of § 2 (per cell: mean and median hold, $ on OFF's winners / losers, on OFF's hold buckets, the clock at the same hold) — a reader of `fills.tsv`, no engine change. Build `mh` only when a variant of § 5 gets within reach of OFF and needs the registered null.

## 5. Next variants of the MACD idea (ranked by what the counts above point to; none run, none a verdict)

1. **The histogram as the exit of the lots OFF loses on, not of every lot.** The prize is 24 707 $ on H-J phase 0 (§ 2.1). The 0.25-s MACD cannot see it: slow 52 is 13 s, OFF's losers form over 10 – 60 minutes. Variant: the same rule (2 / 39 / 15, his default) on 5 – 15-s bars — a span of 3 – 10 minutes — in mode 2, armed only after the lot is N minutes old or more than X bps against. Its baseline is run K's ladder stop and a plain time stop at the same age, not OFF alone: otherwise a stop is credited to the histogram.
2. **Lock the profit, leave the rest to the take.** One-shot rule from the pairing (a model: frozen entries, slot effects ignored, the lot's sign after fees at the check): «at 60 s close the lots that are in profit, leave the others to OFF» = 15 719 against 15 338 (H-J phase 0), 16 229 against 13 583 (H-J phase 500), 9 724 against 10 131 (H-H phase 0), 11 534 against 10 266 (H-H phase 500): above OFF in 3 of 4 passes, mean +970 $. The mirror «close the lots in loss» is far below OFF in all four (8 238, 6 506, 5 911, 4 701): a lot in loss at 60 s mostly comes back — being under water early is the trade, not a warning. MACD form: rule T or R armed only while the lot is in profit by ≥ x bps. A weak lead, 2 rules × 5 cells looked at; it needs the engine, not this model.
3. **Rule R on a longer bar.** R beats its 2-s clock by 4 – 51 % (the four passes, the default and the best R cells); if it kept that at a 30 – 60-s hold (bars of 2 – 5 s) it would stand near 9 – 13 thousand $ on H-J (a guess: the 60-s clock's 8 699 $ times that margin) — still under OFF's 15 338 $, so only as a part of the lot (half by R, half by the take) or under the arming of items 1 – 2.
4. **Every next run with costs as the primary row:** slippage 2 ticks (`mt` = 2) and the 100-ms delay, since the present fill pays no spread.
5. Not first: a wider 0.25-s lattice (fast 12, slow 78). The lattice edge is a hold axis (F1): it buys a longer clock, which the timer row already prices (60 s: 8 699 $ on common lots, still 57 % of OFF).

## 6. FIX for the report and the card (wording; no number changes)

- **F1.** «The best cells sit on the edge of the lattice» → add: the order of the cells by net is their order by hold (best cell 12.6 s, default R 2.4 s, G 0.3 – 0.7 s); at the same hold rule T closed is below a clock and rule R above it. «Best rule T» is a hold, not a rule quality.
- **F2.** «The signal exit removes the end-of-tape loss and gives up most of what the take earns» → the loss it removes is 27 576 $ on 1 082 losing lots (most of them closed by OFF's own exit after 10 – 60 minutes), not only the 3 664 $ of the 142 end-of-tape lots.
- **F3.** The target 2 % line: add the paired phases (2 of 4 above on H-J, 0 of 4 on H-H), the tail (550 lots, −19 676 $) and the common-lot figure; drop the unpaired «+747 $».

## 7. Trial count, and what was not checked

- Added by this record, all in-sample (Oct 1 – Dec 18, both hosts picked on these months, one tape): the pairing of 385 cells × 4 passes (5 cells read in full), the clock residual of 352 cells × 4 passes, 2 one-shot rules × 5 cells × 4 passes, the coin choice of 5 cells × 3 passes. On top of L-1062's counter: 768 base strings of stage B after 48 133 prior base strings and ≥ 41 078 looks on one trade.
- Not checked: phases 250 and 750 for the pairing; Feb – Jul and any other tape; the hold matched by its mean only; what OFF's exit is on its losing «take» lots (the code of the host's exit was not read); the spread cost on more than one trade; items 1 – 3 of § 5 in the engine; H-J and H-H are not two samples.

## 8. The critic's axes

- False positive: the reading «no MACD cell reaches OFF» accepted while wrong — low: it is paired on 98.7 % of OFF's lots in 4 of 8 passes, the gap is 10 087 $ of 15 145 $ against a phase band of 900 – 1 400 $, and the fill model leans for the MACD exit; left open: 0 untuned days, one tape.
- False negative: a working part called noise or missed — open in two places: rule R's margin over its clock (+67 … +992 $) is of the size of the timer curve's roughness (1 677 … 2 831 $), and the profit lock is above OFF in 3 of 4 passes only as a frozen-entry model; the slow-bar variants of § 5 were not run, so nothing here says they fail.
- Drop basis: n/a — this record drops no cell, lot, coin or variant; the per-coin choice is ranked last by a count (not persisting in 3 of 3 passes), the wider 0.25-s lattice is ranked last by the timer row, both stay open.
