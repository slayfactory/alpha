# H-515 / PS-1525, step 1: the size in OKX's book (4 October days)

**The word depends on which fills the page means.** By the brief's letter (the critic's 130 fills, the limit with OKX's band) the median is 5 $: «no size». But 70 of those 130 are fills at a price the cell's limit would not take. On the 60 it takes the median is 1 612 $: the deposit would be 500 $. The 60-fill group was added after the 5 $ was seen. Coordinator's call before the page stops.

No R, no $ of a result, nothing after the arrival but the book itself. Owner: «ну оставляй окекс тогда».

## $ standing at our limit or better, state at or before the arrival
| group | n | band: median $ | 25 / 75 / 90 % | >= 100 $ | >= 500 $ | no band: median $ | >= 100 $ | >= 500 $ |
|---|---|---|---|---|---|---|---|---|
| all triggers | 188 | 0 | 0 / 1 859 / 28 973 | 73 | 63 | 2 093 | 137 | 119 |
| the critic's fills | 130 | **5** | 0 / 2 646 / 24 619 | 58 | 48 | 5 255 | 116 | 100 |
| fills the cell's limit takes | 60 | **1 612** | 121 / 19 253 / 39 821 | 46 | 41 | 9 276 | 55 | 48 |
| fills where the band does not bind | 22 | 1 654 | 239 / 9 594 / 31 035 | 17 | 15 | 1 654 | 17 | 15 |
| fills without BTWUSDT | 67 | 0 | 0 / 733 / 17 343 | 22 | 17 | 4 515 | 60 | 54 |

- By day, and without BTWUSDT on all triggers: `okx-late-size.md`; one line a trigger: `okx-late-size.tsv`. No arrival was without a book.
- Later states, the 130 fills, median with / without the band: + 5 ms 1 / 4 140 $, + 20 ms 0 / 3 216, + 150 ms 0 / 3 169, first state after the arrival 0 / 3 205.
- Best quote on our side to Binance's price, the 130 fills: 0.86 % at the median; only 8 stand within the 0.5 % limit's distance. All 188: 0.71 %, 45.
- Age of the state: 47 ms at the median (70 at 75 %, 87 at 90 %, 269 at most). **The vendor's OKX book moves every 100 ms**, so a state older than 60 ms is from before the trigger; the next state comes 55 ms after the arrival at the median.

## How the code reads it (`src/wickentry/lagtake/size.rs`, `alpha-wickentry lagtake size`)
1. Triggers: the critic's 188 rows (180 different coin-ms-side). The print taken is the first of the ms that is 2.5 % from 1 s ago **and** has the 0.5 % gap; the first 2.5 % print of a ms often still has the old price of the other side. His gap is matched within 0.01 % in 186.
2. Binance's price = the last print of the side of the one who leaves (PS-1522). Limit = that less 0.5 %, over the standing difference; with the band, the nearer of it and OKX's last print 1 s before the trigger × (1 ± today's `floatPxLmtPct`, 1.5 or 2 % here).
3. Arrival = + 60 ms; 5 ms + lateness where the trigger print was over 55 ms late (11 of 188).
4. $ = contracts × `ctVal` × `ctMult` × price, every level at the limit or better. RPI orders are not told apart.
5. «Fills the cell's limit takes»: the critic's fill price (`ex`, `limx`, 2 decimals) is inside the cell's limit. «Band does not bind»: Binance's limit itself lies inside the band (43 of 188 triggers; the critic's stand-in had 48).

## Found on the way
- **BBUSDT is another asset on OKX:** OKX / Binance = 970, inside the 5 % of a power of ten that H-513's rule allows (Binance 0.009, OKX 9.0). 7 of the 188 triggers, none a fill, about 28 000 $ «standing» each. The rule for step 2 should ask for the unit the name says.
- Two arrivals recounted from the raw files (`tools/p42/tk1125/okx_size_hand.py`): 3 691.89 $ and 399.61 $, the same as the reader.

## The gate on 27 days (PS-1527): not stopped, deposit 428 $; at + 1 s the sum is OKX's, the coin-days are even

October's days other than 2, 10, 18, 26, the cell's own walk (`lagtake size`, `okx.rs`), no net % and no $ of a result printed. All tables: `okx-late-gate.md`; one line an order: srv `/data/tk1125/okx-late/size.tsv`.

- 3 405 orders, **837 fills** on 91 contracts, 193 coin-days. 264 of 548 contracts are on OKX; out as another asset 12 209 moments (today INIT, JD, BB, ON, QNT, OPENAI are off the unit), no standing difference 158.
- **Size, the smaller of B and C: median 428 $** (25 % is 0 $, 75 % 3 173; 100 $ and more in 514, 500 $ in 404). Without the largest coin-day (IRYSUSDT 23.10, 350 fills) 412 $; the book before the arrival alone 1 345 $; without the band 1 230 $ (1 496 fills).
- **+ 1 s, by the sum:** OKX closes 56 % of the gap, Binance comes back -7 %. **By coin-days: OKX more 97, Binance more 96.** The 97th is one fill of NEARUSDT, one tick on each exchange: in truth 96 : 96 and one even. Coin-days drawn again give -25 .. +27, so the vote tells nothing; the page stops only when Binance's share is the larger one. By middle prices 94 to 99, Binance more: that reading would stop the page. Without the largest coin-day 96 to 96. Point 4 names no price. The page's own 80 / -4 and 20 of 29 and the critic's 9 : 7 are by last prints, the middle was his control; the code read last prints before the pass (19:57 against 22:16).
- + 5 s: OKX 51 %, Binance 18 %; by coin-days 73 to 120, Binance more.
- October's 900 fills x 48 / 31 = 1 394 against the floor 753 (sd 2.94 % of the net a trade, mean hidden).
- Wait for the fill's print: 218 under 5 ms, 466 at 5 - 100 ms, 153 over 100.

**The check on the four old days.** The same code on the critic's list: 59 fills, smaller of B and C 0 / 794 / 2 777; his 58, 0 / 811 / 2 777. The one more is APRUSDT 26.10 (ms 1792981472364): a print under 2.5 % in the ms of a moment he skipped as blocked lifts the block here. Without it: 58, 0 / 811 / 2 777, 100 $ and more 37, 500 $ and more 31, as his. The full walk on those days has 63 fills (56 in both, 7 only here, 3 only on his list): his list carried the positions of the old fill rule.

The check also found a bug of mine before the numbers above: the prints' dollars were not multiplied by the contract size (the book's were; step 1 above is untouched).
