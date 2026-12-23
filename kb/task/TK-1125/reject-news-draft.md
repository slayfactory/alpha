# TK-1125 / H-536: after a rejection the engine learns of it too late - the second order sooner

Owner: «2 раза не попали в сделку, на третий идеально попали / надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «отклонено биржей что? сигнал чтоли?» · «рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации».

**Where it comes from.** The verifier of H-530 (24.12.2026, `tk1125-verifier-2026-12-24-long-wait.md`, section 5). A post-only order that would fill at once is refused by the exchange. The live rule then sends the next one at the new extreme. In the engine the news of the refusal stands d = 4 ms after the order's arrival and the next order needs d again: 8 ms from the first arrival to the second. 50 of the 406 fine lots a grid, 194 $ of 1 009, come after a refusal.

**What a robot has.** Its 4 ms are two ways: a print comes to it in f, its order goes to the exchange in g, f + g = d = 4 ms. The reply to an order comes back in r. The second order arrives r + g after the first. On the engine's clock (which adds d to the last print read) the news therefore stands at r - f after the arrival. A reply and a print go the same way back, so r = f and the news stands at **0 ms**; the second order arrives 4 ms after the first, not 8. If the reply is 2 ms slower than a print, at 2 ms. The engine's 4 ms is a reply 4 ms slower than a print.
Not measured by us: r and f on Binance's own line. Only live orders show them (Test 0, not allowed yet).

**Row.** Vessel «wins». **Thesis.** See: the refusal at the moment it can be known. Do: the same rule, the next order sooner. Why: a refused order means the price went through our level, the stick was still flying; the next extreme stands for a few ms only, and 74 % of the profit is in lots filled up to 4 ms after the arrival. If it is false, the earlier second order meets the stick still flying and is stopped.

**Known before the run (the verifier's replay of 274 fine orders with a refusal, four grids, no exits).** At 4 ms all 274 as the engine. At 2 ms 25 of the 50 lots a grid stay at their ms, 24 more orders fill; at 0 ms 22 stay and 60 more fill (9 coins, 11 days, all grids together). The price 10 s after those 60 fills stands 4.0 % our way, after live's 50 lots 1.4 %.

## Object and cells
Cell 1504, every key as it is, 1 October - 18 December 2026, four grids, every contract (fine step read out of it), LYNUSDT out, mended exits. One new key: the news of a refusal, ms after the arrival.
- gate: 4 ms = the stored cell byte for byte;
- **main: 0 ms**; beside: 1, 2, 8 ms;
- the network at 8 ms with the news at 0 and at 8 (is the loss from 4 to 8 ms, -434 $, partly this?).
Six cells, one engine turn.

## What is read
1. Gate, then blind: lots a grid that stay, move, go, are new; orders refused twice and more; coins and days they stand on.
2. The owner's full set (% of 500 $, drawdown, Sharpe, trades, won, plus / minus, worst, МПП, МПУ, months, long / short), fine step and every contract, $ at live's drawdown.
3. Main minus live, paired, in $ and in R: band by 3-day blocks and by coin-days, the wider one; without the largest coin and the largest day.
4. The new lots and the lost ones by themselves: R, stopped within 1 s, won.
5. Five orders by hand beside the tape, FIGHTUSDT 14 December 18:32:06 GMT+4 among them (two refusals, the third filled).

## Reading
This is first a repair of the model: the word is about which clock is right, and 0 - 2 ms is argued from the two ways, not from the money. The live number is printed for 0, 2 and 4 ms side by side until live orders have measured r and f; no cell is called better because it earns more. «The rule is worth more than we print» = the difference of the main cell above zero with the band off zero and without one coin or one day carrying it; else «the news of the refusal does not decide».
Tries: 5 cells beside the gate. Seen days. Drop basis: LYNUSDT, the owner's word.
