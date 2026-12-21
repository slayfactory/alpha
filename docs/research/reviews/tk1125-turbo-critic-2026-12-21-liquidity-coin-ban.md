# TK-1125: the liquidity bar as a coin-level ban, known before the entry (turbo-critic, design v2, 21.12.2026)

Owner words (21.12.2026, rejecting the fill cap of design v1 as the answer): «ненене. есть монеты в которые в целом нелльзхя заливаться потому что есть риски огромных проскальзываний и неоткрытий и незакрытий по тем ценам по которым нам надо» · «просто ну потому что там мало крутится» · earlier: «пусть супер критик перепридумает порог по ликвидности чтобы у нас не было такой ебанутой статистики и невозможной как по аке и лин» · «вот такие монеты мы не торгуем LYNUSDT посмотри они не двигаются там буквально не будет косаря или двух косарей объёма».

Object: a design; no engine run. Design v1 (`tk1125-turbo-critic-2026-12-21-liquidity-bar.md`, e0bc628de) made a per-lot fill cap primary and rejected the coin bar. The owner's object is the COIN; this record designs the coin ban and keeps the fill cap as a second layer. v1 also judged the coin bar on a same-day pooled statistic — not ex-ante; every number here reads only complete UTC days before the entry day.

Data (measured): the 17 657 lots of the four MACD books (`off` 4 006, `stop` 3 797, `c2` 4 935, `c4` 4 919; 100 coins; lot 500 $; Oct 1 – Dec 18 2026) from `/data/tk1125/fill-realism/out/lots.tsv` (pre-fix; `t3/tk1125-fill-realism-fix` @ 89859eb76 changes code only — its per-lot `liquidity-lots.tsv` is not produced yet, and its prior-day column is a day mean, not a median); the minute store `/data/bars/m42` (1-min quote volume per coin, every UTC day; 0 lots without 7 prior days). «Unfillable» = a lot whose maker fills are over 100 % of the matching $ in the fill second (v1): 557 `stop` lots, +6 914 $ of the book's +9 800 $. My count: one Python pass on srv (`/data/tk1125/liq-coin-ban/code/coin_ban.py`, tables in `/data/tk1125/liq-coin-ban/out/`, not in git; a critic's count, not repo code; wall 93 s + 137 s).

**Verdict: the coin ban is buildable from his own number; build it as P below and show the book with and without it. It is a risk rule on his word, not a detector of paper money — the tables cannot confirm it and cannot refute it (§ 4).**

Recommendation: **P = a coin is not traded on UTC day D when the median $ traded per minute over the 7 complete UTC days before D is under 2 000 $; recomputed once a day at 00:00 UTC. S1 = the same at 1 000 $. S2 = P, but the ban is lifted when yesterday's median minute was 2 000 $ or more.** The fill cap of v1 stays as the second layer over the kept lots.

Scope vs owner words: in scope — a coin-level ban by how little trades there, known before the entry, with its cost. «косарь или два» is his number; the unit (per minute, the median minute, 7 days) is ours — the one unit under which his sentence is literally true for the LYN he looked at (December: median minute 634 $ over 7 days, 1 013 $ the day before; 62 % of its minutes under 1 000 $, 78 % under 2 000 $). Out of scope, not done: any run, any retune, the lot size.
Speed first: n/a — no engine run. For the executor: the ban is one `bool` per coin and UTC day, computed once before the walk from the minute store (100 coins × 86 days, < 1 s); nothing on the event path.
False positive: P removes 1 637 `stop` lots, 1 359 of them (83 %) fillable in the fill second, net +924 $; 867 of the 1 637 are in coins whose median minute the day before was 2 000 $ or more (484 at 20 000 $ or more) — busy coins banned for a quiet week behind them.
False negative: 279 of the 557 unfillable `stop` lots stay (+3 258 $); AKEUSDT 0 of 181 lots (its 7-day median minute is 12.7 – 84.3 k$); LYNUSDT October 0 of 27 and November 0 of 24 (5.0 k$ and 7.4 k$).
Drop basis: 3 conditions (P, S1, S2), 3 checked as detectors on the owner-named coins (LYN December caught, LYN October / November and AKE not), 0 only label — P removes only in a book shown beside the unbanned one (§ 6).

