# TK-1125 verifier: back inside the extreme or beyond it (H-516, PS-1528) and leaving early without a liquidation (H-491, PS-1526), 23.12.2026

Object: `t3/tk1125-back-inside` @ cbed1a6823515047071bf39fdf5ecf200e28511a (19 files; it holds `t3/tk1125-no-liq-exit` @ 1e7297bcb). Notes: `kb/task/TK-1125/back-inside/back-inside.md`, `kb/task/TK-1125/noliq/no-liq-exit.md`.
**Verdict: LAND.** Every number I recounted is the notes'. One sentence of H-516 says less than its own table (section 5, text 1); both readings by the pages' rules stand.
Scope vs owner words: «надо подумать чем отличается просто рост на 5% условно, откат, закол хая, и возврат обратно под палку, от оч сильного роста на условные 5 процентов и потом импульсный перехай» - the split is counted both ways, before and after the moment, long and short apart. «таймер мне совсем не нравится» - no fixed moment is made a rule.
Speed first: no engine, no build; stored lots and the tick store on 2 threads. My tape pass over 5 271 lots took under two minutes a part, the recounts 6 and 34 s.
CI of the head SHA: GC success, Quality success. The nine tables of the branch are the files on srv (md5).

## 1. H-516: the state, the left price, the held price
Own decoder of the tick store and own code, all 1 317.75 lots a grid:
- **Held end:** 0 lots differ from the stored net.
- **Look-ahead: none.** The state is read from the last print strictly before the close; the left print is never earlier than the close + 4 ms (30 127 of 30 127 open moments). Median 12 ms after it, 90 % within 130 ms.
- In 35 moments the left print comes after the rule itself has left (thin tape, up to 11 s). Without them the first-bar mean is 0.187 instead of 0.186.
- Every cell of all / long / short / wild / not wild (135 cells): lots, left, held, difference, МПП and МПУ equal to 0.00005 R.
- **Bands** with another generator: ends within 0.055 R on cells of 10 lots a grid and more; no sign changes that the reading rests on.
- **Order:** the page is of 15:58 UTC, the tables of 16:39.
- **Reading as written:** none of the three states has a band wholly below zero at any moment on all lots. The cells below zero elsewhere are the ones the note lists (I did not recount fine step and «without the best coin»).
- Leaving 8, 20 or 50 ms after the close instead of 4 moves the means by at most 0.09 R (inside: 0.02) and no reading.
- Lots exactly at the extreme count as inside (15.75 a grid at the first bar, 7.25 at the fourth). Strictly inside: +0.181 and +0.216, the same.

## 2. What the H-516 note words wrongly
«Beyond the extreme ... holding it is worth about the same: held less left is small against its band at most moments» is right for «beyond by more» and wrong for «beyond by less than half of the stop». There the band is wholly above zero at **six of nine** moments, five of them neighbours:

| bar | 1 | 2 | 3 | 4 | 6 | 8 | 12 | 20 | 40 |
|---|---|---|---|---|---|---|---|---|---|
| held - left, R | +0.31 | +0.08 | +0.09 | +0.19 | +0.22 | +0.31 | +0.43 | +0.22 | +0.14 |
| lower end | +0.11 | -0.09 | -0.07 | +0.01 | +0.03 | +0.06 | +0.21 | +0.00 | -0.04 |

Bars 4 and 20 are on the edge (my draws: +0.004 and -0.011). So a small overshoot is not a reason to leave: holding gains there as it does inside. This is the other way round from the thesis, so nothing is to be built from it either.

«Beyond by more» is 7 - 55 lots a grid, 2.8 SE 0.24 - 0.52 R up to bar 20: a loss of 0.2 - 0.5 R by holding would not be seen. The one cell with a band below zero is bar 4 at the stored book's price, -0.24 [-0.44 .. -0.03].

The column «with the book's held end» takes the book for the held exit and the tape for the left one. A real leaving would pay the book too, so the column leans against holding; at the tape on both ends the two are even.

