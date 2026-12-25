# TK-1127 / H-570: the hour after a Binance notice (seen days) and the 2024 - 2025 posts counted blind

25.12.2026, executor. A look, not a word; nothing registered. Tables: `binance-past/`. Code: `looks/src/notices/{seen,past,trade}.rs`.

## Result (all **measured** unless labelled)
- **From h + 30 s the way of the jump does not go on, over the kinds of the thesis**: 19 pairs of 10 posts, way at 60 min by post **- 3.04 %** (by pair - 1.75, median - 2.89), 2 posts of 10 above zero; bars 10/10 3 for / 4 against / 12 neither, **- 2.16 %** a trade.
- **Futures delisting goes on** (1 enterable post, 3 pairs): way at 60 min + 11.5 %, 10/10 3 / 0 / 0, + 9.90 %; 3/1.5 0 / 3 / 0 (- 2.06 %). **Spot delisting, swap, tag come back.** Every kind has 1 - 3 posts: **too few to tell on these days.**
- **The past has the posts to count:** 93 posts, 198 pairs; 76 posts / 159 pairs could be entered at h + 30 s (contract 24 h before, no ban). Futures delisting: 23 posts, 51 pairs, all enterable, but PORT3 (23.11.2025) and AIA (11.12.2025) settle 31 - 32 min after the post: a 60-min way exists for 21 posts.
- **Model:** with 76 posts a true share of winners of 0.65 is seen 80 times of 100; with the 23 futures posts 0.75. Only a large effect is seen by kind.

## Seen days, 1.10 - 18.12.2026, from h + 30 s
h = first print 1 % from the last print before the stamp, any coin of the post, within 60 s. Way = the coin's own first second. Price = worst own-side print of the second after the start. Stop: real print 100 ms after the bar. Fees 0.10 % a trade.

| kind | pairs / posts | already paid | way 5 / 15 / 60 min / 4 h, % | 10/10: F / A / N, % a trade | reading |
|---|---|---|---|---|---|
| thesis, all | 19 / 10 | + 5.66 | - 1.66 / - 2.82 / - 1.75 / - 1.28 | 3 / 4 / 12, - 2.16 | comes back |
| futures delisting | 3 / 1 | + 5.66 | - 0.30 / + 6.40 / + 11.48 / + 7.80 | 3 / 0 / 0, + 9.90 | goes on; too few |
| spot delisting | 3 / 2 | + 11.33 | - 2.24 / - 14.69 / - 10.46 / - 2.14 | 0 / 3 / 0, - 10.36 | comes back; too few |
| Monitoring Tag | 7 / 2 | + 4.28 | - 0.63 / - 1.43 / - 2.42 / - 1.61 | 0 / 0 / 7, - 2.52 | comes back; too few |
| swap | 4 / 3 | + 6.02 | - 4.77 / - 4.52 / - 4.36 / - 6.47 | 0 / 1 / 3, - 4.96 | comes back; too few |
| spot listing | 2 / 2 | + 5.14 | - 0.19 / - 0.28 / - 1.00 / - 2.05 | 0 / 0 / 2, - 1.10 | too few |
| margin | 0 (PNUT banned) | - | - | - | too few |
| cannot be entered | 6 / 4 | + 5.87 | + 5.82 / + 9.78 / + 18.75 / + 25.01 | 4 / 0 / 2, + 7.00 | marked, not counted |

- «Already paid» = our price over the last price before h, in the way.
- **The six banned pairs all sit in delisting posts; five went on, PNUT after the margin post did not (- 0.51 % at 60 min)** (PTB, MITO 21.10; GUA, PNUT 15.12; PNUT margin and spot). With them the pooled sign would turn; they could not be entered.
- Rise 6 pairs / 5 posts, by post - 3.04; fall 13 / 5, - 3.03: both come back.
- Step under 0.01 %: 2 pairs only (way 60 min - 2.02 by pair): nothing can be said about the price step.
- Other starts, way at 60 min by pair, thesis: h + 5 s + 1.02 (by post - 0.41; GUA, PNUT still enterable), h + 60 s - 1.87, h + 300 s + 0.39. Futures at h + 5 s: 5 pairs, 2 posts, + 17.48.
- Bars from h + 30 s, thesis (F / A / N, % a trade): 3/1.5 2/17/0, - 1.44; 5/5 4/10/5, - 1.94; 10/5 1/12/6, - 2.97; 10/10 3/4/12, - 2.16. h + 60 s and h + 300 s: all four bars minus.
- Furthest within 60 min from h + 30 s, median: for + 2.74, against - 5.68 (`seen-ways.tsv`).
- **Cells read: 680** (bar and way rows over groups, starts, two price rules); the control rows come on top.

