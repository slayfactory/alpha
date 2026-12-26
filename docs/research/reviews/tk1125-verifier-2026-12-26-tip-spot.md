# TK-1125, verifier: H-592, spot and the OKX swap beside the stick

Head 865fa538e0973dcc2ad288a7fa7d01187851d3d3, branch `t3/tk1125-tip-spot`; read: the diff above 31c51516b. Page `kb/task/TK-1125/tip-spot.md`. **GC and Quality are red on this SHA** (clippy, `spot.rs:57`, lint budget 9 against 8); the next commit 1f4126750 changes that one line and is green. Conflict with master in `kb/task/TK-1125.md`. Days 1 - 10 November 2026; no day after 18 Dec, 24 Dec not opened.

**RETURN: two OKX pairs are other assets, so the marks and the reading go again (minutes); and «no» is «not told».**
1. **ONUSDT on Binance is a coin of 0.19 $, ON-USDT-SWAP on OKX a stock of 71.7 $** (OKX's own category 3, as TSLA and NVDA; coins are 1). QNTUSDT / QNT-USDT-SWAP the same (0.22 of the price). ON is 119 of the 601 OKX marks and of the 714 of `both`, 62 fills of 299.
2. **Without them `both` on A is 1.07 [0.73 .. 1.37]**: the bar is still not met, but 1.3 is no longer outside the band. OKX alone is 1.33 [1.03 .. 1.69], all of it AKEUSDT.
3. **The reversal on B is the age of the stick**, whole: with OKX at its arrival, inside fifths of age, 1.01 [0.35 .. 1.70].
4. **The 0.59 without the top coin does not stand either**: 0.60 [0.20 .. 1.11], 6 of 22 fills.

- Scope vs owner words: «а спот?» - answered on 213 moments and 67 fills, too few for a word; «ну оставляй окекс тогда» - OKX is in, with two foreign pairs; «либо не входили с лимитками там, где палка ещё летит» - not told by these data.
- Speed first: own pass over 3 051 files and 417 coin-days under 40 s on 4 threads, tables 2 s; the correction needs no new download.

## How
Own Rust, no crate of the project, in `kb/task/TK-1125/tip-spot-verify/`: `sp_v.rs` (minutes, clocks, pairs, `along`; `sp.txt`, `sp.tsv`), `st_v.rs` (`st.txt`), outcomes and push from `fresh-book-verify/fb_v.rs`. `along` of all five marks and both ages equal the page's in 2 856 of 2 856 moments: the code does what the page says. The shares come out the same but for one or two moments on a border. All measured, seen days, bands 95 % by coin-days.

## Item 1. Clocks and pairs
- **Spot: right.** Arrival less trade time over 321 514 trades: 1.5 / 2.6 / 11.1 ms (1 %, half, 99 %). No line out of order or of another minute.
- **OKX: the 60 ms is not a lateness of the quote.** В-373 asks that our **order** still pays 60 ms after Binance's print; by the same card OKX has stood in Tokyo since July. Its quotes reach the recorder 2.3 / 3.8 / 11.1 ms after their `ts`. The 60 ms blind the mark where most moments are: sticks up to 60 ms old show `along` 0.02 - 0.07 instead of 0.11 - 0.20. A cautious choice, frozen before; the row at the arrival, as for spot, is missing.
- **Multipliers: right.** FLOKI 0.001, CAT the same; 1000CATUSDT has a spot of the same size.
- **Pairs were matched by name alone** (`fetch-x.sh`). Price of the other market over the futures at the base, 125 coin-markets: all within 3 % of 1 (or of 0.001) at the middle but ON 318.5, QNT 0.215, INIT (OKX 0.95, spot 1.09), DEXE spot 1.04. INIT is the same coin torn apart in the storm; it can stay, named.

| third of the way | marks | A: along / middle / stayed | A | B |
|---|---|---|---|---|
| `both`, the page | 714 | 46.1 / 45.0 / 45.6 | 1.02 [0.73 .. 1.26] | 0.25 |
| **`both`, ON and QNT out** | 595 | 47.5 / 46.7 / 42.0 | **1.07 [0.73 .. 1.37]** | 0.13 [0.05 .. 0.26] |
| the same, OKX at its arrival | 595 | 50.0 / 45.1 / 41.9 | 1.15 [0.78 .. 1.62] | 0.26 [0.11 .. 0.41] |
| the same, borders by the source | 595 | 44.8 / 44.9 / 45.7 | 0.99 [0.65 .. 1.29] | 0.15 |
| OKX, the page | 601 | 53.1 / 40.2 / 44.9 | 1.25 [0.95 .. 1.58] | 0.21 |
| **OKX, out** | 480 | 55.6 / 40.9 / 43.1 | **1.33 [1.03 .. 1.69]** | 0.06 [0.00 .. 0.13] |
| OKX, out, at its arrival | 480 | 51.1 / 47.5 / 38.5 | 1.19 [0.81 .. 1.68] | 0.21 |
| OKX, out, 0 / 30 / 100 ms | 480 | | 0.96 / 1.33 / 1.11 | 0.67 / 0.09 / 0.06 |

Live's moments, `both` out: 0.53 [0.22 .. 1.14], 51 fills.

## Item 2. The power: «not told», not «no»
- **The page's 1.35 - 1.42 is hopeful.** From the bands themselves 80 of 100 is reached at 1.47, without the foreign pairs at 1.53 (237 fills, 74 coin-days); spot alone at 3.8 (67 fills).
- **The bar asks the point itself to be 1.3:** at a true 1.3 it is met in 41 of 100 cases, at a true 1.5 in 76.
- What the data do say: a difference of 1.5 and more is unlikely in `both`; 1.3 is neither shown nor ruled out. For spot nothing is told.
- 222 moments have a market and no base quote. Filled with the first quote after it, or «stayed»: 1.09 [0.82 .. 1.35], 335 fills. No bias from there.

## Item 3. B by age: the attack is right, and goes further than the page
| age at the send, fifths | takers' $ of 100 ms | went along, of 100 | B, of 100 |
|---|---|---|---|
| 0 ms | 111 000 | 6 | 34.1 |
| 1 ms | 97 000 | 6 | 26.3 |
| 2 - 60 ms, half | 94 000 | 7 | 29.0 |
| 0.4 s | 1 600 | 65 | 5.0 |
| 9 s | 130 | 82 | 0.0 |

- **One thing drives both: time since the start.** The push dies with it and the other market has had time to follow.
- Went along over the rest on B: raw 0.13; inside fifths of age 0.55 [0.13 .. 1.12]; of age and push 0.61 [0.15 .. 1.28]; OKX at its arrival inside age **1.01 [0.35 .. 1.70]**.
- Within 60 s instead of 1 s: raw 0.72 [0.56 .. 0.89], inside age 1.01 [0.74 .. 1.37].
- Of two moments alike in age and push, the one that went on has the smaller `along` in 48.6 of 100 pairs, p 0.68: nothing left. The page's «not all of it» rests on a wide bin (1 - 627 ms) with the age still moving inside.
- The push stays beside the age (68 of 100 pairs inside an age), as in H-591.

## Item 4. Without the top coin
- **The split is one coin against the source.** AKEUSDT has no spot. Without it the high third is 18 fills from spot and 4 from OKX.
- Foreign pairs out: AKE alone 59.5 / 52.2 / 36.7, 1.37 [1.07 .. 1.89]; all the others 27.3 / 40.9 / 53.6, 0.60 [0.20 .. 1.11], p 0.12, 17 coins, none with more than 3 fills in the third.
- Leaving out any other coin moves `both` only between 1.04 and 1.14.
- So neither: one coin does not hide a reversal (it is not shown), it makes the rise. Inside the coin 1.20 [0.86 .. 1.59].
- **Is AKE a lead?** OKX row 1.42 [1.15 .. 1.92], inside the day 1.27 [1.01 .. 1.80], but without borders 53 of 100 pairs, p 0.55; at OKX's arrival 1.28 [0.83 .. 2.02]; 36 fills in 8 days. Weak: the more exact the clock, the less is left.

## The mends
1. **Pairs**: ON-USDT-SWAP and QNT-USDT-SWAP out of `pairs.tsv`, a gate on the price ratio at the base (within 20 % after the multiplier), marks and reading again; the page names it as a mend made after the reading. Counts follow: OKX 64 coins, `both` 595 of 2 123, on neither market 1 306.
2. **The word**: «not told» for 1.3 in the headline and the card; power 1.5, chance of the bar 41 of 100; spot alone 67 fills.
3. **The 60 ms**: what В-373 says and what it does not; one row with OKX at its arrival.
4. **B**: the reversal is age, whole; drop «not all of it».
5. **The top coin**: 0.60 [0.20 .. 1.11], not a reversal; OKX's rise is AKE alone.
6. **CI**: land from a green head (1f4126750 or later).
7. **Merge of master** (the card).

## Can both land as one
**Yes, after both lists of mends.** `tip-spot` holds 31c51516b whole, the two diffs do not clash, and master conflicts in the one card. The seven mends of `fresh-book` (record `tk1125-verifier-2026-12-26-fresh-book.md`) are not on this branch yet: make them here and land once.

## Development
1. **AKE's kind of coin**, where OKX trades as much as Binance: `along` at the arrival, one named row, new days.
2. **Spot needs more moments, not more marks**: 67 fills in ten days; about ten times that for a 1.3.
3. **Age of the stick** as the first thing any mark of the send is compared with, beside the push.
