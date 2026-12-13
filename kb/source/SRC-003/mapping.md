# SRC-003 mapping (made in TK-1039): his rules (R-numbers of `system.md`) onto the П-42 short breakout

Vessels (`docs/research/VESSELS.md`): **FILT** fewer coins by filters · **SZ-DN** size down · **SZ-UP** size up · **WIN** long profit · **STOP** cut the long loss · **SMALL** small minuses. Status: **have** = engine key / tested row exists; **part** = close variant or the old test exists, the new part is named; **new** = hypothesis row; **n/a** = a human act, no engine rule. Old labels («не работает» …) are directions, never closures (В-282); they say where to read first. A source is a lead, not a result.

Mirror: he scalps longs by what the book and the tape of one coin show (stops of 3 ticks, sizes 50-100 k USD, seconds to minutes); we short the break of a 30-min pivot level (minutes to hours, 500 $ deposit scale). Bid ↔ ask, buyer ↔ seller, green ↔ red prints, stop below ↔ stop above, «пушит вверх» ↔ pushes down. The scale gap is large: his mechanism may not carry to our horizon, which is exactly what a test of a row would say.

## Same author as SRC-002? Repeats and new

Same school and slang, not a proven same person (the workbook of SRC-002 names «Виктор Витальевич»; the stream is by «Саша» / «Volkov»). Link: [[kb/source/SRC-002.md]], the sheet `perestavlyash-system.md` (P01-P17). The stream explains and extends that sheet:

| SRC-002 sheet rule | in this stream | verdict |
|---|---|---|
| P01 «В стакане цену начинают толкать сайзом» | R01, R10: the re-placed size that presses the price | **repeats**, now with the mechanism (a size re-placed one tick at a time, growing) |
| P03, P06 stop behind the size / the last of several | R11, R12: stop on its side, behind three things, moved along | **repeats**, extended (hand reaction, not a resting stop) |
| P04 add if the size is eaten slowly | R12 «Санечек добавился» (add while it re-places) | **repeats** |
| P05 exit after the size is eaten or pulled | R18, R20, R23 «контрол» | **repeats** |
| P02 clip ≤ 1.5 «плеча» «от сайза» | no plecho figure in the stream; R13 sizes the clip by the remaining risk (half when the risk doubles), R14 cuts in thirds | **new reading** of how the clip is sized; the uncertain «от сайза» stays open |
| P13 note: futures pulled to spot at the end | R05(b): a spot push forces the futures makers to follow | **close**, not the same sentence |
| — | R03 capacity, R04-R06 purposes, R08 relative size, R09 pre-conditions, R12 flicker-tolerant stop, R15-R16 eat estimate, R19 counter-entry when it ends, R21 decay with days, R22 size threshold | **new**, mapped below |

## Do we have the data (same checks as in `kb/source/SRC-002/perestavlyash-mapping.md`, srv 12.12)

- **Tape: yes.** Tick store of trades 28.06.2025 → 10.12.2026. **Book: not stored**; per-event L2 rebuild from the vendor hourly diffs (cost per event window, TK-930 extractor, TK-996). Free depth bands (TK-927) are too coarse for a single size.
- **His clips are from 2024** (27.07.2024), before our store begins: none of his examples can be replayed. Any test is on our own breaks from 28.06.2025 on.
- **Spot book: not checked** whether the vendor delivers it; his spot-first claims (R04, R05) would need it.

## Mapping

