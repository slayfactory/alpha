# TK-1129: the live day beside the backtest (branch `t3/tk1129-live-day`)

## State
- Code done: the live record in `day.sh` / `live.rs`, `beside.rs`, `troubles.rs`, the page's words (`looks/botpage`). How: [replay.md](replay.md) § «The live day».
- srv work folder `/root/tk1129-liveday`: unit `tk1129-liveday-builds` (rows of the live builds beside 271e21b79, `builds.log`), `made/` (made live day), `head/`.

## Next
- `builds.tsv` rows for the builds `builds.log` shows EQUAL; CI green; the page is published by the coordinator (binary + unit; `bot.html` unchanged).
- After the archive of 1.01: `REC=/root/bot-page/run/live bash bot/replay/day.sh <alpha-bot-replay> 2027-01-01`, then `ln -s <OUT> /root/bot-page/cmp/live/2027-01-01`.
