# TK-979 (H-368) — one-time fresh Fable audit of the coordinator's conclusions, 2026-12-10

Auditor: Fable 5.2, thread `thr_unpwd68pz2` (wrote nothing in this line before). Read: `docs/findings/h368-tk979-tick-pass-2026-12-10.md`,
`kb/task/TK-979.md`, `kb/task/TK-979/prereg-v2.md`, `tools/p42/tk979/v2.py` / `read.py` / `path.py` (branch `bb/tk-979-v1-thr_nvjer4jxx4` @
1f945ca16), the live-critic record `tk979-critic-2026-12-10.md` (reviews 3–5b), the restatement, `chron.py hyp show H-368`.
Own numbers: one descriptive script over the records of the finished 250-ms batch `/data/tk979/out` (`tools/p42/tk979/audit_fable.py`,
unit `tk979-fable-audit`, 1 core, 45 s; output `/data/tk979-fable-audit/a.md`) — nothing new is traded, everything below marked
«audit» is **«found on these data»**. The 4-ms outputs (`/data/tk979/out2`, 109 of 592 coins at the time) were **not opened**: sections
B–D are written before any 4-ms outcome.

Owner 10.12 (verbatim): «что такое средний плюс?» · «почему мы оцениваем плюс не ивент дривен а тайм бейсд? это идиотизм» · «нахуй
держаться оба года неэффективности которая работает в тории даже если брать то меньше секунды?» · «всё это проверяй перепроверяй
фейблом, потому что выглядит это как кусок дерьма твои выводы».
Owner answers 10.12 (verbatim, binding): 1 «плюс мпп, чтобы понять вообще альфу» · 2 «все верно» · 3 «да. Тут неэффективность может
вообще работать раз в 2 месяца по 15 минут. Определять надо внутри монеты а не средними».

## Answer

1. **The owner is right on all three attacks.** What he was shown is not the result of any trade: a price path measured from a price
   nobody can buy at, cut at clock times, averaged over 555 coins and 17 months, then gated by calendar years.
2. **Claim 1 is wrong by construction** (its three rows add a per-signal slip to one-position holds — two different sets of events),
   **claim 2 is wrong at the horizon that matters** (at 2 s the plus is broad: 58 of 100 bursts, 485 of 555 coins; the «rare big shots»
   are the 5- and 30-min numbers), **claim 3 names one end of a measured range and a wrong gate**.
3. **What the 250-ms records do say (audit):** the jump happens before the fill — 250 ms later the buy is +19,8 bps (median) above the
   burst price, and from that fill 25 of 100 are above water at 2 s. Whether a 4-ms entry sits before the jump is the only open
   question of the tape pass, and no 4-ms number exists yet.
4. **The trade to test is event-driven** (section B, 4 rows); the running 4-ms batch cannot produce it (its records hold 7 fixed
   bracket cells and 4 clock holds, no path) — one new pass, оценка 3–4 h of engine after `tk979-run2`, plus ≈ 2 h of code.
5. **The gate is the episode inside a coin with a trigger known before the trade** (section C). «Positive in both years» is dropped.

## 0. The owner's three questions, in plain words

| question | answer |
|---|---|
| «что такое средний плюс?» | The arithmetic mean, over all 44 255 bursts of all coins and both years, of «sell-side print N seconds after the 250-ms fill minus the price of the burst print», in bps. It is not the money of any trade: the burst print's price cannot be bought after the burst is seen, and nothing is sold «in N seconds» by a rule. |
| «почему … тайм бейсд?» | No trading reason. The clock holds (2 s / 1 / 5 / 30 min) were a context row of the prereg («fixed holds») that the read and then the coordinator promoted to the headline. On these coins the price swings ±135–165 bps inside 5 min (audit, below): a clock cut samples that noise, it is ≈ 10 × the effect. The trade rows of the batch do have a take and a stop, but a take one NATR **beyond** the level and a stop 0,5 NATR from the **entry** — not the owner's «локального максимума … стоп короткий, резкие выходы». |
| «нахуй держаться оба года …?» | No reason either. A sub-second inefficiency lives on today's competition and tick sizes; 2025 neither proves nor kills it. In these data 2026 is 14 bps worse than 2025 on the same row (−33,0 vs −19,0 net) and the entry slip grew (+39,7 vs +32,9) — the race is getting faster, so the old year is the less relevant one. The year split was standing in for «replication»; the right replication is section C. |

