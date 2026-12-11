# H-368 — validation and restatement by the Fable critic, 2026-12-10

Critic thread `thr_iwjrrab3rk` (Fable 5.2), design only: no prereg, no Chronicle verdict, no new batch. Descriptive cuts of EXISTING
outputs (TK-977 fill files + minute bars); everything that looks good below is **«found on these data»**.

Owner 10.12 (verbatim): «типа совместить уровень + стенку + предикт на проедание с рассчетом на перехай на волатильной монете с плечамми» ·
«пусть фейбл идею разъебет» · entry «до либо в нее, тк как стену разберут ожидается импульс» · target «локального максимума. "локального"
понимай вплоть до локального за последний час. на волатильности даже такие максимумы могут иметь место быть как ускорители. но на самом
деле я не знаю надо всё тестить» · «стоп короткий, резкие выходы. плечо от натра зависит. если больше 1% то наверно не больше 1-2. если
меньше 1% натр то можно 1-3. если больше 2% натр то плечо до 1» · NATR / pivot / wall size: «не знаю».
Owner 10.12 on NATR (TK-975 card): «бля давай в натрах … натрах 30 1м периодов» · «скорость света это больше  равно 1%».

## Answer

1. **Thesis (who pays).** On a very volatile coin the stops and liquidations of shorts and the stop orders of breakout buyers sit just
   behind a visible local high; a big sell wall under it is the last seller. When it is gone these forced buyers hit an empty book and
   pay the impulse to whoever bought from the wall; we carry the risk of a failed break and are paid for it.
2. **Verdict on the idea as worded — «не работает» on the existing data (true − inside what was measured).** Level + wall + the 2-s eat
   forecast, exit within 5 min: the level adds nothing (never-wrong forecast: +9,3 bps gross at the level vs +10,0 away from it), the
   real signal at the level is right in 13 of 100 and earns +0,5 gross = **−6,5 net**; entry «до» (first touch) −2,1 gross.
3. **Where it can still live (not measured, one lead).** NATR(30 × 1 min) ≥ 1 % × wall ≥ 12 500 $ standing 0–100 bps under the 60-min
   high × hold 5 min: the real signal gives +27,9 bps gross [−4,2; +56,2], n 400 on 58 coin-days — the interval covers 0, best of ≈ 500
   cells. The owner's literal picture (wall exactly AT the pivot on such a coin) has **8 events** in the sample — not measured.
4. **Re-stated task**: entry by the FACT of the attack (wall half eaten by prints), not by the forecast; wall ≥ 12 500 $ under a 60-min
   pivot on a coin with NATR(30) ≥ 1 %; target = the pivot and one NATR beyond; stop in NATR units; verdict unleveraged. Run order:
   the no-wall base on ticks first (1 day), then book windows only where the base exists. ETA 3,5–4,5 days.

## 1. Thesis and what it needs

The money can only come from buyers who must buy at any price right after the wall is gone. For the idea to pay four things must hold:

| # | must be true | measured here |
|---|---|---|
| R1 | the move behind an eaten wall is bigger at a pivot than elsewhere | no: +9,3 vs +10,0 (5 min); 30 min +12,2 (verified book) vs +11,0 |
| R2 | it grows after the first 2 s and beats 7 bps of fees + the failed breaks | no on the average wall (flat 2 s → 5 min); grows only in the volatile cell (lead) |
| R3 | it is bigger on a volatile coin | the first jump is (+14,6 vs +8,4 at 2 s) and so is the spread; the continuation — only as the lead of §2.4 |
| R4 | the eat is known in time | forecast right in 13–22 of 100 at these places; its 2-s head start is worth +5 … +15 bps when never wrong |

## 2. Does TK-977 «no continuation» kill the mechanism

TK-977 answered for the average wall. The cut below asks the same of the owner's three conditions. Source: all 7 029 229 E / B / K
entries of `/data/tk977/out/f` (2 436 coin-days, 100 coins, 2025-09 … 2026-11), per signal, no one-position filter, book-walk fills at
4 ms, gross = before fees, 500 $ (2 500 $ where said). Level = max high (min low for a bid wall) of the last 60 closed minutes, set
≥ 5 min ago; «at the level» = entry price from 10 bps before to 5 bps beyond it. K = entry up to 2 s before a wall that IS eaten
(look-ahead, the ceiling of any forecast); E = the real model signal; touch = first frame ≤ 1 tick from the wall, model silent.
Intervals: day-block bootstrap, 95 %. Bars cover 99,6 % of entries; 98,8 % of entry prices lie inside their minute bar.