## 3. H-491: the two tests
Own pairs, own marks from the liquidation hours, own bands:

| | the note | mine |
|---|---|---|
| lots: no file / after the end / OLD / NEW | 147 / 144.25 / 236.25 / 790.25 | the same |
| tested; `none` / `has`; wild | 418.5; 274.5 / 144; 33.75 / 62.5 | the same |
| test 1, R | -0.092 [-0.243 .. +0.032], p 0.93 | -0.0924 [-0.238 .. +0.035], p 0.92 |
| test 2, R | +0.050 [-0.162 .. +0.257], p 0.31 | +0.0500 [-0.169 .. +0.262], p 0.31 |
| window to fill + 1 s: 1 / 2 | -0.068 / +0.088 | -0.0677 / +0.0876 |
| October / later / without best coin / best block | -0.045 / -0.117 / -0.114 / -0.104 | the same |
| `has`, quick less slow | -0.18 [-0.37 .. -0.02] | -0.184 [-0.374 .. -0.028] |
| wild `none` | +0.03 (34) | +0.033 [-0.276 .. +0.343] (33.75) |
| every lot at fill + L: inside / beyond | +0.75 (856) / -0.75 (462) | +0.746 / -0.748 |

- **Mark:** rows count by the time they were received. With the decision 4 ms earlier (the order's flight) no tested lot changes its mark.
- **Order:** page 14:48 UTC, blind tables 15:22, blind commit 15:23:49 (CI started 15:24:04, red on one lint, a type alias, fixed in 1e7297bcb), first money folder 15:39. The gate prints a spread and no mean.
- **Word as the page has it:** neither test is seen, so «not seen, under 0.20 / 0.30 R not excluded». The band of test 1 ends at +0.03 R, as the note says.
- **87 R:** `macd-exit/recheck-main1.tsv` has the quick exit at -44.7 [-75.9 .. -19.6] on the fine step and **-86.7 [-134.6 .. -43.1]** on every contract; my pairs give -86.66. The note's correction of the page is right.
- One coin, JCTUSDT, gives -14.5 of the -25.4 R a grid of test 1; without it -10.9 R are left, still below zero.

## 4. Code
`look` reads the state by `partition_point(t < close)` and the left print from `close + 4`; `mark` asks `recv <= decision`; `fires` asks fill + 1 200 ms and before the slow exit. Unit tests cover each of the three edges. `load_hours` only reads the listed hours in parallel. As the pages have it; the notes list where the code chose a reading.

## 5. Texts
1. `back-inside.md`, second plain fact: replace «Beyond the extreme, what is left there is negative (-0.16 to -0.68 R) and holding it is worth about the same: held less left is small against its band at most moments. The state is the price.» by «Beyond the extreme, what is left there is negative (-0.16 to -0.68 R). Beyond by less than half of the stop, holding still gains over leaving: +0.08 to +0.43 R, band above zero at six of nine moments (bars 1, 4, 6, 8, 12, 20). Beyond by more (7 - 55 lots a grid) the two are not told apart: under 0.24 - 0.52 R not excluded. No state asks to leave: the state is the price.»
2. The same note, under the tables' heading: «"With the book's held end" prices only the held exit by the book, the left one by the tape: it leans against holding.»
3. Chronicle L-1111 (an amendment): the line «Beyond the extreme ... holding is worth about the same as leaving» as in text 1.
4. Chronicle L-1110 (an amendment): point 1 says «Blows of a wild minute without a liquidation»; -0.092 R on 274.5 lots is **every** blow without a liquidation of its side. The wild ones alone are 33.75 lots, +0.03 [-0.28 .. +0.34], a row without a word. The title's «wild» goes too.

## Not checked
The engine's fills and the stored book prices; the cuts fine step and «without the best coin» of H-516; the halves (noise, $ of the blow, median second) of H-491; OLD against 260 events instead of all 329 (the note says so; 236.25 lots against the critic's 235).