## 1. Why coins like this are in the book at all — the hole in the bar we already have

The watchlist already has a turnover floor: `wickfit::VOL_MIN` = 1 M$ over the trailing 24 h (`src/wickfit/watch.rs`, `rank_table`), then the top 20 by 3-h NATR (`wickentry::grid::MAIN_SELECTOR`). 1 M$ a day is a MEAN of 694 $ per minute, and the burst that makes the coin volatile is itself what lifts the sum over the floor. So the floor admits exactly the owner's coin: dead most of the day, one hour of trading.

Measured on the minute store: of the coins with 1 M$ or more on the previous day, **254 – 297 of 386 – 482 (55 – 66 %) have a 7-day median minute under 2 000 $** (1.10 / 1.11 / 1.12 / 18.12.2026: 297 of 482, 213 of 395, 266 of 409, 254 of 386); under 1 000 $: 148 – 215. The book's own coins: the median `stop` lot of FLUID, TA, JELLYJELLY, XNY, TOWNS, IOTX, AIOT, TAKE sits in a coin with a 7-day median minute of 130 – 300 $.

A median cannot be lifted by a burst: that is the whole design. A coin has to trade in most of its minutes to pass.

## 2. Candidates (all ex-ante: complete UTC days before the entry day)

`stop` is the owner's layer (3 797 lots, +9 800 $; Oct 1 587 / +3 953, Nov 1 365 / +2 738, Dec 845 / +3 110). «Coins» = coins with a removed lot (of 100) / of them with every lot removed. LYN = `stop` lots removed of 27 / 24 / 57 in Oct / Nov / Dec; AKE of 18 / 163.

| # | a coin is banned for the day when | coins | `stop` lots removed, net $ | by month, lots | by month, net $ | LYN Oct / Nov / Dec | AKE | unfillable covered (of 557) | verdict |
|---|---|---|---|---|---|---|---|---|---|
| **P** | median minute of the 7 prior days < 2 000 $ | 79 / 55 | 1 637, +4 580 | 831 / 301 / 505 | +1 461 / +492 / +2 627 | 0 / 0 / 57 | 0 / 0 | 278 | **primary** |
| **S1** | the same < 1 000 $ | 66 / 45 | 1 133, +3 361 | 585 / 166 / 382 | +935 / +295 / +2 131 | 0 / 0 / 53 | 0 / 0 | 224 | sensitivity |
| **S2** | P and the previous day's median minute < 2 000 $ | 61 / — | 770, +3 597 | 310 / 167 / 293 | +930 / +510 / +2 157 | 0 / 0 / 39 | 0 / 0 | 149 | sensitivity |
| A1 | median minute of the previous day < 2 000 $ | 68 / 27 | 860, +3 782 | 335 / 211 / 314 | +1 073 / +612 / +2 097 | 0 / 0 / 39 | 0 / 0 | 162 | rejected: the list flips 8 times per coin (median; max 24) |
| A30 | median minute of the 30 prior days < 2 000 $ | 89 / 67 | 2 094, +6 345 | 1 035 / 446 / 613 | +2 156 / +1 086 / +3 103 | 27 / 0 / 57 | 0 / 0 | 344 | rejected: 55 % of the lots; bans a coin for a month after it woke up |
| A5k | 7 days < 5 000 $ (the lot = 10 % of the typical minute) | 90 / 62 | 2 210, +6 081 | 1 004 / 582 / 624 | +2 430 / +1 017 / +2 635 | 12 / 0 / 57 | 0 / 0 | 346 | rejected: 58 % of the lots, the number is ours |
| A20k | 7 days < 20 000 $ — the lowest level that takes LYN in every month | 98 / 82 | 2 666, +7 241 | 1 168 / 780 / 718 | +3 165 / +1 527 / +2 549 | 27 / 24 / 57 | 8 / 13 | 438 | rejected: 98 of 100 coins |
| A36k | 7 days < 36 000 $ — reaches a third of AKE | 99 / 86 | 2 892, +7 711 | 1 249 / 918 / 725 | +3 335 / +1 810 / +2 565 | 27 / 24 / 57 | 18 / 61 | 457 | rejected: 99 of 100 coins |
| B | the quiet minute: p10 minute of the 7 prior days < 250 $ | 76 / 54 | 1 513, +4 362 | 712 / 332 / 469 | +1 199 / +651 / +2 512 | 12 / 0 / 57 | 0 / 0 | 274 | rejected: the same coins as P (76 vs 79), a level with no word of his behind it |
| C | minutes with no print ≥ 0.5 % of the 7 prior days | 37 / 29 | 625, +1 602 | 275 / 168 / 182 | −298 / +351 / +1 550 | 0 / 0 / 22 | 0 / 0 | 107 | rejected: misses 35 of LYN's 57 December lots; at ≥ 1 % misses LYN whole |
| D | our lot as % of the typical minute | — | — | — | — | — | — | — | the same measure as P: 500 $ ≥ 25 % of the median minute ⇔ median < 2 000 $; the full 7-rung ladder (3 500 $) ≥ 100 % ⇔ median < 3 500 $ |
| E | tick ≥ 5 bps of price (previous day; the least possible spread) | 27 / 12 | 437, +1 738 | 87 / 216 / 134 | +202 / +654 / +882 | 0 / 9 / 54 | 0 / 39 | 110 | label column: narrow, catches AKE in November (tick 3.8 bps median, 39 lots at ≥ 5) — but it is «slippage», not «мало крутится» |
| E10 | tick ≥ 10 bps | 8 / 2 | 108, +1 029 | 28 / 32 / 48 | −66 / +181 / +914 | 0 / 0 / 40 | 0 / 0 | 46 | label column |

