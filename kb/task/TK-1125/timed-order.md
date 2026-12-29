# TK-1125: the timed order at a blow (plan, 29.12; nothing sent)

**Not run: `В-398`** (owner: «Замер на сутки не надо. Статус»). Kept as a page.

Owner: «ну давай сдеаем задержку 3 мс, что в целом тоже более менее реально» · «Да под реальнуб задержку» · «меня интересует всегда просадка и риск ревард»

**Question.** How long does an order of ours take to stand at the exchange in the second of a blow? The 29.12 timing (`delay-tail.md` on `t3/tk1125-delay-tail`: one way about 0.6 ms, 60 orders) was taken in quiet minutes, no order at the touch.

| | |
|---|---|
| order | post-only (GTX) limit, the smallest the contract takes (`exchangeInfo`; about 6 $ on 29.12), the robot's side (a sell after a blow up, a buy after a blow down), **3 % further from the market than the blow's extreme**, so it does not fill; cancelled after 1 s; one order a blow, one coin quiet 60 s |
| trigger | the robot's own moment at a smaller blow: the first 2 % bounce after a blow of 3 %, over ws-fapi; in a second with several coins one order on each |
| how many | **135 orders on three separate days** (about 45 a day), about 0.75 $. A day has about 145 - 165 blows of 3 % at one order a coin in 60 s (stored sends, one grid; blows of 5 % are about 45), so the 45 are chosen by the second: a second with a blow is taken with a chance of 3 in 10, drawn from its own time, and then every coin of that second gets its order. On the quiet side one order an hour on a quiet coin (24), the same day |
| if one fills | market order back at once; loss: cents |
| what it writes, a row an order | coin, side; the trigger print's exchange time `T` and when it was heard; send; answer heard; the answer's `updateTime`; the cancel's send, answer and `updateTime`; the coin's prints 1 s before and after the send; the error code of a refusal or overload; which connection heard the print first |
| machine | the smallest in AWS Tokyo (price list of 28.12.2026, Linux on demand): `t4g.nano` 0.0054 $/h (ARM), `t3a.nano` 0.0061, `t3.nano` 0.0068; public address 0.005 $/h ([AWS, 2023](https://aws.amazon.com/blogs/aws/new-aws-public-ipv4-address-charge-public-ip-insights), not re-read on the current page). **About 0.25 $ a day.** Orders that do not fill cost no fee |
| code | a small Rust program on the collector's lines (`probe/lines.rs`); the 29.12 script was Python and quiet |
| key | the test key of `В-397` (on `t3/tk1125-delay-tail`): small limits for timing only, never a strategy order |

## What it decides

The road = the news (3.7 | 3.3 ms at the middle, `feed-lateness.md`; this day's own is written too) + one way of our order. One way is read as `updateTime` minus send (whole ms, the clock on Amazon's time server), with half of send-to-answer as its check. Read by $: each order's road, the news it heard plus its one way, held between 4 and 8 ms, and the mean of all; the middle and 9 of 10 beside it. 135 orders give it to 0.25 ms, 45 to 0.35; with 135 orders the 99th of 100 is one or two orders and is not read.

| road by $ | cell the robot and 2025 are read at | the 3 - 5 % sticks |
|---|---|---|
| up to 5.5 ms | 5 ms | paid on the seen days at the measured road (150 against 98 $ per $ of bad case, critic §6): their one clean reading on 2025 is set |
| 5.5 - 6.5 ms | 6 ms (the headline of `launch.md`) | at 6 ms: more $ on both ranges, more $ per $ of bad case on February - July only; to be re-counted before any reading |
| over 6.5 ms | 7 or 8 ms | at 7 ms the ranges split: not read, not launched |

- **The ladder's stop** (`launch.md` §5 (a)): a road by $ over 7.5 ms.
- **Not answered by it:** an order at the touch (queue at the price), the robot's own time between the print and the send in a burst, the news of our own fill.
