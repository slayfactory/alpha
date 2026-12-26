# TK-1125, verifier: H-598, the quiet falls through their own book

Head 2558d2f2e166af127a560b2a917ad9dd89333ce5, branch `t3/tk1125-quiet-book`. Page `kb/task/TK-1125/quiet-book.md`, code `looks/src/tipquotes/quietbook.rs`, rows srv `/data/tk1125/quiet-book/`. GC and Quality are a success on this SHA. Days read: 1 October - 18 December 2026; 24 Dec not opened. Nothing fetched.

**LAND. Every lot of the page is the same by my own code. No money is shown by any of the three entries, but the «no» has three strengths: the market entry loses for certain, the quote entry is at zero or a little under, the named row is not told from zero: its minus is one evening. Known at the send, the quote entry gives -0.026 R, not -0.002. Five ready texts, none turns a reading round.**

- Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» - none of the three entries pays; at 5 $ of risk a lot of the named row loses up to 40.5 $, of the quote entry 34.7 $; half size with a take half back at most 17.3 $; «ложно положительные ложноотрицательные не нужны» - both sides are attacked below: the look-ahead (too kind), 4 December and the bands by days (too harsh).
- Speed first: base = my H-597 readers and the books on disk; 8 929 moments x 5 entries x 16 ways out in under a minute on 4 threads, tables in seconds, 0 GB fetched. The page's run was not started again.

All figures are measured, R a lot, on seen days, unless marked. Bands: 2 000 draws, whole days as clusters unless marked.

## Ready texts (not a condition of the landing)
1. **«Result», after «without the best 3 coins or the best day -0.107».** «The other way too: without the worst evening, 4 December (315 of 1 544 lots, -0.52 R each), the row is +0.028 [-0.089 .. +0.124]. By whole days, not coin-days, it is -0.083 [-0.254 .. +0.101]: not told from zero, no proven loss (verifier).»
2. **«Entries», instead of «so it is an upper bound».** «so it is an upper bound. With our side's last print in place of the quote (known at the send) 61 of 100 are filled and a lot pays -0.026 [-0.110 .. +0.056]. On 1 - 10 November (414 falls), by the best quotes with their own ms, +0.084 a lot becomes +0.015; the look-ahead is 0.054 R a moment [-0.005 .. +0.119] (verifier).»
3. **«One 500 $ deposit», after the quote falls.** «The +78 $ over live alone is the look-ahead: with the last print the same deposit makes +769 $ (fall 334), 158 $ less than live alone; the quote falls alone -64 $ (verifier).»
4. **«A candidate only».** «Half size, take half back: with the last print +0.043 [+0.001 .. +0.080] (rises -0.069), so the look-ahead does not make it; but October +0.089, November +0.047, December -0.010, without the best five days +0.013. The best of 144 rows is as good by chance in 10 of 100 (model). Fine step with a limit after 10 s: on 1 - 10 November, days this page left out, -0.021 [-0.107 .. +0.079] on 104 lots, by the quote known at the send -0.006; as good by chance in 23 of 100: dropped from the candidates (verifier).»
5. **`new-days-freeze.md`, one line beside, with no say in the money.** «Watched only: quiet falls (24 h $ under 55 969 438), post-only at our side's last print at the send, moved once after 100 ms, gone 1 s after; half size; take half of the way back, 60 s, then market. Expected +0.02 .. +0.04 R; the rises beside must stay under it.»

## Item 1. The «no»: my own reader on the same lots
Own tape walk, own colour of live's way out, own fills and exits, the page's kept books (`books2/`).

