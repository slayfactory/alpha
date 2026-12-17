# TK-1125 H1 — the life of the burst decides the re-arming and the exit (executor, 17.12.2026; rerun 17.12 after the verifier)

**Result (seen data, a description, nothing registered, no critic record; label: direction).** H1 as written does not beat v2 per coin. Against v2 (rule a, same headline row) H1 is above on 5 coins, below on 12, equal on 8 of the 25 coins that have a v2 or H1 fill in the two months (14.09–13.11.2026); in the month (14.10–13.11) 6 above, 6 below, 4 equal of 16. Against the stored base layer H1 is above on 3 and below on 22 of the 25 (month: 3 above, 13 below of 16). Part (a) alone gives the same 5 / 12 / 8; part (b) alone (the pulled target) is above v2 on 1 coin, below on 4, equal on 20 (month: 1 / 2 of 16); H1c is 2 above, 4 below, 19 equal.

**What works: the no-re-arm rule on the coins whose month hangs on one long break.** Month: UAI −429 $ → −159 $ (8 → 5 fills), AIN −45 → +111 (41 → 31), ICNT −29 → +3 (7 → 3), LIGHT −45 → −14. Two months: UAI −113 → −19, ICNT −29 → +3, AIN +130 → +95 (the month gain of AIN is partly given back in September). **What breaks:** IRYS +586 → +218 (month, 12 → 2 fills), AGT +51 → −132 (23 → 18 fills), TRUTH +83 → +50; in the two months also BR +382 → +181, AKE +186 → +63, LYN +97 → +46, AIOT +27 → +2. The rule stops the second and third rung of an ordinary wick whose tape needs 30 s – 2 min to fade, and on those coins those fills are the winners (not filled, v2 $, two months: AGT mid-life fills 4 / +171, AIN 12 / +193, UAI 5 / +216, ICNT 1 / +14).

**One caveat that changes the decision.** The gain on UAI rests on one break (08.11.2026 01:20 UTC, v2 3 fills −479 $; H1 takes the first fill, −164 $, and not the other two): the first fill is taken before anyone can know the burst is long, so the loss is cut, not removed. Everything here is fitted on 1–7 episodes a coin.

**Fix after the verifier (this rerun).** (1) The block state is now carried across a coin's windows (the first version reset it at each window start, so 7 fills over all days got through a block, 3 of them AIN buys of 06.11.2026 04:53–04:55, −85.32 $; `block-check-fills-inside-a-block.csv` now has 0 rows for (a) and for H1). (2) The all-coins hold figure is gone; hold and fade are per coin below. (3) One fade reference everywhere, in the code default, the run and this text: the coin's own MEAN.

Owner words: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно» · «нужно четкое обоснование для таймаута. он не может просто так быть».
Thesis (brief): exiting when the burst's life ends (tape fade), and not re-arming until the tape fades, turns the long-burst losses on AIN, UAI, ICNT and AGT into small ones, with no loss on the fills whose burst faded within 30 s.
**Thesis reading, per coin (month, v2 fills whose burst was alive > 2 min or never faded):** AIN 18 fills −127 $ → H1 12 fills −59 $ (6 not filled, v2 −67 $); UAI 3 fills −479 $ → 1 fill −164 $; ICNT 3 fills −65 $ → 1 fill −30 $; AGT 2 fills +25 $ → 1 fill +9 $ (a gain lost). So three of four long-burst losses shrink and none disappears. The fills that faded within 30 s are NOT all in plus in the v2 headline row (two months: AGT 7 fills −60 $, ICNT 2 / −4, UAI 2 / −19, AIN 13 / +10), unlike the turbo-critic's reading of the base fills (13 of 13 coins in plus); H1 leaves them out only where they were losers (not filled, v2 $: AGT 2 / −53, AIN 3 / −46, ICNT 1 / −10). The collateral is in the 30 s – 2 min class (above), not in the fast class.