### 2.1 Never-wrong forecast (K): the wall adds ≈ 10 bps, the level adds nothing

| place · wall left | n (coin-days / 15-min clusters) | 2 s | 1 min | 5 min | 30 min |
|---|---|---|---|---|---|
| at the level · < 2 500 $ | 9 649 (507 / 3 289) | −1,7 | −1,3 | +2,9 [−5,4; +10,6] | +2,1 [−17,2; +23,2] |
| at the level · 12 500–50 000 $ | 360 (139 / 290) | +4,4 | +7,9 | +9,2 [+2,5; +16,6] | +31,6 [+10,8; +61,5] |
| at the level · ≥ 50 000 $ | 77 (42 / 56) | +5,5 | +4,9 | +9,7 [+0,9; +26,5] | +20,1 [+4,5; +46,2] |
| at the level · ≥ 12 500 $, 30 min of verified book | 230 (109 / 186) | +3,7 | +6,1 | +8,2 [+2,9; +14,6] | +12,2 [+2,3; +22,3] |
| away from the level · < 2 500 $ | 2 401 693 | −0,6 | −0,7 | −0,6 [−1,7; +0,3] | −1,7 [−4,2; +0,4] |
| away from the level · 12 500–50 000 $ | 28 152 (1 281 / 11 098) | +9,5 | +8,9 | +10,0 [+7,4; +12,8] | +11,0 [+3,8; +19,0] |
| away from the level · ≥ 50 000 $ | 5 023 (556 / 2 710) | +11,6 | +11,0 | +14,9 [+8,7; +20,3] | +21,1 [+7,1; +34,2] |

- At the level the first jump is smaller (+4,4 vs +9,5) and the 5-min result is the same. The 30-min +31,6 rests on entries without
  verified book ahead; on the verified ones it is +12,2 — the same as away from the level.
- At 2 500 $ the at-level row is +2,9 → +7,5 [+2,2; +12,9] (5 min): after 7 bps of fees ≈ 0 with a forecast that is never wrong.
- Pivot type (5 min, walls ≥ 12 500 $): 60-min +9,3 [+3,9; +15,0] (n 437) · 4-hour +4,9 [−3,4; +12,8] (251) · 24-hour +1,2
  [−16,9; +19,9] (112). A bigger pivot is not better.
- After the eat at the level (n 437): of 100, 25 are above +20 bps after 5 min, 11 below −20, median +4,2. Minute bars, next 15 min:
  median best move +17 bps, median worst move **−30 bps** — a stop shorter than 30 bps is hit in about half of the trades.
- 2025-09 and 2025-10 hold 271 of the 437 at-level entries.

### 2.2 The real signal (E) at the level, walls ≥ 12 500 $

| cut | n (coin-days / clusters) | of 100 eaten in 2 s | 2 s | 1 min | 5 min | 30 min | net 5 min, taker + taker | taker + maker exit |
|---|---|---|---|---|---|---|---|---|
| all | 738 (118 / 450) | 13 | −1,5 | −2,6 | +0,5 [−5,5; +6,6] | +10,1 [−2,2; +22,8] | −6,5 | −4,4 |
| eaten within 2 s (hindsight) | 95 | 100 | +2,6 | +6,8 | +13,4 [+3,6; +26,3] | +13,9 [−3,4; +36,7] | +6,4 | +8,5 |
| not eaten | 643 | 0 | −2,1 | −4,0 | −1,4 [−7,9; +5,1] | +9,5 [−2,1; +22,3] | −8,4 | −6,3 |

Same picture at the 4-hour and 24-hour pivots (+0,5 [−9,0; +11,4], +6,5 [−11,2; +38,6]).

### 2.3 Entry «до»: the first touch of a wall at the level