| # | his rule | mirrored short | vessel | do we have it | data it needs |
|---|---|---|---|---|---|
| F01 | R01, R07, R10: detect the re-placer (a size re-placed step by step, growing) near a key level and trade with it, not against | an ask size stepping down ahead of our falling price at the broken level; short with it | WIN / STOP | part: row **H-400** (SRC-002, extended here); H-043 (a placed wall moves price), H-034, H-005 (moved walls), all Bybit-era «не ясно» | L2: vendor replay |
| F02 | R08: «big» is read against our own working volume, the day's turnover, volatility and spread | a size threshold normalised by the coin's day turnover, NATR and spread, not an absolute dollar figure | FILT | part: H-027 (absolute minimum on top of a relative size, не ясно), H-032 (size depends on context, не работает), H-123; folded into **H-400** | day turnover, NATR (have), spread (L2) |
| F03 | R09, R20: trade only with a key level, a thick book behind the stop and an empty way ahead; skip when the book is half full, the place is not a key one, the 4 h chart is a range, the algorithm is small | thick asks above, thin bids below at a broken 30-min level; skip a break with no such asymmetry | FILT | part: TK-927 / TK-930 read the asks above only as an outcome filter (no difference, per the SRC-002 mapping); H-007 / H-044 / H-031 (book imbalance family, «не работает»); H-246 / H-280 (compression, «не работает») | L2 |
| F04 | R11: the stop sits where it is protected: the algorithm itself, a level others see, the dense book on our side | stop above the standing ask size, above a visible level, above the dense asks | STOP | part: **H-401** (SRC-002), H-396 (stop by structure), H-105 / H-107 (Bybit era); our stop is level + `sl` NATR with `sm` | L2 for the size; level history: have |
| F05 | R12: do not put a resting stop while the size can flicker: a pulled size returns and the stop was a wick; keep about 3 ticks and react by hand | a stop that waits N seconds (or for traded volume beyond it) before executing on the first touch | STOP | **new: H-403**; near: H-107 (re-touch hits a tight stop), keys `rf` / `rs` (hold after the return of price) | ticks: have (wick-stop version); L2 for the flicker |
| F06 | R12: add while it keeps re-placing, move the stop along | add a clip while the ask size keeps stepping down, stop follows it | WIN / SZ-UP | part: H-400 (extended); H-092 (each re-placement add full size, after 3-5 move the stop to breakeven: «не работает», Bybit era — the same idea on another era and wall type), H-377 (add in profit, SRC-001) | L2 |
| F07 | R13: a late entry has twice the risk and half the potential left, so half the size, react fast, no greed | size the late lot (`e2`, `ex` late fills) by the distance to the stop at the fill and by the potential that remains | SZ-DN | part: H-378 (size an add by the worst case, SRC-001), H-098 (size by distance first-to-last wall, «не ясно»), H-122; our first lot is a limit at the level, so late fills are the second lot only | ticks: have |
| F08 | R14: right after entry cut in three equal parts so the average moves to where the algorithm began; the rest rides free | take ladder cutting about 90 % in three steps, stop to breakeven after the first | SMALL / WIN | have: `n_tp` / `q` / `t_low` / `t_high`, `be` / `bm`, far part `fp` / `fz` (H-232, H-235, H-374, H-392); units of «30 dollars» are a **[guess]** | ticks: have |
| F09 | R15, R16: eat estimate by eye: algorithm size + as much from joining people vs the book in its way; 1 M against 700 k means eaten | the same on the bids under a short: our push + equal crowd vs the bid stack; predicts where the bid stack is eaten | SMALL / WIN | part: TK-956 / TK-977 (eat model ranks eats with AUC 0,95-0,97, money «does not»), H-367 (walls model); the factor «crowd = equal to the algorithm» is the new part, folded into **H-400** | L2 |
| F10 | R18, R19: the algorithm ends (last portions poured, nobody throws into it) after piercing a key low by about 3 ticks, no reaction: buy-back | after an up-pushing algorithm pierces a level and ends with no follow-through, short the return to the level; or cover / skip our short when its push is the thing that ends | FILT / SMALL / WIN | **new: H-404**; near: H-391 / H-395 (failed pierce read by volume, SRC-002), H-385 (absorption), H-079 (spoof wall reaction in 1-2 s, dropped) | L2 for the size; ticks proxy: a one-sided burst that stops past the level |
| F11 | R21: the algorithm shrinks with the days; read it against the coin's own earlier days | the ask / bid size of a coin read against its own history | FILT | part: H-049 (tier-list coins by wall history, «не работает»), H-091 (a new wall owner starts small, dropped); not a new row, needs many days of L2 per coin | L2 over days: costly |
| F12 | R03: capacity 50-100 k USD, the more people load into it the worse it works | our per-trade size (500 $ deposit scale) is far under it; crowding of the signal itself | SZ-UP | part: H-123 (keep a position below 1-2 % of the daily volume, «не работает»); the ceiling is not binding for us, the crowding claim has no data | day volume: have |
| F13 | R04-R06: a spot push forces futures makers to follow; spot is stronger, futures has the liquidity; maker also collects funding while supporting the trend | spot leads the futures at the break (spot prints below the level first) | FILT | part: H-314 (spot leads at the break, «не ясно»), H-186, H-179, H-318, H-051 (funding extremes, dropped) | spot ticks: have; spot L2 not checked |
| F14 | R22: highlight sizes from 60-70 k USD on a mid-cap alt | an absolute floor for a size to count | FILT | part: H-027 | L2 |
| F15 | R02, R20, R23: context adds nothing in 90 % of cases; zero emotion; the hotkey exit | none: acts of a human, the engine has no mood; the 90 % has no sample | n/a | n/a (the contextless engine is not backed by this claim) | none |

## Counts

- 23 rules (R01-R23) in `system.md`; 15 mapped features (F01-F15).
- by status: **have 1** (F08) · **part 11** (F01-F04, F06, F07, F09, F11-F14) · **new 2** (F05, F10) · **n/a 1** (F15).
- H rows: **new H-403** (flicker-tolerant stop) and **H-404** (fade the pierce when its engine switches off); **extended H-400, H-401, H-386** (SRC-002 rows, not duplicated).
- F01-F04, F06, F09-F11, F14 need L2 (vendor replay per event); F05 (wick-stop version), F07, F08, F12, F13 run on the ticks we have.