The other three books, P / S1 / S2 (lots removed, net $; by month lots; by month net $):

| book (lots, net $) | P | S1 | S2 |
|---|---|---|---|
| `off` (4 006, +15 338) | 1 734, +6 718; 873 / 316 / 545; +1 764 / +2 452 / +2 502 | 1 206, +4 658; 614 / 177 / 415; +610 / +1 748 / +2 301 | 816, +5 814; 323 / 180 / 313; +2 103 / +1 373 / +2 338 |
| `c2` (4 935, +5 964) | 2 147, +2 984; 1 130 / 376 / 641; +715 / +464 / +1 805 | 1 537, +1 289; 821 / 219 / 497; −151 / +223 / +1 217 | 968, +2 025; 399 / 212 / 357; +470 / +266 / +1 289 |
| `c4` (4 919, +5 608) | 2 135, +2 601; 1 124 / 371 / 640; +913 / +230 / +1 458 | 1 524, +900; 817 / 215 / 492; −113 / +84 / +928 | 959, +1 520; 392 / 209 / 358; +339 / +128 / +1 054 |

The kept `stop` book under P: 2 160 lots, +5 220 $ — Oct 756 / +2 492, Nov 1 064 / +2 245, Dec 340 / +483.

Coins removed by P (79; `stop` lots removed / all): 1000000BOB 1/1, 1000RATS 36/36, 4 3/3, ACE 23/27, AGT 121/317, AIN 123/348, AIOT 21/47, ARC 22/22, ARPA 4/4, AT 56/56, AVAAI 48/48, BEL 1/1, BLESS 33/56, BR 23/83, BTR 25/25, BULLA 31/189, CLO 32/32, C 3/3, CVC 2/2, EDEN 12/31, EPIC 7/7, ESPORTS 20/33, EVAA 14/171, FLOCK 3/3, FLUID 5/5, FOLKS 14/14, G 4/4, HAEDAL 1/1, HANA 4/4, HMSTR 2/2, IDOL 40/165, INIT 13/34, IOTX 24/24, IRYS 47/56, JELLYJELLY 14/14, KOMA 10/10, LIGHT 13/13, LUMIA 43/43, LYN 57/108, MMT 24/24, MOVE 2/2, MOVR 5/15, M 2/2, MYX 2/2, NAORIS 30/30, ONE 4/4, ON 7/36, PARTI 29/104, PIPPIN 26/26, PLAY 9/9, PORTAL 72/87, POWER 49/135, PROMPT 4/4, PTB 45/45, PUMPBTC 23/23, SAHARA 5/5, SHELL 4/8, SIREN 48/48, SKYAI 1/53, SOLV 1/1, SWARMS 16/16, SYN 14/14, TAG 24/24, TAIKO 10/10, TAKE 60/63, TA 24/26, THE 4/5, TLM 3/3, TOWNS 12/12, TRUTH 34/34, TST 2/2, VELVET 9/9, VTHO 5/5, XAN 33/33, XNY 15/15, XPIN 4/4, YB 3/3, ZEREBRO 12/12, ZIL 6/6. Never touched (21): ACT, AKE, APR, ARIA, BEAT, BLUR, CYBER, ERA, FHE, GTC, HEI, HOT, ICNT, JCT, NIL, PROM, Q, RIVER, SOPH, UAI, WLFI.

