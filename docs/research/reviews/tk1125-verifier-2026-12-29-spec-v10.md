# TK-1125 verifier: spec v10 and the repair R5, `t3/tk1125-spec-v10` @ 8dc6c78c24b01b0bfec0cce2173394c73224320a

**LAND, with six texts.** No rule and no number of the page is wrong. A robot written from v10 alone makes the engine's trades and its money; the six texts of §5 sharpen it.

Owner words: «пока собираешь параллельно спеку провалидируй» · «нужна максимальная правдоподобность движка» · «не забывай проверять себя в спеке на хуйню»

## 1. The rules against the code

Read against the code of the head SHA, not against v9. The trades had been replayed from the text the same day (`tk1125-verifier-2026-12-29-spec.md`: 60 of 60 lots, 1 216 cut decisions); that replay used the texts which are now in v10. It was not run again.

| rule | verdict |
|---|---|
| 1.6 still coins | the repaired rule is in; the last clause is too wide (text 1) |
| 6.3 refusal | both prices are in, as `quote.rs` `judge`, `crosses`, `listed` have them |
| 6.5, 7.1, 8.3 | hold |
| 9.1 - 9.4, 9A | hold; the charge at the stop is in |
| 10, 12.3, 13.1 | hold |
| 11.4 | the last print of our side, the 14 distances, 12 % past the last one, the size before 8.3: all in |
| 14 brake | numbers hold (`brake.rs` `LAUNCH`); what the half is taken of, and when, is not said (text 2) |

- **My 15 texts: all in.** Text 9 is replaced by the repaired rule, as it should be.
- **The critic's section 6: all in**, but for «not bounded» in 9.1, which is replaced and said.
- **The two contradictions are settled rightly.**
  - Sends nobody judged: 6 | 2 at 4 ms, 11 | 2 at 8 ms (`post-only.md`, lines 161 and 210). My record gave the 8 ms figures: **my fault**.
  - The stop: the engine does hold it in [0.3 %, 5 %] (`riskexit.rs:239`). «Not bounded» would have been wrong for a robot, on one lot of 1 963.
- Every function v10 names exists at that SHA.

## 2. R5

**The code does what the sentence says.** The band of unknown volume, and a band under 20 walked lots, no longer has a charge of its own; such a lot takes that of all bands together.

**The test** on srv, the head's source: 33 of 33 pass. With the one repaired line taken out: the new test fails at `recheck_tests.rs:301` (the thin band), the other 32 pass.

**No other lot moves.** The charge of the five known bands is the same number before and after; the smallest of them holds 729 lots in February - July and 216 in October - December, so the 20 never acts there.

| charge of an unknown volume, bps | walked lots | before | after |
|---|---|---|---|
| February - July | 99 | 50.5 | 91.8 |
| 1 October - 18 December | 1 | 0.0 | 137.6 |

**Its price, counted again** (my own patch of the page's feed at 4 ms, grid 0, the page's counter):

| lot | before, $ | after, $ | moved |
|---|---|---|---|
| CTUSDT long, 1 October | +10.15 | +6.20 | -3.94 |
| CTUSDT short, 1 October | +5.95 | +3.05 | -2.90 (three grids of four: -2.2 in the mean) |
| BSBUSDT short, 25 March | +4.05 | +3.09 | -0.95 |
| STARUSDT short, 14 May | +2.04 | +1.06 | -0.98 |
| SLXUSDT long, 1 June | +6.86 | +5.87 | -0.98 |
| ZESTUSDT short, 4 June | +3.44 | +2.89 | -0.55 |

- Six of the seven are repeated. The seventh, AZTECUSDT long, moves on two grids only and not on grid 0; by arithmetic -1.42 $ on each, -0.7 in the mean.
- The sums agree with the page: **-4.2 | -6.1 $ in the mean of four grids** (page: -4.1 | -6.1). No other lot of grid 0 changed, the fall is the same.
- With the brake I did not run the count. The page's 4 362 | 1 366 is what the same lots give from 4 365.95 | 1 372.12.

