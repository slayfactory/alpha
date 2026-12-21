# TK-1125 fill cap: the § 7 labels, WITHOUT LYNUSDT (primary, В-356)

Printed by `tools/p42/tk1125/fill_cap_labels.py` from `books.tsv`, `coins.tsv`, `cut.tsv`, `check.txt` of this directory; no engine number is new. Rule: design record `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md` § 7 (written before any run). Per book the label = capped net / uncapped net: ≥ 0.8 «real at 500 $», 0.5 – 0.8 «partly paper», < 0.5 «mostly paper at this size». A label, not a closure (В-282): under 0.8 the next step is the size axis (a smaller lot), not dropping the book. Measured (engine's own money, Oct 1 – Dec 18, lot 500 $).

## 1. The ratio label, engine end (capped net / none net)

| book | none net $ | row | rule name | net $ | ratio | label |
|---|---|---|---|---|---|---|
| off | 13939 | `fs` | side rules, no cap | 13899 | 0.997 | real at 500 $ |
| off | 13939 | `cap100` | P (cap 100 %) | 13417 | 0.963 | real at 500 $ |
| off | 13939 | `cap25` | S1 (cap 25 %) | 11774 | 0.845 | real at 500 $ |
| off | 13939 | `cap100+P` | cap 100 % + coin ban P | 8312 | 0.596 | partly paper |
| stop | 8882 | `fs` | side rules, no cap | 8841 | 0.995 | real at 500 $ |
| stop | 8882 | `cap100` | P (cap 100 %) | 8590 | 0.967 | real at 500 $ |
| stop | 8882 | `cap25` | S1 (cap 25 %) | 7560 | 0.851 | real at 500 $ |
| stop | 8882 | `cap100+P` | cap 100 % + coin ban P | 5141 | 0.579 | partly paper |
| c2 | 5521 | `fs` | side rules, no cap | 5413 | 0.980 | real at 500 $ |
| c2 | 5521 | `cap100` | P (cap 100 %) | 5230 | 0.947 | real at 500 $ |
| c2 | 5521 | `cap25` | S1 (cap 25 %) | 4860 | 0.880 | real at 500 $ |
| c2 | 5521 | `cap100+P` | cap 100 % + coin ban P | 3055 | 0.553 | partly paper |
| c4 | 5377 | `fs` | side rules, no cap | 5184 | 0.964 | real at 500 $ |
| c4 | 5377 | `cap100` | P (cap 100 %) | 5002 | 0.930 | real at 500 $ |
| c4 | 5377 | `cap25` | S1 (cap 25 %) | 4665 | 0.868 | real at 500 $ |
| c4 | 5377 | `cap100+P` | cap 100 % + coin ban P | 3000 | 0.558 | partly paper |

- `fs` = side rules, no cap: F1 / F2 of the critic (taker price, side-aware touch); not a cap, same bars for completeness.
- `cap100` = P (cap 100 %): the capped book of the rule.
- `cap25` = S1 (cap 25 %): the lower row of the rule; the queue ahead is a convention.
- `cap100+P` = cap 100 % + coin ban P: a coin-removal row: a label column only (C1, C2), not a cap label.

## 2. The sign rule (P against S1, per book)

| book | P net $ | S1 net $ | P sign | S1 sign | reading |
|---|---|---|---|---|---|
| off | 13417 | 11774 | + | + | same sign: the sign is known |
| stop | 8590 | 7560 | + | + | same sign: the sign is known |
| c2 | 5230 | 4860 | + | + | same sign: the sign is known |
| c4 | 5002 | 4665 | + | + | same sign: the sign is known |

## 3. The model end (the unfilled rest of a maker exit valued at 0), cap 100 %: the pessimistic bound

| book | stored (none) $ | engine $ | model $ | model / stored | label at the model end | engine / stored | label at the engine end |
|---|---|---|---|---|---|---|---|
| off | +13939 | +13417 | +12082 | 0.867 | real at 500 $ | 0.963 | real at 500 $ |
| stop | +8882 | +8590 | +5316 | 0.599 | partly paper | 0.967 | real at 500 $ |
| c2 | +5521 | +5230 | +5344 | 0.968 | real at 500 $ | 0.947 | real at 500 $ |
| c4 | +5377 | +5002 | +5094 | 0.947 | real at 500 $ | 0.930 | real at 500 $ |

After the rest cap (the F1 fix) the engine end is the reading for a maker-exit rest; the model end is the lower bound. The `stop` book's label also depends on its stop exits, which no cap touches (stops are uncapped by design, README «Stops»): the 448 stop exits over 100 % of the matching $ of their second (1 944 stop exits, −3 688 $, no LYN) carry only losses (critic record `tk1125-critic-2026-12-21-fill-cap-recheck.md` X2), so slippage on them can only lower the `stop` net: its engine-end label is conditional on that line.

## 4. LYNUSDT and AKEUSDT per capped book (rule: lots, lots cut, net, with and without the cap)

Rows `none` (no cap) beside `cap100` / `cap25`. `net cut $` = net of `none` minus net of the row for the coin (`cut.tsv`, `cut_usd`; negative = the row earns more). Lots part-filled per coin are not tabulated by coin (book level only, `books.tsv`): the cut is read as `lots` and `filled $` falling against `none`.

| book | coin | row | lots | filled $ | net cut $ | net $ | net Dec $ |
|---|---|---|---|---|---|---|---|
| off | AKE | `none` | 189 | 94500.00 | — | 199.50 | 0.00 |
| off | AKE | `cap100` | 189 | 93773.80 | 38.33 | 161.17 | 0.00 |
| off | AKE | `cap25` | 188 | 90905.70 | 36.59 | 162.91 | 0.00 |
| stop | AKE | `none` | 181 | 90500.00 | — | 426.17 | 0.00 |
| stop | AKE | `cap100` | 181 | 89773.80 | -13.95 | 440.12 | 0.00 |
| stop | AKE | `cap25` | 181 | 87405.70 | -2.32 | 428.50 | 0.00 |
| c2 | AKE | `none` | 259 | 129500.00 | — | -128.94 | 0.00 |
| c2 | AKE | `cap100` | 259 | 128773.80 | -34.07 | -94.86 | 0.00 |
| c2 | AKE | `cap25` | 259 | 125921.70 | -33.53 | -95.41 | 0.00 |
| c4 | AKE | `none` | 260 | 130000.00 | — | -469.02 | 0.00 |
| c4 | AKE | `cap100` | 260 | 129273.80 | -18.33 | -450.69 | 0.00 |
| c4 | AKE | `cap25` | 260 | 126762.33 | -11.69 | -457.33 | 0.00 |

LYNUSDT has no lots in the primary pass (В-356: out of the coin list). Its December rule is read on the reference line: `with-lyn/labels.md`.

## 5. S2 and the coin-removal row

- **S2** (rungs not armed when the 5 minutes before the entry traded < 10 k$): not measured in this pass (no S2 row among the 20 cells); the rule asks lots ≥ 20, from ≥ 3 coins or ≥ 2 months, with a capped net ≤ 0 before it may become a rule — nothing to read.
- **`cap100+P`** (coin ban by the median traded $ per minute of the 7 days before, 2 000 $, daily block): a pooled statistic by coin, so by C1 / C2 a label column and not a removal; its ratio is printed in § 1 only for the reader, it is not a book label of the rule.

## 6. Why the cap-25 label is above 0.8 here (the move is the LYN exclusion, not the rest-cap fix)

| book | with LYN, first pass (rest uncapped): cap25 / none | with LYN, after the fix: cap25 / none | label | without LYN (this table): cap25 / none | label |
|---|---|---|---|---|---|
| off | 0.792 | 0.769 | partly paper | 0.845 | real at 500 $ |
| stop | 0.783 | 0.775 | partly paper | 0.851 | real at 500 $ |
| c2 | 0.792 | 0.792 | partly paper | 0.880 | real at 500 $ |
| c4 | 0.818 | 0.813 | real at 500 $ | 0.868 | real at 500 $ |

Cap 100 % / none after the fix: with LYN off 0.881, stop 0.889, c2 0.850, c4 0.870; without LYN off 0.963, stop 0.967, c2 0.947, c4 0.930.

