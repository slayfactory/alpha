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
