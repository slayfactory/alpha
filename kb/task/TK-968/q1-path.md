# TK-968 Q1 path — the 3 minutes before the signal (amendments 14 / 14a / 14c) and the 3 minutes after it (14b / 14c); sets N / A, trade level, cross-year

Per trade and feature over the good frames of the window: mean · slope (mean of the last 60 s − mean of the first 60 s) · share of the frames above the feature's POOLED median (per year, over all window frames of all trades with a path). Window rule: ≥ 100 good frames and ≥ 10 in each 60 s end part. Fits without wu_min, PS-1267 parameters, one thread; AUC of the test year with the setup-level bootstrap CI (2 000 draws); stop = the trade ends in a stop, loss = not a win (as Q1c). Gate (14c) = all windows, both test years; the window format and the month-blocked read are printed beside. A label with < 15 positives in a test year is «проверка слепа».


## Before the signal: the 3 minutes (signal − 3 min, signal] (amendments 14, 14a, 14c)

| year | trades | with a path | excluded (window rule) | stops / small / wins (with a path) | warm format | snapshot-anchored (exact) |
|---|---|---|---|---|---|---|
| 2025 | 236 | 229 | 7 | 28 / 78 / 123 | 229 | 0 |
| 2026 | 330 | 321 | 9 | 20 / 108 / 193 | 207 | 114 |

Features: set N 55 × 3 = 165, set A 188 × 3 = 564 path features; frames in the window: median 720, min 595.


