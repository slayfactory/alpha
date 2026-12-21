# TK-1125 fill cap: the § 7 labels, WITH LYNUSDT (reference line, В-356)

Printed by `tools/p42/tk1125/fill_cap_labels.py` from `books.tsv`, `coins.tsv`, `cut.tsv`, `check.txt` of this directory; no engine number is new. Rule: design record `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md` § 7 (written before any run). Per book the label = capped net / uncapped net: ≥ 0.8 «real at 500 $», 0.5 – 0.8 «partly paper», < 0.5 «mostly paper at this size». A label, not a closure (В-282): under 0.8 the next step is the size axis (a smaller lot), not dropping the book. Measured (engine's own money, Oct 1 – Dec 18, lot 500 $).

## 1. The ratio label, engine end (capped net / none net)

| book | none net $ | row | rule name | net $ | ratio | label |
|---|---|---|---|---|---|---|
| off | 15338 | `fs` | side rules, no cap | 15059 | 0.982 | real at 500 $ |
| off | 15338 | `cap100` | P (cap 100 %) | 13518 | 0.881 | real at 500 $ |
| off | 15338 | `cap25` | S1 (cap 25 %) | 11800 | 0.769 | partly paper |
| off | 15338 | `cap100+P` | cap 100 % + coin ban P | 8239 | 0.537 | partly paper |
| stop | 9800 | `fs` | side rules, no cap | 9937 | 1.014 | real at 500 $ |
| stop | 9800 | `cap100` | P (cap 100 %) | 8715 | 0.889 | real at 500 $ |
| stop | 9800 | `cap25` | S1 (cap 25 %) | 7596 | 0.775 | partly paper |
| stop | 9800 | `cap100+P` | cap 100 % + coin ban P | 5105 | 0.521 | partly paper |
| c2 | 5964 | `fs` | side rules, no cap | 5881 | 0.986 | real at 500 $ |
| c2 | 5964 | `cap100` | P (cap 100 %) | 5068 | 0.850 | real at 500 $ |
| c2 | 5964 | `cap25` | S1 (cap 25 %) | 4721 | 0.792 | partly paper |
| c2 | 5964 | `cap100+P` | cap 100 % + coin ban P | 2906 | 0.487 | mostly paper at this size |
| c4 | 5608 | `fs` | side rules, no cap | 5518 | 0.984 | real at 500 $ |
| c4 | 5608 | `cap100` | P (cap 100 %) | 4879 | 0.870 | real at 500 $ |
| c4 | 5608 | `cap25` | S1 (cap 25 %) | 4560 | 0.813 | real at 500 $ |
| c4 | 5608 | `cap100+P` | cap 100 % + coin ban P | 2884 | 0.514 | partly paper |

- `fs` = side rules, no cap: F1 / F2 of the critic (taker price, side-aware touch); not a cap, same bars for completeness.
- `cap100` = P (cap 100 %): the capped book of the rule.
- `cap25` = S1 (cap 25 %): the lower row of the rule; the queue ahead is a convention.
- `cap100+P` = cap 100 % + coin ban P: a coin-removal row: a label column only (C1, C2), not a cap label.

## 2. The sign rule (P against S1, per book)

| book | P net $ | S1 net $ | P sign | S1 sign | reading |
|---|---|---|---|---|---|
| off | 13518 | 11800 | + | + | same sign: the sign is known |
| stop | 8715 | 7596 | + | + | same sign: the sign is known |
| c2 | 5068 | 4721 | + | + | same sign: the sign is known |
| c4 | 4879 | 4560 | + | + | same sign: the sign is known |

## 3. The model end (the unfilled rest of a maker exit valued at 0), cap 100 %: the pessimistic bound

| book | stored (none) $ | engine $ | model $ | model / stored | label at the model end | engine / stored | label at the engine end |
|---|---|---|---|---|---|---|---|
| off | +15338 | +13518 | +12306 | 0.802 | real at 500 $ | 0.881 | real at 500 $ |
| stop | +9800 | +8715 | +5027 | 0.513 | partly paper | 0.889 | real at 500 $ |
| c2 | +5964 | +5068 | +5193 | 0.871 | real at 500 $ | 0.850 | real at 500 $ |
| c4 | +5608 | +4879 | +4878 | 0.870 | real at 500 $ | 0.870 | real at 500 $ |

After the rest cap (the F1 fix) the engine end is the reading for a maker-exit rest; the model end is the lower bound. The `stop` book's label also depends on its stop exits, which no cap touches (stops are uncapped by design, README «Stops»): the count of stop exits over 100 % of the matching $ is measured without LYN only (critic record X2); not counted on this reference line.

## 4. LYNUSDT and AKEUSDT per capped book (rule: lots, lots cut, net, with and without the cap)

Rows `none` (no cap) beside `cap100` / `cap25`. `net cut $` = net of `none` minus net of the row for the coin (`cut.tsv`, `cut_usd`; negative = the row earns more). Lots part-filled per coin are not tabulated by coin (book level only, `books.tsv`): the cut is read as `lots` and `filled $` falling against `none`.

| book | coin | row | lots | filled $ | net cut $ | net $ | net Dec $ |
|---|---|---|---|---|---|---|---|
| off | LYN | `none` | 113 | 56500.00 | — | 1399.09 | 1474.72 |
| off | LYN | `cap100` | 93 | 42252.83 | 1298.59 | 100.50 | 172.78 |
| off | LYN | `cap25` | 83 | 33435.92 | 1373.92 | 25.17 | 101.09 |
| off | AKE | `none` | 189 | 94500.00 | — | 199.50 | 0.00 |
| off | AKE | `cap100` | 189 | 93773.80 | 38.33 | 161.17 | 0.00 |
| off | AKE | `cap25` | 188 | 90905.70 | 36.59 | 162.91 | 0.00 |
| stop | LYN | `none` | 108 | 54000.00 | — | 917.70 | 954.03 |
| stop | LYN | `cap100` | 89 | 40252.83 | 792.43 | 125.28 | 161.61 |
| stop | LYN | `cap25` | 79 | 31435.92 | 881.30 | 36.40 | 80.20 |
| stop | AKE | `none` | 181 | 90500.00 | — | 426.17 | 0.00 |
| stop | AKE | `cap100` | 181 | 89773.80 | -13.95 | 440.12 | 0.00 |
| stop | AKE | `cap25` | 181 | 87405.70 | -2.32 | 428.50 | 0.00 |
| c2 | LYN | `none` | 151 | 75500.00 | — | 442.50 | 589.58 |
| c2 | LYN | `cap100` | 131 | 60594.80 | 604.34 | -161.84 | -13.33 |
| c2 | LYN | `cap25` | 121 | 50830.48 | 580.80 | -138.30 | 2.10 |
| c2 | AKE | `none` | 259 | 129500.00 | — | -128.94 | 0.00 |
| c2 | AKE | `cap100` | 259 | 128773.80 | -34.07 | -94.86 | 0.00 |
| c2 | AKE | `cap25` | 259 | 125921.70 | -33.53 | -95.41 | 0.00 |
| c4 | LYN | `none` | 151 | 75500.00 | — | 230.10 | 334.52 |
| c4 | LYN | `cap100` | 131 | 60594.80 | 353.25 | -123.16 | -7.73 |
| c4 | LYN | `cap25` | 121 | 50830.48 | 334.83 | -104.73 | 5.52 |
| c4 | AKE | `none` | 260 | 130000.00 | — | -469.02 | 0.00 |
| c4 | AKE | `cap100` | 260 | 129273.80 | -18.33 | -450.69 | 0.00 |
| c4 | AKE | `cap25` | 260 | 126762.33 | -11.69 | -457.33 | 0.00 |

**LYN December capped net, per the rule** (reference only: LYN is out of the primary universe by В-356, «лин не может быть в выборке. это неторгуемо»):

| book | cap100 Dec $ | label | cap25 Dec $ | label |
|---|---|---|---|---|
| off | +172.78 | > +100: show him those lots | +101.09 | > +100: show him those lots |
| stop | +161.61 | > +100: show him those lots | +80.20 | 0 – +100: no label in the rule |
| c2 | -13.33 | ≤ 0: consistent with his word | +2.10 | 0 – +100: no label in the rule |
| c4 | -7.73 | ≤ 0: consistent with his word | +5.52 | 0 – +100: no label in the rule |

The «show him those lots» rows: the LYN lot extremes under the cap are in the README (lines «LYNUSDT lines»); the December lots of every row are in `top-lots.tsv`.

## 5. S2 and the coin-removal row

- **S2** (rungs not armed when the 5 minutes before the entry traded < 10 k$): not measured in this pass (no S2 row among the 20 cells); the rule asks lots ≥ 20, from ≥ 3 coins or ≥ 2 months, with a capped net ≤ 0 before it may become a rule — nothing to read.
- **`cap100+P`** (coin ban by the median traded $ per minute of the 7 days before, 2 000 $, daily block): a pooled statistic by coin, so by C1 / C2 a label column and not a removal; its ratio is printed in § 1 only for the reader, it is not a book label of the rule.

