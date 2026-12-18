DRAFT written 19.12.2026 BEFORE any latency run or message count, for the critic. Status: not run; nothing of the three latencies or of the message flow has been computed. Gap rows 12 and 14 of `.claude/handoff-archive/tk1125-gap-list-2026-12-18.md` (the coordinator's list, not committed). Protocol: Chronicle `P-TK1125-wick-limits` (section entered after the critic's PASS and the coordinator's «go»).

Owner words (verbatim): «титровать до 2 мс» (the latency curve, down to 2 ms) · «лимиток сколько угодно много» (the limit orders: as many as we like) · «ага в целом ускоряйся» (go faster).

# TK-1125 — latency 4 / 3 / 2 ms per coin on `ctrl-live`, and the order messages against the exchange limit

## 1. VESSELS row

Vessel: **gauge** — the measurement of the base itself (what the 4-ms headline of В-162 / В-168 hides per coin), not a lever on stops, wins or size. Reason (why money could come): a resting maker order of a decision second is live `lat` ms after that second (`src/wickentry/scan.rs`: «The order is live `lat` ms after the decision second»); a print inside the first `lat` ms of the second that reaches the level is a fill at 2 or 3 ms and a miss at 4 ms. Money changes only through fills that appear, vanish or move (a fill model of «a print through the level», no queue: spec v3 H4), so every effect is read from the changed fills. Counted ceiling (a count under an hour): **not counted** before the run; the count of changed fills per coin is the first print of the run (§ 9). Opposite direction: a slower order (5 – 10 ms) — a side row not in this prereg. Data that SEES the object: the tick store (every print with its millisecond stamp); it does NOT see the queue (our order's place in the queue at the level), so a lower latency is credited with fills that a real queue would not always give — the caveat of the whole row.

Second row, **venue limit** (gap row 14): «лимиток сколько угодно много» against the exchange's order-message limit. Binance USDⓈ-M futures: 1 200 order messages a minute and 300 per 10 s per account (A9 README, from the Binance FAQ; Modify Order costs 1 on each counter; whether a cancel counts was not confirmed there, so every count is given with and without cancels). Seen before: A9 (a Python kernel, layer `h6c`, month 14.10 – 13.11): all coins at once, peak 60 s **1 373** against 1 200; the R2 grid's rung-seconds 4.03 M against 3.78 M (an upper bound, not messages). The messages of the CURRENT base were never counted.

## 2. Question and decision

- Q1: for each coin of the current base (`ctrl-live`), how many coins' money changes — beyond the noise of the 8 parts — when the order delay is 3 ms and 2 ms instead of 4 ms, in each of two months?
- Q2: how many order messages (place, amend, cancel) does each of the five current layers send in its peak minute, all coins at once and per coin, against 1 200 a minute?
- If «yes» on Q1 (§ 11 LAT-MOVES): the 4-ms headline stops being one number for all coins; the per-coin tables at 3 and 2 ms become the working side rows, and the coins that move are named for a per-coin latency assumption (В-331 / В-334: each coin on its own data). If «no»: the 4-ms headline stands for the base as measured, and the next step is the same count with the queue modelled (the part the tape does not see). If «unclear»: more coins or months, the bar named in § 9.
- If Q2 is OVER: the ladder needs fewer messages before it can be traded (a re-peg step, a rung subset, a pause rule — each a new pre-registered row, none chosen here); if UNDER: the limit does not bind at the tested definition and the layer is cleared on this count. No outcome closes an idea (В-282).

## 3. Thesis

Brief's thesis (verbatim): lower latency (3 and 2 ms against 4 ms) changes the per-coin money of `ctrl-live` by more than the noise of 8 parts on at least 10 coins, and the peak-minute order messages of the 5 current layers exceed the exchange's 1 200 per minute. Unknown until counted.

What we see → what we do → why money comes: the ms-stamped prints around the decision second → place the rung orders 1 – 2 ms earlier → the extra prints that reach the level inside the 2 – 4 ms are fills a slower order misses. The second half is a constraint, not a source of money: it decides whether the ladder can be sent at all.

## 4. Hypotheses and refutation

- **H1 (latency).** At 2 ms against 4 ms, in each of the months A and B, at least 10 coins pass the noise bar of § 7 («move»). Shown wrong at this definition by: fewer than 10 coins move at 2 ms in a month (label LAT-FEW / LAT-NONE, § 11) — a label of the reading, not a closure.
- **H2 (messages).** For each of the five current layers, in at least 4 of its 8 parts the account's busiest 60 seconds carry more than 1 200 «place + cancel» messages (column C1, § 6). Shown wrong at this definition by: a layer with fewer than 4 of 8 parts above 1 200 on C1 (label UNDER or MIXED, § 11).
- The thesis = H1 AND H2; it is read as two counts, never as one number.

## 5. Data

Source: the Binance tick store on srv (`/data/p42-tk599/tick-store`, the proven store: no `--store-verify`), the selector's armed windows, the months of the current base — **A = entries 14.10.2026 00:00 UTC – 13.11.2026 23:59 UTC** (the base month; the context `/data/tk1125/wick-entries/ctx`) and **B = entries 14.09.2026 00:00 UTC – 13.10.2026 23:59 UTC** (R7's month; `/data/tk1125/r7-month-b/ctx`, 86 coins and 1 291 windows armed, entries cut at 14.10.2026 00:00 UTC by `--cut-end`). Coins: every coin that has at least one `ctrl-live` fill in a month at 4 ms (the stored files give A 54 and B 57 coins on part `r0-ph0`; the counts at 3 and 2 ms are printed; a coin that has fills only at a lower latency is listed and counted with its 4-ms money 0 and its capital by the rule below). Gaps: none known for the tape (r7-inputs: 0 days, 0 coins missing). Window: all data of the two months for all coins; per month, per coin, per part (both months are already seen at 4 ms: A is the base month, B is R7's month; label «both months seen at 4 ms»). Unseen days: none used; these are descriptive months for a gauge row, not a forward check.

**The stored reference (what the equality gate of § 10 compares with), measured on srv 19.12.2026** — body rows of the fills files, md5 of the first 12 hex:

| month | part | rows | md5 | | month | part | rows | md5 |
|---|---|---|---|---|---|---|---|---|
| A | r3-ph0 | 1 359 | 6f94f65112a1 | | B | r3-ph0 | 1 108 | 1395e6cc6f18 |
| A | r3-ph250 | 1 440 | 91bb92284c2a | | B | r3-ph250 | 1 188 | dc1b3812e930 |
| A | r3-ph500 | 1 450 | f9567093dcb4 | | B | r3-ph500 | 1 133 | 24825ff0d7e4 |
| A | r3-ph750 | 1 429 | fee8fac92f34 | | B | r3-ph750 | 1 178 | 29ce439a50e9 |
| A | r2-ph0 | 1 526 | 879c86fb263e | | B | r2-ph0 | 1 242 | 35bd2381245e |
| A | r2-ph250 | 1 595 | 4b89ffbbee6e | | B | r2-ph250 | 1 304 | 74aadf4f3908 |
| A | r2-ph500 | 1 612 | 1cc0afbbc4d6 | | B | r2-ph500 | 1 264 | 7ad500df1687 |
| A | r2-ph750 | 1 576 | 25c135c89bcc | | B | r2-ph750 | 1 307 | 2e40938c8cf8 |

A: `/data/tk1125/wickwalk/in/fills-<r3|r2>-ph<P>.tsv`; B: `/data/tk1125/r7-month-b/run/entries/fills-<r3|r2>-ph<P>.tsv` (the A files carry no `kx0 … mae0` columns, B's do: the gate compares the common columns).

## 6. What is frozen

- **The base: `ctrl-live`** = the walker cell with no stop and no exit rule other than the maker exit at the live centre (the row `ctrl-live` of `cells-g56.tsv`; «no exit time-out», В-333; step 0a measured 0 how-3 (window-end forced) closes in 11 805 (A) and 0 in 9 613 (B) at 4 ms, so the 600-s constant of `src/wickentry/run.rs:29` does not act; the count of how-3 closes is printed per latency to show it still does not).
- **Entries: `alpha-wickentry run`**, the two bases `r3:0.33:0:1:0` (R0 gate cell, label `r0`) and `r2:10:p15:a0.33@1` (W10s10), the phases 0 / 250 / 500 / 750 ms of the grid clock = **8 parts per month** (`r0-ph*` ↔ `r3-ph*`, `W10s10-ph*` ↔ `r2-ph*`), the arguments exactly as the stored runs (A: `--month 2026-10-14:2026-11-13`; B: `--month 2026-09-14:2026-10-13 --cut-end`); the walker `alpha-wick walk` with the one cell `ctrl-live` on the entry fills and its tape cache (`alpha-wick cache`, rebuilt for every latency).
- **Variants table** (the one thing that changes is `lat`, both in the entry engine — the order is live `lat` ms after the decision second, the base exit's arrival — and in the walker — `wickwalk::run::LAT`, one value for both; the fills file records it in `#meta` and the walker refuses a file whose `lat` differs from its own):

| variant | lat (ms) | role | entries | walker cell | parts |
|---|---|---|---|---|---|
| L4 | 4 | the reference; equal to the stored runs (gate) | `alpha-wickentry run --lat 4` | `ctrl-live` | 8 per month |
| L3 | 3 | titration step | `--lat 3` | `ctrl-live` | 8 per month |
| L2 | 2 | titration end («до 2 мс») | `--lat 2` | `ctrl-live` | 8 per month |

  `--lat` does not exist yet (`LAT` is a constant in `src/wickentry/run.rs:30` and `src/wickwalk/run.rs:28`, used at `src/wickentry/run.rs:399, 564` and `src/wickwalk/run.rs:488, 736`). It is added in Rust with a unit test, default 4, so that `--lat 4` is bit-for-bit the present binary (§ 10 gate). Its edit is code, not a result: no value of 3 or 2 is looked at before the gate passes.
- **Fee:** Bybit VIP 3 maker 1.4 / taker 3.5 bps per leg by order type, as in the stored runs (the walker's `MK` / `TK`).
- **Capital (per coin, per month, ONE number for all latencies):** the most `ctrl-live` positions open at one instant across the coin's windows, the maximum over the 8 parts at L4, × 500 $ (`alpha-wick capital`, the R7 rule, F3 / G1); computed from the L4 fills before any L3 / L2 number is read; the same capital for every part, latency and table, so that a difference of money is a difference of money and not of the divisor. A coin that has no L4 fill but has L3 / L2 fills takes the capital from its own L3 / L2 count (named in the table, outside the counts). Beside: each latency's own capital (the count at its own fills), `r7-capitals.csv` / `size-levers/capitals-B.csv` as references (an equality line, not an input).
- **Message model (a deterministic count of the simulated flow of the L4 run; latency does not change the number of messages, only when the order is live):** the entry engine's own per-second rung timeline, the A9 definitions so the numbers are comparable with A9's 1 373:
  - **E-place**: a rung (side, rung index) of a window has a wanted order at the decision second s — the selector arms the second, the rung's unit and base are finite and positive, the rung is not shallower than the coin's floor from the live centre, the last print before the second is not through the level (the conditions of `scan.rs` that skip a second) — and had none at s − 1 at that price; **E-amend**: wanted at s − 1 and s at a different tick-rounded level (one Modify); **E-cancel**: wanted at s − 1, not wanted at s, and not filled in s − 1. One order per price per coin and side (В-335): rungs whose level is the same price are one order, counted once. A filled rung sends nothing more (the fill is the end of the order).
  - **X-place**: one maker exit at the live centre when a fill happens; **X-amend**: at every second at which the tick-rounded centre target of an open position changes; no cancel (the exit ends in a fill: how 0; a forced close would be a cancel + taker, counted if it occurs and listed).
  - Columns: **C1 = place + cancel** (E-place + E-cancel + X-place; the coordinator's words, the headline for H2), **C2 = place + amend + cancel** (all messages, the A9 «all messages»), **C3 = place + amend** (without cancels, the A9 «without cancels» line: whether a cancel counts toward the exchange counter was not confirmed). Messages are booked to the decision second of the window grid.
  - **Peak minute** = the largest sum over any 60 consecutive seconds of absolute time (UTC), over all coins of the part at once (the limit is per account); also printed: the same for any 10 consecutive seconds against 300 (the other Binance limit); and per coin: the coin's own largest 60-s sum, its second, and its share of the account's peak minute.
  - **The five current layers** are the five layers of the «Сделки» tab (В-341 «Текущая: фитили»): `ca` = `ctrl-live`, month A; `cb` = `ctrl-live`, month B; `d4` = the day's-loss coin lever D4, month A; `b1` = the stop-list coin lever B1, month A; `rwb` = the stop cell `stk-rgk0.25-offw` with the back-loaded rung weights (`-rwB`), month A. Each over its 8 parts. For `ca` and `cb` the count above is exact. For `d4`, `b1`, `rwb` the rung flow of a barred coin (a pause, ladder off after a stop) is `ctrl-live`'s rung flow minus the messages of the seconds in which the walker's own cell holds that coin barred (a cancel burst at the start of the bar, nothing after it until it lifts) and, for the stop cells, the resting stop's own messages (place at the stack's first fill, amend when the stack's stop level moves, cancel at a non-stop close). **If the walker does not expose the barred intervals or the stop events of a cell, that layer is reported as «upper bound: `ctrl-live`'s rung flow, the cell's own stop / pause messages not counted»** and the label of § 11 carries «(upper bound)». Nothing replaces a missing count by a model.

## 7. Metrics and the noise bar

Per coin, per month, per latency, per part (8): `ctrl-live` net $ and **net % of the coin's capital (§ 6)**, fills n, wins n·$ and the walker's remaining table columns (money ex-UAI and all coins, dd MTM, dd coin); all 8 parts are printed per coin, none is pooled across coins and no result is an average over coins. The only mean is the one inside the bar, over the same coin's own 8 parts. In the README the % comes first and the $ last (В-331 / В-334: results per coin, no averages; the brief: per-coin tables in %, $ last).

**Delta of a coin:** Δ_p(L) = net%(L, part p) − net%(4, part p), for the 8 parts p, paired by part (the same grid clock and the same windows; only `lat` differs).

**A coin «moves» at latency L in month m** when ALL THREE hold (the bar, written before the run):
- (a) size: |mean_p Δ_p| ≥ **0.25 pp** of the coin's capital (the floor is a guess, not a measurement; the count of coins is also printed at 0.1 / 0.5 / 1.0 pp so the reading can be seen against it — the reading uses 0.25 pp only);
- (b) sign: Δ_p has the sign of the mean in **at least 7 of the 8 parts** (a part with Δ_p = 0 counts as disagreeing);
- (c) noise: |mean_p Δ_p| ≥ **2 × sd_p(Δ_p) / √8** (the paired standard error of the 8 parts, sd with n − 1; a coin with sd = 0 passes (c) when its mean is not 0).
The 8 parts are 2 bases × 4 phases of the SAME market events, so the effective number of independent parts is smaller than 8 (догадка; spec v3's band argument); (b) is the guard against a single large part, (c) against a wide spread. A coin that moves is MOVES-UP (mean > 0) or MOVES-DOWN (mean < 0). Every other coin: NOT-DISTINGUISHABLE, with its own bar printed (the smallest |mean Δ| it would have needed: the larger of 0.25 pp and 2·sd/√8).

**The mechanism check (blind check of the engine, not a result):** per coin and part, the fills present at only one latency, present at both with a different price or exit, identical. A coin with zero changed fills in all 8 parts must have Δ_p = 0 exactly in all 8; one that does not stops the run (§ 10).

## 8. Trial budget

Latency: 2 months × 2 titration steps (3, 2) × the coins with fills (≤ 62 in A, ≤ 86 in B; the actual numbers printed) = the coin comparisons, each one trial; the 8 parts are inside a trial, not trials; the three bars of § 7 count once. Messages: 5 layers × 8 parts × 3 columns; no search over cells, no parameter chosen from a result. Looked at before this prereg: the stored `ctrl-live` rows of A and B at 4 ms (counts above); the E1 grid's 4 / 3 / 2 ms on the E1 base only (gap row 12: its numbers are not used here); the A9 counts of the older `h6c` layer. The counter is kept in the journal.

## 9. What the bar can see

- The latency effect is carried by a few fills: a coin with n fills a part moves only through the k that change; with k = 1 – 2 in a part, Δ_p is one fill's money (± a few tenths of a pp), and the bar (c) sees it only when the 8 parts agree. The minimal Δ the paired bar can see for a coin is max(0.25 pp, 2·sd/√8); written per coin in the table (the column «bar»). Coins with fewer than 3 changed fills over the 8 parts are listed as «blind (k < 3)» and never read as «no latency effect».
- The dumb rule beside it: the count of coins with at least one changed fill (a coin with none cannot move). If that count is < 10 at 2 ms in a month, H1 is «blind at this month», not refuted.
- For messages: no noise, a deterministic count over the L4 tape; the uncertainty is the model (what counts as a message): C1 / C2 / C3 bracket it; the label depends on the column named.
- **Expected unclear**: coins with a small capital (500 – 1 500 $) and few fills; the money of the whole base at 2 ms is expected to move little in total (догадка) while a few coins carry most of any change.

## 10. Analysis plan

Speed (В-305): one engine at a time on srv (`flock /data/p42-engine.lock`), `systemd-run` units, `MemoryMax=40G`, only `systemctl stop` of our own unit, no `pkill`; one entry pass per latency value, all coins and all 8 parts in one process (the engine already decodes a window's tape ONCE and runs every (base, phase) on it), the walker one cell, `--threads 8`; the lat-4 control is a pass like the others. The base: **14.7 s** for the entry run of 8 variants on one month and 1.23 cell-walks/s for the walker (measured, TK-1125 cards); the report gives wall time and the engine idle share. All computing in Rust (В-339): the entries (`alpha-wickentry`), the walker, the capital, the tables, the message count (`alpha-wick msgs`, new) and the reading (`alpha-wick latency`, new: it reads the 3 × 8 fills and walk outputs per month, writes the per-coin tables, the bars and the labels of § 11); shell glue only.

Order:
1. `--lat` in both binaries + unit tests; build on srv (`tools/p42/build-srv.sh`); md5 of the binaries recorded.
2. **Gate (nothing else is read before it passes):** `--lat 4` entries equal the stored fills (§ 5 table, the common columns, byte for byte, meta line aside as in `run_wick_r7b.sh check`: 16 of 16), and the `ctrl-live` rows of the `alpha-wick tables` of the 8 parts equal the stored tables (A: the G56 tables; B: the R7 walk) — fills, money ex-UAI, money all, dd MTM %, dd coin. A DIFF stops the task («not run: reconciliation failed»), no latency number is read.
3. Capitals from L4 (`alpha-wick capital`, before any L3 / L2 table is written).
4. L3 and L2 entries + caches + walks for both months; the changed-fills check of § 7 (a violation stops the run).
5. Messages (`alpha-wick msgs`) on the L4 run of both months, five layers, 8 parts.
6. Tables, bars and labels by `alpha-wick latency`; README.
Equality of the new reading and counting code against an independent implementation on one small part (the 8 numbers of one coin by hand from the fills file) is printed in the README (blind check, not a result).

## 11. Reading rule (written before the run; labels, none closes anything — В-282)

**Latency (per month, at L2 against L4; the same at L3 beside):** n2(m) = the number of coins that move at L2 in month m (§ 7).
- **LAT-MOVES**: n2(A) ≥ 10 AND n2(B) ≥ 10 — H1 holds at this definition; named beside: the coins that move in the SAME direction in both months, the counts MOVES-UP / MOVES-DOWN, and how many of the moving coins also move at L3 with the same sign.
- **LAT-MOVES-ONE**: n2 ≥ 10 in exactly one month — the effect does not repeat across the two months; a lead, not a pattern; the month and the carriers named.
- **LAT-FEW**: 1 ≤ n2 ≤ 9 in both months — latency buys money on a few named coins only; the coins are listed with their Δ per part.
- **LAT-NONE**: n2 = 0 in both months, with the count of coins with a changed fill given (a blind check of the bar: if that count is below 10 the label reads «LAT-NONE, blind»).
- A coin's own label (MOVES-UP / MOVES-DOWN / NOT-DISTINGUISHABLE / blind) is in the per-coin table; no label crowns or kills a coin.

**Messages (per layer, by column C1 — the headline — and the same for C2 / C3):** k = the number of the layer's 8 parts whose account-level 60-s peak exceeds 1 200.
- **OVER**: k ≥ 4; **MIXED**: 1 ≤ k ≤ 3; **UNDER**: k = 0. Beside: the largest and smallest peak over the 8 parts, the second of the largest peak, the coins that carry the top peak minute (the five largest shares), the share of the peak minute made of cancels / amends, and the 10-s peak against 300. A layer counted as the upper bound of § 6 carries «(upper bound)»: k = 0 is UNDER (the real count is lower still); k ≥ 4 reads «OVER (upper bound)» (the real count may be lower); in between «MIXED (upper bound)».
- Per coin: the coin's own peak minute against 1 200, per layer (an account sends its coins together; the per-coin column is for scale).

**The thesis = H1 AND H2:** «the two halves hold» only if LAT-MOVES and all five layers are OVER on C1; every other combination is printed as the two labels, not summed; the pair of labels is the result. Each reading is placed in the four cells TP / FP / TN / FN with its checks by the critic. What is seen after the look (a coin, a split by base or phase, a better step) is «found after the look» and gets its own prereg on days not yet seen.

The development paths go into the README: which coins move and what changed in their fills (which rung, which side, how deep), whether the two bases and the four phases agree, the queue-modelled next step, and for the messages which class carries the peak (placing, re-pegging or cancelling) and where it comes from (the gate going off on the same seconds across coins), without choosing a cure.

## 12. Deviations

(Filled in along the way: the date, what deviated, why, how it affects the conclusion.)
