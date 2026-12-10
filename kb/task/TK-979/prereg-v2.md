# TK-979 prereg — H-368 «level + wall → new local high on a very volatile coin»: V2 (no wall), V1t / V3t (tape wall), the gate to V1 (book)

Written 10.12.2026 before any TK-979 outcome was computed (only the event sizing of § Sizing — counts, no price after the decision).
Problem statement: `docs/research/reviews/h368-fable-restatement-2026-12-10.md` (§ 1 thesis, § 3 V1 / V2 / V3, § 4 data). Critic review 0
(`thr_76q8w4fmrp`, `docs/research/reviews/tk979-critic-2026-12-10.md` @ 80e737b09, items A1–A6, B1–B10) is closed inside this text.
Coordinator ruling 10.12 (`thr_ty6ae9r46y`): A1 — V1 (book) runs regardless of the V2 sign, V2 is the comparison bar, never a gate;
A4 — the tape-wall proxy is in the V2 tick pass; the 2025 half runs on the TK-901 tick store (not a bar model).

Owner 10.12 (verbatim): «типа совместить уровень + стенку + предикт на проедание с рассчетом на перехай на волатильной монете с
плечамми» · entry «до либо в нее, тк как стену разберут ожидается импульс» · target «локального максимума … вплоть до локального за
последний час … надо всё тестить» · «стоп короткий, резкие выходы. плечо от натра зависит. если больше 1% то наверно не больше 1-2.
если меньше 1% натр то можно 1-3. если больше 2% натр то плечо до 1» · «натрах 30 1м периодов» · «скорость света это больше  равно 1%».

## Thesis (who pays)

On a very volatile coin the stops / liquidations of shorts and the breakout buyers' stop orders sit just behind a visible local high;
a big sell wall under it is the last seller. When prints eat it, these forced buyers hit an empty book and pay the impulse to whoever
bought from the wall. Mirror for a local low (bid wall, short). The lead from the restatement (+27,9 bps gross [−4,2; +56,2], n 400,
best of ≈ 500 cells) is «найдено на этих данных» — a hypothesis, never a result; its coin-days are excluded (below).

## Data

- Ticks: Binance USDT-M aggTrades, proven tick stores — `/data/tk901/tick-store` (TK-901, ≤ 11.12.2025) and `/data/p42-tk599/tick-store`
  (≥ 12.12.2025); all contracts present in the store (592 symbols). Window **28.06.2025 – 06.12.2026** (≈ 17 months; the start = the
  first day of the TK-901 store kept on srv + 1-min bars, the end = the last full tick day). Never Bybit data.
- Minute bars: `/data/bars/m42` (+ `/data/tk973/fx-cache` after 24.11.2026) — only for the level and NATR (closed bars before the
  decision minute). Every price of a trade comes from prints.
- **Fresh (B2): every coin-day of the TK-977 sample (2 436, `/data/tk977/out/f/<sym>/<day>`) is excluded from every primary and
  every verdict row** (it contains the 58 coin-days of the lead and the K / touch cells); «incl. these coin-days» is a context row only.

## Definitions (fixed)

- q-space: q = d · price, d = +1 long toward the local high, −1 short toward the local low; favourable = higher q.
- **Level L(W)** at minute m: the extreme (max high for d = +1, min low for d = −1) of the closed 1-min bars m − W … m − 1 (≥ 0,9·W
  bars present), the bar that set it closed ≥ 5 minutes before m (m − 1 − idx ≥ 5). W = 60 primary; 240 and 1 440 rows.