## 3. LYN and AKE, plainly

- **LYN December: caught whole** by P (57 of 57 `stop` lots, +954 $, 48 of them unfillable; `off` 58, `c2` / `c4` 61). The 7-day median minute at its December lots: 548 – 1 177 $.
- **LYN October and November: not caught, and no honest coin bar catches them.** At its October lots the 7-day median minute was 3.3 – 5.7 k$, in November 5.2 – 19.2 k$ — above most of this book (79 of the 100 coins have a `stop` lot on a day under 2 000 $). To take LYN in every month the level must be 20 000 $: 98 of 100 coins, 70 % of the `stop` lots. His word for LYN describes the December coin (price 0.021 → 0.0004 on 9 – 17.12); «caught in every month» was our requirement in В-352, not his.
- **AKE is not a thin coin on any trailing measure.** 7-day median minute 26.4 k$ (October lots) and 55.3 k$ (November), never under 12.7 k$; no minute without a print over the 7 days (median of its lots). Reaching a third of its lots takes the 36 000 $ level: 99 of 100 coins. What AKE has is a coarse tick in November (3.8 bps median, 39 of 163 lots at ≥ 5 bps) and 16 lots over the fill cap (v1 § 2). Against his «ake такая же»: by turnover it is one of the 21 coins P never touches.

## 4. What the ban does and does not do — the count that decides

| `stop` | lots | net $ | unfillable lots (share) | their net $ | fillable lots | their net $ | $ per fillable lot |
|---|---|---|---|---|---|---|---|
| removed by P | 1 637 | +4 580 | 278 (17.0 %) | +3 656 | 1 359 | +924 | 0.68 |
| kept | 2 160 | +5 220 | 279 (12.9 %) | +3 258 | 1 881 | +1 962 | 1.04 |
| removed by S1 | 1 133 | +3 361 | 224 (19.8 %) | +3 200 | 909 | +162 | 0.18 |
| removed by S2 | 770 | +3 597 | 149 (19.4 %) | +2 501 | 621 | +1 096 | 1.77 |
| P, busy yesterday (≥ 2 000 $) | 867 | +983 | 129 (14.9 %) | +1 155 | 738 | −172 | −0.23 |

