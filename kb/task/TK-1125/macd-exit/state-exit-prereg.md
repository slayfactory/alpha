# TK-1125: exit by the state of the position (minus leaves, plus is led on) - pre-registration DRAFT 1 (22.12.2026)

Not run. The keys are being written (`t3/tk1125-state-exit`). Critic of this text: pending.

**Owner words.** «таймер мне совсем не нравится. лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику сам умную придумай … в том числе микроструктурных» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «что угодно кроме можешь юзать как взлом системы но не просадку» · «до середины макди - одни настройки а после середины, именно на трейле другие настройки, чуть пошире» · «500 одна лимитка» · «почему депозит 8000 если депозит 500?» · «с реинвестом».

## 1. Thesis
A position in plus at the first break of the 6/52/21 histogram still has buyers (sellers) pushing the bounce; the break of the signed-flow histogram marks their end better than a clock. A position in minus gets nothing from waiting that is allowed.
Wrong at this definition if the handover to flow MACD is not above plain P on the same entries, or not above a fixed extra hold of the same length given to the same positions in plus.

## 2. What was seen (all on these days)
Tape grid, no refills, Oct 1 - Dec 18, 4 phases, 178 + 24 printed exits: P 2 717 $; plus -> flow 3 954 (1 289 / 1 258 / 1 407); plus -> wide 3 791; plus -> three weaker 3 476. Critic's split (record tk1125-critic-2026-12-22-exit-scan.md): over the same extra hold flow +2.9 bps [0.1 .. 5.6], three weaker +2.6 [0.8 .. 4.3], wide +1.6 [-2.2 .. 5.3]. So the run is a check of the engine's path (refills, overlaps, re-entry) on seen days, not a proof of the edge. The proof needs days not yet read; they stay closed (В-358).

## 3. Cells (entries, stop, costs = the site book; re-entry only on a new impulse, В-361; no LYNUSDT; 4 phases)
| cell | exit |
|---|---|
| 1 | P 6/52/21, bars 0.25 s |
| 2 MAIN | state -> flow MACD 16/64/21 rule P |
| 3 | state -> three weaker bars of 6/52/21 |
| 4 | state -> 12/104/42 rule P |
| 5 - 7 control | state -> fixed extra hold 1.5 / 3 / 6 s |
| 8 reference | 12/104/42 for all positions (shows the forbidden part) |
| 9 gate | cell 1 through the state key with the second exit = leave at once: equal to cell 1 lot for lot |

State: at the close of the break bar, result against the average entry net of the taker fee and 2 ticks; <= 0 leaves. The flow signal period 21 is fixed here (the scan used 21 and 32).

## 4. Reading, written before the run
Unit: a wick event; phases of one event are averaged, days resampled in blocks (2 000 draws, seed 1125, 5 - 95 %).
- «handover pays»: cell - cell 1 above 0 with the band, all positions of the live book, $ and bps.
- «the signal knows»: cell - the extra hold interpolated between cells 5 - 7 to the same median extra hold, on positions in plus at the break; band above 0. Smallest effect seen: about 5 bps for flow, so the likely label is «not visible».
- Main cell = 2. Cells 3 and 4 are printed beside it with the count of comparisons (3 x 2).
- Forbidden part: gain earned by positions in minus at the break must be 0 by construction; the count of such positions held longer is printed. Any above 0 = a bug, the run is void.
- МПП / МПУ per cell: mean, worst 5 % and 1 %, share of МПП taken, given back after the handover, share of handed positions that ended in minus.
- By month, by phase, without the best 3 coins and the best 10 events.
- Deposit 500 $ (В-364): one order of the whole equity at a time, first come first served, size <= the volume that traded through the limit, with and without reinvesting: end $, drawdown %, by month. Margin of resting orders and larger exit slippage are not modelled and are named beside the number.
No verdict on the strategy follows from this run.

## 5. After it
«pays» in cell 2 or 3 -> the site shows that book next to the present one, for his eye. «Pays» and the signal «not visible» -> said as «letting a winner run a few seconds longer», not as a merit of the flow. Not above cell 1 -> the difference to the scan is explained by refills / overlaps before anything else is tried.

## 6. Cost
9 cells x 4 phases, about 5 min on srv (model from the 47-cell pass, 4.8 min).
