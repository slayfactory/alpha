# TK-1129: the live day beside the backtest (branch `t3/tk1129-live-day`)

## State
- Code done: the live record in `day.sh` / `live.rs`, `beside.rs`, `troubles.rs`, the page's words (`looks/botpage`). How: [replay.md](replay.md) § «The live day».
- srv work folder `/root/tk1129-liveday`: unit `tk1129-liveday-builds` (rows of the live builds beside 271e21b79, `builds.log`), `made/` (made live day), `head/`.

## Next
- `builds.tsv` rows for the builds `builds.log` shows EQUAL; CI green; the page is published by the coordinator (binary + unit; `bot.html` unchanged).
- After the archive of 1.01: `REC=/root/bot-page/run/live bash bot/replay/day.sh <alpha-bot-replay> 2027-01-01`, then `ln -s <OUT> /root/bot-page/cmp/live/2027-01-01`.

## The verifier's RETURN of 2 January, repaired

Doctored copies of the made live day (`live-day-attack.py.txt` of `t3/tk1129-live-day-verify`), binary of 9587a2fb5 beside 2aac60605, measured on srv
(`tools/p42/tk1129/liveday/attack-table.sh`; the script switches the store-wide silence search off). «stop» = unexplained beside the engine +
beside our replay; the undoctored day has 0+7, the dry record's own (verifier's note), and 35 orders / 7 equal.

| case | before: stop, orders/equal | after | what the tool now says |
|---|---|---|---|
| 00 undoctored | 0+7, 35/7 | 0+7, 35/7 | the same; one more unexplained before the count's start: KOMAUSDT's note with no row (the dry record lacks it) |
| 01 extra unfilled send | 1+8, 36/8 | 1+8, 36/7 | «sent here, not there» |
| 03 extra row without a note | 0+8, 36/8 | 0+8, 36/7 | «sent here, not there» beside the unusable line |
| 04 note `Ok`, no row | 0+7, 35/7 | 0+8, 35/7 | «the bot's note says sent, no send row of it» |
| 05 send and note gone | 0+7, 34/6 | 1+8, 34/6 | «only the backtest» (was «240 minutes») |
| 06 row gone, note kept | 0+7, 34/6 | 1+9, 34/6 | «only the backtest», and the note with no row |
| 08 restart before a missing send | 0+7, 35/7 | 0+7, 35/7 | «warm-up after a start» |
| 09 restart, send kept | 1+8, 35/7 | 1+8, 35/7 | «sent while the record says: warm-up» |
| 10 own stop exit | 0+7, 35/7 | 0+7, 35/7 | «own stop on the exchange for the backtest's exit» |
| 11 restart exit | 0+7, 35/6 | 0+7, 35/6 | «exit kind» |
| 12 restart exit, no name in our replay | 0+7, 35/7 | 0+7, 35/6 | «exit kind» (was «equal») |
| 13 late refusal | 0+7, 34/6 | 1+8, 34/6 | «the live core refused it: Late» (was «240 minutes») |
| 14 price one step off | 0+8, 35/7 | 0+8, 35/7 | the order's price differs |
| 18 half filled | 0+7, 35/7 | 0+7, 35/7 | «filled in another part, price» (was «price»; SKL was not equal before either) |
| 22 two rows of one blow | 0+7, 35/7 | 0+8, 35/7 | «sent twice» |
| 23 the same with a second order and fill | 0+8, 35/6 | 0+9, 35/6 | «sent twice», and the lot did not close |
| 24, 26 no coin held | 1+8, 34/6 | 1+8, 34/6 | as before |
| 25 oldstep send our replay refused | 1+8, 36/8 | 1+8, 36/7 | «sent here, not there» beside the refusal |