- The ban takes half of the unfillable lots (278 of 557) and half of their money (+3 656 of +6 914 $) for 43 % of the lots: thin coins hold slightly more paper (17.0 % against 12.9 %), not most of it. By month the fillable $ per lot of the removed against the kept: Oct −0.20 / 2.19, Nov 0.72 / 0.40, Dec 2.22 / 0.38 — no stable sign.
- So the tables do not say «thin coins lose» and do not say «thin coins earn». They cannot: the risk he names — slippage of a taker exit, an order that is not reached, a stop that trades through — is not in the fill model (taker exits fill at a print, resting depth is unknown). The basis of the ban is his judgment of that risk, and the cost is what this table shows: on paper P gives up +4 580 $ of +9 800 $ in `stop` (47 %), of which +924 $ in lots the fill second could have filled.
- Good coins it costs (fillable net of the removed lots): AIN 123 of 348 lots +426 $, AVAAI 48 of 48 +352 $, TAG 24 of 24 +280 $, POWER 49 of 135 +242 $, PORTAL 72 of 87 +230 $, EDEN 12 of 31 +198 $, AT 56 of 56 +126 $, TAKE 60 of 63 +120 $, BLESS 33 of 56 +115 $, TAIKO 10 of 10 +113 $. In all 33 coins with a positive fillable net, +2 997 $; 46 coins at or under zero, −2 073 $ (IRYS −266 $, 1000RATS −186 $, SIREN −158 $, PARTI −128 $, TRUTH −125 $).
- **The caveat that changes the decision:** 867 of P's 1 637 lots (53 %) are in coins whose typical minute the day before was 2 000 $ or more — 484 of them at 20 000 $ or more (IRYS, IDOL, SHELL, CLO: a week at 300 – 400 $ per minute, then 40 – 200 k$). Whether «в целом нельзя» means the coin's week (P) or lets a coin in once it trades (S2: 770 lots) is the owner's choice; the thin-yesterday part holds the higher share of unfillable lots (19.4 % against 14.9 %).
- List stability (79 days, the 97 coins with a banned day under P): 2 changes of state per coin (median), 8 at most; 14 coins banned on every day. One day: 8 changes (median), 24 at most.

## 5. The rule in full

- **Measure.** For coin `c` and UTC day `D`: `m7(c, D)` = the median of the 1-minute quote volume ($) over the 10 080 minutes of days `D − 7 … D − 1` from the minute store (a minute without a print counts as 0 $). Fewer than 7 complete days in the store (a new listing) → banned (0 lots of these books).
- **Ban.** `c` is banned on day `D` when `m7(c, D) < 2 000 $` (S1: 1 000 $; S2: and `m1(c, D) < 2 000 $`). The list is fixed at 00:00 UTC for the whole day; no hysteresis.
- **Effect.** No rung of a banned coin is armed on that day. A position opened before the ban exits by its own rules; nothing is force-closed.
- **No look-ahead.** Only complete UTC days before `D`. Forbidden: the entry day itself, any window around the entry or the exit, a statistic pooled over the coin's trade days (v1's C1 / C2 were that).
- **Second layer.** The fill cap of v1 (§ 4 there) over the kept lots: 279 unfillable `stop` lots stay after P.

## 6. Drop basis (В-350)

| condition | whose notion | formula, units in words | checked as a detector of that notion | removes |
|---|---|---|---|---|
| P | the owner's: «есть монеты в которые в целом нелльзхя заливаться потому что есть риски огромных проскальзываний и неоткрытий и незакрытий по тем ценам по которым нам надо», «просто ну потому что там мало крутится»; the number is his: «буквально не будет косаря или двух косарей объёма» (2 000 $); the unit — per minute, the median minute, the 7 days before — is ours | the median $ traded per minute over the 7 complete UTC days before the entry day is under 2 000 $ → the coin is not traded that day | his named coins: LYN December 57 of 57 lots caught (median minute 548 – 1 177 $); LYN October 0 of 27, November 0 of 24 (3.3 – 19.2 k$); AKE 0 of 181 (12.7 – 84.3 k$). Others caught: 78 coins | `stop` 1 637 lots, +4 580 $ (Oct 831 / +1 461, Nov 301 / +492, Dec 505 / +2 627); `off` 1 734, +6 718; `c2` 2 147, +2 984; `c4` 2 135, +2 601 |
| S1 | the same; his lower number «косарь» (1 000 $) | the same at 1 000 $ | LYN December 53 of 57, October / November 0; AKE 0; others 65 coins | `stop` 1 133, +3 361; `off` 1 206, +4 658; `c2` 1 537, +1 289; `c4` 1 524, +900 |
| S2 | the same; «в целом» read as «also yesterday» — ours | P and the median minute of the previous UTC day under 2 000 $ | LYN December 39 of 57, October / November 0; AKE 0; others 60 coins | `stop` 770, +3 597; `off` 816, +5 814; `c2` 968, +2 025; `c4` 959, +1 520 |

The unit is the part that is ours. It was chosen as the one reading under which his sentence is true of the coin he pointed at, not by any net; the owner confirms or replaces it when he sees the two books.