### Fell out (41 pairs, 30 read; `seen-pairs.tsv`)
- Contract not trading at the stamp (6): STG 7.10, CUDIS, EPT 9.10, PTB 23.10, VELODROME 19.11, MITO 20.11.
- No 1 % within 60 s on any coin of the post (5): ZRO, SLX, AERO 19.11, HYPE, MORPHO.
- LYNUSDT (1, dropped by rule В-356): the futures post of 15.12 names it; not in the critic's list, not read.
- No own jump: 0. Posts of the CMS list naming no contract (4): RWUSD; margin posts of 7.12, 8.12, 15.12.
- Trading ban (6): read, marked «cannot be entered».

## Attack on this reading
- **Dealt times** (same coins, clock hour ± 30 min on other seen days, a 1 % jump of one second in place of the notice): thesis 74 moments on 17 pairs, way 60 min by pair + 0.55, 10/10 3 / 2 / 69, + 0.22 a trade. After any 1 % jump the path is flat: neither goes on nor comes back.
- **Largest out** (furthest from zero): thesis way 60 min by post - 3.04; without the largest pair - 2.79, without the largest post - 1.96; fall without its largest post - 0.60 (leans on one post); rise - 2.42.
- **First print as the price** (from h + 30 s): way 60 min - 1.52 (worst price: - 1.75), 10/10 - 2.02 (- 2.16). The price rule changes little.

## Past: 1.01.2024 - 11.12.2025, blind (no price read)
Titles of catalogs 48, 49, 161 (1 812), bodies of the picked 102; contract 24 h before = the daily file exists on data.binance.vision. Days 12.12.2025 - 30.09.2026 dropped on arrival: not kept, not counted.

| kind | 2024: posts / pairs / days | 2025 | enterable, both years: posts / pairs | winners needed; share seen at 80 of 100 (model) |
|---|---|---|---|---|
| futures delisting | 6 / 21 / 6 | 17 / 30 / 17 | 23 / 51 | 16 of 23; 0.75 |
| spot listing | 23 / 29 / 23 | 12 / 23 / 12 | 18 / 27 | 13 of 18; 0.78 |
| spot delisting | 7 / 13 / 7 | 8 / 23 / 8 | 15 / 34 | 12 of 15; 0.84 |
| Monitoring Tag | 4 / 16 / 4 | 10 / 35 / 10 | 14 / 41 | 11 of 14; 0.83 |
| swap | 6 / 8 / 6 | 0 | 6 / 6 | 6 of 6; 0.96 |
| margin | 0 | 0 | 0 | none |
| all | 46 / 87 / 44 | 47 / 111 / 46 | 76 / 159 | 46 of 76; 0.65 |

- First two columns: all named pairs; «enterable»: with a contract and no ban at stamp + 32 s.
- **Model:** one-sided 5 % against a half, post as one bet. The same share as a mean way at 60 min with the seen spread between posts (6.4 %, 10 seen posts): all 2.4 %, futures 4.3 %, spot delisting 6.5 %. A spread from 10 posts: rough.
- 9 posts name no USDT contract (`past-no-contract-named.tsv`); among them the only margin post (TUSD).
- Ban and settlement moment read from the text for every futures pair (`past-past.tsv`). Written way: delisting and tag down, listing up, tag taken off up, swap none.

## Not checked
- The control is **not size-matched**: notice jumps are 5 - 15 %, control jumps 1 %. A come-back after any jump that large would look the same.
- A fade (against the way) was not priced: the other side's worst print, its stop and its funding.
- Book depth, slippage beyond the worst print of one second, funding.
- Past: title rules hand-made; «same ticker, same coin» not checked; edited or withdrawn posts; whether the ban took hold as written; h of the past unknown (entry taken at stamp + 32 s).
- Launchpool, HODLer airdrop and Megadrop posts are not counted as listings.
- Four settlement moments in `past-past.tsv` are a day early (by the texts CVX, RAD 2024-05-14; AUDIO, MDT 2024-05-16): to be mended before a page reads them; the count does not use them.
- Margin posts name coins mostly without a futures contract; margin pair removals («Notice on Removal of Trading Pairs») are not counted as delisting.

## What to try next
1. A page for **futures delisting alone**, from h + 30 s and h + 5 s, on the 23 past posts (all enterable, 21 with a full hour); it sees only a large effect (winners needed 16 of 23, for the hour 15 of 21).
2. A page for the **come-back** of spot delisting + tag + swap (35 enterable past posts), with our price on the other side and a control of jumps of the same size on seen days first.
3. Listing: seen days say nothing (2 posts); keep it out of both pages until a reason is found.

Reproduce (srv `/data/tk1127/binance-past`, 73 MB): `python3 -I notices_past_fetch.py titles|bodies`, `vision_exists.py symbols|exists`, `alpha-look notices-seen --events events.tsv --bans bans.tsv --out seen`, `alpha-look notices-past --stage pick|want|table` (`--seen seen/pairs.tsv`). Public endpoints, no key; no request refused. `events.tsv`: `notice-trade-critic/`.