> **Correction 11.12.2026 (coordinator ruling on `docs/research/reviews/tk988-critic-2026-12-11.md` Review 4 (critic branch 2906232a2, TK-988)).** The row «first touch, with the eaters, under the level» (58, −32,9 bps) and the «до» row of the verdict table (true −, «approximate fills (bounce trade mirrored …)») are **void**: the 58 stored touches are bounce entries (bid wall + long / ask wall + short), the wall sits on the far side from the level. The same note applies to the lead **+27,9 bps (E, under the level, n 400)**: of the 431 stored E rows with the same filters and ZL ≥ 12 500 $ (TK-988 table) 370 have a wall younger than 10 s and 194 younger than 1 s; **1** is a moment of the owner entry (a wall standing ≥ 10 s, entry before / into it). The lead is not evidence for the owner entry. Text below is left as written.

| wall left | touches | of 100 eaten within 2 s / 1 min / 5 min / 30 min | pulled within 5 min | trade with the eaters, 5 min (approx.: −bounce − 2 spreads) |
|---|---|---|---|---|
| < 2 500 $ | 17 580 | 5 / 16 / 17 / 18 | 75 | +3,3 [+1,8; +5,0] |
| 12 500–50 000 $ | 160 | 6 / 29 / 34 / 37 | 44 | −2,1 [−10,7; +6,1] |
| ≥ 50 000 $ | 31 | 3 / 16 / 29 / 29 | 58 | −21,3 [−47,6; +4,3] |

Of 100 big walls met at a pivot 34 are eaten within 5 min and 44 are pulled. Buying before the attack does not pay before fees.

### 2.4 The volatile coin — the owner's NATR (30 × 1 min), walls ≥ 12 500 $

NATR(30) at the entry: mean true range of the 30 closed 1-min bars / close, %. ≥ 1 % is ≈ 1 % of all coin-minutes (TK-975 card).
«under the level» = entry from 100 bps before the 60-min extreme to 5 bps beyond it (extreme ≥ 5 min old).

| NATR(30) ≥ 1 % | n (coin-days / clusters / coins) | 2 s | 1 min | 5 min | 30 min |
|---|---|---|---|---|---|
| K (look-ahead), under the level | 383 (62 / 171 / 33) | +14,9 | +23,5 | +36,2 [+4,5; +69,2] | +77,8 [−31,7; +205,3] |
| K, far from the level (> 100 bps) | 5 892 (173 / 1 234 / 66) | +14,6 | +13,3 | +14,0 [+4,5; +23,5] | +20,8 [−7,1; +52,1] |
| **E (real signal), under the level** | 400 (58 / 166 / 34) | −6,9 | +4,5 | **+27,9 [−4,2; +56,2]** | +101,7 [−18,4; +233,8] |
| E, far from the level | 5 679 (144 / 1 008 / 61) | −9,4 | −11,4 | −15,7 [−25,7; −6,4] | −8,9 [−42,9; +25,5] |
| first touch, with the eaters, under the level | 58 (33 / 46 / 24) | −2,1 | −4,2 | −32,9 [−79,8; +5,9] | −95,9 [−198,8; −7,1] |

- E under the level: of 100 signals 22 eaten within 2 s. Longs +13,8 [−43,4; +65,0] (200), shorts +42,0 [+1,8; +78,2] (200); 2025 +21,2
  [−30,6; +62,7], 2026 +35,9 [−8,8; +79,4]; without the top 3 coins +23,5 [−30,2; +73,2]; at 2 500 $ +22,2 [−10,1; +50,6]. Net at 5 min
  ≈ +21 (taker + taker). Nothing in the first minute: the money, if real, comes between 1 and 5 min.
- Against it: the interval covers 0 in every split; the touch row has the opposite sign; one of ≈ 500 cells looked at here (≈ 25
  «significant» ones are expected by chance); 58 coin-days.
- Exactly AT the pivot with NATR(30) ≥ 1 % and a wall ≥ 12 500 $: **8 K entries on 5 coin-days — not measured.** NATR 0,45–1 %, at the
  pivot: K +67,2 [+33,8; +102,7] on 33 entries (27 clusters, look-ahead).
- NATR(30) ≥ 0,45 %, under the level: K +14,8 [+5,9; +23,6] (2 307) = far from the level +13,2; E +2,0 [−11,9; +16,6] (2 243); touch
  −4,9 [−13,2; +2,6] (598). The lead exists only from 1 % up.