## 1. The three statements — right / wrong / misleading

| # | statement | verdict | why (numbers) |
|---|---|---|---|
| 1 | «после крупного всплеска … цена идёт дальше: +19 / +31 / +43 bps (2 s / 5 min / 30 min); random moment −13 / −9 / −8; approach −2 / +7 / +10» | **wrong numbers, misleading sentence** | (a) Each row = the per-signal slip of § 4 of the read (+42,5; +4,1; +22,4) plus the one-position holds — different event sets. On one set: burst **+13,0 / +24,8 / +37,3** (one position, n 44 255) or +17,3 / +33,0 / +42,5 (per signal, n 78 716); pool **−6,0 / −3,5 / −3,1**; approach **−5,5 / +3,7 / +6,4**. (b) The zero point is the burst print. The first price we can buy is later: at 250 ms the fill is +36,6 mean / +19,8 median above it, and from that fill the same 2 s is **−23,7** (25 of 100 above the fill, 36 of 555 coins). «Идёт дальше» describes a jump that is over before the order arrives, half of which comes back within 2 s. (c) It is a mean with the tail inside: at 30 min 442 events of 44 255 (1 %) carry +1 502 688 of the +1 651 326 bps (91 %), at 5 min 73 %. |
| 2 | «mean +13 / +37 vs median +5,5 / −17,8 → в обычном случае цена дальше не идёт, средний плюс тянут редкие большие выстрелы»; burst vs no-burst at 5 min +31 / +22 mean, +3 / +8 median | **arithmetic right; the conclusion is wrong at 2 s and right at 5–30 min; the wrong statistic** | At 2 s the «usual case» does go on: median +5,5, 58 of 100 above the burst price, 485 of 555 coins with a positive sum, the top 1 % of events carry 27 % and without them the mean is still +9,6. The tail sentence is true only for 5 min (73 % in the top 1 %, the rest +6,7) and 30 min (91 %, the rest +3,4). One sentence merged the horizons — and so hid the fact that the broad part of the effect is the first seconds, i.e. exactly the sub-second question. And the median of a price path is not a verdict on a trade: «стоп короткий» means many small stops and a few big wins, such a trade has a negative median by design (section A). |
| 3 | «вход через 250 мс теряет ~42 bps → −27 bps net; 4-ms batch running; counts only if it holds in both years, on both fill models, not on the top 1 % of trades» | **one end of a range; gate 1 of 3 wrong, 1 misapplied** | «42» is the per-signal mean on the print model «worst print of the window»; one position: +36,6 mean, **+19,8 median**; the book walk (177 measured burst moments) puts the print fill 19,4 bps too high in the mean (2,5 in the median). So: slip ≈ 17–42 mean, ≈ 20 median; net **−26,7 on print fills … ≈ −7 on book fills** — the live critic had filed this range (L-888), the line to the owner dropped it. «−27» is also the result of one bracket (take L + 1 NATR, stop 0,5 NATR from the entry, 5 min), not of the owner's trade. Gates: «both fill models» — right, keep. «Both years» — wrong for this object (section C). «Not on the top 1 % of trades» — the critic's S2 asked to **show** that share; as a pass condition it forbids exactly the trade the owner described (short stops, rare big wins). On the bracket rows it does not even bite: the top 1 % of trades hold 5–11 % of the win money (audit). The right condition is «not one episode, not one coin» (section C). |

4 cells (В-264) for the coordinator's own summary «the signal exists, the entry eats it»: the part «250 ms after the burst is too late»
is **true−** (every month, both sides, both fill models for V2; V1t inside the fill range). The part «the signal exists» is
**not shown**: a path from an unreachable price is not a signal until an entry that can be filled sits before the jump. The opposite
overclaim («в обычном случае не идёт») is a **false−** at 2 s.

## A. The statistic

**Was «mean vs median of the price path» a sensible thing to show the owner? No.** Three reasons: it is not a trade (unreachable zero
point, clock exit); the owner's standing rule already bans the median as a strategy number (sum + count, wins and losses apart); and it
built a false dilemma «mean says yes, median says no» in which neither number answers «платит ли сделка». It is a legitimate
**analyst's** diagnostic (it shows where a mean comes from) and belongs in an appendix, never in the line to the owner.