**Is a band of 99 lots good enough to stand alone? No; the page is right to pool it.**
- The 99 lots are **25 sticks of 11 coins, one day a coin**, each counted up to four times. The charge rests on the worst quarter, 25 lots.
- One coin carries it: without AIGENSYNUSDT it is 34 bps, not 50; without any other coin 51 - 56.
- Kept alone, the band would give back 4.1 $ of 4 608 in February - July (0.1 %). Pooling is the harsh side. By the rule's words it is also the plain reading: an unknown volume is no volume band.

## 3. Sections 14 - 17 against their pages

- **14:** 4 / 2 % and 7 / 3.5 %, one second step that does nothing on the seen days: `brake.md`, the critic's row. Hold.
- **15:** 20th lot, 8.6 %, 20 $, 7 %, 100 lots, 0.540 x lots - 13.6, 3.0 | 25.3 % within 300 lots at 6 ms: `launch.md` lines 170 and 195. Hold.
- **16:** all four rows equal `delay-tail.md` (lines 15, 16, 113, 122). «The plan» is the row with the measured tail and says it is the critic's model. The road of 2.2 ms (2.7 in a crowd) and 130 - 150 ms of `@aggTrade`: hold.
- **17:** equal to my replay, and to the engine's own lot in `week-dec28.md` (377 $, +19.11 $, 21:42:53 GMT+4 = 17:42:53 UTC). «Bought back» corrects a wrong word of mine.
- **With `week-dec28.md`:** the still-coin rule, the lost half hour and the missing MAGMA stick read the same on both pages.

## 4. The rest

- **2025:** in `clean-2025.md` only the link to v9 moved. `pins.md5` and `srv.sh` are untouched, and `srv.sh` refuses any other binary, so **R5 cannot reach that run**. It keeps the charge before R5, by its own frozen words («a band with no walked lot takes all bands together»). v10 does not say so (text 3).
- **CI on the head SHA:** GC success, Quality success. `kb.py check`: 0 errors, 5 old warnings.
- **Merges:** clean with `origin/master` ee64d042a, `origin/t3/tk1125-three-tops` b7b054130 and `origin/t3/tk1125-dec28` 565f4331a.
- The February replay cited in v10 (387 of 387 lots equal) stands on `t3/tk1125-three-tops`; I read the table there (`neighbours.md:53-54`; the $ equal on 385) and did not repeat it.

## 5. Texts to put (none blocks)

1. **1.6, the last clause.** «a day that neither holds stops the reader with an error» → «a day that neither holds stops the reader with an error if the coin has bars of an earlier day; a coin with none before (a new listing) is judged on what there is» (`still.rs`, `windows`, `hole`).
2. **14, first bullet**, after «until under **3.5 %**.»: «The share is set **at the send**, by the pieces closed by that ms; the third taken off is a piece of its own. It is a share of the $ of 8.1; the cap of 8.2 and the factor of 8.3, with its full border, come after it. Each grid has its own sum» (`brake.rs`, `Replay::size`).
3. **R5 row**, append: «The reading of 2025 (`clean-2025.md`, PS-1575) runs on binaries pinned before R5 and keeps the old charge.»
4. **R5 row**, append: «The site's feed and `week-dec28.md` were also counted before R5: about 10 $ of the 500 $ fixed view on grid 0 (verifier, on the 4 ms feed of 28.12: 3.4 in February - July, 6.8 on 1 October) go at the next build.»
5. **11.4**, «a band with fewer than 20 walked lots» → «a band with fewer than 20 walked lots (four grids together, so about five sticks)».
6. **`launch.md:76`**, «(`spec-v9.md`, «Known only afterwards»)» → «(`spec-v10.md`, «Known only afterwards»)». The table above it, row «stop crossed»: spec «9» → «9, 9A».

## 6. Not checked

- AZTECUSDT long on the two grids where it moves (arithmetic only); the 8 ms figures after R5 (2 345 | 688).
- The part of `t3/tk1125-dec28` itself: another verifier's.
- The critic's neighbour rows were compared with the critic's record, not counted again.

Scope vs owner words: «провалидируй» is §1 and §2, done against the code and stored lots; «не забывай проверять себя» found one wrong figure of my own record, corrected in v10. Nothing was added beyond the brief.

Speed first: n/a, reading; the slow part was one test build on srv, 199 s each way, run beside the reading. Work files were under `/dev/shm/tk1125-vs10/` and are removed.