## 7. The Rust change (one executor; base master + `t3/tk1125-fill-realism-fix` when it lands)

1. New `src/wickentry/coinban.rs`: `struct CoinBan { days: usize, min_usd: f64, wake_usd: f64 }` (`min_usd` 0 = off; `wake_usd` 0 = no S2 exemption); `fn median_usd(q: &[f64], day: usize, days: usize) -> f64` over the minute column of `wickfit::bars::read_minutes` (NaN when a day is missing); `fn ban_days(q, span, &CoinBan) -> Vec<bool>` — one flag per UTC day of the span.
2. `src/wickwin/ctx.rs` (writes `rank.tsv`): write `ban.tsv` beside it (`sym <tab> one 0 / 1 per UTC day`) and `ban-med.tsv` (the measure itself, for the label column); `src/wickentry/io.rs`: read it into the context (`ban: Vec<bool>`, absent file = no ban).
3. `src/wickentry/grid.rs`, `sel_mask`: a second is armed only when `!ban[(us).div_euclid(86_400_000) − day0]` — beside the rank test, computed before the walk (time from the grid second, no wall clock, nothing on the event path). This is the **mask mode**: the rank table is untouched, so the result is a pure removal.
4. **Watchlist mode** (second flag, `--coin-ban-rank`): `src/wickfit/watch.rs`, `rank_table` — eligibility becomes `q24 >= VOL_MIN && !ban`, so the top 20 refills with the next coins. This is what trading would do; it creates lots the tables here do not hold.
5. `src/wickentry/fillreal.rs`, `liquidity_tsv` (fix branch): add `med7_usd_per_min` and `med1_usd_per_min` from `coinban::median_usd` next to `prior_day_usd_per_min`, so the label and the ban share one function.
6. `drops.rs`: counters `coin_ban_days`, `coin_ban_seconds` (armed seconds refused), lots and net with and without per book and month; CLI `--coin-ban-min <usd> --coin-ban-days <n> --coin-ban-wake <usd>` on `alpha-wickentry retune`, default off.
7. Tests (`coinban_tests.rs`): ban off → today's books bit for bit; a day's flag reads no minute of that day (a change of day `D`'s minutes leaves `ban[D]` unchanged); LYNUSDT 17.12.2026 banned, AKEUSDT never; a coin with fewer than 7 days banned. **Gate of the mask mode: the lots of the banned coin-days of the unbanned dump are exactly the lots missing — `stop` 1 637, `off` 1 734, `c2` 2 147, `c4` 2 135 at P; every difference in the kept lots is printed as its own row.**

## 8. Reading rule, written before any run

- Every book is shown as four rows: unbanned, P, S1, S2 — the banned book never alone. No setting is re-tuned on a banned book in the same pass.
- The ban is not read by its net: «it removed profit» is not a reason against it and «it removed a loss» is not a proof for it. It is read by what it is for: per book the share of maker lots over 100 % (`retune fill-real`) in the kept and in the removed lots, and the kept book under the fill cap. Kept share of unfillable lots at or above the removed share = the ban does not buy realism on this book: say so.
- Label per book = kept net / unbanned net, with the lots removed: stated, not judged (В-282).
- If P and S1, or P and S2, give opposite signs for a book or for a month of it, the sign is «depends on the bar» — say so, do not average.
- LYN and AKE rows for every banned book: lots, lots removed by month, net with and without.
- Watchlist mode: the lots of promoted coins are printed apart (count, coins, net); that book is not compared to the table of this record.
- If the owner wants LYN of October / November or AKE out as well, the row to show him first is A20k / A36k (98 / 99 of 100 coins) — not a quiet change of the level.

## 9. Not checked

Any engine run (the counts are removals from stored lots; whether a removed coin changes another coin's lots is the gate of § 7); the watchlist mode (which coins take the freed places); the unit of his number (ours until he confirms); slippage and depth of taker exits (not in the data); a rolling window ending at the last full hour instead of UTC days; coins outside the 100 that traded; the post-fix lot table (F2 changes the count of unfillable lots, not the ban's removals); the lot at sizes other than 500 $.
