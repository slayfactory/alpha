# TK-988 prereg — H-368 step (A): the owner's entry «до либо в нее» on the ORDER BOOK, stores on hand

Written 11.12.2026 before any TK-988 outcome was computed (nothing read after a decision; only the file listings and column names of the
TK-956 / TK-977 stores). Spec: `docs/research/reviews/tasks-audit-2026-12-11.md` § 5.2–5.3 (coordinator `thr_ty6ae9r46y`), restatement
`docs/research/reviews/h368-fable-restatement-2026-12-10.md`. Critic: `thr_76q8w4fmrp` (Fable). Step 0 filed: correction **L-899**, bank row H-368 → «не ясно».

Owner (verbatim). Idea 10.12: «совместить уровень + стенку + предикт на проедание с рассчетом на перехай на волатильной монете с плечамми»; entry:
«до либо в нее, тк как стену разберут ожидается импульс». 11.12: «а нахуй проверялось "вход по рынку после съеденного всплеска"» · «это же даже
звучит как "закидывание удочки после того как вся рыба съебалась"» · «почему не раньше зайти по рынку? или не раньше зайти лимитками?» · «ну на
ленте не видно в стакане то видно алло» · «нельзя гонять бессмысленные хуёвины рассчитывая на то что прокнет».

**Why money should come (В-272, one line).** Short stops and breakout buy-stops sit behind the local high; a big sell wall under it is the last
seller; when it is gone the forced buyers pay the impulse — the trade buys BEFORE or INTO that seller. **The data sees the wall:** the TK-956
order-book stores (per-level size, 51–100 ms, prints with aggressor side). No tape proxy, no entry after the burst.

## What (A) can and cannot say (binding)

- The cell (NATR ≥ 1 %, wall ≥ 12 500 $, zone −100 … +5 bps) was picked on the SAME 100 coins / 2 436 coin-days from the E-signal lead: every number of
  (A) is **«найдено на этих данных»**; none is fresh. 58 touches (46 clusters / 33 coin-days / 24 coins) cannot decide: smallest visible effect
  ≈ 60 bps (model, spread ≈ 165 bps a touch). **(A) gives: fill rate of each entry, the true spread of a trade (sd, bps), and the size of step (B)
  (vendor order-book history, ≈ 1 200 touches).** No «работает / не работает» from (A): the Chronicle entry is kind `measure`, verdict «не ясно»
  or «описательно»; H-368 stays «не ясно». A positive row is a lead for (B), a negative row closes nothing (CI covers 0, 6 primary + 6 context rows).
- Not in (A): fresh coins / months (the 592 coins have no book), Bybit book, leverage, resting orders other than the three below, walls
  < 12 500 $ as a primary row, a bigger pivot, a stop shorter than 1 NATR.

## Data (fixed)

- Stores: TK-956 `.t956` on `/box/alpha/tk956/store/<sym>/<day>.t956` (read through the rclone mount, no copy), the coin-days of
  `/data/tk956/jobs3000.csv` in months 2025-09 … 2026-11 (the TK-977 test months; 100 coins, 2 436 coin-days). Replay kernel = TK-977
  `book_q.queries` (book rows t < q applied, prints since the last row subtracted from the level they hit, anchors / resets as `walls.kernel`).
- Wall candidates: `/data/tk956/walls/episodes.jsonl` (K = 3 episodes of TK-956; fields P, P_open, norm_open, c, t0, t_end, why, arr, first_zone, dirty).
  Pre-filter (a superset, no outcome): P ≥ 12 500 $ and first_zone not null. The decision rules below are evaluated on the replayed book, not on P.
- Level / NATR: minute bars `/data/bars/m42` (closed minutes only), the code of `tools/p42/h368/desc.py` (`bars`, `roll_ext`): **L** = extreme of the 60
  closed minutes before the minute of the decision (max high for d = +1, min low for d = −1), the bar that set it closed ≥ 5 min earlier;
  **NATR(30)** = mean true range of the 30 closed 1-min bars / close of the last closed bar (%); N (price units) = NATR × L / 100.
