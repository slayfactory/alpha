# TK-1125 verifier: the risk row on February - July, `t3/tk1125-risk-feb-jul` @ 4473c0433

**Verdict: LAND.** Every number of the fine step came out of my own count to the cent. LS yes, LST yes by the frozen rule. The largest fall goes down for LST and not for LS, as the page says. No look-ahead found in the size rule. Five small things to mend below; none moves a number.

Owner words: «я про новое. что снизит рисковую нагрузку» · «поверхностные выводы ложно положительные ложноотрицательные не нужны» · «не забывай проверять себя в спеке на хуйню»

- Scope vs owner words: one frozen row read on the new months, its reader mended to the frozen pool, the first two readings kept as history. Nothing on the site, no word on the money. Minimal.
- Speed first: no engine turn, no lock, 2 threads. My lots, books and prints of 181 days in 134 s, the tables in 5 s. The sample from the vendor's raw hours ran beside the writing.

Own code and outputs: `kb/task/TK-1125/risk-feb-jul-verify/` (`fj.rs` + `read.rs` = lots, charge, $ behind, take, 500 $ rule, falls, bands; `bk.rs` = a warm book from raw hours; no crate of the project). Days read: 1 February - 31 July and 1 October - 18 December 2026. All numbers measured on stored fills, unless labelled.

## 1. The rule read is the frozen one: yes
- § 4 of `new-days-freeze.md` has not changed since 663a73301. The pool of the charge is cell 1504's walked lots alone: `row.rs` passes `charge_cell` (1504 by default), `load_charged` gives the run's own lots no say. My charge by bands of volume: 118 / 76 / 73 / 77 / 53 bps over 11 910 walked lots.
- The first two readings stand under «History». Both gave yes / yes too, so the wrong pool changed no word and no choice of rows.

## 2. The numbers: equal
| fine step | $ page / mine | fall | mean of five | minuses | times live's | the wider band, page / mine |
|---|---|---|---|---|---|---|
| live | 2 141.19 / 2 141.19 | 68.06 / 68.06 | 59.64 / 59.64 | -2 613.0 / -2 613.0 | 1 | |
| LS | 1 929.87 / 1 929.87 | 71.71 / 71.71 | 53.17 / 53.17 | -1 629.4 / -1 629.4 | 1.20 / 1.20 | 1.11 - 1.30 / 1.11 - 1.30 |
| LST | 1 990.19 / 1 990.19 | 53.00 / 53.00 | 36.68 / 36.68 | -1 261.4 / -1 261.4 | 1.42 / 1.42 | 1.29 - 1.56 / 1.29 - 1.56 |
| LST, arrival ms dead | 1 969.43 / 1 969.43 | 55.97 / 55.97 | 37.28 / 37.28 | -1 273.7 / -1 273.7 | 1.40 / 1.40 | 1.28 - 1.54 / 1.28 - 1.54 |

At the 2.5 % end the answers are the same (1.10 and 1.27). Every contract without the BABYUSDT lot: 5 026 / 4 511 / 4 474 $, falls 123 / 78 / 57, equal. With the charge left out: 2 217 / 1 990 / 2 031 $, equal. Seen days by the new pool: 954.16 / 924.45 / 912.41 $, falls 52.4 / 32.0 / 32.0, ×1.30 / ×1.58, equal.

## 3. Does the fall go down?
**LST: yes, and it is not one or two days. LS: no.** Over drawn 3-day blocks (my draws):

| row less live | seen | 5 / 50 / 95 % | smaller fall in |
|---|---|---|---|
| LS, the fall | +3.7 | -51 / -18 / +6 | 91 % |
| LS, against live made smaller to the same $ | +10.4 | -42 / -10 / +14 | 76 % |
| LST, the fall | -15.1 | -79 / -37 / -15 | 100 % |
| LST, against live made smaller to the same $ | -10.3 | -78 / -32 / -10 | 99.7 % |

| left out | live $ / fall | LS | LST | live made smaller to LST's fall, $ |
|---|---|---|---|---|
| nothing | 2 141 / 68 | 1 930 / 72 | 1 990 / 53 | 1 667 |
| February | 2 014 / 68 | 1 838 / 72 | 1 859 / 53 | 1 568 |
| March | 2 103 / 67 | 1 858 / 72 | 1 833 / 53 | 1 671 |
| April | 1 489 / 68 | 1 317 / 54 | 1 436 / 37 | 808 |
| May | 1 681 / 68 | 1 543 / 72 | 1 663 / 53 | 1 309 |
| June | 1 621 / 68 | 1 461 / 72 | 1 498 / 53 | 1 263 |
| July | 1 813 / 68 | 1 632 / 72 | 1 662 / 53 | 1 412 |
| live's worst five days | 2 317 / 54 | 2 024 / 49 | 2 031 / 42 | 1 812 |
| LST's worst five days | 2 262 / 57 | 2 046 / 49 | 2 084 / 33 | 1 320 |
| 22 - 27 March and 5 June | 2 133 / 67 | 1 919 / 72 | 1 938 / 53 | 1 695 |