**The pulled target (b) per coin (all days, v2 fills; fade = the first second the 10-s tape is ≤ 3 × the coin's own mean rate).** AIN: 60 fills, hold p50 186 s, fade p50 52 s; the coin's own T (KM p75 of earlier fills, p50 over its windows) 172 s; the burst was still alive at T with the position open on 18 fills, the target was pulled and filled on 2. UAI: 34 fills, hold p50 147 s, fade p50 53 s, T p50 67 s; alive at T and open 11, pulled exits 2. AGT: 34 fills, hold p50 249 s, fade p50 49 s, T p50 69 s; alive at T and open 10, pulled exits 2. ICNT: 8 fills, hold p50 222 s, fade p50 41 s (2 fills have no reference), T not measured (fewer than 5 faded earlier fills), no pull. So (b) engages on a quarter to a third of the fills of AIN, UAI and AGT, but the price made the earlier best again on 2 of each: the nearest bounce is not revisited when the burst is a break.

## What was run

Same machinery as v2 (`wick_only.py`, kernel `wick_kernel.machines3`): the frozen windows, selector (top 20 by 3-h NATR, armed 24 h), live Kalman centre re-pegged every grid second, 500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms order delay, no clock, seen days 2025-12-12 … 2026-11-13: 5 713 windows, 103 coins; the headline row of v2 = ladder A 40 / 55 / 80 σ, 1-s range ≥ 1.5 σ (830 fills on 66 coins over all days; 25 coins with a fill in the two months). **Variant 0 of this run reproduces the stored v2 fills exactly: 830 of 830 matched, 0 only on either side, max |net difference| 0 bps, max |exit time difference| 0 ms** (`reconcile.csv`). The kernel is restructured as an event merge (`wick_h1_kernel.py`) so a rule can couple the rungs; run by `wick_h1.py`, aggregated by `wick_h1_agg.py` / `wick_h1_tables.py`.

**Fade (the tape only, up to the decision).** For grid second s, F(s) = the notional printed in the 10 s BEFORE s. The reference is the coin's own MEAN of F over the 1 800 s that ended 60 s before s (the turbo-critic's «rate of the 30 min before the burst»); the burst of a fill in second sf has faded at the first second s > sf with F(s) ≤ 3 × reference(sf). No reference (fewer than 300 s of tape) = no rule.

