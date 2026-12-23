# TK-1125 critic: H-536, the news of a refusal (`reject-news-draft.md` @ 7b89d9fcf), 24.12.2026, before registration

**FIX, 6 texts. The arithmetic r - f is right. But the engine learns of a refusal 4 ms after it and of its own fill at once. Moving only the refusal to 0 takes the gain of the clock (about +60 $ expected) and leaves its cost (48 - 59 $, already counted) out.**

Scope vs owner words: «2 раза не попали в сделку, на третий идеально попали» is met; the rule does not change, the robot always sends as soon as it knows. «4мс даже длинная задержка для колокации» is about the way there, not about the reply; this page does not price it.
Speed first: the engine's code, stored tables, two small scripts; no run, no tape.
Drop basis: 1 condition, 0 checked as detectors, 0 only label; LYNUSDT is the owner's word.
False positive: n/a - a protocol before the run.
False negative: n/a - a protocol before the run.

## 1. The clock
- **Right on the engine's axis.** A decision labelled s is made at s + f and arrives at s + d. The refusal at A is known at A + r, so its label is A + r - f, and the second order arrives r + g after the first. The code reads every print up to A before it sends at A: no look-ahead at 0.
- **r = f is a fair middle, not a fact.** I found no public measurement of the order's reply against the trade stream. What there is: pings from Tokyo of [0 - 1 ms](https://www.quantvps.com/latency), network only. By a Binance [notice](https://binance.com/en-AE/square/post/308233) of 2023 a refused post-only order gives no `ORDER_TRADE_UPDATE`: the only news is the reply to the request itself.
- Our own recording: the trade stream stamps a print within 1 - 2 ms of the trade, also in the rush (p90, 33 blows), and in the rush it reached us 3.5 ms later than usual (median of 19 blows of 1 000 prints and more). So f grows just there. How the reply behaves there nobody has seen.
- May be said: «4 ms is a reply 4 ms slower than a print». May not be said: «0 ms is what a robot has», «4 ms is wrong».

## 2. The same clock elsewhere in the live rule
| place | in the engine | with r = f |
|---|---|---|
| first send, print + 4 | right | right |
| taking back: fillable 4 ms more | right | right, no reply needed |
| exit by the MACD, bar's end + 4 | right | right |
| **our own fill, before the stop may be sent** | **0 ms** | 0 ms |
| **a refusal** | **4 ms** | 0 ms |

Two places wait for a reply, and they stand on two clocks. At 0 / 0 they agree, that is a good argument for the main cell and the page does not make it. But at 1, 2 and 8 ms the page would make the refusal late and leave the fill at once: these rows lean up. It matters: in 625 of 2 724 stops (23 %) the trigger comes within 4 ms of the fill, and waiting for the message costs 48 - 59 $ of the 1 000 (verifier, delay curve). The two replies also come by two channels, the request's reply and the user stream; a robot may infer a fill from the tape, a refusal it may infer too (a print beyond its price before the arrival).

## 3. What the bar can see
The 50 lots a grid after a refusal: 194 $, by coin-days [97, 294], standard error 49 $, on 20 coins and 38 coin-days. At 0 ms 28 of them move or go and 15 a grid are new: about 70 changed lots a grid, standard error of the difference about 60 $ (model). Seen at 80 %: **about 160 $ a grid.** Expected, if the new lots earn as the 50 do (3.9 $): **about 60 $.** The band leaves zero in one case of six. Then «without one coin or one day»: 60 fills on 9 coins over four grids are 15 - 20 different orders. So the page would end in «does not decide» nearly by construction, and that sentence would be false: the right one is «smaller than 160 $ is not seen».

## 4. Is it kept from a choice by money
Not fully.
- The money was looked at before the main cell was named: «4.0 % our way after 10 s, after live's 50 lots 1.4 %» stands on the page. The argument from the two ways stands without it, but the page must say the order of things.
- «The live number is printed for 0, 2 and 4 side by side» leaves open which one is quoted. That has to be fixed now.
- «The rule is worth more than we print» is a word about money for a repair of a clock. It goes.

## Texts
1. «What a robot has», last sentences → «If the reply is as late as a print, r = f, the news stands at 0 ms and the second order arrives 4 ms after the first. This is the middle, not a fact: r and f are not measured by us, no public measurement was found, and in the rush the prints themselves came 3.5 ms later (19 recorded blows). The engine already gives the robot the news of its own fill at 0 ms: with the refusal at 4 it runs on two clocks.»
2. «One new key» → «One new key: the news of a refusal. **Every row has one clock for both replies:** the stop is not sent before the news of the fill either, the same number of ms after it (the count of the delay curve, 48 - 59 $ at 4 ms, made again on the lots of each cell).»
3. Cells → «gate: refusal 4, fill 0 = the stored cell byte for byte. **Main: 0 / 0.** Beside: 1 / 1, 2 / 2, 4 / 4. The network at 8 ms: 0 / 0 beside the stored 8 / 0. Four new cells and the gate in one engine turn; 4 / 4 is the stored cell with the later stop.»
4. «Known before the run», added → «The 10 s after the new fills were seen before the main cell was named. The main cell rests on the clock of the fill and on r = f, not on them.»
5. Point 3 of «What is read», added → «Seen at 80 %: about 160 $ a grid, expected about 60 (model). The band is printed and gives no word.»
6. «Reading», whole → «A repair of the model, no change of the rule: the robot sends as soon as it knows. Decided now, before any $: **the headline stays the stored cell** until live orders have measured r and f; beside it one line «by one clock: from X to Y» = the lowest and the highest of 0 / 0, 2 / 2 and 4 / 4. If the lowest is under the headline, the lowest becomes the headline. No row is called better, no other rule is chosen on these cells. The difference is said with «smaller than 160 $ is not seen», never as «does not decide». Test 0 writes down for every order: sent, reply, own fill's message, and the same print in the trade stream.»

## Development
- The refusal can be known before the reply: a print beyond our price that comes in while the order flies says it will be refused. A second order sent on that print arrives up to 4 ms earlier still; two orders must then never rest together. A rule, not a repair: its own page.
- The rush is where these lots live. A row with f of the rush later by 3.5 ms for prints and replies alike would show whether 0 / 0 survives where the stream is slow.

## Not checked
- The 274 replayed orders were not replayed again. The standard error of the difference is built from the spread of the 50 lots, not from the changed lots.
- The 48 - 59 $ are the verifier's at 4 ms; at 1 and 2 ms they are not counted.
- Whether a refusal and a fill have the same r.

## Reproduce
`src/wickentry/blow.rs` @ 7b89d9fcf: `flight_fill` (refusal: `f.gone(s.arrive + flight_ms)`), the page's path `engine/blow.rs` does not exist; `src/wickentry/engine.rs` (stop walked from the fill's print); `delay-curve/delay-blind-arrive.tsv` (625 of 2 724); `spec-v8-draft.md`, weak place 2; `lev2/out/f1/lots.tsv` (`rejected`); srv `/data/tk1125/critic-lat/lag.txt`.