| entry | lots of the page | the same fill, size and ms | the same $ in 12 ways out |
|---|---|---|---|
| limit at the extreme | 2 868 | 2 868 | all priced ones |
| limit at the touch | 3 698 | 3 698 | all priced ones |
| post-only at the quote | 7 504 | 7 504 | all priced ones |
| market | 8 684 | 8 684 | all but one (GUA, a rise: one grid has no book by mine, -159.9 $ by the page's) |

| falls | by coin-days | **by days** | without 4 December | without the best five days | days above zero | median |
|---|---|---|---|---|---|---|
| named row (1 544) | -0.083 [-0.163 .. -0.000] | **-0.083 [-0.254 .. +0.101]** | +0.028 [-0.089 .. +0.124] | -0.177 [-0.315 .. -0.009] | 33 of 69 | -0.55 |
| quote, live's way out (4 049) | -0.002 [-0.035 .. +0.033] | **-0.002 [-0.065 .. +0.058]** | +0.030 [-0.007 .. +0.065] | -0.031 [-0.085 .. +0.021] | 38 of 69 | +0.04 |
| market (4 653) | -0.172 [-0.198 .. -0.144] | **-0.172 [-0.258 .. -0.093]** | -0.118 [-0.151 .. -0.087] | -0.186 [-0.269 .. -0.107] | 14 of 69 | -0.08 |

| falls, by days | October | November | December |
|---|---|---|---|
| named row | +0.128 [-0.026 .. +0.249] | -0.085 [-0.293 .. +0.138] | -0.284 [-0.425 .. +0.027] |
| quote | +0.068 [+0.011 .. +0.125] | +0.013 [-0.064 .. +0.080] | -0.089 [-0.162 .. +0.010] |
| market | -0.095 [-0.150 .. -0.041] | -0.102 [-0.162 .. -0.050] | -0.281 [-0.377 .. -0.132] |

- **Not a false negative of the price.** The check on live's orders is +0.038 R (kind, not harsh); on 1 - 10 November the next message stands 0.01 R from the best quote with its own ms (H-597 record).
- **It may be one of the sample for the named row only:** up to +0.10 R a lot is inside the band by days. Ten more days, 1 - 10 November by the quotes: +0.109 [-0.231 .. +0.320] on 122 lots, without its best five days -0.497. All 79 days together: -0.07 on 1 666 lots.
- **The rises lose by every entry** (named -0.325, quote -0.121, market -0.234 by mine and -0.242 by the page's, the one GUA lot), also without the best five days. Falls less rises: 0.24, 0.12, 0.06 - 0.07.

## Item 2. The look-ahead of the quote entry

**1 - 10 November, the 414 quiet falls**, live's way out, priced by the quotes for all rows alike:

| the price we post at | filled, of 100 | R a lot | R a moment, less the page's rule, by coin-days |
|---|---|---|---|
| the next message (the page's rule) | 78 | +0.084 [+0.008 .. +0.140] | |
| **the best quote stamped by the send** | 71 | **+0.015 [-0.088 .. +0.086]** | **-0.054 [-0.119 .. +0.005]** |
| the same, 3 ms old | 64 | -0.001 [-0.051 .. +0.041] | -0.066 [-0.115 .. -0.021] |
| the same, 8 ms of flight | 66 | -0.001 [-0.080 .. +0.057] | -0.066 [-0.124 .. -0.013] |
| the last book message + 3.3 ms | 54 | +0.035 [-0.048 .. +0.114] | -0.047 [-0.105 .. +0.006] |
| that message cut by the prints since | 63 | +0.095 [-0.080 .. +0.251] | -0.005 [-0.072 .. +0.060] |
| our side's last print | 67 | +0.050 [-0.105 .. +0.166] | -0.032 [-0.097 .. +0.031] |

Rises by the known quote -0.171. The market entry on these days: -0.174 [-0.230 .. -0.112], 0 days of 10 above zero.

**The 69 days** (4 800 falls; the last book message at the send is not on disk for these moments, so the last print):

| | filled | live's way out, a lot | rises |
|---|---|---|---|
| next message | 84 | -0.002 [-0.065 .. +0.058] | -0.121 |
| last print | 61 | -0.026 [-0.110 .. +0.056] | -0.180 [-0.236 .. -0.116] |

- The same moments, no fill = 0: -0.016 against -0.002, difference -0.014 [-0.033 .. +0.005].
- **So of -0.002 the look-ahead is 0.014 R a moment by the last print, up to 0.054 by November's exact quotes** (where the last print itself was 0.022 kinder than the quote). The true row is between about -0.03 and -0.07 R a lot (model: November's difference put on the 69 days).
- 61 of the 2 895 last-print lots with live's way out, 1 500 with the take, leave at a ms with no kept book. They are priced by the tape's last print moved by the mean difference on the page's own quote lots (by way out, side and reason). On the page's quote lots this gives +0.003 for -0.002 and +0.031 for +0.035. Without this repair the take reads +0.111: only its winners have a price. A trap for the next reader.

## Item 3. The two candidates

| | page's rule, 69 days | last print, 69 days | 1 - 10 November: next message / known quote |
|---|---|---|---|
| **half size, take half back**, all falls | +0.035 [+0.007 .. +0.067] | +0.043 [+0.001 .. +0.080] | +0.114 / +0.055 [-0.037 .. +0.124] |
| - rises | -0.036 | -0.069 [-0.104 .. -0.029] | -0.015 / -0.009 |
| - months | +0.066, +0.040, -0.003 | +0.089, +0.047, -0.010 | |
| - from 16 November | +0.011 [-0.016 .. +0.048] | +0.003 [-0.050 .. +0.043] | |
| - without the best five days | +0.013 [-0.008 .. +0.038] | +0.013 [-0.025 .. +0.054] | +0.003 / -0.065 |
| **fine step, limit after 10 s** | +0.082 [-0.001 .. +0.157] (482) | +0.097 [-0.033 .. +0.218] (344) | **-0.021 [-0.107 .. +0.079] / -0.006** (104 / 89) |
| - without the best five days | +0.017 [-0.056 .. +0.086] | +0.007 [-0.116 .. +0.118] | -0.127 / -0.196 |

- **Chance** (model: 144 rows = 4 entries x 12 ways out x all, fine, coarse; whole days with random signs around zero; the largest t kept): the first candidate is the best of all, t 2.38, and as large somewhere in 10 of 100; the second t 2.03, in 23 of 100.
- **First: worth a line that is only watched.** It holds the sign without the look-ahead, on the 69 days and on the ten; on the 69 the rises go the other way; its cost and slip are 0.010 R where live's way out pays 0.072. It is small and gets smaller by month. A true +0.035 is seen with 80 % on the 181 days of stretch (a), +0.045 on the 108 of (b) (model). It must not carry a money decision.
- **Second: no place.** The ten days the page left out give nothing, and the best five days of 68 carry it.
- What could be tried next: the same maker-in, maker-out pair with the quote taken from our own feed; the evening of 4 December as its own class (many coins at once) before any filter is named.

## Item 4. The deposit
Own walk of the 500 $ (lots by fill time, live first in one ms, the mean of four grids):

| deposit | trades | won of 100 | $ | largest fall |
|---|---|---|---|---|
| live alone | 365 | 58 | +927.4 | 46 |
| live + quote falls, the page's way | 3 790 | 54 | +1 005.2 | 167 |
| the same, each grid's own way out | 3 787 | 54 | +999.8 | 190 |
| **live + quote falls, last print** | 2 746 | 53 | **+769.2** | **334** |
| quote falls alone: page's rule / last print | 3 441 / 2 399 | 54 / 52 | +165.5 / -64.3 | 371 / 519 |
| live + market falls | 3 992 | 48 | -1 234.8 | 1 449 |
| live + named falls | 1 544 | 45 | +527.0 | 381 |
| live + first candidate: page's rule / last print | 4 023 / 2 984 | 64 / 61 | +1 097.9 / +1 074.4 | 83 / 136 |

- The page's figures stand. Its +78 $ for 3.6 times the fall is no gain once the price is one we knew: -158 $ and 7 times the fall.
- The first candidate adds +147 $ for 3 times the fall: the same chance as in item 3.

## Item 5. The merge
- Master b622bc8e5 and 84a103e01 are both inside. Master against the head: 32 files, 4 996 lines added, **0 taken away**: the card has all of master's lines and two more (H-597, H-598), `looks/` has all of master's stages and six more.
- My five texts of H-597 are in `quiet-falls.md` and the record with its files is in. A merge with today's master has no conflict.
- The merge commit e6aab8843 was red (three lint findings), the head is green.
- The order of the freeze is as the page says: amendment 2 was pushed 08:49:58, the lots by it were written 09:06:52 UTC; -0.140 and +0.588 were read before it, and the page tells it.

## Not checked
- The vendor's hours were not fetched and rebuilt again. What speaks for the kept books: the way of all priced falls by them is +26.2 bps, by my own H-597 rebuild of a random half +24.3. The last message at the send for the 69 days. Other sizes than 5 $ of risk.

Files: `kb/task/TK-1125/quiet-book-verify/` (`qv.rs` = every lot, `qs.rs` = the tables, `o-*.txt` = the outputs: `cmp`, `main`, `rows`, `nov`, `novrows`, `dep`, `max`, `parts`).

LAND t3/tk1125-quiet-book 2558d2f2e166af127a560b2a917ad9dd89333ce5