**The money statistic of a trade row** (every row, per coin and per month, at 2 500 $, Bybit VIP 3):

| line | what | why |
|---|---|---|
| trades · Σ net $ | count and sum | the result |
| wins n · Σ $ (avg) | take or any exit with net > 0 | the three lines are three different cost / income sources (owner 01.12, 05.12) |
| stops n · Σ $ (avg) | exits by the stop rule | |
| small minuses n · Σ $ | flow / stall / time exits with net < 0 | |
| needed win rate vs actual | 1 / (1 + avg win / avg stop) | one line that says why a row loses |
| **МПП** (owner 10.12) | per trade the best price seen from the fill **until the exit**, and **until the idea is cancelled** (first print back under the wall price − b, cap 30 min): Σ $, «of 100: N saw ≥ +0,25 / 0,5 / 1 NATR» | the alpha apart from the exit rule; net ÷ МПП = what the exit kept |
| adverse move before the МПП, and the same МПП at no-burst moments of the coin | | МПП alone is volatility (below) |
| share of the win $ in the top 1 % of trades, Σ without the best episode / coin | shown, not a gate | tells «rare big wins» from «one accident» |
| «of 100: N reached +a before −b» (a, b in NATR, 3 × 3) | a race measured from the fill, no clock | alpha for **any** take / stop at once; 50 of 100 at a = b is «no alpha» |

The existing 250-ms rows in this form (audit; V1t, X* 12 500 $, one position per coin, 28.06.2025 – 06.12.2026):

| row | trades | net $ | wins n · $ (avg) | stops n · $ (avg) | small minuses n · $ | win rate: needed / actual | top 1 % of trades, share of the win $ |
|---|---|---|---|---|---|---|---|
| P: take L + 1 NATR, stop 0,5 NATR, 5 min | 44 255 | −295 210 | 10 546 · +441 603 (+41,87) | 33 269 · −733 527 (−22,05) | 440 · −3 287 | 34 / 24 of 100 | 11 % |
| take at L (the local high), same stop | 34 192 | −196 183 | 15 342 · +172 582 (+11,25) | 18 206 · −367 840 (−20,20) | 644 · −924 | 64 / 45 of 100 | 5 % |
| no stop, exit at 5 min | 37 352 | −175 825 | 18 891 · +714 326 (+37,81) | — | 18 461 · −890 151 | 56 / 51 of 100 | 6 % |

МПП on the same records (stored as «best print within 5 min of the fill», **not** cut at the exit — the engine cannot do better yet):

| | МПП median / mean, bps | of 100: ≥ 50 / ≥ 100 bps | worst move, median |
|---|---|---|---|
| after a burst (250-ms fill) | +135 / +221 | 72 / 58 | −163 |
| same zone and NATR, no burst | +90 / +140 | 65 / 46 | −102 |
| burst per signal, 2025 · 2026 (median; ≥ 50) | +142 · +125 | 75 · 70 | |

Reading: after the 250-ms fill 72 of 100 trades see +50 bps and 58 see +100 bps within 5 min — and the median trade also sees −163.
The stopped trades have a median МПП of +89 bps in the same window, and the records cannot say whether it came before or after the
stop. So МПП beside the net is the right request, and it needs three things the engine lacks: cut at the exit, the adverse move
before it, and the no-burst МПП of the same coin beside (burst 135 / −163 = 0,83 against no-burst 90 / −102 = 0,88 — on these
records the burst marks a wilder moment, not a better-skewed one).

## B. The event-driven trade

Fixed holds are measurement only (owner: «все верно»). The trade = an entry on the wall-eat event and exits on events.

Event (unchanged): own-side taker $ at ONE price P* within 10 s ≥ X, no print beyond P*, the print −100 … +5 bps from the 60-min
extreme L, NATR(30) ≥ 1 % (N = NATR in bps). Position 2 500 $, VIP 3, one position per coin.

