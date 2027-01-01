# TK-1129 verifier: the core of the live bot, 31.12.2026

**RETURN `t3/tk1129-lot` @ `565c257cf8eaf40b257c3224a5238acbd468a2ba`.** The rule files (`bars`, `coin`, `size`, and `blow` @ `f939b194d`) hold the text and equal my engine on five days. The lot (`exits.rs`) holds it only while every answer comes and comes in time: in A1 - A5 and A11 - A13 below it forgets coins or an order, or sends orders without end.

- **Scope vs owner words:** the brief's items 1 - 5 on `bot/src/{types,bars,blow,coin,size,exits}.rs`; the main loop, the tape exchange and the live feed were not verified. One look into `t3/tk1129-loop` @ `5ecf46eef`, only to see what becomes of a lot that says `done()`.
- **Speed first:** read first; 16 tests on the lot and the blow run in 0.05 s; the five days ran at once, one thread a day, about a minute.
- **The premise of the brief is off:** `f939b194d` is not in `565c257cf`; there `bot/src/blow.rs` is a one-line stub. A LAND of that SHA would carry no blow. CI (GC, Quality) is green on both SHAs, each alone. The loop's branch has both and changes `blow.rs` after `f939b194d` (+82 / -22 lines): that newer text is not read here.
- Tests: `kb/task/TK-1129/core-attack.rs.txt` (copy to `bot/tests/attack.rs`; needs `blow.rs`). Each asserts what a safe lot does; **14 of 14 attacks fail, the 2 controls pass**, the crate's own 66 pass in the same build.

## 1. What the lot does with coins, worst first (items 1 and 2)

T = the send. «Tape» = the test's own prints and answers. Long 1 000 coins at 1.0005.

| # | what happens | where | text | tape |
|---|---|---|---|---|
| A1 | **Coins with no stop, no order, no deadline.** Three refused cancels = no order. The entry filled at T + 1 003, the cancel leaves at T + 1 004, `-2011` three times, the lot is `done()` 162 ms after the first cancel; the fill is heard 100 ms later | `exits.rs:299-303` | 16A.9 «dead only by the exchange's answer; a later fill is a lot like any other»: **missing** | `a1` |
| A2 | **A resting entry is forgotten.** The code of the refusal is not read: `-1003` (too many requests) three times counts as «no such order»; the order still stands and can fill later | `exits.rs:296-303` | 16A.9: **otherwise** | `a2` |
| A3 | **Coins the exchange itself announced are given up.** `Cancelled { left: 400 }` = 600 bought; their message over 1 s late: `done()` | `exits.rs:371-373` | 16A.9, 16A.10: **otherwise** | `a3` |
| A4 | **Orders without end.** The market order filled, its message lost: after three refused cancels its coins count as unsold, a new order every 50 ms against a position of zero: **1 178 orders in a minute**; the late fill is then not known any more (its slot was given away), so the loop never stops | `exits.rs:299-303`, `544`, `306-316` | 16A.12 «until the position is zero»: **otherwise** | `a4` |
| A12, A13 | The same loop for a close refused for good: 196 equal orders in 10 s, no flag. If the refusal has no stamp (0), the 50 ms pause falls away: 125 orders in 1 s, one each round trip of 8 ms | `exits.rs:310-316` | 16A.12: **otherwise** | `a12`, `a13` |
| A11 | **Coins sent out twice.** The take filled whole, its message slow, three refused cancels: 667 + 333 go out beside the 333 already sold. In hedge mode the exchange should refuse the extra (not tried), then A4 | `exits.rs:299-303` | 16A.12: **otherwise** | `a11` |
| A5 | **A lot that never ends.** A closing order over with 1 000 announced sold, 600 heard: no order, no deadline, 400 coins open by its books, 400 $ of the 500 $ held for ever: the bot goes silent, it does not lose | `exits.rs:107-112`, `371` | 16A.5, 16A.12: **otherwise** | `a5` |
| A6 | **The limit at the stop is skipped.** The stop crossed before the news; a part fill (300) is heard before the refusal of the close: 50 ms pause, then all to market | `exits.rs:310-315` | 16A.11 «again at the fill message», 16A.12: **otherwise** | `a6` |
| A8 | **The colour exit is lost.** The news of the fill two bars late: only the newest bar is walked again, the cross in the older one is gone | `exits.rs:351-354`, `419-426` | 11.2: **otherwise** | `a8` |
| A7 | A print through the level in (T, T + 4] fires the stop, though the order has not arrived. Counted: 3 of 690 sends, one of my 68 lots (ACUUSDT, 30 December, -1.87 $ on 123 $) | `exits.rs:326` | 16A.11 by its word, 9.3 «from the fill's print on» **otherwise** | `a7` |
| A9 | «Cancelled» heard before «accepted» for the limit at the stop: a second limit, 100 ms more, instead of market | `exits.rs:264`, `279-289` | 16A.12: **otherwise** | `a9` |
| A10 | `Cancelled { left: 400 }` heard, its 600 not yet, the stop crossed: the close goes for 1 000 | `exits.rs:531-533` | 16A.12: **otherwise** | `a10` |