- **Four grids apart:** live 67 - 69, LS 71 - 73, LST 52 - 54 $. They hold the same lots: four looks at one episode, not four trials.
- **Where the falls are:** live's deepest is 22 - 26 March (SIRENUSDT, A2ZUSDT) with 5 - 8 April (KOMAUSDT) as deep (68 and 68 $). LST takes March from 68 to 37 $ and April to 53. LS leaves April at 72.
- **Which lever does it: the take.** On live alone, without the other two, it gives 2 250 $, fall 58, ×1.13 [1.08; 1.19]; its fall is smaller in 99.6 % of the draws. The short life alone: 2 047 $, fall 74. Life and size take a third off the sum of the minuses (-2 613 -> -1 629) and nothing certain off the largest fall.
- **Why the size rule misses the worst lot:** KOMAUSDT, 5 April, -23.7 $, the same in all three rows. 45 172 $ stood behind it 5 ms before the arrival (border 35 425, so full size) and 0 at the arrival.
- **The take must be fast (model: the same prints, a later start):**

| the take stands after the fill, ms | $ | fall | times live's | live made smaller to that fall, $ | smaller fall than live at equal $ |
|---|---|---|---|---|---|
| 8 (the page) | 1 990 | 53 | 1.42 | 1 667 | 99.7 % |
| 12 | 1 870 | 58 | 1.31 | 1 829 | 98 % |
| 20 | 1 836 | 58 | 1.29 | 1 829 | 97 % |
| 50 | 1 791 | 58 | 1.25 | 1 829 | 96 % |

388 of the 1 725 lots the take pays are paid first in the very ms it arrives. The yes holds at every row of this table; the gain over simply trading smaller, on the path as it was, is gone at 20 ms.

## 4. Look-ahead, clocks, lots without a book
- **The size:** the book 30 and 90 ms older gives LS 1 934 and 1 932 $, ×1.20, fall 72. So neither the last ms nor a shift of clocks up to 90 ms carries the answer. A book 100 ms AFTER the arrival would give ×1.46 and a fall of 47: that is what a look ahead looks like here, and the page is not there.
- **The extreme:** in all 3 300 fine-step orders of the life its price was on the tape at or before the send; in none later.
- **The clock:** the send is the ms of the print that gives the signal, all 4 ms are the way to the exchange. It is the clock of the look, not of this row.
- **The stored warm books against the vendor's raw hours:** 50 sends (every 60th, the lots of the falls of March and April, the empty ones): 45 books, the same $ behind in 45; 2 with one side empty and 3 with no file at the vendor, the same in both. The best price differs in one (SIRENUSDT, 25 March, 2.194 against 2.227); it only serves the 10 % check and changes nothing there.
- **Kept at full size without a count** (four grids, fine step, LS): no book 84 lots, +47 $ a grid; **a stop past 10 % 308 lots of 3 300, +286 $ a grid of 1 930**. The rule says so; the page does not say how many. With those 308 cut as well: LS 1 922, LST 1 982 $, falls the same, ×1.20 / ×1.42.
- **Charged lots:** 146 in live (+62 $ a grid), 112 in LS (+85), 112 in LST (+81).
- No lot without a print in its hold, no day of the tape missing.

## 5. Code, tests, merge
- `lots.rs`, `money.rs`, `row.rs`, `recheck.rs`, `books.rs` read; they do what the page says. `run.sh` / `srv.sh`: on a new range the reader's sha256 is pinned (`9b7cc098…`, the file on srv has it), `RISK_OUT` / `RISK_BIN` are dropped, a day of a lot without ticks stops the reading (21 333 rows, 0).
- **No test would fail if the size rule or the pool were wrong.** The tests cover the take's prints, the freed half, the falls, the ratio band and the yes. `money::scale` with its two borders, `books::answer` and `load_charged` have none, and the wrong pool was the error of the first reading.
- The hand merges: no function, type or constant of either side is lost (`STANDS_MS` became 2 × the flight). The card has no conflict marks; both sides' lines stand, each once.
- CI on 4473c0433: GC and Quality success. Merge with master 5e7e11de5: clean. `kb.py check`: 0 errors.

## To mend (none blocks)
1. Two tests: a lot at half the border gets half its size (long and short, no book = whole); a charge taken from cell 1504 and not from the run's own lots.
2. The page: the count of lots with a stop past 10 % (308, 286 $ of LS).
3. The page: which lever cuts the fall (the take alone, above) and what a later take costs. It answers «что снизит рисковую нагрузку» better than the three together.
4. The page: «four grids» are the same lots.
5. The page's «not yet read by a verifier» and the card's «Next: verifier» are out of date with this record.

## Paths
- The take on live without the other two levers is the cheapest to run and the only one of the three that keeps all of live's $ (2 250 against 2 141; seen days 954 against 954, fall 42 against 52). It was not a row of the frozen page, so here it is a reading after the fact: a hypothesis for days after 25 December.
- The size rule asked again on the way (cancel when the $ behind vanish) reaches the KOMAUSDT kind of lot; the 0 $ at the arrival shows there is something to see.

## Not checked
The queue and rejects of the take; whether 8 ms after the fill can be had live; the `exits` side of the warm books (the look's record has it); the sums by month and by side beyond the fine-step $ of each month.