**Part (a), no re-arm.** A same-side fill opens a block from te + 4 ms (the cancel of the resting rungs arrives 4 ms later; fills inside that stand) until the fade second + 4 ms; a rung that would fill inside the block is not filled and is armed fresh (a new touch is needed) after it. The block is carried across the coin's windows: at a window start the fade of the carried burst is searched in the new window's grid with the carried threshold (3 × the reference of the fill that set the block), from the second after that fill and not before the 11th second of the grid. **Part (b), pulled target.** The coin's own fade time T = the Kaplan–Meier p75 of the time-to-fade of the coin's EARLIER fills of the same row under v2 (a fill not faded by the window start is censored there; fewer than 5 faded fills = no pull); a position whose burst is still alive T after its fill gets the resting maker target pulled from the live centre to the nearest bounce = the best price printed since the fill (floor: the entry price), re-pegged each second from prints before it — a maker order, never a stop; `how 7` = filled there. **The reason for T (the owner's «обоснование для таймаута»)** is the coin's own measured life of its bursts, not a clock; where it is not measured the position keeps the v2 exit.

Five variants on the same windows: 0 = v2 rule a, 1 = (a) only (`h1a`), 2 = (b) only (`h1b`), 3 = (a) + (b) = **H1**, 4 = **H1c**: (a) opens only T after the fill (a stack inside the coin's usual wick life stands) + (b).

## Looks (counted, nothing corrected)

One reference (the mean), five variants, one threshold (3×), one quantile (p75), one fade window (10 s): five rows of one headline row on seen data. A first run used the coin's median as the reference; its (b) fired even less (above v2 on 0 coins, below on 1, two months) and it had the block reset at each window; that run is superseded and not kept, the code has no median option.

## Not done, caveats

- A fill that H1 does not take frees nothing and is not replaced by a later one except through the re-arm after the fade (`h1-added-fills-*.csv` lists the fills H1 has that v2 has not).
- The base column is the stored base layer (all its fills in the frozen windows), a different fill set from v2 and H1; the turbo-critic's «alive > 2 min» numbers (AIN −335, UAI −552, ICNT −192, AGT −103) are on the base fills and were not recomputed here, the bursts below are the v2 fills'.
- Entries by UTC date: month = 14.10.2026 00:00 – 13.11.2026 23:59, two months = 14.09 – 13.11; no unopened window was run.
- A fill counts 500 $, no queue position, no capacity check (turbo-critic F7: PTB's v2 fills and others print thin).

## Files

`fills.csv.gz` (all five variants; `setting` 4 = v2, 101 = (a), 102 = (b), 103 = H1, 104 = H1c; columns of the v2 runs + `fade_ms` = time from the fill to the fade second, `tpull_ms`), `windows.csv.gz`, `per-coin-month.csv`, `per-coin-2months.csv` (= `per-coin-last-2-months.csv`), `classes-month.csv`, `classes-2months.csv`, `counts-of-coins.csv`, `bursts-AIN-UAI-ICNT-AGT.csv` (every v2 fill alive > 2 min with the outcome under H1 / H1c) and `-grouped.csv` (one row a burst), `h1-added-fills-*.csv`, `v2-fills-with-burst-life-and-h1-outcome-2months.csv.gz`, `block-check-fills-inside-a-block.csv`, `reconcile.csv`, `run.log`, `tables-body.md` (the tables below). Trades tab: layer `wk-h1` («Фитили · H1 · жизнь всплеска»), H1 = setting 103, the fills of 14.09–13.11 (147 fills on 25 coins, re-exported after the rerun; the page's per-coin $ equal `per-coin-last-2-months.csv` to the cent).

## Wall

Rerun 263 s on 6 shards (srv idle); the first run 393 s on 3 shards; the 199 s of v2 was 8 shards for 56 settings.

## Next

1. Block only while the same-side stack is under water AND the tape is alive (the state in the moment instead of the tape alone) — it keeps the mid-life winners that (a) stops now (IRYS, AGT, BR, AKE); per coin against v2 on the same fills, on the unopened window 14.11 – 13.12.2026 after registration.
2. Pull the target at the coin's own p50 hold (not the p75 fade): (b) engages on 18 of 60 AIN fills but the earlier best is revisited on 2.
3. Recount the AIN / UAI / ICNT / AGT «alive > 2 min» numbers on the base fills with this fade definition (the base fills carry the critic's numbers).

## Per coin: base vs v2 vs H1 (fills / $ per coin; entries by UTC date)

Columns: base = the stored base layer (5 known rungs, always armed, 600-s exit); v2 = rule a of the wick-only v2 headline row; H1 = (a) no re-arm until the fade + (b) pulled target; H1c = (a) opens only after the coin's own fade time + (b). A coin that has a fill in none of the four columns in the period is not listed.

### 14.10 – 13.11.2026

| coin | base n / $ | v2 n / $ | H1 n / $ | H1c n / $ | H1 − v2 $ | H1c − v2 $ |
|---|---|---|---|---|---|---|
| 4 | 5 / +29 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ACT | 1 / +2 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| AGT | 109 / +181 | 23 / +51 | 18 / -132 | 22 / -7 | -184 | -58 |
| AIN | 275 / +201 | 41 / -45 | 31 / +111 | 41 / +22 | +156 | +67 |
| AKE | 5 / +7 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ARC | 8 / +102 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ARIA | 278 / +466 | 2 / +17 | 1 / +2 | 2 / +17 | -15 | +0 |
| BLESS | 5 / +9 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| BR | 28 / +290 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| BTR | 13 / +87 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| BULLA | 88 / +97 | 9 / +109 | 8 / +81 | 9 / +120 | -28 | +11 |
| EPIC | 59 / +161 | 2 / +27 | 2 / +27 | 2 / +27 | +0 | +0 |
| ESPORTS | 30 / +86 | 2 / +14 | 1 / +9 | 2 / +14 | -4 | +0 |
| GTC | 2 / -9 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| HANA | 2 / +10 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| HMSTR | 1 / -3 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ICNT | 39 / -17 | 7 / -29 | 3 / +3 | 7 / -29 | +31 | +0 |
| IRYS | 36 / +552 | 12 / +586 | 2 / +218 | 12 / +586 | -367 | +0 |
| LIGHT | 4 / -9 | 3 / -45 | 1 / -14 | 3 / -45 | +31 | +0 |
| NIL | 5 / +49 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ONE | 3 / +2 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| PROM | 5 / -11 | 1 / -4 | 1 / -4 | 1 / -4 | +0 | +0 |
| PTB | 85 / +216 | 6 / -33 | 5 / -22 | 6 / -33 | +11 | +0 |
| Q | 131 / +132 | 31 / -5 | 21 / +0 | 31 / -30 | +5 | -25 |
| SOPH | 1 / +6 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| TLM | 3 / -15 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| TOWNS | 6 / +26 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| TRUTH | 32 / +77 | 7 / +83 | 5 / +50 | 7 / +83 | -33 | +0 |
| TST | 3 / +14 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| UAI | 53 / -348 | 8 / -429 | 5 / -159 | 8 / -429 | +270 | +0 |
| XNY | 10 / +62 | 1 / +10 | 1 / +10 | 1 / +10 | +0 | +0 |
| ZEREBRO | 6 / +75 | 1 / +24 | 1 / +24 | 1 / +24 | +0 | +0 |
| ZIL | 1 / -1 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |

### 14.09 – 13.11.2026 (two months)

| coin | base n / $ | v2 n / $ | H1 n / $ | H1c n / $ | H1 − v2 $ | H1c − v2 $ |
|---|---|---|---|---|---|---|
| 4 | 12 / +30 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ACT | 1 / +2 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| AGT | 109 / +181 | 23 / +51 | 18 / -132 | 22 / -7 | -184 | -58 |
| AIN | 432 / +364 | 55 / +130 | 35 / +95 | 55 / +186 | -35 | +56 |
| AIOT | 8 / +103 | 2 / +27 | 1 / +2 | 2 / +27 | -26 | +0 |
| AKE | 74 / +242 | 5 / +186 | 3 / +63 | 5 / +186 | -123 | +0 |
| ARC | 8 / +102 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ARIA | 278 / +466 | 2 / +17 | 1 / +2 | 2 / +17 | -15 | +0 |
| ASR | 4 / +6 | 1 / +4 | 1 / +4 | 1 / +4 | +0 | +0 |
| BLESS | 14 / -15 | 1 / +2 | 1 / +2 | 1 / +2 | +0 | +0 |
| BR | 116 / +1156 | 17 / +382 | 10 / +181 | 15 / +333 | -200 | -48 |
| BTR | 64 / +80 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| BULLA | 119 / +135 | 11 / +116 | 10 / +88 | 11 / +127 | -28 | +11 |
| C | 1 / -8 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| EPIC | 59 / +161 | 2 / +27 | 2 / +27 | 2 / +27 | +0 | +0 |
| ESPORTS | 30 / +86 | 2 / +14 | 1 / +9 | 2 / +14 | -4 | +0 |
| FHE | 6 / +0 | 2 / +4 | 1 / -1 | 2 / +4 | -5 | +0 |
| GTC | 2 / -9 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| HANA | 2 / +10 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| HEI | 1 / +11 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| HEMI | 38 / +71 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| HMSTR | 1 / -3 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ICNT | 39 / -17 | 7 / -29 | 3 / +3 | 7 / -29 | +31 | +0 |
| IRYS | 36 / +552 | 12 / +586 | 2 / +218 | 12 / +586 | -367 | +0 |
| LIGHT | 4 / -9 | 3 / -45 | 1 / -14 | 3 / -45 | +31 | +0 |
| LSK | 4 / +32 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| LUMIA | 1 / -22 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| LYN | 59 / +133 | 14 / +97 | 11 / +46 | 14 / +97 | -50 | +0 |
| MYX | 7 / +7 | 1 / -2 | 1 / -2 | 1 / -2 | +0 | +0 |
| NIL | 5 / +49 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| ONE | 94 / +22 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| PIXEL | 3 / -8 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| PLAY | 6 / -60 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| PORTAL | 2 / +0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| POWER | 7 / -19 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| PROM | 5 / -11 | 1 / -4 | 1 / -4 | 1 / -4 | +0 | +0 |
| PTB | 88 / +258 | 6 / -33 | 5 / -22 | 6 / -33 | +11 | +0 |
| Q | 131 / +132 | 31 / -5 | 21 / +0 | 31 / -30 | +5 | -25 |
| RESOLV | 1 / +6 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| SCR | 7 / -4 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| SOPH | 4 / +31 | 1 / +6 | 1 / +6 | 1 / +6 | +0 | +0 |
| SYN | 29 / +31 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| TLM | 3 / -15 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| TOWNS | 9 / +29 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| TRUTH | 32 / +77 | 7 / +83 | 5 / +50 | 7 / +83 | -33 | +0 |
| TST | 3 / +14 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| UAI | 86 / +64 | 17 / -113 | 10 / -19 | 17 / -118 | +94 | -5 |
| UB | 26 / +7 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| USELESS | 14 / -53 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| VELVET | 3 / +13 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |
| XNY | 10 / +62 | 1 / +10 | 1 / +10 | 1 / +10 | +0 | +0 |
| ZEREBRO | 6 / +75 | 1 / +24 | 1 / +24 | 1 / +24 | +0 | +0 |
| ZIL | 10 / -23 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 |

### Counts of coins (coins with a v2 or H1 fill; $ difference larger than half a cent)

| count | month | two months |
|---|---|---|
| period | month | 2months |
| coins_with_a_fill | 16 | 25 |
| h1_above_v2 | 6 | 5 |
| h1_below_v2 | 6 | 12 |
| h1_equal_v2 | 4 | 8 |
| h1_above_base | 3 | 3 |
| h1_below_base | 13 | 22 |
| h1a_above_v2 | 6 | 5 |
| h1a_below_v2 | 6 | 12 |
| h1b_above_v2 | 1 | 1 |
| h1b_below_v2 | 2 | 4 |
| h1c_above_v2 | 2 | 2 |
| h1c_below_v2 | 2 | 4 |
| h1c_equal_v2 | 12 | 19 |

### AIN / UAI / ICNT / AGT by the life of the burst of each v2 fill (two months)

fast = the tape faded within 30 s of the fill; mid = 30 s – 2 min; alive = still alive after 2 min or never faded in the tape. 'Kept' = the same fill (coin, side, rung, entry time) exists under the variant; 'v2 $ → H1 $' is its $ before and after.

| coin | burst life of the v2 fill | v2 fills / $ | H1 kept: n, v2 $ → H1 $ | H1 not filled: n, v2 $ lost or saved | H1c kept: n, v2 $ → H1c $ | H1c not filled: n, v2 $ | pulled exits H1 / H1c |
|---|---|---|---|---|---|---|---|
| AGT | alive_gt2min_or_never | 2 / +25 | 1, +9 → +9 | 1, +17 | 2, +25 → +25 | 0, +0 | 0 / 0 |
| AGT | fast_le30s | 7 / -60 | 5, -7 → -7 | 2, -53 | 7, -60 → -60 | 0, +0 | 0 / 0 |
| AGT | mid_30s_2min | 14 / +86 | 10, -85 → -105 | 4, +171 | 13, +47 → +27 | 1, +38 | 1 / 1 |
| AIN | alive_gt2min_or_never | 23 / -140 | 15, -79 → -79 | 8, -61 | 23, -140 → -140 | 0, +0 | 0 / 0 |
| AIN | fast_le30s | 13 / +10 | 10, +56 → +56 | 3, -46 | 12, +43 → +43 | 1, -33 | 0 / 0 |
| AIN | mid_30s_2min | 19 / +260 | 7, +68 → +68 | 12, +193 | 19, +260 → +249 | 0, +0 | 0 / 2 |
| ICNT | alive_gt2min_or_never | 3 / -65 | 1, -30 → -30 | 2, -35 | 3, -65 → -65 | 0, +0 | 0 / 0 |
| ICNT | fast_le30s | 2 / -4 | 1, +6 → +6 | 1, -10 | 2, -4 → -4 | 0, +0 | 0 / 0 |
| ICNT | mid_30s_2min | 2 / +40 | 1, +26 → +26 | 1, +14 | 2, +40 → +40 | 0, +0 | 0 / 0 |
| UAI | alive_gt2min_or_never | 3 / -479 | 1, -164 → -164 | 2, -315 | 3, -479 → -479 | 0, +0 | 0 / 0 |
| UAI | fast_le30s | 2 / -19 | 2, -19 → -19 | 0, +0 | 2, -19 → -19 | 0, +0 | 0 / 0 |
| UAI | mid_30s_2min | 12 / +385 | 7, +169 → +164 | 5, +216 | 12, +385 → +380 | 0, +0 | 1 / 1 |

### AIN / UAI / ICNT / AGT by the life of the burst of each v2 fill (14.10 – 13.11)

fast = the tape faded within 30 s of the fill; mid = 30 s – 2 min; alive = still alive after 2 min or never faded in the tape. 'Kept' = the same fill (coin, side, rung, entry time) exists under the variant; 'v2 $ → H1 $' is its $ before and after.

| coin | burst life of the v2 fill | v2 fills / $ | H1 kept: n, v2 $ → H1 $ | H1 not filled: n, v2 $ lost or saved | H1c kept: n, v2 $ → H1c $ | H1c not filled: n, v2 $ | pulled exits H1 / H1c |
|---|---|---|---|---|---|---|---|
| AGT | alive_gt2min_or_never | 2 / +25 | 1, +9 → +9 | 1, +17 | 2, +25 → +25 | 0, +0 | 0 / 0 |
| AGT | fast_le30s | 7 / -60 | 5, -7 → -7 | 2, -53 | 7, -60 → -60 | 0, +0 | 0 / 0 |
| AGT | mid_30s_2min | 14 / +86 | 10, -85 → -105 | 4, +171 | 13, +47 → +27 | 1, +38 | 1 / 1 |
| AIN | alive_gt2min_or_never | 18 / -127 | 12, -59 → -59 | 6, -67 | 18, -127 → -127 | 0, +0 | 0 / 0 |
| AIN | fast_le30s | 11 / -13 | 9, +52 → +52 | 2, -65 | 10, +20 → +20 | 1, -33 | 0 / 0 |
| AIN | mid_30s_2min | 12 / +95 | 7, +68 → +68 | 5, +27 | 12, +95 → +95 | 0, +0 | 0 / 0 |
| ICNT | alive_gt2min_or_never | 3 / -65 | 1, -30 → -30 | 2, -35 | 3, -65 → -65 | 0, +0 | 0 / 0 |
| ICNT | fast_le30s | 2 / -4 | 1, +6 → +6 | 1, -10 | 2, -4 → -4 | 0, +0 | 0 / 0 |
| ICNT | mid_30s_2min | 2 / +40 | 1, +26 → +26 | 1, +14 | 2, +40 → +40 | 0, +0 | 0 / 0 |
| UAI | alive_gt2min_or_never | 3 / -479 | 1, -164 → -164 | 2, -315 | 3, -479 → -479 | 0, +0 | 0 / 0 |
| UAI | fast_le30s | 2 / -19 | 2, -19 → -19 | 0, +0 | 2, -19 → -19 | 0, +0 | 0 / 0 |
| UAI | mid_30s_2min | 3 / +68 | 2, +24 → +24 | 1, +45 | 3, +68 → +68 | 0, +0 | 0 / 0 |

### The AIN / UAI / ICNT / AGT bursts that stayed alive more than 2 min (v2 fills of one side, gaps < 10 min = one burst; all days 12.12.2025 – 13.11.2026)

Each row = one burst: its v2 fills / $, and the $ of the SAME fills under H1 / H1c (a fill that is not filled counts 0 $ and is not in the 'filled' count).

| coin | side | start_utc | fade_s | v2 fills / $ | H1 filled / $ | H1c filled / $ | in |
|---|---|---|---|---|---|---|---|
| AGT | buy | 2026-07-20 06:36:05 | 151–151 | 2 / -40 | 2 / -40 | 2 / -40 | earlier |
| AGT | sell | 2026-10-23 19:19:50 | 125–130 | 2 / +25 | 1 / +9 | 2 / +25 | month |
| AIN | sell | 2026-04-11 18:30:10 | 320–320 | 1 / -18 | 1 / -18 | 1 / -18 | earlier |
| AIN | sell | 2026-10-04 12:00:13 | 137–137 | 2 / +7 | 0 / +0 | 2 / +7 | 2 months |
| AIN | sell | 2026-10-07 15:37:31 | 182–244 | 3 / -20 | 3 / -20 | 3 / -20 | 2 months |
| AIN | sell | 2026-10-26 20:14:15 | 217–236 | 3 / -114 | 1 / -52 | 3 / -114 | month |
| AIN | sell | 2026-10-27 00:35:42 | 608–608 | 3 / -6 | 3 / -6 | 3 / -6 | month |
| AIN | sell | 2026-10-31 00:21:50 | 128–144 | 2 / +24 | 2 / +24 | 2 / +24 | month |
| AIN | sell | 2026-11-01 17:36:44 | 151–172 | 4 / +23 | 3 / +11 | 4 / +23 | month |
| AIN | sell | 2026-11-02 16:08:05 | 218–218 | 2 / -2 | 1 / +1 | 2 / -2 | month |
| AIN | sell | 2026-11-03 07:57:06 | 150–164 | 2 / +31 | 1 / +10 | 2 / +31 | month |
| AIN | buy | 2026-11-06 04:52:51 | 308–328 | 2 / -83 | 1 / -49 | 2 / -83 | month |
| ICNT | sell | 2026-11-07 11:16:37 | 170–170 | 3 / -65 | 1 / -30 | 3 / -65 | month |
| UAI | sell | 2026-03-08 11:55:04 | 623–626 | 2 / -37 | 1 / -15 | 2 / -37 | earlier |
| UAI | buy | 2026-11-08 01:20:12 | 933–991 | 3 / -479 | 1 / -164 | 3 / -479 | month |