- q-space: d = +1 long (ask wall under the 60-min high), d = −1 short (bid wall above the 60-min low), q = d · price; both sides, one set.
- Position **2 500 $** (= 20 % of the 12 500 $ wall floor; capped by the wall), no leverage. One position per coin at a time per variant (a moment inside
  the previous taken trade of the same coin and variant is skipped, counted).
- Fees (В-269, Bybit VIP 3): taker 3,5 bps, maker 1,4 bps per leg by order type.

## Moments (decision times), fixed

The grid is every 100 ms (state at t_g = book rows t < t_g; an order arrives at t_g + 4 ms, В-162). For a candidate episode of side d (wall level c, 5-level
window c ± 2, price P_w = px[c], near edge E_w = c − 2d, ZL(t) = $ of the 5 levels on the raw book):

**Trigger (entries M and L)** = the first t_g with ALL of: (1) t_g − t0 ≥ **T = 10 s** (the wall has stood); (2) ZL ≥ 12 500 $; (3) the near best (best ask for d = +1, best bid for
d = −1) is strictly before the near edge E_w and its distance to the edge ≤ **D = 10 bps** or 3 ticks, whichever is wider («first comes within D under the wall»);
(4) x_w = d (P_w − L) / L · 1e4 ∈ [−100, +5] bps; (5) NATR(30) ≥ θ with θ = 1 % (primary) and θ = 0,45 % (context, the same rule on the wider set; every row below exists for both θ); (6) the episode has not ended
(t_g < t_end) and is not dirty; (7) the whole path [t_g, t_g + 3 660 s] lies inside the store day and clear of unverified spans / trade-id holes (the TK-977 `covered`
rule with this span; moments that fail are counted, never filled in); (8) **gap-clean (F1)**: t_g < the store's `cut` (the first unrepaired snapshot-less gap of the day + 30 min warm-up, the TK-977 / TK-978 `clean` definition). **Every row is read on the gap-clean moments (primary) and on the full set (beside); a row is a lead only if it holds in both.** One trigger per episode.
**Trigger (entry I, «into»)** = the first t_g with (1), (4)–(7) and: (a) P_run ≥ 12 500 $, P_run = max ZL since t0; (b) F10 ≥ 0,5 · P_run, F10 = $ of own-side aggressor prints at the 5 levels c ± 2 in
(t_g − 10 s, t_g] (the wall lost half of its size to prints, cancels do not count); (c) ZL ≥ 2 500 $ (the wall still stands); (d) the near best is not beyond the wall's far edge (c + 2d).
S0 = max ZL over [t0, decision time] («its first size»).
**Base (no wall), F6.** Per coin-day, side d and each of the three bands of x = d (P_near − L) / L · 1e4 (−100 … −50, −50 … −10, −10 … +5) the base moment is **the first 1-s grid time of a 15-min cluster at which the near best enters that band** (L valid, age ≥ 5, NATR(30) ≥ θ) **with no 5-level window of ≥ 12 500 $ on the break side between the near best and L + 5 bps** (read on the book at that time). Coins = the coins that have ≥ 1 wall moment; all their store coin-days of the same months. Same entry fills as M and L (L: resting at the best near-side level, same queue rule, cancelled at 60 s or when the near best reaches L), same plain exits P. The base for entry I is the M base of the wall's band. **Headline wall − base = Σ over coin × band cells of w · (wall mean − base mean), w = the number of wall moments in the cell** (cells without base moments are listed and dropped); the pooled base beside; by month beside.

## The three entries — one value each (D, T, F10 share above fixed)