| row | entry | exits | reason |
|---|---|---|---|
| **E1 «после проедания → локальный максимум»** | taker 4 ms after the full trigger (X* = 12 500 $); rows 50 / 250 ms on the same events | take = maker limit at the nearest of L(60) / L(240) / L(1 440) that is ≥ 0,25 N above the entry, filled 1 tick through; stop **behind the wall**: first print ≤ P* − 0,1 N → market; no clock exit (cap 30 min, share printed) | the owner's literal trade: «локального максимума», «стоп короткий». The stop is tied to the thesis (price back under the eaten wall = the level did not break), not to the entry price |
| **E2 «после проедания → держать импульс»** | as E1 | no take; exit by market at the first of: an **opposite burst** (exit-side taker $ at one price ≥ X*/2 in 10 s, no print beyond), a **stall** (2 s without a new high and exit-side taker $ > own-side taker $ over those 2 s), the stop of E1 | «резкие выходы», «выход на встречном потоке / затухании». The money of the path sits in rare long runs (73–91 % in 1 % of events): a take at L cuts them (avg win +11 $ against a −20 $ stop), an exit by flow keeps them |
| **E3 «в стену»** | marketable limit (IOC) at P*, sent 4 ms after the **half** trigger (X*/2 at one price); filled only if own-side prints at P* after t0 + 4 ms sum to ≥ 2 500 $ (the wall still stood); else no trade, unfilled share printed | take and stop of E1 with the stop at P* − 0,25 N; plus «wall not eaten»: an opposite burst → market | the owner's entry «до либо в нее». The measured cause of the 250-ms loss is the fill above the wall (+19,8 median); this row buys **at** the wall and pays for it with the walls that are not eaten |
| **E4 «в стену → держать импульс»** | as E3 | exits of E2 | the pair of E2 for the entry without slip |

- Every row prints the section-A lines, МПП both ways, the 3 × 3 race table, the latency rows (E1 / E2 at 4 / 50 / 250 ms), and the
  same rows at no-burst pool moments of the same coin (base).
- Stop width, stall length and the half-trigger are **one setting each**; the 3 × 3 race table shows what any other take / stop would
  have met — as a measurement, not as 9 more rows.
- E3 / E4 on the tape are «модель»: a later own-side print at P* proves an ask stood there later, not that it never left; the book
  stores (TK-956, 165 coin-days) check it the way G1 checked the taker fill.

**Can the running 4-ms batch (`tk979-run2`, PS-1329) support these rows? No.** Its records hold: 7 bracket cells (take at L + k · N,
stop s · N **from the entry**, sharp exit at 60 s, clock exit), 4 clock holds, МПП / worst move over a fixed 5 min, slip, burst $,
10-s move. No tick path, no wall-referenced stop, no flow exit, no entry at the wall. What it does give, free: the slip and the bracket
rows at 4 / 50 / 250 ms (the latency curve), the 5-min МПП at the 4-ms fill, and per coin × month tables of the existing cells.

**New pass.** Kernel: entries E1 / E3, exits as above, МПП until exit / until cancel, adverse move before МПП, time to МПП, race
table, causal state columns of section C. Plus an **event tape** — for every X* event and an equal pool sample the prints from
t0 − 10 s to t0 + 5 min (time, price in ticks, side × $; a 1-s grid to 30 min) — so the next exit rule is a reader change, not a
pass (В-213). Cost (оценка): code + synthetic and truncation gates ≈ 2 h; pass ≈ 3–4 h at 3 cores (bursts + pool only, no approach
events: the first batch took 3,6 h for everything, run2 runs at ≈ 100 coins an hour with 5 entry variants); tape size 3–10 GB, to be
measured on the 3 smoke coins first (47 GB free). srv runs one engine at a time: the pass starts when `tk979-run2` ends (оценка
≈ 5 h from 14:50 UTC at its pace) — the code, the prereg and the critic fit inside that wait.

## C. The gate: an episode inside a coin, with a trigger known before the trade

**Is «positive in both years» the right gate? No.** (1) It tests the wrong unit: a year over 555 coins is an average, and the owner's
object is «раз в 2 месяца по 15 минут» on one coin — it cancels out of any yearly mean in both directions (a false− when the episodes
are diluted, a false+ when one of them paints the year). (2) Its job was replication on data not used for the choice; that job is
done better by replication **across episodes and coins on later data**. (3) For a sub-second effect the old year is the wrong
witness (2026 already differs from 2025 by 14 bps a trade).

What the 250-ms records say about «inside the coin» (audit, per signal, n 78 716 — context for the design, not a result):

