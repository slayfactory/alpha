> **Old page. The spec is now `spec-v10.md` (29.12.2026), built from the code.**

# TK-1125 wick strategy — spec v5, DRAFT (22.12.2026)

What is left once every rule of ours without a basis is removed. Not registered, not run, no new grid. Source of each number: `docs/research/reviews/tk1125-critic-2026-12-22-spec-teardown.md` (R-numbers).
Mark: **[his]** his word · **[fact]** measured · **[start]** our value, titrated on Oct – Dec 18 2026 only, a starting point and not a finding · **[Q]** question.

**Scope [his], В-360:** «ну вот мы сейчас изучаем ТОЛЬКО макди стратегию с импульсами»; books without MACD are a reference only.

**Idea [his].** Volatile coins shoot wicks and come back. A ladder of limits stands beyond the deviation from a live Kalman centre, follows the price, catches the wick and leaves on the return.

| part | rule | mark |
|---|---|---|
| **Coins** | top 20 by volatility, trade those of them that trade: «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» | [his]; today 25 |
| | volume from 1 M$ a day; LYN out | [his] |
| | one shared start, then each coin on its own: «никаких средних или общих значений» | [his]; today one config |
| | volatility measure: NATR 3 h, hourly re-rank | [Q1] |
| **When** | hours after known wicks; the wick definition and «≥ 5 earlier wicks» are ours; fills under 5 wicks stay, labelled | [Q2] |
| **Entry** | limits from the live centre ± deviation, any number of them, one order per price | [his] |
| | ladder scale 0.25, 10 rungs without the 2 inner, floor 2.5 %, burst 120 s, range gate 1.75 σ, gain 0.035 | [start] |
| | «резкого долёта» = share 20 / 120 s ≥ 0.275 | [start], a label until checked on his episodes |
| | re-entry: **on a new impulse only** (В-361: «да если был новый импульс мы пока такое рассматриваем»); inside the same impulse off, a separate column; the definition of a new impulse is ours, pending | [his] |
| **Exit, profit** | a limit at the live centre: «Центр, как сейчас» | [his]; memory 229 s [start] |
| **Exit, loss** | a centre exit below entry is called a loss, never a target; today 827 lots, −21 272 $ | [fact] |
| | reaction to a missing return (MACD): out of the zone to zero, trend to the other side, exit when it breaks: «выход должжен был быть как только тренд зеленых прервется» | [his], rule P |
| | MACD 2 / 39 / 15 on a 0.1-s bar; other periods only beside it | [his] |
| **Stop** | beyond the impulse high the limits stand from, levels «0.1 - 0.3 - 0.5 - 0.7 - 1%» | [his] |
| | no stop for the first 10 s after each fill: 95 % of first adverse bursts end within ≈ 8 s | [his] + [fact] |
| | which extreme: before the ladder, or the one after the fill (today's; median loss 1.04 % from entry) | [Q3] |
| | no stop of 2 % of capital, no 5 %, no «none» as a candidate; the no-stop book is a reference only | [his] |
| **Time** | no time-out and no close by the end of the tape: a lot lives until its exit | [his] |
| **Size** | 500 $ per limit («500 одна лимитка», [his]), no cap in lots; the limit is the margin | [Q4] |
| **Costs** | latency 4 ms [his]; fees 1.4 / 3.5 bps [fact]; every taker exit +100 ms and 2 ticks; funding charged; a fill never exceeds the traded second | [fact] for fees and cap, [start] for the slip |

**How a book is read (no score, no bar of ours).** Side by side, per month: return %, marked drawdown %, days without a new high; then the loss of one position (median, worst, % of margin) and the number of liquidations against **zero**. One rejection: a minus month [his]. Printed and never rejecting: number of trades, phase spread, best-3-coin share, peak open, coin liquidity, trial count.

**What today's books look like on this reading** (H-J, no LYN, Oct 1 – Dec 18, in-sample, return with 100 ms + 2 ticks, median of 4 phases; positions at phase 0, zero slip): no stop 122.6 %, 46 positions worse than −10 % · stop 0.1 % / 10 s 70.2 %, 1 position · MACD rule T 47.4 – 47.7 % · MACD rule P 26.2 – 26.9 % (on periods chosen for T). All of them still have re-entry on. **v5 itself: not measured.**

**Open questions to the owner** (our wording, not quotes)

- Q1. «Волатильность для топ-20: за 3 часа с пересчётом раз в час — так, или другой срок?»
- Q2. «Покажешь 5 – 10 шпилек, которые ты считаешь правильными, и 5 резких долётов?» (then our definitions are checked on them)
- Q3. «Импульсный хай для стопа: экстремум до постановки лимиток или худшая цена после налива?»
- Q4. «Какой депозит и какое плечо? 500 $ — это одна лимитка или вся лестница?» (until then 10 000 $ is our number: our own peak open rounded up)

**Order of work.** First he looks at trades: «я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть». No Feb – Jul data until he says so.
