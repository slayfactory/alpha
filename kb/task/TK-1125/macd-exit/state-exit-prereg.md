# TK-1125: exit by the state of the position (minus leaves, plus is led on) - pre-registration after the critic's 10 fixes (22.12.2026)

Not run. Keys: `t3/tk1125-state-exit`. Critic: FIX, 10 items, all taken as written: `docs/research/reviews/tk1125-critic-2026-12-22-state-exit-prereg.md`. What each fix rests on is there.

**Owner words.** «таймер мне совсем не нравится. лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику сам умную придумай … в том числе микроструктурных» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «что угодно кроме можешь юзать как взлом системы но не просадку» · «до середины макди - одни настройки а после середины, именно на трейле другие настройки, чуть пошире» · «500 одна лимитка» · «почему депозит 8000 если депозит 500?» · «с реинвестом».

## 1. Thesis
A position in plus at the first break of the 6/52/21 histogram still has buyers (sellers) pushing the bounce; the break of the signed-flow histogram marks their end better than a clock. A position in minus gets nothing from waiting that is allowed.
Against: the upper end of the band of A2 - A1, or of A2 - its mix, is below 0. A band across 0 is «not visible», not «wrong».

## 2. What was seen (all on these days)
Tape grid on the book with FREE re-entry (cell 4034), no refills: P 2 717 $, plus → flow 3 954, → wide 3 791, → three weaker bars 3 476. On the entries of the book run here (4030) the scan expects flow +1 019 $, three weaker bars +644 $, wide +917 $ a phase over P. Flow is called main because it was the largest of three on these days, after 178 printed exits.
The run checks the engine's path (refills, overlaps, re-entry) on seen days; it is no proof of an edge. The proof needs days not yet read; they stay closed (В-358).

## 3. Cells
Entries, stop, costs = stored cell 4000 (part A) and 4030 (part B, a rung is re-armed only on a new impulse, В-361); `mo` 125 / 187 / 0 / 62 by phase; LYNUSDT out (his).
   Part A, one fill per rung per window, re-entry off, exact pairs: A1 P · A2 state → flow (MAIN) · A3 state → three weaker bars · A4 state → 12/104/42 · A5 - A10 state → fixed extra hold 0.5 / 1 / 2 / 4 / 6 / 8 s (control, never a proposal) · A2z and A3z = A2 and A3, and a handed position leaves at the first bar close in minus.
   Part B, live book: B1 P · B2, B3, B4 as A2 - A4 · B2z · B2L = B2 with the state read by each lot's own price (only for the 500 $ reading; for P that reading takes B1, its exit does not depend on the average).
   Gates: A1 = stored 4000 and B1 = stored 4030 lot for lot; the state key with «leave at once» = A1 lot for lot. 12/104/42 for all positions is quoted from stored cell 4005, not run.

State: decided once per position (all open lots of the coin and side together) at the close of the bar where the first set breaks: the size-weighted average of the lots filled before that bar's end, result net of the taker fee and 2 ticks; <= 0: all lots leave, as in cell 1. A lot filled after the handover is a new fact: at the close of its bar the state is read again on the new average, <= 0: all leave. The number of such fills and their dollars are printed. The flow signal period 21 is fixed here. As coded: a lot not yet armed when a sibling breaks keeps its own P and reads the state at its own break (the «leave at once» gate needs it).

## 4. Reading, written before the run
- Unit. bps = sum of the lots' bps / number of lots; dollars a phase. An event = fills of one coin and side less than 60 s apart, over all phases. Days are resampled in blocks with all phases inside. The phases are not four samples. Months, phases, best 3 coins and best 10 events are printed and decide nothing. MPP and MPU are of the position against its average entry, from the last fill to the exit; the engine's `mfe_bps` / `mae_bps` are of the lot and are converted.
- The engine against the scan. The engine repeats the scan: B2 - B1 (book, $ and bps) and A2 - A1 (pairs) with their bands. A2 - A1 on positions in plus is read against the scan's +8.4 bps [4.4 .. 12.5]. Inside that band: «repeats on seen days». Below it: «the engine takes away N $», split into same lots, lost entries and added fills. The label «pays» is not used.
- «The signal knows». Part A, positions in plus at the break: A2 minus the mix of the fixed-hold cells. The mix = cell A1 (0 s) and A5 - A10 weighted by the signal's own extra holds (each hold is split linearly between the two nearest lengths, above 8 s = 8 s; the share above 8 s is printed). Smallest effect seen: 2.8 SE of this comparison; on the scan about 4 bps for flow and 3 for three weaker bars. Band above 0: «something beyond the hold on seen days». Band across 0: «not visible». Upper end below 0: «worse than its hold».
- Sitting through a loss (В-363). (a) Part A: positions in minus at the break have the same exit as in A1, difference exactly 0; anything else is a bug. In part B the difference is split into same lots and lots present in one book only; it is printed and voids nothing. (b) After the handover: count of positions that close a bar in minus, seconds in minus (median, 95 %, longest), new low of the position, dollars of those that came back. (c) Money of waiting in minus = A2 - A2z and B2 - B2z. The gain of the exit is always printed twice: with it and without it. If more than half of the gain is (c), the exit is not a proposal (В-363).
- МПП / МПУ per cell: mean, worst 5 % and 1 %, share of МПП taken, given back after the handover, share of handed positions that ended in minus.
- Deposit 500 $ (В-364). Cells B1 and B2L. One order at a time, first come first served; same millisecond: the order of the coin names, and the end with the reverse order beside it. First line: 500 $ fixed, dollars and % by month, drawdown %, bps a trade taken beside bps of all lots, number taken of number offered. Second line: with reinvesting, all four phases side by side and never one alone, drawdown, the day band, without the best 10 trades and the best 3 days, the share of trades cut by the size cap. Said in the same line: seen days; resting margin, cancelling the other orders in time and larger slippage are not modelled; the cap by the volume traded through the limit is a partial fill known only afterwards.
No verdict on the strategy follows from this run.

## 5. After it
Cell B2 goes to the site beside the present book when it repeats the scan, with the label of the signal question and with the money of waiting in minus. B3 is shown only as «the second of three looked at». If B2 does not repeat, the split of fix 6 is reported as it is; no new exit is tried on these days in its place.

## 6. Cost
19 cells x 4 phases, model 36 s + 0.75 s a cell a pass = 50 s, about 3.5 min.

## 7. Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT out | his | coin | — | one coin |
| re-entry only on a new impulse | his; the definition is ours | a print at or through the live centre after the exit | not checked on his episodes | 935 of 4 911 lots a phase; the stored free book (4034) for P stands beside |
| one fill per rung per window (part A) | ours, for pairs only | first fill | — | repeats; they stay in part B |
| fill not above the traded volume | fact of the tape | cap of the order's second | fill-cap record | count per cell |
| state at the break | ours | fix 1 | not checked | 0 trades, it only moves the exit |
| one order at a time (500 $ reading) | his; the order of choice is ours | first come first served | — | about 57 % of lots, in that reading only |