| cut | number | reading |
|---|---|---|
| coin mean 2025 → the same coin in 2026, rank correlation (103 coins with ≥ 30 bursts in each year) | 2 s from the burst print +0,32; 5 min after the fill −0,12 | the first-seconds jump is a coin property (tick, book); the 5-min result is not |
| top-20 % coins of 2025 (5 min after the fill, +100 gross) → 2026 | −52 (other coins −28) | «the best coins of last year» is a story |
| coin-month > 0 → next month of the coin (171 pairs, ≥ 20 bursts each) | next −0,1, 44 of 100 > 0; after a month ≤ 0: −6,7, 32 of 100 | a weak memory inside the coin, below fees |
| last burst of the coin (≤ 15 min ago) ended > +20 at 2 s → the next one, 5 min after the fill | +1,5 mean, −45,5 median (all: −9,5 / −39,1) | «the last one paid» alone does not switch a regime on |
| ≥ 10 bursts on the coin · side in the last 15 min | +26,3 mean (−9,3 median); 2025 +55,1, 2026 −46,0 | a lead in one year, the opposite in the other — a candidate trigger, nothing more |
| 15-min clusters: spread of cluster means vs outcomes shuffled inside the coin | 92 900 vs 23 230 [20 903; 25 876]; top 1 % of clusters Σ +2,30 M vs +1,27 M | hot windows are 1,8 × hotter than by a shuffle — but overlapping 5-min paths and volatility clustering alone produce that. **A hot window found afterwards proves nothing** |

So the episodes cannot be read off the outcomes; they need a trigger. All of this is at the 250-ms fill, where the entry is already
late — the same cuts at the 4-ms fill are part of the new read.

### C1. What turns the regime on (causal, fixed before the run)

An **episode** opens at the first burst of a coin · side at which trigger T is true, stays open while bursts keep coming with gaps
≤ 15 min and T holds, and closes after 15 min without a burst. T uses only bars and prints before t0 and the finished paper trades
of the same coin.

| trigger | definition | reason |
|---|---|---|
| T0 | every burst (no regime) | the base every trigger must beat inside the same coin |
| T1 «разгон» | price moved ≥ 1 N toward the level over the last 15 min | forced buyers stand behind a high that is being run at; the bar lead of 10.12 (hot entries +39 vs +10 bps) |
| T2 «толпа» | own-side taker $ of the last 5 min ≥ 5 × the coin's median 5-min taker $ of the last 24 h | a stop / liquidation cascade needs a crowd; scale is the coin's own |
| T3 «табло» | of the last 3 finished burst trades of this coin · side within 60 min ≥ 2 reached +0,5 N before −0,25 N (paper) | the regime detects itself inside the coin; weak on the 250-ms proxy above — tested once at the 4-ms fill, then kept or dropped |

Four triggers × four rows = 16 cells, counted as such. A trigger suggested later by a hot-window scan (allowed: best 15-min windows
per coin, their pre-window state against cold windows of the same coin) is **«найдено на этих данных»** and enters only through C3.

### C2. How it is shown — per coin × episode, no averages over coins

One line per episode, grouped by coin, in time order: coin · start (GMT+4) · length · trigger value at the open · trades · Σ net $ ·
wins n · $ · stops n · $ · small minuses n · $ · МПП Σ and best · stops in a row. Coin header: episodes, of them positive, Σ $, and the
same coin's bursts **outside** episodes (n, Σ $) beside. Above the table only counts and sums: episodes, coins, «of 100 episodes N
positive», Σ $, Σ without the best episode and without the best coin, months with ≥ 1 episode. The 5 best and 5 worst episodes — trade
by trade (owner 06.12 «микроскопно»). The table goes to the srv DB (В-179), text in chat.

### C3. The check against chance

1. **Trigger before outcome.** T and its numbers are in the prereg; the episode list is built by code that cannot see an outcome
   (truncation gate: trigger columns on prints cut at t0 = the full-data values, 0 mismatches).
2. **Shift inside the coin.** Keep every coin's trades where they are, shift its on / off series by a random offset ≥ 6 h around the
   coin's own timeline, 1 000 draws: p = share of draws whose in-episode Σ ≥ the real one. This null keeps the coin's volatility
   clustering and overlapping paths — the two things that fake a hot window.
3. **In against out, inside the coin.** For each coin: its in-episode trades against its own out-of-episode bursts of the same month.
   Reported as a count («of N coins with both, K better inside»), not as a mean over coins.
