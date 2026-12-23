# TK-1125 / H-536: after a rejection the engine learns of it too late - the second order sooner

Owner: «2 раза не попали в сделку, на третий идеально попали / надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «отклонено биржей что? сигнал чтоли?» · «рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации».

**Where it comes from.** The verifier of H-530 (24.12.2026, `tk1125-verifier-2026-12-24-long-wait.md`, section 5). A post-only order that would fill at once is refused by the exchange. The live rule then sends the next one at the new extreme. In the engine the news of the refusal stands d = 4 ms after the order's arrival and the next order needs d again: 8 ms from the first arrival to the second. 50 of the 406 fine lots a grid, 194 $ of 1 009, come after a refusal.

**What a robot has.** Its 4 ms are two ways: a print comes to it in f, its order goes to the exchange in g, f + g = d = 4 ms. The reply to an order comes back in r. The second order arrives r + g after the first. On the engine's clock (which adds d to the last print read) the news therefore stands at r - f after the arrival. If the reply is as late as a print, r = f, the news stands at **0 ms** and the second order arrives 4 ms after the first. This is the middle, not a fact: r and f are not measured by us, no public measurement was found, and in the rush the prints themselves came 3.5 ms later (19 recorded blows). The engine already gives the robot the news of its own fill at 0 ms: with the refusal at 4 it runs on two clocks.
Not measured by us: r and f on Binance's own line. Only live orders show them (Test 0, not allowed yet).

**Row.** Vessel «wins». **Thesis.** See: the refusal at the moment it can be known. Do: the same rule, the next order sooner. Why: a refused order means the price went through our level, the stick was still flying; the next extreme stands for a few ms only, and 74 % of the profit is in lots filled up to 4 ms after the arrival. If it is false, the earlier second order meets the stick still flying and is stopped.

**Known before the run (the verifier's replay of 274 fine orders with a refusal, four grids, no exits).** At 4 ms all 274 as the engine. At 2 ms 25 of the 50 lots a grid stay at their ms, 24 more orders fill; at 0 ms 22 stay and 60 more fill (9 coins, 11 days, all grids together). The price 10 s after those 60 fills stands 4.0 % our way, after live's 50 lots 1.4 %. The 10 s after the new fills were seen before the main cell was named. The main cell rests on the clock of the fill and on r = f, not on them.

## Object and cells
Cell 1504, every key as it is, 1 October - 18 December 2026, four grids, every contract (fine step read out of it), LYNUSDT out, mended exits. One new key: the news of a refusal. **Every row has one clock for both replies:** the stop is not sent before the news of the fill either, the same number of ms after it (the count of the delay curve, 48 - 59 $ at 4 ms, made again on the lots of each cell).
- gate: refusal 4, fill 0 = the stored cell byte for byte;
- **main: 0 / 0** (refusal / fill); beside: 1 / 1, 2 / 2, 4 / 4 (the stored cell with the later stop);
- the network at 8 ms: 0 / 0 beside the stored 8 / 0.
Four new cells and the gate in one engine turn.

## What is read
1. Gate, then blind: lots a grid that stay, move, go, are new; orders refused twice and more; coins and days they stand on.
2. The owner's full set (% of 500 $, drawdown, Sharpe, trades, won, plus / minus, worst, МПП, МПУ, months, long / short), fine step and every contract, $ at live's drawdown.
3. Main minus live, paired, in $ and in R: band by 3-day blocks and by coin-days, the wider one; without the largest coin and the largest day. Seen at 80 %: about 160 $ a grid, expected about 60 (model). The band is printed and gives no word.
4. The new lots and the lost ones by themselves: R, stopped within 1 s, won.
5. Five orders by hand beside the tape, FIGHTUSDT 14 December 18:32:06 GMT+4 among them (two refusals, the third filled).

## Reading
A repair of the model, no change of the rule: the robot sends as soon as it knows. Decided now, before any $: **the headline stays the stored cell** until live orders have measured r and f; beside it one line «by one clock: from X to Y» = the lowest and the highest of 0 / 0, 2 / 2 and 4 / 4. If the lowest is under the headline, the lowest becomes the headline. No row is called better, no other rule is chosen on these cells. The difference is said with «smaller than 160 $ is not seen», never as «does not decide». Test 0 writes down for every order: sent, reply, own fill's message, and the same print in the trade stream.
Tries: 4 cells beside the gate. Seen days. Drop basis: LYNUSDT, the owner's word.
