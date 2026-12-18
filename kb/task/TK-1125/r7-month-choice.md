# TK-1125 R7 — the second month: the rule, the data check, the choice (executor, 18.12.2026)

Owner words: «зачем ждать моего да?» (on «Брать ещё один месяц, зафиксированный заранее — да или нет?») · «причем тут 9 месяцев если я говорил вообще про один?».
Label: измерено (file counts on srv). No outcome of either candidate month was opened by this step: nothing but file existence and day counts was read.

## The rule (given by the coordinator in the brief, before any look at either month)

First choice 14.11–13.12.2026. If the srv data for it are incomplete, 14.09–13.10.2026. Data availability alone decides. Same coins as the base month (the 71 coins of the base context), the same 8 parts, the same cells.
«Complete» is made exact here, before the count was read: a coin is complete in a month when (1) the tick store `/data/p42-tk599/tick-store/<SYM>/<SYM>-<date>.tk` holds a non-empty file for each of the month's 30 UTC dates, AND (2) the minute store `/data/bars/m42/<SYM>.m42` holds a candle day for each of those 30 dates and for the day before (the NATR look-back of 180 minutes; the walker's `natf` and the NATR stop cells read it). The month is complete when all 71 coins are.

## The count (`tools/p42/tk1125/r7_month_avail.py`, srv, output `/data/tk1125/code-r7/avail.out`)

| month | dates | coins complete (of 71) | what is missing |
|---|---|---|---|
| A 14.11–13.12.2026 | 30 | **0** | tick store: 3 coins have no file at all in the month (EPICUSDT, MITOUSDT, PTBUSDT: last file 20.10 / 23.10.2026, delisted); minute store: **12 of 31** candle days for 68 coins (1 of 31 for the 3), so the NATR series ends mid-month |
| B 14.09–13.10.2026 | 30 | **71** | nothing |

Tick store as a count alone, without the minute store: A 68 of 71 coins, B 71 of 71. Either reading gives the same month.

## The choice

**Month B, 14.09.2026 00:00 – 14.10.2026 00:00 UTC** (the rule's fallback; month A fails the rule on both stores).

## What the choice does and does not mean (stated before the run, for the critic)

- B is the month directly BEFORE the base month (14.10–13.11). It lies inside the days every earlier pass of TK-1125 could read (2025-12-12 … 2026-11-13). What was run on it: the burst catalogue and the per-coin fits (descriptions), the K1 paper trade of the ladder on every armed window of the seen days, and the history the base month's own windows were fitted from (known wicks before each window). What was NOT run on it: the walker's stop cells (`stk-*`), the 47-cell pick and the MTM selection null (spec v3: every number of R0–R6 is on the base month). Entries of the ladder family were run on seen days in earlier passes; which of those touched B was not counted (не посчитано). The stop cell `stk-rgk0.25-offw` was picked from 47 cells on the base month only (the critic's record, `docs/research/reviews/tk1125-critic-2026-12-18-g56-mtm-null.md`). So B is held out for THE CHOICE OF THE STOP CELL, and it is NOT an untouched month for the entry family: label it «second month, held out for the stop-cell choice, not for the entries». It is not a forward month.
- A (14.11–13.12) would be a forward month. It is not available: the minute store is not filled past the middle of the month and three base coins ended. Making it available needs the minute store filled to 13.12 and the day constants of the engines moved (DAY1 in `src/wickfit`, `src/wickentry`, `src/wickwalk`, `tools/p42/tk1125/setups.py`); not done here, offered as a later step.
- The pass-5 window protocol (`prereg-window-2026-12-17.md`) reserves 14.11–13.12.2026 as unread days for ITS thesis. Choosing B leaves that reservation untouched.