What A1 costs in the loop: `main_loop.rs:577` @ `5ecf46eef` frees a lot that is `done()`, and an answer no lot knows is dropped without a note (`main_loop.rs:338-364`). So the coins stand with no stop and nobody is told. If only the account's stream is silent while prints go on, 16A.13 does not fire and every fill ends as A1.

**The writer's choices.** 50 ms after a refused close: right as a pause, wrong without a limit, a longer step or a loud flag (A4, A12). Asking after 1 s by a cancel: right. Three refusals = gone: **not safe** (A1, A2, A4, A11): a count of refusals cannot tell «filled» from «never was»; only a question to the exchange (the order by our id, or the position) can. Fill news never given up: right for the coins, but it needs a deadline and that same question (A5). The first fill's price for stop and take: no case found that makes it wrong: a post-only order fills at its own price.

The random walk of 100 000 lots does not see these: it loses no answer, refuses no cancel of a live order, sends no code but `-2011` / `-2022`, and its prints stand after the arrival.

How often news comes 160 ms or 1 s late at the exchange: **not counted**; the tape has no account stream.

## 2. The other paragraphs

Held, not listed one by one: 1, 2, 3, 4, 5.2, 8.1, 8.3, 9.1, 9.2, 10.1, 12.1 - 12.2, 13, 14, 15, 16A.2, .8, .10. On 14 April, 7 June, 4, 28, 30 December (707 million prints) beside my engine:

| | asked | equal |
|---|---|---|
| bounces (side, ms, reference, extreme, blow's ms; integers) | 690 | **685**, none missing, none extra |
| 80 % step of a coin | 2 618 coin-days | all |
| entry price, on the list or not | 690 | all |
| still coin (1.6) | 690 | all |
| stop's distance, $ of 8.1, factor of 8.3 | 68 lots | all |

The five others (ARIAUSDT 2, DOSUSDT 3) are mine, not the bot's: I took a new extreme only from more than half an 80 % step; 3.2 says «Prints off the price grid count», and the bot does that. Four go out in the same ms, one 18 ms earlier.

8.2 is not in the bot, as 16A.1 wants. Not held in these six files and not verified: 16A.3's midnight, .4's file, .6, .7's log, .13, .14's disk.

## 3. The blow

- **«A new counted blow replaces the waiting one»: 0 times in 721 blows on the five days.** No sentence of the text decides it. When it happens, the engine keeps both; the new print is a new extreme of both, they turn in the same ms at the same price, the **older** goes first and 7.2 refuses the second. The bot sends the **newer**: nearer reference, nearer stop, more $. Tape `b1` (100, 95, 61 s, 95.5, 90, 91.9): bot 1.44 % and 335 $, engine 2.5 % and 196 $. The risk stays about 5 $. Name it in the text, either way.
- **«Late prints move the extreme, never the last price» is not a sentence of 4.2.** 4.2 says a print counts once, when first heard, and what closes a ms; it does not say where a print of an older ms goes. The choice is sensible. The stored tape has no late print, so nothing here has tried it. Unsaid beside it: a late print also starts the 1 ms of silence again (`blow.rs:229` @ `f939b194d`).

## 4. Integers

- 1e-8 $ a coin and 500 $: 5e18 units, under the 9.2e18 of `i64`; products go through `i128` or saturate. No overflow found by reading.
- 364.5 is right: 16A.10 rounds coins **down** to the step; section 17's 364.6 is a rounded figure in the text.
- Equality at 5 % and 2 % counts in both, and 690 bounces agree.
- **Not checked:** the exchange's largest market order (`MARKET_LOT_SIZE`). `Rules` has no such field; the stored exchange file has none either. A close over it would be A12. The cheapest coins need the look before live.

## 5. Speed laws

- No map, clock, `async`, or `f64` in a price or size. One allocation, in `Blow::new`, before the warm-up. `f64` only in the MACD, as the contract allows.
- No breach, one cost: `StepCount::print` (`coin.rs:33`) takes 209 - 276 ns a print, up to 57 remainders; bars + MACD 6/52/21 + blow together take 91 - 158 ns (five days in parallel, so both are high). If it runs live before the decision it more than doubles the core; it can run after it.

RETURN t3/tk1129-lot 565c257cf8eaf40b257c3224a5238acbd468a2ba