- 5-min NATR(14) ≥ 1 % (a wider «volatile»): K under the level +14,2 [+6,0; +22,9] (2 484) = far +13,5; E +0,3 [−11,3; +13,5]. Nothing.
  There, wall size as a multiple (≥ 10 × normal) instead of $: K +1,9 [−4,6; +8,6] — worse, dropped.
- Volatile coins and big walls hardly meet: walls ≥ 12 500 $ are 2,8 % of the eaten walls at NATR(30) < 0,45 % and 0,7–0,9 % above it.
- «Перехай» of the 60-min extreme from 10–100 bps under it (all NATR, bars): after an eaten wall of 12 500–50 000 $ the extreme is
  reached within 15 / 60 min in 39 / 60 of 100; after a mere touch of such a wall in 28 / 51.

### 2.5 Verdict by claim (4 cells)

| claim | cell | what it rests on / what was attacked |
|---|---|---|
| «стену разберут → импульс» within 5 min, average wall | true − (TK-977) | holds at the level, at 3 pivot sizes, both wall sizes |
| the level makes it stronger | true − up to 30 min | not tested: pivots with ≥ 2 touches (detector levels), holds > 30 min |
| the eat forecast as the entry trigger | true − | 13–22 right of 100; never-wrong ceiling ≈ fees at 2 500 $ |
| entry «до» (first touch) | true − | approximate fills (bounce trade mirrored, two spreads charged) |
| volatile coin (NATR(30) ≥ 1 %) + wall under the local high | **not decided — lead** | +27,9 [−4,2; +56,2]; chance not excluded |
| wall exactly at the pivot on a volatile coin (the owner's picture) | **not measured** | 8 events in 2 436 random coin-days |
| short stop | against the data | median worst move −30 bps in 15 min; TK-975: every tighter stop was worse |

## 3. Re-stated task

| element | restated | reason |
|---|---|---|
| universe | coin-minutes with NATR(30 × 1 min) ≥ 1 %; rows < 0,45 / 0,45–1 / 1–2 / > 2 % beside | the owner's own measure and his «≥ 1 %»; the lead exists only from 1 % |
| level | extreme of the last 60 closed minutes, set ≥ 5 min ago; 4-hour and 24-hour as two fixed rows | «вплоть до локального за последний час»; bigger pivots were not better |
| place | wall on the break side from 100 bps before the level to 5 bps beyond; «exactly at the level» (± 10 bps) as its own row | the target is then the «перехай»; the exact-level cell is the owner's picture and is unmeasured |
| wall | ≥ 12 500 $ left at the decision and ≥ 5 × the position; ≥ 50 000 $ as a row | TK-977; the wall is our fill and the mark of a real seller; multiples of normal measured worse |
| entry | FACT: the wall lost ≥ 50 % of its size to prints within the last 10 s (cancels do not count) → taker buy, 250 ms; the model fire (E) as a row beside | forecast right 13–22 of 100; the first 2 s are not where the money is (−6,9 → +27,9 between 2 s and 5 min) |
| target | maker take at the level + 1 × NATR(30); time exit 5 min; row «take at the level» | the lead is a 1–5-min move; at NATR ≥ 1 % the level is under one minute's range away |
| stop | 0,5 × NATR(30) by market — the owner's «короткий»; rows 1 × NATR and «time only» | NATR units keep the noise tolerance equal across coins; a short stop is the weakest part (§2.1) — it is tested, not assumed |
| «резкий выход» | row: price back under the wall's price after 60 s → out | measured against «time only», because the lead pays after the first minute |
| leverage | the owner's ladder: NATR < 1 % ≤ 3, 1–2 % ≤ 2, > 2 % ≤ 1 — a table after the verdict, not a variant | with a 0,5-NATR stop it equalises one stop at ≈ 0,9–1,5 % of the account; the position is capped by the wall, so leverage frees margin and adds no $ |

Variants, best first (search mode; 3 runs, not a grid):

1. **V1 — eaten big wall under the local high of a coin at «скорость света».** The row of the table above. The only cell with a
   positive real-signal estimate. Killed if on fresh windows the net is ≤ 0, or the interval covers 0, or it is not above V2, or it
   dies without the top 3 coins / days, or longs and shorts disagree in sign.
2. **V2 — the same moments without the wall** (price comes within 100 bps of the 60-min pivot, NATR(30) ≥ 1 %, taker entry, the same
   exits). The base V1 must beat (TK-968: the book did not beat the simple rule); if V2 alone pays it is the cheaper rule. Runs first.
3. **V3 — wall exactly at the pivot** (± 10 bps), same coin filter: the owner's literal picture, a row of the V1 pass. Killed if
   < 100 events in 16 months on the 100 coins or not above V1.

Closed without a run: the 2-s forecast as the trigger within 5 min at any place; entry at the first touch; wall size in multiples of
normal; NATR(30) < 1 % as the main cell; a bigger pivot as a lever.

Reading (binding for the prereg): «из 100 сигналов: N до цели, N стоп, N мелкий минус» with the base rate of V2 beside, never AUC;
net at Bybit VIP 3 (taker 3,5 in, maker 1,4 take, taker 3,5 stop / time); stops n · $ and small minuses n · $ as separate lines, per
year AND month; max days to a new high, win rate, Sharpe, max stops / minuses in a row, R:R; fresh windows only (the 58 coin-days of
the lead are excluded). Goal (В-268) ≥ 3 % a month unleveraged: the position is wall-bound at 2 500 $, so the account that earns 3 % is
N × net bps × 2 500 $ / 300; e.g. 200 trades a month × +10 bps net = 500 $ = 3 % of 16 700 $.

## 4. Data and time

| what | state |
|---|---|
| minute bars `/data/bars/m42`, 639 coins, to 24.11.2026 | exist; level, NATR, event list |
| ticks `/data/p42-tk599/tick-store` (from 28.06.2025) | exist; V2 needs nothing else |
| TK-956 stores `box:alpha/tk956/store` (2 971 random coin-days, 100 coins) + TK-977 fills | exist and are used up here: 58 coin-days hold the lead, 5 the exact-level cell |
| CHFT L2 (from 28.06.2025) | to download: the hours with NATR(30) ≥ 1 % on the 100 wall coins |
| srv disk | 13 GB free (97 %) — the windows go straight to the Storage Box |

Sizing (minute bars, no outcome read; `count.py`): approaches within 10 bps of a 60-min pivot at NATR(30) ≥ 1 % — ≈ 380 a month on the
100 wall coins, ≈ 2 300 on all 639 coins (4-hour ≈ 200 / 1 190; 24-hour ≈ 110 / 660). Eaten walls ≥ 12 500 $ under the level at
NATR(30) ≥ 1 %: 171 clusters on 2 436 coin-days ≈ 200 a month on the 100 coins.

| step | time |
|---|---|
| prereg (V2, then V1 + V3) + critic | 0,5 day |
| V2 on ticks, all coins, from 28.06.2025 (TK-975 event engine, new level / NATR) | 0,5–1 day |
| CHFT windows: ≈ 12 000 coin-hours (≈ 3 × TK-955), ≈ 25 GB stored on the box | 1,5–2 days |
| wall pass + fills (TK-956 `walls.py`, TK-977 `book_q.py`, the fact trigger added) + identity gate | 0,5 day |
| one read + critic | 0,5 day |

V2 answers after day 1; if V2 and the lead both fail there, the book download is not started.

## Weak points

- One critic, one evening, ≈ 500 cells; no prereg. The lead's interval covers 0.
- Per signal, clustered in time (clusters given); 2025-09 / 10 dominate the at-level rows.
- Fixed holds only: no bracket was simulated; the stop statement rests on minute bars after the entry minute.
- The «with the eaters» touch trade is the mirrored bounce fill minus two entry spreads, 500 $ only.
- Level = rolling extreme, not a pivot with touches; the wall is the K = 3 episode of TK-956.

## Reproduce

`tools/p42/h368/desc.py ext /data/tk977/out /data/h368` → `desc.py rep /data/h368` (5-min NATR) and
`NCOL=natr1 NEDGES=0.45,1,2 HV=1.0 desc.py rep` (the owner's NATR; `HV=0.45` for the wider cell); `count.py` for the sizing.
srv `/data/h368/`: `rep.md`, `rep-n1.md`, `rep-n1b.md`, `count.log`, `x/<sym>.npz`; units `h368-desc-*`, `h368-count*`
(≤ 3 cores, MemoryMax ≤ 8G, peak 2,5 GB, finished).