- **NATR(30)** % at m: mean true range (with the previous close) of the closed bars m − 30 … m − 1 / close of m − 1 × 100; all 31
  bars present. «Volatile» = NATR(30) ≥ 1 % (the owner's «скорость света»); in bps N = NATR × 100.
- **Distance** of a print to L: (q − L_q) / |L_q| · 1e4 bps; the zone = −100 … +5 bps; «exactly at the level» = −10 … +5 bps.
- **Entry (all rows)**: taker, 250 ms after the decision print t0: the worse of the worst print in [t0, t0 + 250 ms) and the first
  own-side aggressor print at ≥ t0 + 250 ms (the TK-975 E250 fill on prints). Position 2 500 $.
- **Exits of the primary cell P**: take = maker limit at L + 1 × N (rounded one tick further), filled only by a print ≥ 1 tick through
  it (B5); stop = 0,5 × N below the entry by market, filled at the first exit-side aggressor print after the trigger print; time
  exit at 5 min = the first exit-side aggressor print at ≥ t_e + 300 s. If the take limit ≤ the entry price the trade is not taken
  (counted). Gross bps = (q_exit − q_entry) / |q_entry| · 1e4 (short = 1 − c1 / c0).
- **Fees (В-269, Bybit VIP 3)**: taker 3,5 in; maker 1,4 at the take; taker 3,5 at stop / sharp / time.
- **One position per coin at a time** in every row (B8): an event is taken only at / after the exit of the previous taken one of the
  same coin.

## Rows

| id | what | decision print |
|---|---|---|
| **V2 primary** | W 60, the price comes within Z = 100 bps of L from a close (m − 1) further than 100 bps; NATR(30) ≥ 1 % | the first print of minute m at ≥ L − 100 bps; skipped if > L + 5 bps; first entry per (side, level bar) |
| **V1t primary** (A4) | a wall eaten by prints seen on the tape: own-side taker $ printed at ONE price within the last 10 s ≥ X* and no print beyond that price in the same 10 s; the print −100 … +5 bps from L(60) at NATR(30) ≥ 1 %; one trigger per price per 60 s of continued eating | the trigger print |
| **V3t** | V1t with the trigger −10 … +5 bps from L(60) (the owner's literal picture, tape) | the trigger print |
| **pool** (matched base, B3) | one uniform random moment per «candidate minute» (L(60) valid, NATR(30) ≥ 1 %, the bar meets the zone); kept if its decision print is inside the zone; «no wall» = no tape trigger at X* of the same side within ± 10 s | the first print at / after the random moment |
| V1 primary (book) | the restatement's V1 — § Gate to V1 | — |

**X*** = the tape threshold among {2 500, 6 250, 12 500, 25 000} $ with the best F1 against the TK-956 eaten walls with peak ≥ 12 500 $
(calibration gate below) — fixed from the calibration, before any outcome.

**Matched base (B3)**: pool moments in the cell of each V1t trade: distance band (−100 … −50 / −50 … −10 / −10 … +5) × NATR band
(1–2 / ≥ 2 %) × side × own-side taker $ in the last 10 s (quartiles of the V1t trades) × 10-s price move (terciles of the V1t trades);
base = the V1t-weighted mean of the pool cells' net; Δ = V1t net − base, interval by the day bootstrap (both sides re-drawn). The
base rate «из 100 без стены: N до цели, N стоп, N мелкий минус» is the matched pool's. Plain V2 is printed beside.

**One-at-a-time deviations (B1; counted for «лучший из N»)**, each changes ONE thing of a primary: pivot 240 / 1 440 min (V2);
Z = 10 (V2, at the level); cells — take at L (k = 0), stop 1 × N, no stop (time only), «резкий выход» (at 60 s, if the last print is
below the entry → market out), time exit 30 min (A6), «take filled at the touch» (bound row, B5, never a winner) — for V2 and V1t;
X ∈ the other 3 thresholds (V1t); V3t. Context rows (not counted): NATR < 0,45 / 0,45–1 % (V2 W 60 · Z 100, 1 of 32 coin-days by hash), NATR 1–2 /
> 2 %, long / short, 100 wall coins / the rest, top 3 coins / days out, the TK-977 coin-days included, fixed holds 2 s / 1 / 5 / 30 min.

## Verdict rules (on the primaries only)

Claim «V2 pays», claim «V1t pays» (net per trade, one position per coin):
- **«работает»** — net mean > 0 AND the day-bootstrap 95 % lower bound > 0 (blocks = calendar days UTC over all coins, 2 000 draws)
  AND 2025 and 2026 each > 0 AND ≥ 2 / 3 of the months with ≥ 20 trades > 0 AND > 0 without the top 3 coins and without the top 3
  days; if all hold but one side (long / short) is ≤ 0 → **«кандидат, one side»** (A5: replication needed, not a kill).
- **«не работает»** — net mean ≤ 0. **«не ясно»** — any other case.
- **«проверка слепа»** is added when |net| < MDE = 2,8 × the bootstrap SE (80 % power, 5 % two-sided) and the verdict is not «работает» (B9).

Claim «the wall adds over the same moment without it» (V1t vs its matched base; V3t vs its own matched base, A3):
- **«работает»** — Δ lower bound > 0; **«не работает»** — Δ ≤ 0; else «не ясно». V3t with < 100 trades → **«не измерено»** (A3).
- «N of 100 reach the level / the target» is never the evidence (B6): only net money against the matched base.

A winning deviation row is «лучший из N» (N = the counted rows with ≥ 100 trades) and needs its own confirmation; it does not change
the verdict of the primary. Leverage (the owner's ladder: NATR < 1 % ≤ 3, 1–2 % ≤ 2, > 2 % ≤ 1) — a table after the verdict only.

## Reading format (owner, binding)

- The read leads with the best working row (search mode), then the 4-cell table per claim (true+ / false+ / true− / false−, В-264).
- «Из 100 сигналов: N до цели, N стоп, N мелкий минус» + the matched no-wall base rate; per year and per month.
- Stops n · $ and small minuses (sharp / time exit with net < 0) n · $ as separate lines per year and month; win rate, R:R, max stops /
  minuses in a row, max days to a new high (calendar days of the daily P&L curve), Sharpe (daily, × √365).
- % a month unleveraged (B10, В-268, goal ≥ 3 %) = month net $ ÷ (max simultaneous positions × 2 500 $); the column «one position at a
  time» (п. 44) beside; capacity (trades a month) as its own line, never as return.

## Gates before the batch (sent to the critic with numbers)

1. **Level / NATR identity** — v2.py vs `tools/p42/h368/desc.py` (roll_ext) and `count.py` (natr1) on coin-days: max |Δ| ≈ 0 (done:
   SOLUSDT 2025-10-10 / 2026-03-05 / 2026-11-20, 1000PEPEUSDT 2025-08-01: NATR |Δ| ≤ 8e-12 %, level |Δ| 0 bps, age Δ 0 of 5 760 minutes).
   Event count per month against the restatement sizing (§ Sizing).
2. **Tape calibration** (`calib.py`, no outcome): recall / precision against the TK-956 eaten walls ≥ 12 500 $ on a seeded sample of
   the TK-977 coin-days → X*.
3. **Truncation (B7)**: the tape trigger and the decision features on prints cut right after the decision print equal the full-data
   values on ≥ 1 000 random triggers (`trunc.py`): 0 mismatches required.
4. **Reader on synthetic planted data** (`synth.py` → `read.py`): planted V2 net −11,9 and Δ +20 read back (done: −12,0 and +20,8).
5. Smoke: 3 coins, seconds per coin and peak GB; the batch = systemd-run, ≤ 3 cores, MemoryMax ≤ 24G, Nice 15.

## Gate to V1 (book) — the restatement's V1, runs regardless of the V2 sign (A1)

V1 = eaten big wall (≥ 12 500 $ left at the decision and ≥ 5 × the position) under L(60), −100 … +5 bps, NATR(30) ≥ 1 %, entry by
the FACT (the wall lost ≥ 50 % of its reference size to prints within the last 10 s; cancels do not count) → taker 250 ms, cell P,
2 500 $; rows: E (model fire), first touch («до», A2 — real book-walk fills), V3 (exactly at the level). Data: CHFT L2 windows =
the coin-hours with NATR(30) ≥ 1 % on the 100 wall coins (fresh coin-days only), stored on the Storage Box. Before that run a
**prereg amendment** (critic PASS) fixes: the reference size (B7, causal: the wall's size 10 s before the decision, or its running
peak), the print / cancel split as TK-935, V1 also through this tick engine with tick-vs-book fills compared in bps (B4), walls.py /
book_q.py identity with TK-956 / TK-977 on one overlapping coin-day, the matched base for V1 (the same pool, wall-free moments).

## Sizing (counts only, no outcome; `v2.py count` → `/data/tk979/sizing.md`, 592 coins, mean of the 17 full months 2025-07 … 2026-11)

| events a month (first entry per level bar) | NATR(30) < 0,45 | 0,45–1 | 1–2 | > 2 % | ≥ 1 % |
|---|---|---|---|---|---|
| W 60 · Z 100 (V2 primary), all coins | 455 447 | 40 408 | 5 684 | 765 | **6 449** |
| W 60 · Z 10, all coins | 734 672 | 30 160 | 4 535 | 675 | 5 210 |
| W 240 · Z 100 / W 1 440 · Z 100, all coins | | | | | 3 312 / 1 886 |
| W 60 · Z 100, the 100 wall coins | 75 112 | 7 051 | 965 | 101 | 1 066 |
| W 60 · Z 10, the 100 wall coins | | | | | 854 |

- Against the restatement (≈ 2 300 a month within 10 bps on 639 coins; ≈ 380 on the 100 wall coins): this code counts one event per
  level bar (a new extreme = a new level), the restatement one per coin · side · 60 min — 5 210 / 854 here vs 2 300 / 380 there.
- V2 primary by month (all coins, before the fresh and one-position filters): 2025-07 3 114 · 08 2 498 · 09 5 674 · 10 12 477 · 11 9 132 ·
  12 5 743 · 2026-01 4 854 · 02 6 084 · 03 5 128 · 04 10 534 · 05 5 329 · 06 8 920 · 07 6 405 · 08 7 710 · 09 5 994 · 10 5 575 · 11 4 460.
- Context rows NATR < 1 %: W 60 · Z 100 only, 1 of 32 coin-days (hash); pool: 1 of 10 candidate minutes (hash).
- Power (B9, model on the assumption of a per-day SD of the mean net ≈ 10 bps over ≈ 520 days): MDE ≈ 1–2 bps for V2; the reader
  prints the measured MDE (2,8 × the day-bootstrap SE) beside every verdict; V1t's count comes from the calibration (triggers a coin-day).

## What would refute

- V2: net ≤ 0 on the primary → the cheap rule «approach to the 60-min extreme on a volatile coin» does not pay.
- V1t: net ≤ 0 or Δ ≤ 0 vs the matched base → the tape-seen eaten wall adds nothing to the same moment without it.
- Neither result closes V1 (book) — A1.

## Amendment 1 (10.12.2026, critic review 1 = FIX G1–G9; written before any outcome — smoke on 3 coins read for counts / timing only)

Overrides the text above where they differ. Code: `tools/p42/tk979/v2.py` (engine), `read.py` (reader), `calib.py`, `fills.py`.

- **G1 fills.** `fills.py` on the TK-956 stores (book + own prints; a seeded sample of the TK-977 coin-days, prices only, no outcome):
  each v2.py moment of the coin-day at NATR(30) ≥ 1 % (V2 primary, tape triggers at X*, pool) is traded by `v2.trade` exactly as in
  the batch (cell P); entry = v2's E250 print price vs a 2 500 $ walk of the print-adjusted book at t0 + 250 ms (`tk977/book_q`);
  stop / sharp / time exit = v2's exit print vs a walk of the entry quantity at that print (TK-977 remainder rule); the take is a maker
  limit (not walked). Bias bps (adverse > 0) per NATR band (1–2 / ≥ 2 %) × tick band (< 1 / 1–2 / 2–5 / ≥ 5 bps): n, mean, p90,
  no-depth share. The verdict row is «net, book-adjusted» (mean entry bias always, mean exit bias on market exits, per band with
  ≥ 30 moments); raw beside. Without the adjustment file a «работает» of V2 / V1t reads **«не ясно (fills)»**. Does not block the batch.
- **G2 tick.** Tick-bps terciles (edges from the V1t trades' tick size, no outcome) are added to the matching cells; context rows per
  tick tercile; the V1t trigger share per tercile (triggers per 100 pool moments) is printed.
- **G3 causal pool.** Primary base: pool moments with no same-side tape trigger at X* in the LAST 10 s (`dprev`); the ± 10 s version
  (uses the future) beside.
- **G4 matching.** Finest cell = distance band × NATR band × side × tick tercile × burst quartile × move tercile; a V1t trade whose cell
  has < 30 pool moments falls back in the fixed order: drop the move tercile → drop the burst quartile → drop the tick tercile
  (distance × NATR × side). The share matched at each level is printed; < 80 % matched at all → Δ «не ясно (no base)».
- **Pool density (new, from the smoke).** 1 moment in 1 of 10 candidate minutes gave ≈ 1 pool moment per 8 V1t triggers on the smoke
  coins (triggers cluster inside few minutes) — the cells could not reach 30. Now: **every candidate minute, 4 uniform random moments**
  (seeded per coin); smoke: 292 pool vs 187 V1t (X*) records on 3 coins. Not an outcome-driven change (counts only).
- **G5 cross-year.** For each claim the counted row (≥ 100 trades in the year) best by net on 2025 is checked by the «работает»
  conditions on 2026, and the best on 2026 on 2025; a row passing → «кандидат»; other positive rows → «лид, лучший из N». The line
  for the owner = the best confirmed row. The IDEA is «не работает» only when the V2 primary is ≤ 0 and no row is «кандидат».
- **G6 calibration** (`calib.py`, 254 coin-days of the TK-977 sample; `/data/tk979/calib2.json`): X* = **12 500 $** (best F1 over all
  minutes, fixed before any outcome; all minutes: recall 0,38, precision 0,14). At NATR(30) ≥ 1 % (walls 1 711): X 2 500 / 6 250 /
  12 500 / 25 000 $ → recall 0,61 / 0,57 / 0,32 / 0,11, precision 0,11 / 0,33 / 0,50 / 0,54, F1 0,18 / 0,42 / 0,39 / 0,18 (X 6 250 $ is a
  counted row). Precision at X* is 0,50 at NATR ≥ 1 % and 0,14 overall → by the coordinator ruling (10.12) V1t / V3t are named
  **«taker burst at one price»**: neither their pass nor their fail is carried to the wall claim; V1 (book) decides.
- **G7 seen before.** TK-975 (Chronicle L-866) ran on these Binance ticks the approach to
  X24 / X168 / L30 extremes (taker entry Z 10 / 20 / 30 / 50 bps before the level, top-100 coins): 7 200 cells, all gross < 0, best
  −6,4 bps net, plus a NATR(30) 7-bucket cut of those trades. The V2 rows with W 1 440 (X24-like) are therefore **«not fresh»**; the
  family count is N(V2) += 7 200. W 60 / 240 and the NATR ≥ 1 % filter were not run there.
- **G8 % a month** — three columns: p = 1 position (first come, account 2 500 $), p ≤ 3 (account 7 500 $), unlimited (÷ max
  simultaneous); trades taken per column printed.
- **G9 floor.** A claim with < 100 trades in a year → «проверка слепа in <year>» added to its verdict.
- **Multiplicity (note).** 4 claims (V2, V1t, Δ V1t, Δ V3t) are each read at 95 %; the read states it.
- **Smoke (gate 5)**: SOLUSDT 9 s / 0,41 GB, 1000PEPEUSDT 27 s / 0,64 GB, MOODENGUSDT 35 s / 0,55 GB (one process each) → batch of
  592 coins at 3 processes ≈ 1,5–2 h, ≈ 2 GB RAM, ≈ 60 MB on disk.
- **H1 residual confounding (critic review 2).** The synthetic read keeps ≈ 1/3 of a planted confound (naive +24 → matched +21,3, truth
  +20). The read prints the naive Δ (unmatched) and the Δ matched at each single fallback level beside the matched Δ; Δ «работает»
  needs its lower bound > 1/3 × |naive Δ − matched Δ|, else **«не ясно (residual confounding)»**.
- **H2 G1 bands.** A NATR × tick band with < 30 measured moments takes its NATR band pooled over tick bands, then the overall mean
  (the source is printed per band); a pessimistic row subtracts the p90 bias; outside the 100 wall coins the adjustment is labelled
  **«модель»** (rows: wall coins / other coins).
- **H3 pool and one position.** The primary pool does NOT pass the one-position filter (every pool moment is a sample of the no-wall
  outcome; V1t trades do pass it); the pool filtered one position per coin (the same rule as V1t) is printed beside.
- Disclosure: to test the reader the smoke read of 3 coins (SOLUSDT, 1000PEPEUSDT, MOODENGUSDT, part of the batch) was rendered and its
  numbers were seen (n 49–61 a row); no rule, threshold or row was changed after it.

## Amendment 2 (10.12.2026, POST-HOC — written after the read of the 250-ms batch; critic review 3 R4 + coordinator ruling)

The read (`docs/findings/h368-tk979-tick-pass-2026-12-10.md`) showed the taker entry 250 ms after the decision print filling
+22 bps (V2) / +42 bps (V1t) above it, while the price from the decision print moves +13 → +37 bps (V1t means). This amendment adds
entry variants only; everything else (events, X* = 12 500 $, exits, cells, fees, matching, verdict rules of amendment 1) is unchanged.

- **Entries** (`v2.ENTS`, one engine pass, records carry `ent`): taker 250 ms (the prereg entry, reproduces the first batch), taker
  50 ms, **taker 4 ms = the headline** (owner В-162 «у нас все задержки 4 мс»), limit 4 ms, limit 250 ms. Taker = the worse of the
  worst print in [t0, t0 + lat) and the first own-side aggressor print at ≥ t0 + lat. Limit = a passive order at the decision-print
  price placed at t0 + lat, life 2 s, filled at its price by the first print ≥ 1 tick through it (queue-honest), maker fee 1,4 in;
  unfilled → not a trade, the unfilled share is printed. All 5 variants on the primaries (V2 W 60 · Z 100 · NATR ≥ 1 %, V1t at X*)
  and on the pool (the matched base uses the pool of the same variant); taker 4 / 250 ms on the other counted rows.
- **Span fix** (deviation 2 of the read): the tick span now covers the decision up to 60 s after the minute start + 2 s limit life
  + 15 s margin (the smoke: `0:short` 106 → 21 on MOODENGUSDT).
- **G1 at each taker latency** (`fills.py`): the book walk at t0 + lat per event type (V2 / triggers / pool), incl. kind ≤ 0 entries;
  the reader of variant k uses `fills3-adj-e<k>.json`.
- **Reading.** Each variant is read by `read.py` (env `TK979_ENT`) with the unchanged rules; the claims are worded with the latency
  tested. Every non-250-ms row is post-hoc: N(family) += 4 variants × the counted rows; the G5 cross-year rule decides «кандидат» /
  «лид»; nothing found here is a result without its own fresh confirmation.

## Amendment 3 (10.12.2026, EVENT-DRIVEN pass — Fable audit `docs/research/reviews/tk979-fable-audit-2026-12-10.md` § B–C adopted by the coordinator; critic review 6 K1–K10 answered; written before any 4-ms outcome and before any event-pass number)

Owner 10.12 (verbatim): «почему мы оцениваем плюс не ивент дривен а тайм бейсд? это идиотизм» · «плюс мпп, чтобы понять вообще альфу» ·
«все верно» · «да. Тут неэффективность может вообще работать раз в 2 месяца по 15 минут. Определять надо внутри монеты а не средними».
Replaces, for the event pass, the bracket cells, the clock holds and the cross-year rule G5. The 250-ms verdicts L-887 … L-889 stand
for their bracket; H-368 stays «не решено» until this pass is read. Code: `tools/p42/tk979/ev.py` (engine), `read_ev.py` (reader).

### Events (unchanged detector, `v2.tape`)

Own-side taker $ at ONE price P* within 10 s ≥ X, no print beyond P* in those 10 s, the print −100 … +5 bps from L(60) of its minute,
NATR(30) ≥ 1 % (N = NATR(30) in bps of the decision price). Full trigger X* = 12 500 $; half trigger X*/2 = 6 250 $ (= `XS[1]`). One
trigger per price per 60 s. Pool (base): `v2` pool moments of the same coin (zone + NATR, no trigger within the previous 10 s at X*).
Coins: all 592; fresh = not a TK-977 coin-day (B2, unchanged). Approach events (V2), the 30-min hold row and the extra pivots are
dropped (audit D9). Position 2 500 $, one position per coin per row, Bybit VIP 3 (taker 3,5, maker 1,4).

### Rows (4) — one setting each

| row | entry | exits (first that happens; cap 30 min → market, share printed) |
|---|---|---|
| E1 «после проедания → локальный максимум» | taker at t0 + 4 ms after the full trigger (latency rows 50 / 250 ms on the same events) | take = maker limit at the nearest of L(60) / L(240) / L(1 440) that is ≥ 0,25 N above the entry, filled by a print ≥ 1 tick through; stop «behind the wall»: first print ≤ P* − 0,1 N → market |
| E2 «после проедания → держать импульс» | as E1 | market at the first of: opposite burst (exit-side taker $ at one price ≥ X*/2 within 10 s, no print beyond it on the exit side); stall (2 s without a new high since the fill AND exit-side taker $ > own-side taker $ over those 2 s); the E1 stop |
| E3 «в стену» | IOC limit at P* sent at t0 + 4 ms after the HALF trigger; tape fill = own-side prints at P* in (t0 + 4 ms, t0 + 4 ms + 1 s] sum ≥ 2 500 $, at P*; else no trade (unfilled share printed) | E1 take; stop P* − 0,25 N; plus an opposite burst (as E2) → market |
| E4 «в стену → держать импульс» | as E3 | E2 exits with the stop P* − 0,25 N |

- Taker entry (E1 / E2): the worse of the worst print in [t0, t0 + lat) and the first own-side aggressor print at ≥ t0 + lat (v2 rule).
- **Market exits (K6)** use the entry's fill models: print model = the worse of the worst exit-side print in [t_x, t_x + 4 ms) and the
  first exit-side aggressor print at ≥ t_x + 4 ms (t_x = the triggering print of the exit); book model = minus the measured market-exit
  bias (G1 `b_out`, by event type). Gate: synthetic path with a planted gap through the stop reads back the gap price, not the stop.
- Entry book model (E1 / E2): G1 entry bias of the same latency by event type (`fills4-bysrc.npz`), with W5 n floors. **E3 / E4 (K1):**
  the tape fill selects trades by the later flow — the tape rows are at most «лид (fill model)». On the TK-956 book coin-days the pass
  measures (a) the share of tape-filled E3 entries whose ask / bid at P* stood at t0 + 4 ms with ≥ 2 500 $ (truth fill), (b) the share
  of truth fills the tape rule drops, (c) net on the truth fills alone. «Кандидат» for E3 / E4 needs (c) > 0 with ≥ 100 truth fills on
  ≥ 20 coin-days — on later-period book data, i.e. a CHFT download after this pass; this pass cannot make E3 / E4 a candidate.

### Measured per trade (no clock exit, nothing is a row)

- МПП until the exit and МПП until the idea is cancelled (first print ≤ P* − stop distance of the row, cap 30 min), bps from the fill;
  the adverse move before the МПП; time to the МПП; «of 100: N saw ≥ +0,25 / 0,5 / 1 N».
- Race table from the fill: for a, b ∈ {0,25; 0,5; 1} N — reached +a before −b (1) / −b first (0) / neither in 30 min (−1); the same
  at the pool moments of the same coin with a taker 4-ms entry (the no-burst base).
- Causal state at t0 (prints / bars before t0 only; truncation gate): T1, T2 columns below; the 10-s own-side $ / X; tick bps.
- Event tape (В-213): for every X* event and an equal-sized pool sample the prints t0 − 10 s … t0 + 5 min (time, price in ticks,
  signed $) and a 1-s grid (last price, own / exit taker $) to t0 + 30 min. Size measured on the smoke coins first; if the full tape
  exceeds 10 GB the pool tape is cut to 1 of 4 (hash) and the note says so.

### Triggers (fixed now, one setting each, audit C1) and the episode

| trigger | definition | seen on 01.07 – 06.12.2026 before this prereg (K4) |
|---|---|---|
| T0 | every burst | base only — never «кандидат» (K3); its own check = the race table against the same coin's pool moments |
| T1 «разгон» | q(t0) − q(t0 − 15 min) ≥ 1 N toward the level (last print before each time) | YES: the bar lead of 10.12 (hot entries) was read on the whole period → confirmed on forward days only |
| T2 «толпа» | own-side taker $ of the last 5 min ≥ 5 × the coin's median 5-min own-side taker $ over the previous 24 h (per-minute sums from the tick days; < 12 h of history → off) | NO (never computed) → the later part counts |
| T3 «табло» | of the last 3 FINISHED E1-4-ms paper trades of this coin · side within 60 min (finished = exit < t0 − 4 ms, K10), ≥ 2 reached +0,5 N before −0,25 N | YES: the 250-ms proxy («last burst paid») was read by the audit on the whole period → forward days only |

Episode: opens at the first burst of a coin · side at which T is true; stays open while bursts keep coming with gaps ≤ 15 min and T
holds at each; closes 15 min after the last burst. Cells: rows E1–E4 × T0–T3 = 16, counted as N = 16.

### Reading (reader `read_ev.py`; the 4-ms read rules D1–D6 apply)

- Every row, per coin and per coin × month and per episode (audit C2): trades · Σ net $; wins n · $ (avg); stops n · $ (avg); small
  minuses n · $; needed vs actual win rate; МПП (both); top-1 % share of the win $ (a number, never a condition); Σ without the best
  episode and without the best coin; months with ≥ 1 episode. 5 best and 5 worst episodes trade by trade. Latency table E1 / E2 at
  4 / 50 / 250 ms per fill model. No price-path mean / median in the owner line; the zero point is the fill.
- Read period that counts: 01.07 – 06.12.2026 (the trigger numbers are not fitted; T1 / T3 «seen» → forward only, see table). Earlier
  data are shown as context. No calendar-year condition anywhere.
- **In this pass only E1 / E2 × T2 can read «кандидат»** (E3 / E4 capped by K1, T1 / T3 by K4 → forward days; T0 is the base, K3).
- **Gate C4 + K2 / K5 / K8 (+ review 7 M1–M7 below)** for an E1 / E2 × T2 cell to read «кандидат»: on the later part, at 4 ms, in-episode Σ net $ > 0 on BOTH fill
  models (book model with the W5 n floor); bootstrap over episodes: lower bound stated, ≤ 0 → «не ясно» (K5); ≥ 30 episodes on
  ≥ 10 coins, else «не измерено» (K8); shift null inside the coin (each coin's on / off series shifted circularly by a random offset
  ≥ 6 h along the coin's own event timeline, 1 000 draws; the statistic = in-episode Σ) — ONE max-statistic null over the 12 T1–T3
  cells, p < 0,05 (K2); Σ > 0 without the best episode and without the best coin; in against out inside the coin as a count («of N
  coins with both, K better inside»); the last 3 months apart (Σ ≤ 0 there → «было, сейчас нет»). E3 / E4 cap at «лид (fill model)»
  (K1). If only 4 ms is above zero → «кандидат (гонка)» (needs our measured order round-trip before any forward).
- **«Не работает» for the idea** needs every cell ≤ 0 on both fill models AND the race table from the fill not above the same coin's
  pool moments; a cell ≤ 0 with the race table above the pool prints by rule «выходы плохие, не "идеи нет"» (K9). Any negative verdict
  names «absolute X* = 12 500 $ only; a coin-relative X not tested» (K7).
- Shown, not decided: capacity (events a month, Σ $ a month at 2 500 $ on book fills), the 3 × 3 race table, the latency curve.

### Gates before the batch (to the critic with numbers)

1. Synthetic paths (`synth_ev.py`): a planted take, a planted wall stop, a planted gap through the stop (exit = the gap print), a
   planted opposite burst and a stall, a planted E3 fill / no-fill — each read back exactly; a planted episode (one coin, T on for
   15 min with +X bps trades, noise elsewhere) read back by the reader with the shift null p < 0,05, and a no-effect plant with p ≈ U.
2. Truncation: T1 / T2 / the 10-s features / the trigger on prints cut at t0 equal the full-data values on ≥ 1 000 random events,
   0 mismatches; T3 uses only trades with exit < t0 − 4 ms (asserted in code).
3. Identity: E1 entry at 4 ms on the same events = the run2 taker-4-ms entry price (qe) on ≥ 1 000 events, 0 mismatches.
4. Smoke: the 3 smoke coins — seconds per coin, peak GB, tape MB; the batch = systemd-run, ≤ 3 cores, MemoryMax ≤ 24G, Nice 15,
   after `tk979-run2` ends (one engine at a time).

### Amendment 3 — critic review 7 (M1–M7), before any event number

- **M1** The multiple-cell null: for each of the 12 T1–T3 cells its own shift-null rank p_c; the family statistic = min over cells of
  p_c, its null = the min-p of the same draws (each draw's per-cell ranks against that cell's draws); family p < 0,05. Not raw Σ $.
- **M2** The shift keeps the count: each coin · side's on / off labels are shifted circularly along the coin · side's BURST SEQUENCE
  (index, not clock) by a random offset that moves every label ≥ 6 h of clock time where the sequence allows (else the largest offset),
  1 000 draws; the statistic is count-neutral: in-episode Σ net − n_in × the coin's out-of-episode mean net (same row, same latency).
  Synthetic gate added: a no-effect plant with the trigger on at burst-dense, volatile times → p ≈ U (KS over 200 plants, p > 0,05).
- **M3** T1 / T2 are computed at the pool moments too; the pool race table is printed split by T on / off; a «кандидат» sentence says
  by rule whether T-on pool moments (no burst) show the same race edge — if they do, the claim is «T (a run / a crowd)», not the wall.
- **M4** Every bootstrap interval of the event read clusters by calendar day (GMT+4); «Σ without the best day» is printed beside
  «without the best episode / the best coin»; the gate needs all three > 0.
- **M5** E1 / E3 take when no L(60) / L(240) / L(1 440) is ≥ 0,25 N above the entry (a new daily high): take = maker limit at entry +
  1 N; the share of such trades and their Σ $ are printed apart (record flag `take_fb`).
- **M6** One position per coin is sequenced inside each cell's own stream (row × latency × trigger: T-filter first, then one position
  per coin · row by exit time); the shifted draws use the same procedure; the count of T-on bursts skipped because a position of the
  cell was open is printed. T3's paper trades = all E1 4-ms full-trigger trades of the coin · side (no one-position filter), finished =
  exit < t0 − 4 ms.
- **M7** «Race table not above the pool»: of 100 at a = b = 0,5 N, burst minus the same coin's pool moments (pool weighted to the
  bursts' coin mix), day-bootstrap interval; «not above» = lower bound ≤ 0 AND half-width ≤ 5 of 100; a wider interval → «проверка
  слепа», and «не работает» for the idea cannot be written.

### Amendment 3 — critic review 10 X1 (before any event outcome)

- E3 / E4 entry fee: the IOC limit at P* lifts a resting order → **taker 3,5 bps in** (not maker); exits as before. Lost events are
  records (kind −2 short, −3 no entry, −4 E3 / E4 unfilled; `t_last` / `q_last` close them for the review-9 bound), race cells carry
  `race_t` and T3 uses a race outcome only if resolved < t0 − 4 ms (X2).