`share` of three features (before the signal; the reference median is pooled per year over all window frames of all trades with a path — it uses the TEST year's later trades too: an engine cell would need the training-year median, 14c 4e):

| feature | family | year | pooled reference median | share p10 | share median | share p90 | trades |
|---|---|---|---|---|---|---|---|
| zb_m | depth | 2025 | 1.13 | 0.000 | 0.483 | 0.999 | 228 |
| zb_m | depth | 2026 | 1.127 | 0.000 | 0.472 | 0.999 | 321 |
| bb_d10 | tape | 2025 | -2.531 | 0.396 | 0.489 | 0.616 | 228 |
| bb_d10 | tape | 2026 | -2.549 | 0.365 | 0.504 | 0.620 | 320 |
| bbL_N | tk950 | 2025 | 1.932 | 0.000 | 0.522 | 0.965 | 229 |
| bbL_N | tk950 | 2026 | 1.976 | 0.000 | 0.556 | 0.961 | 321 |

Trials: 2 sets × 2 labels × 2 directions = 8 fits in the gate (all windows) and 8 more beside (warm → warm, printed, deciding nothing); the rule reads 4 (set, label) cells × 2 test years. The comparison representations are fitted and read the same way and are not trials of the hypothesis; the month-blocked fits and the search table are printed beside and are not trials of the rule.

### all windows: the GATE — AUC of the test year [setup-bootstrap CI] · trades (positives)

| set | label | features | AUC 2025 (model on 2026) | AUC 2026 (model on 2025) | path − q1c, 2025 [CI] | path − q1c, 2026 [CI] |
|---|---|---|---|---|---|---|
| N | stop | **path** (mean, slope, share) | 0,378 [0,273; 0,490] · 229 (28) | 0,274 [0,183; 0,369] · 321 (20) | −0,056 [−0,175; 0,060] | −0,183 [−0,316; −0,051] |
| N | stop | current (a): value at the signal + max over the 3 min (Q1c) | 0,434 [0,331; 0,537] · 229 (28) | 0,457 [0,344; 0,582] · 321 (20) | | |
| N | stop | beside: value + max + min over the 3 min | 0,467 [0,349; 0,586] · 229 (28) | 0,457 [0,334; 0,586] · 321 (20) | | |
| N | loss | **path** (mean, slope, share) | 0,500 [0,423; 0,578] · 229 (106) | 0,456 [0,392; 0,522] · 321 (128) | 0,013 [−0,066; 0,096] | −0,065 [−0,141; 0,016] |
| N | loss | current (a): value at the signal + max over the 3 min (Q1c) | 0,487 [0,412; 0,563] · 229 (106) | 0,520 [0,458; 0,584] · 321 (128) | | |
| N | loss | beside: value + max + min over the 3 min | 0,500 [0,422; 0,575] · 229 (106) | 0,539 [0,475; 0,601] · 321 (128) | | |
| A | stop | **path** (mean, slope, share) | 0,476 [0,359; 0,588] · 229 (28) | 0,449 [0,351; 0,561] · 321 (20) | −0,025 [−0,162; 0,115] | 0,022 [−0,144; 0,181] |
| A | stop | current (a): value at the signal + max over the 3 min (Q1c) | 0,501 [0,382; 0,621] · 229 (28) | 0,427 [0,293; 0,578] · 321 (20) | | |
| A | stop | beside: value + max + min over the 3 min | 0,480 [0,367; 0,600] · 229 (28) | 0,415 [0,299; 0,540] · 321 (20) | | |
| A | loss | **path** (mean, slope, share) | 0,498 [0,420; 0,574] · 229 (106) | 0,451 [0,384; 0,518] · 321 (128) | −0,009 [−0,087; 0,070] | −0,089 [−0,162; −0,011] |
| A | loss | current (a): value at the signal + max over the 3 min (Q1c) | 0,507 [0,433; 0,584] · 229 (106) | 0,540 [0,478; 0,603] · 321 (128) | | |
| A | loss | beside: value + max + min over the 3 min | 0,519 [0,443; 0,595] · 229 (106) | 0,521 [0,458; 0,585] · 321 (128) | | |

#### Pooled month-blocked read (both years pooled, leave one month out) — printed beside the cross-year fits, decides nothing, not a trial

| set | label | path | q1c | paired path − q1c [CI] · n |
|---|---|---|---|---|
| N | stop | 0,397 [0,325; 0,480] · 550 (48) | 0,526 [0,437; 0,611] · 550 (48) | −0,129 [−0,223; −0,023] · 550 |
| N | loss | 0,529 [0,476; 0,580] · 550 (234) | 0,550 [0,501; 0,598] · 550 (234) | −0,022 [−0,073; 0,031] · 550 |
| A | stop | 0,511 [0,430; 0,592] · 550 (48) | 0,464 [0,379; 0,547] · 550 (48) | 0,047 [−0,066; 0,162] · 550 |
| A | loss | 0,494 [0,445; 0,544] · 550 (234) | 0,535 [0,484; 0,585] · 550 (234) | −0,042 [−0,093; 0,012] · 550 |

### warm → warm: printed beside, decides nothing — train AND test on warm trades only; AUC of the test year [CI] · trades (positives)

| set | label | features | AUC 2025 (model on 2026) | AUC 2026 (model on 2025) | path − q1c, 2025 [CI] | path − q1c, 2026 [CI] |
|---|---|---|---|---|---|---|
| N | stop | **path** (mean, slope, share) | 0,357 [0,272; 0,446] · 229 (28) | 0,309 [0,180; 0,448] · 207 (14) | −0,122 [−0,245; 0,004] | −0,165 [−0,329; 0,003] |
| N | stop | current (a): value at the signal + max over the 3 min (Q1c) | 0,480 [0,371; 0,585] · 229 (28) | 0,474 [0,352; 0,597] · 207 (14) | | |
| N | stop | beside: value + max + min over the 3 min | 0,460 [0,363; 0,557] · 229 (28) | 0,442 [0,304; 0,578] · 207 (14) | | |
| N | loss | **path** (mean, slope, share) | 0,509 [0,433; 0,582] · 229 (106) | 0,473 [0,394; 0,558] · 207 (79) | 0,017 [−0,076; 0,111] | −0,031 [−0,134; 0,074] |
| N | loss | current (a): value at the signal + max over the 3 min (Q1c) | 0,492 [0,417; 0,566] · 229 (106) | 0,503 [0,423; 0,581] · 207 (79) | | |
| N | loss | beside: value + max + min over the 3 min | 0,519 [0,445; 0,590] · 229 (106) | 0,529 [0,450; 0,608] · 207 (79) | | |
| A | stop | **path** (mean, slope, share) | 0,543 [0,430; 0,653] · 229 (28) | 0,489 [0,359; 0,626] · 207 (14) | 0,028 [−0,122; 0,176] | 0,117 [−0,076; 0,308] |
| A | stop | current (a): value at the signal + max over the 3 min (Q1c) | 0,515 [0,394; 0,634] · 229 (28) | 0,371 [0,209; 0,548] · 207 (14) | | |
| A | stop | beside: value + max + min over the 3 min | 0,537 [0,404; 0,672] · 229 (28) | 0,347 [0,233; 0,474] · 207 (14) | | |
| A | loss | **path** (mean, slope, share) | 0,495 [0,420; 0,570] · 229 (106) | 0,444 [0,363; 0,532] · 207 (79) | 0,034 [−0,048; 0,117] | −0,076 [−0,168; 0,025] |
| A | loss | current (a): value at the signal + max over the 3 min (Q1c) | 0,462 [0,388; 0,533] · 229 (106) | 0,520 [0,436; 0,600] · 207 (79) | | |
| A | loss | beside: value + max + min over the 3 min | 0,451 [0,377; 0,521] · 229 (106) | 0,485 [0,407; 0,564] · 207 (79) | | |

#### 2026 test year by window format (the pooled model's scores) — printed beside; 2025 is warm only. A subset with n ≥ 30 and ≥ 15 positives whose AUC CI lies WHOLLY on the other side of 0,5 / whose paired Δ CI lies wholly opposite to the pooled Δ turns a pass into «не ясно: формат»; a crossing CI is printed only; a smaller subset decides nothing.

| set | label | subset | n | positives | AUC path [CI] | Δ path − q1c [CI] | status |
|---|---|---|---|---|---|---|---|
| N | stop | 2026 pooled | 321 | 20 | 0,274 | −0,183 |  |
| N | stop | 2026 exact | 114 | 6 | 0,204 [0,090; 0,330] | −0,227 [−0,511; 0,009] | мало для проверки формата |
| N | stop | 2026 warm | 207 | 14 | 0,309 [0,180; 0,448] | −0,165 [−0,329; 0,003] | мало для проверки формата |
| N | loss | 2026 pooled | 321 | 128 | 0,456 | −0,065 |  |
| N | loss | 2026 exact | 114 | 49 | 0,423 [0,323; 0,532] | −0,122 [−0,248; 0,008] | decides |
| N | loss | 2026 warm | 207 | 79 | 0,473 [0,394; 0,558] | −0,031 [−0,134; 0,074] | decides |
| A | stop | 2026 pooled | 321 | 20 | 0,449 | 0,022 |  |
| A | stop | 2026 exact | 114 | 6 | 0,363 [0,176; 0,554] | −0,204 [−0,426; 0,035] | мало для проверки формата |
| A | stop | 2026 warm | 207 | 14 | 0,489 [0,359; 0,626] | 0,117 [−0,076; 0,308] | мало для проверки формата |
| A | loss | 2026 pooled | 321 | 128 | 0,451 | −0,089 |  |
| A | loss | 2026 exact | 114 | 49 | 0,457 [0,352; 0,570] | −0,116 [−0,253; 0,023] | decides |
| A | loss | 2026 warm | 207 | 79 | 0,444 [0,363; 0,532] | −0,076 [−0,168; 0,025] | decides |

Where the path model's gain sits (share of the total split gain by statistic, mean of the two directions; descriptive, no verdict):

| format | set | label | mean | slope | share above the pooled median |
|---|---|---|---|---|---|
| all windows | N | stop | 36 % | 40 % | 24 % |
| all windows | N | loss | 29 % | 36 % | 35 % |
| all windows | A | stop | 37 % | 46 % | 17 % |
| all windows | A | loss | 28 % | 44 % | 29 % |
| warm → warm | N | stop | 38 % | 37 % | 25 % |
| warm → warm | N | loss | 30 % | 35 % | 35 % |
| warm → warm | A | stop | 37 % | 44 % | 19 % |
| warm → warm | A | loss | 29 % | 42 % | 29 % |

#### Search table (before the signal): single path features, the AUC within each year (value vs label, no model); «found» = the same sign and |AUC − 0,5| ≥ 0.07 in both years; 564 features × 2 labels; the null = the same count after 200 label shuffles within year. Printed, decides nothing.

| label | found | null mean | null p95 | share of shuffles with ≥ found | best features (AUC 2025 / 2026) |
|---|---|---|---|---|---|
| stop | 6 | 16.4 | 51 | 0.821 | amm_bps · slope (0.665 / 0.595); blink_bunder_10 · slope (0.384 / 0.418); liqL10 · slope (0.399 / 0.419); blink_bunder_30 · slope (0.383 / 0.420); mliqL60 · mean (0.421 / 0.421) |
| loss | 0 | 0.5 | 2 | 1.000 | none |

### The rule before the signal (written before the run, amendments 14 / 14a / 14c)

Power (14c 4a):
- стопы: positives 28 of 229 (2025) / 20 of 321 (2026); base rate 12.2 % / 6.2 %; the smallest AUC the rule finds at 80 % power 0,663 / 0,687 (50 %: 0,614 / 0,631; Hanley–McNeil) — above 0,600: a «no pass» reads «проверка слепа»
- минусы: positives 106 of 229 (2025) / 128 of 321 (2026); base rate 46.3 % / 39.9 %; the smallest AUC the rule finds at 80 % power 0,607 / 0,592 (50 %: 0,575 / 0,565; Hanley–McNeil) — above 0,600: a «no pass» reads «проверка слепа»

- set N · stop: gate (all windows) no pass
- set N · loss: gate (all windows) no pass
- set A · stop: gate (all windows) no pass
- set A · loss: gate (all windows) no pass
- стопы: no pass — **проверка слепа** (the smallest visible AUC is above 0,600 in a test year)
- минусы: no pass — **проверка слепа** (the smallest visible AUC is above 0,600 in a test year)

**проверка слепа: ни один ярлык не может увидеть эффект в тестовом году — путь за 3 минуты не читается.**

## After the entry: the 3 minutes (signal, signal + 3 min], trades still open at signal + 3 min (amendments 14b, 14c)


Survivors only: the trades still open at signal + 3 min enter the read; the trades closed before it are excluded and listed here, one line per class and year (n · $, $ = the pnl field × 5 as Q1b).

| year | class | closed before signal + 3 min (excluded) n · $ | still open at signal + 3 min (read) n · $ | share of the class $ still open |
|---|---|---|---|---|
| 2025 | stops | 3 · -478 | 25 · -4482 | 90 % |
| 2025 | small minuses | 52 · -827 | 27 · -320 | 28 % |
| 2025 | wins | 84 · +3962 | 45 · +2817 | 42 % |
| 2026 | stops | 1 · -164 | 19 · -3663 | 96 % |
| 2026 | small minuses | 77 · -1137 | 35 · -392 | 26 % |
| 2026 | wins | 147 · +6843 | 51 · +3504 | 34 % |

Reach (14b § 1): the + 3 min moment holds the share of the stop $ and of the small-minus $ shown in the last column; the small-minus line can only be cut earlier.

| year | survivors | with a path and a price | excluded by the window rule or a missing frame | stops / small / wins (read) | warm format | snapshot-anchored (exact) |
|---|---|---|---|---|---|---|
| 2025 | 97 | 96 | 1 | 25 / 26 / 45 | 96 | 0 |
| 2026 | 105 | 99 | 6 | 18 / 32 / 49 | 66 | 33 |

Base rates among the survivors read (the bar the model must beat; the label «rem» = the remaining P&L after + 3 min < 0, the final $ − the $ marked at + 3 min):

| year | stop rate | loss (not a win) rate | rem < 0 rate | n |
|---|---|---|---|---|
| 2025 | 26.0 % | 53.1 % | 45.8 % | 96 |
| 2026 | 18.2 % | 50.5 % | 41.4 % | 99 |

`share` of three features (after the entry; the reference median is pooled per year over all window frames of all trades with a path — it uses the TEST year's later trades too: an engine cell would need the training-year median, 14c 4e):

| feature | family | year | pooled reference median | share p10 | share median | share p90 | trades |
|---|---|---|---|---|---|---|---|
| zb_m | depth | 2025 | 0.9644 | 0.000 | 0.495 | 0.997 | 96 |
| zb_m | depth | 2026 | 0.9222 | 0.000 | 0.511 | 1.000 | 99 |
| bb_d10 | tape | 2025 | 0 | 0.352 | 0.498 | 0.599 | 96 |
| bb_d10 | tape | 2026 | 0 | 0.362 | 0.476 | 0.599 | 99 |
| bbL_N | tk950 | 2025 | 1.131 | 0.000 | 0.565 | 0.956 | 96 |
| bbL_N | tk950 | 2026 | 1.037 | 0.001 | 0.537 | 0.942 | 99 |

Trials of 14b stage 1: 2 sets × 3 labels (stop, loss, rem) × 2 directions = 12 fits in the gate (all windows) and 12 beside (warm → warm): 24 fits and 24 AUC reads of the path printed, 12 of them decide. The plain values at + 3 min and the price baseline are comparisons, not trials. The trials of any stage-2 action are counted together with P-3 (add-on 341…352 / 361 / 362, stop-be 301…312, the exit / cut families 21…52) in the stage-2 amendment.

### all windows: the GATE — AUC of the test year [setup-bootstrap CI] · trades (positives)

| set | label | features | AUC 2025 (model on 2026) | AUC 2026 (model on 2025) | path − val, 2025 [CI] | path − val, 2026 [CI] | path − price, 2025 [CI] | path − price, 2026 [CI] |
|---|---|---|---|---|---|---|---|---|
| N | stop | **path** (mean, slope, share) | 0,567 [0,438; 0,698] · 96 (25) | 0,616 [0,468; 0,761] · 99 (18) | −0,086 [−0,203; 0,022] | −0,051 [−0,225; 0,149] | −0,149 [−0,263; −0,022] | −0,099 [−0,246; 0,043] |
| N | stop | plain feature values at signal + 3 min | 0,654 [0,514; 0,776] · 96 (25) | 0,667 [0,504; 0,804] · 99 (18) | | | | |
| N | stop | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,716 [0,590; 0,827] · 96 (25) | 0,715 [0,584; 0,828] · 99 (18) | | | | |
| N | loss | **path** (mean, slope, share) | 0,614 [0,495; 0,725] · 96 (51) | 0,625 [0,506; 0,735] · 99 (50) | −0,025 [−0,136; 0,080] | −0,040 [−0,164; 0,080] | −0,041 [−0,137; 0,056] | −0,102 [−0,236; 0,032] |
| N | loss | plain feature values at signal + 3 min | 0,639 [0,524; 0,747] · 96 (51) | 0,665 [0,552; 0,766] · 99 (50) | | | | |
| N | loss | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,655 [0,539; 0,760] · 96 (51) | 0,727 [0,626; 0,822] · 99 (50) | | | | |
| N | rem | **path** (mean, slope, share) | 0,549 [0,420; 0,665] · 96 (44) | 0,540 [0,433; 0,651] · 99 (41) | −0,022 [−0,134; 0,092] | −0,097 [−0,210; 0,025] | −0,055 [−0,189; 0,083] | −0,054 [−0,200; 0,098] |
| N | rem | plain feature values at signal + 3 min | 0,570 [0,459; 0,683] · 96 (44) | 0,638 [0,522; 0,739] · 99 (41) | | | | |
| N | rem | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,604 [0,492; 0,709] · 96 (44) | 0,595 [0,482; 0,701] · 99 (41) | | | | |
| A | stop | **path** (mean, slope, share) | 0,687 [0,561; 0,803] · 96 (25) | 0,679 [0,522; 0,814] · 99 (18) | 0,051 [−0,070; 0,168] | 0,006 [−0,176; 0,192] | −0,029 [−0,152; 0,102] | −0,036 [−0,177; 0,115] |
| A | stop | plain feature values at signal + 3 min | 0,636 [0,496; 0,771] · 96 (25) | 0,673 [0,527; 0,796] · 99 (18) | | | | |
| A | stop | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,716 [0,590; 0,827] · 96 (25) | 0,715 [0,584; 0,828] · 99 (18) | | | | |
| A | loss | **path** (mean, slope, share) | 0,612 [0,493; 0,723] · 96 (51) | 0,643 [0,527; 0,743] · 99 (50) | −0,016 [−0,131; 0,091] | 0,060 [−0,061; 0,185] | −0,043 [−0,139; 0,054] | −0,084 [−0,221; 0,056] |
| A | loss | plain feature values at signal + 3 min | 0,628 [0,517; 0,739] · 96 (51) | 0,583 [0,465; 0,695] · 99 (50) | | | | |
| A | loss | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,655 [0,539; 0,760] · 96 (51) | 0,727 [0,626; 0,822] · 99 (50) | | | | |
| A | rem | **path** (mean, slope, share) | 0,527 [0,407; 0,640] · 96 (44) | 0,560 [0,450; 0,669] · 99 (41) | 0,014 [−0,099; 0,130] | 0,011 [−0,103; 0,127] | −0,077 [−0,202; 0,057] | −0,034 [−0,198; 0,135] |
| A | rem | plain feature values at signal + 3 min | 0,513 [0,400; 0,632] · 96 (44) | 0,550 [0,431; 0,664] · 99 (41) | | | | |
| A | rem | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,604 [0,492; 0,709] · 96 (44) | 0,595 [0,482; 0,701] · 99 (41) | | | | |

#### Pooled month-blocked read (both years pooled, leave one month out) — printed beside the cross-year fits, decides nothing, not a trial

| set | label | path | val | price | paired path − val [CI] · n |
|---|---|---|---|---|---|
| N | stop | 0,590 [0,496; 0,681] · 195 (43) | 0,696 [0,605; 0,784] · 195 (43) | 0,713 [0,625; 0,796] · 195 (43) | −0,106 [−0,199; −0,016] · 195 |
| N | loss | 0,678 [0,600; 0,750] · 195 (101) | 0,597 [0,513; 0,678] · 195 (101) | 0,693 [0,619; 0,767] · 195 (101) | 0,081 [−0,000; 0,164] · 195 |
| N | rem | 0,569 [0,489; 0,646] · 195 (85) | 0,521 [0,439; 0,604] · 195 (85) | 0,599 [0,519; 0,676] · 195 (85) | 0,048 [−0,038; 0,131] · 195 |
| A | stop | 0,609 [0,512; 0,703] · 195 (43) | 0,688 [0,605; 0,770] · 195 (43) | 0,713 [0,625; 0,796] · 195 (43) | −0,079 [−0,172; 0,016] · 195 |
| A | loss | 0,653 [0,576; 0,724] · 195 (101) | 0,595 [0,508; 0,675] · 195 (101) | 0,693 [0,619; 0,767] · 195 (101) | 0,058 [−0,018; 0,136] · 195 |
| A | rem | 0,535 [0,451; 0,611] · 195 (85) | 0,548 [0,465; 0,631] · 195 (85) | 0,599 [0,519; 0,676] · 195 (85) | −0,013 [−0,095; 0,066] · 195 |

### warm → warm: printed beside, decides nothing — train AND test on warm trades only; AUC of the test year [CI] · trades (positives)

| set | label | features | AUC 2025 (model on 2026) | AUC 2026 (model on 2025) | path − val, 2025 [CI] | path − val, 2026 [CI] | path − price, 2025 [CI] | path − price, 2026 [CI] |
|---|---|---|---|---|---|---|---|---|
| N | stop | **path** (mean, slope, share) | 0,584 [0,436; 0,729] · 96 (25) | 0,613 [0,407; 0,800] · 66 (12) | −0,054 [−0,192; 0,083] | −0,063 [−0,224; 0,090] | −0,132 [−0,250; 0,000] | −0,139 [−0,329; 0,034] |
| N | stop | plain feature values at signal + 3 min | 0,638 [0,508; 0,756] · 96 (25) | 0,676 [0,515; 0,821] · 66 (12) | | | | |
| N | stop | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,716 [0,590; 0,827] · 96 (25) | 0,752 [0,601; 0,884] · 66 (12) | | | | |
| N | loss | **path** (mean, slope, share) | 0,582 [0,458; 0,698] · 96 (51) | 0,663 [0,532; 0,790] · 66 (33) | −0,044 [−0,146; 0,057] | −0,004 [−0,159; 0,161] | −0,073 [−0,165; 0,023] | −0,090 [−0,243; 0,068] |
| N | loss | plain feature values at signal + 3 min | 0,625 [0,509; 0,733] · 96 (51) | 0,667 [0,528; 0,802] · 66 (33) | | | | |
| N | loss | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,655 [0,539; 0,760] · 96 (51) | 0,753 [0,630; 0,867] · 66 (33) | | | | |
| N | rem | **path** (mean, slope, share) | 0,606 [0,485; 0,712] · 96 (44) | 0,594 [0,452; 0,730] · 66 (26) | 0,087 [−0,052; 0,222] | 0,009 [−0,126; 0,153] | 0,003 [−0,129; 0,139] | −0,014 [−0,194; 0,166] |
| N | rem | plain feature values at signal + 3 min | 0,519 [0,401; 0,635] · 96 (44) | 0,586 [0,448; 0,719] · 66 (26) | | | | |
| N | rem | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,604 [0,492; 0,709] · 96 (44) | 0,609 [0,461; 0,741] · 66 (26) | | | | |
| A | stop | **path** (mean, slope, share) | 0,583 [0,446; 0,720] · 96 (25) | 0,647 [0,462; 0,805] · 66 (12) | −0,010 [−0,116; 0,099] | −0,026 [−0,216; 0,152] | −0,134 [−0,259; −0,001] | −0,105 [−0,259; 0,036] |
| A | stop | plain feature values at signal + 3 min | 0,592 [0,459; 0,719] · 96 (25) | 0,673 [0,514; 0,822] · 66 (12) | | | | |
| A | stop | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,716 [0,590; 0,827] · 96 (25) | 0,752 [0,601; 0,884] · 66 (12) | | | | |
| A | loss | **path** (mean, slope, share) | 0,586 [0,464; 0,700] · 96 (51) | 0,657 [0,520; 0,788] · 66 (33) | −0,017 [−0,108; 0,077] | 0,035 [−0,125; 0,200] | −0,069 [−0,152; 0,018] | −0,096 [−0,270; 0,087] |
| A | loss | plain feature values at signal + 3 min | 0,603 [0,481; 0,722] · 96 (51) | 0,622 [0,477; 0,753] · 66 (33) | | | | |
| A | loss | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,655 [0,539; 0,760] · 96 (51) | 0,753 [0,630; 0,867] · 66 (33) | | | | |
| A | rem | **path** (mean, slope, share) | 0,603 [0,490; 0,708] · 96 (44) | 0,595 [0,457; 0,734] · 66 (26) | 0,084 [−0,030; 0,194] | 0,037 [−0,125; 0,184] | −0,001 [−0,125; 0,129] | −0,013 [−0,200; 0,187] |
| A | rem | plain feature values at signal + 3 min | 0,519 [0,400; 0,635] · 96 (44) | 0,558 [0,418; 0,699] · 66 (26) | | | | |
| A | rem | price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model | 0,604 [0,492; 0,709] · 96 (44) | 0,609 [0,461; 0,741] · 66 (26) | | | | |

#### 2026 test year by window format (the pooled model's scores) — printed beside; 2025 is warm only. A subset with n ≥ 30 and ≥ 15 positives whose AUC CI lies WHOLLY on the other side of 0,5 / whose paired Δ CI lies wholly opposite to the pooled Δ turns a pass into «не ясно: формат»; a crossing CI is printed only; a smaller subset decides nothing.

| set | label | subset | n | positives | AUC path [CI] | Δ path − val [CI] | Δ path − price [CI] | status |
|---|---|---|---|---|---|---|---|---|
| N | stop | 2026 pooled | 99 | 18 | 0,616 | −0,051 | −0,099 |  |
| N | stop | 2026 exact | 33 | 6 | 0,654 [0,400; 0,871] | 0,043 [−0,452; 0,545] | 0,043 [−0,222; 0,364] | мало для проверки формата |
| N | stop | 2026 warm | 66 | 12 | 0,613 [0,407; 0,800] | −0,063 [−0,224; 0,090] | −0,139 [−0,329; 0,034] | мало для проверки формата |
| N | loss | 2026 pooled | 99 | 50 | 0,625 | −0,040 | −0,102 |  |
| N | loss | 2026 exact | 33 | 17 | 0,544 [0,331; 0,741] | −0,140 [−0,384; 0,117] | −0,129 [−0,391; 0,133] | decides |
| N | loss | 2026 warm | 66 | 33 | 0,663 [0,532; 0,790] | −0,004 [−0,159; 0,161] | −0,090 [−0,243; 0,068] | decides |
| N | rem | 2026 pooled | 99 | 41 | 0,540 | −0,097 | −0,054 |  |
| N | rem | 2026 exact | 33 | 15 | 0,396 [0,189; 0,607] | −0,326 [−0,563; −0,085] | −0,181 [−0,463; 0,096] | decides |
| N | rem | 2026 warm | 66 | 26 | 0,594 [0,452; 0,730] | 0,009 [−0,126; 0,153] | −0,014 [−0,194; 0,166] | decides |
| A | stop | 2026 pooled | 99 | 18 | 0,679 | 0,006 | −0,036 |  |
| A | stop | 2026 exact | 33 | 6 | 0,747 [0,434; 0,967] | 0,080 [−0,396; 0,539] | 0,136 [−0,157; 0,509] | мало для проверки формата |
| A | stop | 2026 warm | 66 | 12 | 0,647 [0,462; 0,805] | −0,026 [−0,216; 0,152] | −0,105 [−0,259; 0,036] | мало для проверки формата |
| A | loss | 2026 pooled | 99 | 50 | 0,643 | 0,060 | −0,084 |  |
| A | loss | 2026 exact | 33 | 17 | 0,618 [0,404; 0,809] | 0,085 [−0,128; 0,319] | −0,055 [−0,305; 0,184] | decides |
| A | loss | 2026 warm | 66 | 33 | 0,657 [0,520; 0,788] | 0,035 [−0,125; 0,200] | −0,096 [−0,270; 0,087] | decides |
| A | rem | 2026 pooled | 99 | 41 | 0,560 | 0,011 | −0,034 |  |
| A | rem | 2026 exact | 33 | 15 | 0,478 [0,265; 0,684] | −0,044 [−0,240; 0,150] | −0,100 [−0,396; 0,199] | decides |
| A | rem | 2026 warm | 66 | 26 | 0,595 [0,457; 0,734] | 0,037 [−0,125; 0,184] | −0,013 [−0,200; 0,187] | decides |

Where the path model's gain sits (share of the total split gain by statistic, mean of the two directions; descriptive, no verdict):

| format | set | label | mean | slope | share above the pooled median |
|---|---|---|---|---|---|
| all windows | N | stop | 45 % | 34 % | 21 % |
| all windows | N | loss | 33 % | 44 % | 23 % |
| all windows | N | rem | 26 % | 49 % | 24 % |
| all windows | A | stop | 38 % | 46 % | 16 % |
| all windows | A | loss | 25 % | 55 % | 19 % |
| all windows | A | rem | 19 % | 60 % | 21 % |
| warm → warm | N | stop | 34 % | 38 % | 28 % |
| warm → warm | N | loss | 30 % | 39 % | 30 % |
| warm → warm | N | rem | 26 % | 52 % | 22 % |
| warm → warm | A | stop | 30 % | 49 % | 21 % |
| warm → warm | A | loss | 19 % | 52 % | 29 % |
| warm → warm | A | rem | 19 % | 58 % | 22 % |

#### Search table (after the entry): single path features, the AUC within each year (value vs label, no model); «found» = the same sign and |AUC − 0,5| ≥ 0.07 in both years; 564 features × 3 labels; the null = the same count after 200 label shuffles within year. Printed, decides nothing.

| label | found | null mean | null p95 | share of shuffles with ≥ found | best features (AUC 2025 / 2026) |
|---|---|---|---|---|---|
| stop | 43 | 24.9 | 77 | 0.119 | dmid3_N · mean (0.713 / 0.720); dmid1_N · mean (0.710 / 0.713); bbL_N · mean (0.708 / 0.730); bb_d10 · mean (0.717 / 0.706); dmid10_N · mean (0.691 / 0.713) |
| loss | 65 | 12.9 | 41 | 0.025 | rate_ratio · mean (0.318 / 0.307); rate1_ratio · mean (0.310 / 0.327); ntr_ratio · mean (0.332 / 0.289); zu_n · slope (0.664 / 0.673); dmid1_N · mean (0.650 / 0.731) |
| rem | 43 | 14.1 | 40 | 0.045 | dZL3_P · share (0.661 / 0.634); bb_d10 · mean (0.618 / 0.635); zu_n · slope (0.613 / 0.631); ZL_P · mean (0.609 / 0.611); dmid3_N · mean (0.603 / 0.631) |

### The rule after the entry (written before the run, amendments 14b / 14c)

Power (14c 4a):
- стопы: positives 25 of 96 (2025) / 18 of 99 (2026); base rate 26.0 % / 18.2 %; the smallest AUC the rule finds at 80 % power 0,689 / 0,712 (50 %: 0,632 / 0,648; Hanley–McNeil) — above 0,600: a «no pass» reads «проверка слепа»
- минусы: positives 51 of 96 (2025) / 50 of 99 (2026); base rate 53.1 % / 50.5 %; the smallest AUC the rule finds at 80 % power 0,666 / 0,663 (50 %: 0,616 / 0,614; Hanley–McNeil) — above 0,600: a «no pass» reads «проверка слепа»
- остаток после + 3 мин < 0: positives 44 of 96 (2025) / 41 of 99 (2026); base rate 45.8 % / 41.4 %; the smallest AUC the rule finds at 80 % power 0,666 / 0,666 (50 %: 0,616 / 0,616; Hanley–McNeil) — above 0,600: a «no pass» reads «проверка слепа»

- set N · stop: gate (all windows) no pass
- set N · loss: gate (all windows) no pass
- set N · rem: gate (all windows) no pass
- set A · stop: gate (all windows) AUC CI above 0,5 in both years: 0,687 [0,561; 0,803] / 0,679 [0,522; 0,814]
- set A · loss: gate (all windows) no pass
- set A · rem: gate (all windows) no pass

**The path separates (gate: all windows, both years): A · stop.**
- A · stop vs val: paired path − val 2025 / 2026 0,051 [−0,070; 0,168] / 0,006 [−0,176; 0,192] — **passes, no better than the values at + 3 min** (the paired CI is not above 0 in both years)
- A · stop vs price: paired path − price 2025 / 2026 −0,029 [−0,152; 0,102] / −0,036 [−0,177; 0,115] — **passes, no better than the price at + 3 min** (the paired CI is not above 0 in both years)
- A · stop: exact: мало для проверки формата (n 33, positives 6)
- A · stop: warm: мало для проверки формата (n 66, positives 12)
- минусы: no pass — **проверка слепа** (the smallest visible AUC is above 0,600 in a test year)
- остаток после + 3 мин < 0: no pass — **проверка слепа** (the smallest visible AUC is above 0,600 in a test year)

No (set, label) that passes beats both the plain values and the price at + 3 min without a format doubt: no stage 2.