4. **Later data.** Trigger numbers are fixed on events up to 30.06.2026; the read that counts is 01.07 – 06.12.2026, then forward days.
   One coin with an episode once in 2 months can never be confirmed by itself — **the trigger is the hypothesis, the coins are its
   repetitions**: ≈ 550 coins give enough episodes in the later part even if each coin has two.
5. Every episode-level claim without 1–4 is written as «эпизод найден задним числом — история, не результат».

### C4. The gate

«Кандидат» = on the later part, at the 4-ms fill: in-episode Σ net $ > 0 on **both fill models**; ≥ 30 episodes on ≥ 10 coins; shift
p < 0,05; Σ > 0 without the best episode and without the best coin; the last 3 months shown apart — Σ ≤ 0 there reads «было, сейчас
нет». Beside it, as numbers and not as conditions: the latency curve (net at 4 / 50 / 250 ms — what a millisecond costs; if only 4 ms
is above zero the row is «кандидат (гонка)» and needs our measured order round-trip before any forward), capacity (Σ $ a month at
2 500 $ from book-walk fills, events a month), the top-1 % share. No calendar-year condition anywhere.
«Не работает» for the idea needs both: every prereg'd cell ≤ 0 on both fill models **and** the race table from the fill not above the
same coin's no-burst moments (no alpha for any exit — else it is «выходы плохие», not «идеи нет»).

## D. Ruling the coordinator can apply at once

**The 4-ms read of `tk979-run2` (reader only, before any line to the owner or the Chronicle):**

1. No price-path mean or median in the owner line. The path table moves to an appendix, zero point = the **fill**; the columns from
   the decision print are headed «недостижимая цена».
2. Every row in the section-A form: wins / stops / small minuses n · $, needed vs actual win rate, top-1 % share as a number, МПП
   (5 min, labelled «не обрезан выходом») with the no-burst МПП and the worst move beside.
3. One latency table on the same events: slip mean / median and net of «take at L» and P at 4 / 50 / 250 ms, per fill model.
4. The cross-year rule (G5) no longer decides «кандидат» / «лид»; S1 (both fill models), S3 (post-hoc), S4, S5 stay. Any positive
   bracket row is «лид» until the event pass.
5. Per coin and per coin × month tables of the two rows (n, Σ $, three money lines), sorted, counts above («coins with Σ > 0: K of N»).
6. Verdict wording: only «taker / limit N ms + this bracket — платит / не платит». **H-368 stays «не решено»** whatever the 4-ms
   bracket rows show: a minus there is a minus of the bracket, a plus is a lead.

**The next run (executor, now, while run2 finishes):**

7. Prereg amendment 3 (critic before the run): rows E1–E4, triggers T0–T3, the episode rule, gate C4, checks C3, the cut date
   30.06.2026, N = 16 cells.
8. Engine: event kernel + МПП until exit / until cancel + race table + causal state columns + event tape; gates on synthetic data
   (a planted episode read back; a planted wall-referenced stop) and truncation; smoke on 3 coins for seconds, GB and tape size.
9. Drop from the pass: approach events (V2 — closed at 250 ms on both fill models), the 30-min hold as a row, extra pivots.
10. Do not stop `tk979-run2`: it costs nothing more and gives the latency curve; the event pass takes the engine slot when it ends.

## Weak points

- The audit numbers come from the 250-ms records (entry already late) and the print fill model; the episode cuts must be repeated at
  the 4-ms fill. Per-signal cuts are not one-position; 5-min outcomes of neighbouring bursts overlap.
- МПП here is «best print within 5 min of the fill», any side of the tape, not cut at the exit.
- Trigger numbers in C1 (1 N, 5 ×, 2 of 3, 15 min) are my settings, one each, chosen before any 4-ms outcome and without a scan.
- The pass time and the tape size are estimates; the 4-ms latency is the owner's convention (В-162), not a measurement.
- One auditor, one sitting; the live critic's S1–S5 and W1–W7 were read, not re-derived.

## Reproduce

`systemd-run --unit=tk979-fable-audit -p MemoryMax=8G -p CPUQuota=100% -p Nice=19 /data/tk592/venv/bin/python
tools/p42/tk979/audit_fable.py` (imports `read.py` from `/data/tk979/code/tools/p42/tk979`, reads `/data/tk979/out`) →
`/data/tk979-fable-audit/a.md`. Identity with the read: n 44 255, +13,0 / +24,8 / +37,3 mean and +5,5 / −8,2 / −17,8 median.