| id | what | fill on the order book |
|---|---|---|
| **M** market before the wall | trigger above | taker at t_g + 4 ms, walks the displayed levels on the print-adjusted book (`book_q` mode 0), 2 500 $; no depth → no trade (counted) |
| **L** limit before the wall | trigger above; a resting order of 2 500 $ at the best near-side level at t_g + 4 ms (best bid for d = +1) | queue ahead Q = displayed size at that price on arrival (print-adjusted). Filled when own-side-adverse aggressor prints at that price (sells for d = +1) reach Q + qty, or when one prints strictly through it (sell below our bid). Cancelled at the first of: 60 s after arrival, the episode ends, the near best reaches E_w («the price came to the wall without us»). Cancels ahead of us are NOT counted (conservative). A partial fill at the cancel = not filled (counted). Fee maker |
| **I** into the wall | the I trigger above | a marketable limit at P_w, taker, at t_g + 4 ms: filled only if the print-adjusted displayed notional from the near best up to and including level c is ≥ 2 500 $ (all-or-nothing, fills from the wall's own displayed size); otherwise «not filled», counted |

## Exits — fixed

- **Wall-tied set W** (primary): out at market (t + 4 ms, walk of the exit side, `book_q` mode 1) at the first t_g with: (x1) the episode ended by cancel (`why = cancel`, t_end ≤ t_g) — the wall is pulled; **episode end reasons mapped (F4)**: cancel → x1; eaten and through → hold (x3 and the common exits act); out (|c − mid| > 1,5 %, the wall left the band) → hold; open_end → the moment is excluded by (7)/(6) (counted); the trade is not closed by any other reason;
  (x2) ZL ≥ 1,5 · S0 — refilled above its first size; (x3) the wall was consumed after the fill (the near best at or beyond c + 2d) and now the exit-side best is back under P_w (price fell back under the wall);
  plus the common exits below. **Plain set P** (the base's set, a row for every entry): the common exits only.
- **Common exits**: target = a resting limit at L + 1 · N (d · q), filled by the first aggressor print through it (≥ 1 tick beyond, the TK-979 B5 rule), at the target price, maker fee, placed at the
  entry fill (a trade whose entry is already beyond the target is not taken, counted); **hard stop** (insurance only) = entry − 1 · N (q-space) tested on the exit-side best at each t_g, market at t_g + 4 ms;
  **time cap 60 min** from the fill, market. A target print earlier than t_g + 4 ms of another exit wins.
- Net bps = gross (q-space) − fees (entry leg by its order type, exit leg by its own); $ = net bps · 2 500 / 10⁴.

## Rows, reading, trial count

3 entries × 2 exit sets at θ = 1 % = **6 primary rows**; the same 6 at θ = 0,45 % = 6 context rows; **best of 12 flagged**; no second value of any parameter is run in (A); the base beside each (below). Sub-rows (descriptive, not counted as trials): zone bands, side, month, the 58 first touches
(the stored TK-977 B rows) as a subset of the triggers, wall in own units (below). Format (owner): **«из 100: N до цели, N стоп, N мелкий минус»** — target / stop / other exit with net < 0 / other exit with net ≥ 0
as four lines with counts and $, wins · stops · small minuses · small pluses separately, per month, base beside, best entry first; max days to a new high, win rate, Sharpe, max stops and minuses in a row, R:R, max drawdown
$ and % of $500 margin (п. 35, п. 42). Intervals by day-block bootstrap (coin-day blocks), reported with n, clusters (15 min), coins; top-3-coin and top-3-day out. For L: of 100 placed N filled; of the unfilled — how many ran
to L (a print ≥ L within 60 min of the trigger) and how many the market entry M of the same moment would have taken to the target. The «true spread a trade»: sd of net bps per row → **sizing of (B)**: events needed = (2,8 · sd / 15 bps)², the
coin list (coins with moments), GB (the restatement's 25 GB per ≈ 12 000 coin-hours scaled to the coin-hours of the needed events), hours (from the replay seconds per coin-day measured here).

**Own units (never counted before).** On the same stores, per episode with `arr` (approached): P_open / norm_open = k (its usual level size), counted at the trigger-free approach time (`first_zone`): episodes per month, coins and coin-days with
k ≥ 5 / 10 / 20 and P ≥ 2 500 $ at x_w ∈ [−100, +5], NATR ≥ 1 % / ≥ 0,45 % — against the $ rule (≥ 12 500 $); a table of counts, no outcome.

## Gates (before the read)

1. **Plant test** (before the real run): a synthetic store with a wall of known fate through the same code: (i) wall eaten, price runs to the target → M / I / L fills at hand-computed prices, net as hand-computed; (ii) wall pulled
   → x1 exit at the hand-computed bid walk; (iii) price falls away → hard stop; (iv) L: sells at our price = Q + qty → filled, a straight run → unfilled and counted as «ran»; (v) refill → x2; (vi) fall back → x3. All exact, 0 mismatches.
2. **Identity**: M at the stored touch times of the 58 reproduces the TK-977 stored 4-ms entry fills (`ent[:, 0, :]`, row B) to the tick on every non-dirty moment; the kernel copy equals `book_q.queries` on the 3 smoke coin-days (FIDA 2026-03-21,
   LRC 2025-11-26, BTW 2026-10-17).
3. **Truncation / coverage**: n moments dropped by (6), (7), no depth, entry beyond target, flag 2 exits — all printed before any outcome is read.

## Amendment 1 — critic review 0 (F1–F13), before any compute

Critic `thr_76q8w4fmrp`, `docs/research/reviews/tk988-critic-2026-12-11.md` @ ff7322f1a: gate 0 PASS (the data sees the wall, M / L / I are the owner's entries, the superset trigger is right, fixed values carry no look-ahead); FIX F1–F13.
In place above: F1 (condition 8, gap-clean primary), F4 (end reasons), F6 (base), F7 (6 + 6). New:

- **F2 (I fills).** Every I fill is flagged by the first book row at / after the arrival: the wall still holds ≥ 2 500 $ at or under P_w on that row («stands») or not («pulled / eaten in the same step»); the row is printed both ways, the lead needs both. «В нее» at the first touch = the subset of I fills whose trigger is the touch of the stored 58, labelled so.
- **F3 (stale book).** Beside every M and L row the same moment priced on the **first book row at / after the arrival** (the TK-977 `next_batch` fill; for L the queue and the prints counted from that row). A row is a lead only when above zero on both pricings. For L: if on that row the ask (bid for a short) is at or under our price the order is a taker fill at that ask with the taker fee, counted apart.
- **F5 (selection by data quality).** Before any outcome: n dropped by each of the rules (6) dirty, (7) covered, (8) gap-clean, and for kept against dropped the 60-min move after the trigger from minute bars (the signed move to the extreme of the next 60 minutes, bps, and the share reaching L + 1 N). If they differ every row carries «selected by data quality».
- **F8 (no sign gate for B).** The size of (B) = clusters (not touches) needed per entry = (2,8 · sd ÷ 15 bps)² ÷ its fill rate, sd with its bootstrap interval and a robust sd (1,4826 · MAD) beside, against the ≈ 960 clusters that exist in the vendor history. The go / no-go of (B) is made from these numbers and from the money scale below only — **no row's sign decides it**.
- **F9 (money scale).** From the measured counts: triggers a month (gap-clean and full) × 2 500 $ × an edge of +10 / +20 bps = $ a month and % of a stated deposit (500 $ margin and 2 500 $ deposit, В-271), for the $ rule and for walls in own units (k ≥ 5 / 10 / 20); next to the 100 coins only (the 592 coins have no book).
- **F10 (the third part of the idea; coordinator ruling 11.12).** The owner's idea is «уровень + стенку + предикт на проедание»; the eat prediction is not an entry rule in (A) (TK-977 / TK-950: right in 13–22 of 100). **Descriptive sub-row (join of existing scores only, no fit, no verdict):** at each trigger the walk-forward TK-956 eat score `s` of the last frame of the episode with τ ≤ the trigger (`/data/tk977/out/s/<sym>/<day>.npz`) against the stored per-month fire threshold θ of TK-977; the rows of M / L / I at / above θ against below, with n.
- **F11 (gates).** Added to Gates: (4) **truncation** — trigger, ZL, S0, L, NATR and the queue Q at ≥ 1 000 grid times are identical when the store is cut at t_g; (5) **subset** — each of the 58 stored touches has a trigger at or before its touch (count, lead time in s; touches the price jumped into without a trigger are reported); (6) **label-free counts before any outcome**: triggers per entry × θ (gap-clean / full), clusters (15 min), coin-days, coins, months, the funnel of the conditions.
- **F12 (how trades end, how the limit selects).** Per row: exits by reason (target, stop, x1, x2, x3, cap); if the cap is the most frequent the row is called a clock trade. For L: the M result on the L-filled moments beside the unfilled ones.
- **F13 (first line of the report, fixed).** «(A) не решает» + n, clusters, fill rates, sd a trade, the size of (B), the money scale; the money rows under it, each «найдено на этих данных» with its interval; Chronicle entry kind `measure`, never a verdict.
- «No second value of any parameter is run in (A).»
- Tie order inside one 100-ms step: stop, x1, x2, x3, cap (insurance stop first, so «stop» counts price-triggered losses only).

## Deviations from the coordinator's brief (decided before the run)

1. The moment set is the **trigger** (price first within D under a standing wall, any approach), a superset of the 58 first touches: the 58 exist only because the price reached the wall, so entries «before» tested on them alone would
   know the approach continues (look-ahead selection). The 58 stay as a subset row.
2. The base is built from the book (no 5-level window ≥ 12 500 $ on the break side), not from the TK-956 episodes, because K = 3 episodes of any size are everywhere on thin coins.
3. Values the brief left open, now fixed: D = 10 bps, T = 10 s, F10 = 0,5 · P_run, refill 1,5 · S0, stop 1 N, time cap 60 min, limit life 60 s.

## Weak points (before the outcomes)

- 100 ms grid and 51–100 ms book: a wall pulled and a price spike inside one step are not seen; the exit price walks the book at t + 4 ms, which is optimistic in a fast move (the same open risk as the capacity study).
- The queue model ignores cancels ahead (pessimistic) and our own order's effect on the book; the print-adjusted book is the TK-977 one.
- The cell and the band were found on these stores (in-sample); the base has no look-ahead but is a different sample size (≈ 10 × the wall set).
- One position per coin per variant, 2 500 $ cap; not the live robot.
- A wall cut by cancels to 0,11 … 0,5 of its size does not end a TK-956 episode (cancel = ZL ≤ 0,1 P without flow): x1 does not fire there. The count of trades in which ZL fell under 0,5 · S0 with no x1 is printed per row.
- Phantom walls (F1): books without snapshots keep a level whose removal was lost in a provider gap (2025 stores, 47 of 100 episodes come after an unrepaired gap, TK-978 review 0 A4) — primary = gap-clean moments, full beside.

## Amendment 2 — critic reviews 3 and 4 (11.12.2026), before the run

Critic `thr_76q8w4fmrp`, `docs/research/reviews/tk988-critic-2026-12-11.md` Review 3 (critic branch e21bcd1f8) and Review 4 (critic branch 2906232a2): plants, kernel copy, identity, truncation PASS; no PASS for the run as filed. **What was seen when this was written (label-free; no fill, no exit, no net was read):**
the first trig run (rule 7 = a clear 61-min path) kept 1 051 / 18 of 4 778 / 409 first triggers (θ = 0,45 / 1 %) and the kept were the quieter moments (60-min move median 131 against 208 bps) — void; its grid started at first_zone − 5 s and missed earlier triggers on 3 of 10 coin-days (c2) — void; holes per coin-day (store headers, 2 436 coin-days): 2 116 with ≥ 1 hole, median 4 / mean 15,8 a day, median hole 39,5 s, share of the day in holes mean 2,9 % / p90 8,6 % (March 2026 13,3 %, June–Nov 2026 0,5–1,1 %); the touch tables below; the re-run counts below.

**A2-1 Rule (7) → (7a) + (7b).** (7a) a moment is in the sample when [t_g − 10 s, t_g + 65 s] lies inside the store day and clear of unverified spans / trade-id holes (the F10 window, the arrival, the 60-s life of the limit). The trigger is the FIRST t_g meeting (1)–(6); if it fails (7a) the episode is dropped and counted, never replaced by a later covered time. Fill rates, «of 100 placed N filled» and the I flags are read on all kept moments. (7b) a filled trade is followed to its exit; a hole or the end of the store day before the exit **censors** it: closed at market on the last grid time before the hole (arrival < the hole start), exit «hole», taker fee, book walk on the pre-hole book. Every money row is printed three ways: censored at that mark (main) / uncensored trades only / censored at the stop (−1 N − fees, the floor); the censored share is in the row, above 30 of 100 the row's money is «not readable» (its fill rate stays); the F8 spread = the main way, the other two beside. The cap stays 60 min. Same on the base (a 15-min cluster whose first free moment fails (7a) is dropped, counted). «Ran without us» of an unfilled limit is read from the minute bars m + 1 … m + 60 (high ≥ L), not from the tape. A fill at the edge of a hole with no grid time before it is skipped, counted.

**A2-2 Grid (c2).** Every grid starts at t0 + 1 s; the T = 10 s hits are its points ≥ t0 + 10 s. Gate: the first trigger of 290 episodes on 10 coin-days is identical between a grid from t0 + 1 s (T = 10 s points) and a grid from t0 + 10 s — **0 coin-days differ** (`/data/tk988/g_c2b.log`).

**A2-3 T.** T = 10 s as filed. A second family T = 1 s («wall just appeared», ≥ 10 book rows) is counted in the same trig run and its rows are run only if at θ = 1 % its kept first triggers are ≥ 1,5 × those of T = 10 s (fixed before the counts; best of 24 flagged, a sub-row by wall age < 3 / 3–10 / ≥ 10 s, touches younger than 1 s counted as «no time to enter before»). **Counted: θ = 1 % first triggers T = 10 s 429 (kept 290), T = 1 s 528 (kept 361): ratio 1,24 < 1,5 → the T = 1 s rows are NOT run; the count only is reported.** No second value of any parameter is run. The zone stays on the wall price P_w as filed.

**A2-4 The 58 touches are void as a population of the owner entry.** The sentence «58 touches (46 clusters / 33 coin-days / 24 coins) cannot decide: smallest visible effect ≈ 60 bps …», the sub-row «the 58 first touches», the F2 label «в нее at the first touch», the Gate «identity at the 58» as a statement about the population, and gate F11 (5) «each of the 58 stored touches has a trigger» are void: the 58 (60 rows in the stores) are TK-977 row 1, the **bounce** entry (bid wall + long 31, ask wall + short 29), `x60` measured along that direction; the prereg trigger takes the wall side as the trade side (an ask wall between the price and the 60-min high, long into / before it): x_w = −500 … −2 100 bps on all 60, 0 / 60 pass the zone as filed, 51 / 60 along the stored direction. Their «до» number (−32,9 bps) and the sizing built on them (≈ 1 200 touches, ≈ 960 clusters, 15 bps) are void (notes in `tasks-audit-2026-12-11.md` § 5.3 and `h368-fable-restatement-2026-12-10.md` § 2.3). The identity of M at the stored decision times with the TK-977 fills stays as a kernel check (it passed), not as a population statement. **Replacement of F11 (5), in the report:** the row-0 table (TK-977 E, with the wall = the geometry of (A); same filters natr1 ≥ 1, x60 ∈ [−100, +5], ZL ≥ 12 500 $): 431 events by the first failing condition of the any-trigger stream, T = 10 s / T = 1 s: wall age < T 370 / 194 (194 younger than 1 s) · level bar < 5 min 4 / 8 · zone 56 / 227 · ZL 0 / 1 · **trigger exists 1 / 1**. **Read line 2 is bound:** «the lead had 1 of 431 events with a trigger (370 walls younger than 10 s); the old first-touch number is void».

**A2-5 Counts under the new rule (label-free, `gates.py counts` on `/data/tk988/out2/trig`, 2 436 coin-days, 0 errors).** First triggers of the owner entry (T = 10 s, ml): θ = 1 %: 429, dropped by (7a) 131, dirty 54, kept 290 (gap-clean 239; 148 clusters, 37 coins, 74 coin-days); θ = 0,45 %: 4 922, dropped 705, dirty 270, kept 4 173 (gap-clean 3 139; 1 734 clusters, 95 coins, 379 coin-days). I moments covered: 145 / 727. F5 (60-min move, minute bars, signed bps to the extreme, median): θ = 1 % kept 418 / dropped by (7a) 455 / dirty 349; θ = 0,45 % kept 181 / 251 / 273 — the kept are no longer the quiet ones. Base 18 082 moments.
