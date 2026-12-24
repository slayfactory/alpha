# TK-1125 / H-537, second page: can the order before the wall stand there

Page: `wall-stand-draft.md` (amends PS-1547). Object: the fills of the true wall at 1.5 % and 0.5 % before it, 1 October - 18 December 2026, LYNUSDT out, seen days. **Step 0 only, blind: no R, no $ of a result.** Step 1 waits for the coordinator's read and the verifier's record.

Code: `src/wickentry/beforewall/stand.rs` (`new-highs before-wall-stand`), the machine's timing and arming limit in `machine.rs`; launcher `tools/p42/tk1125/beforewall/run.sh`; tables `wall-stand/`.

## Step 0 as built, written before the numbers

- **One pass of the order machine per coin in eight settings**: the step of the page before it (mark + 95 ms, flight 4 ms); flight 20 and 100 ms; mark + 250 and + 500 ms; arming within 3, 5, 8 %.
- **Which fill is the same fill.** Coin, place, side and the millisecond of the fill. A fill of another setting that is not among the first setting's is counted as new.
- **a. At a fill.** The robot decides 4 ms before it (what it knew then; its message needs as long). Resting = every order of the same place decided to be sent and not yet gone, on all coins. Nearest first = the signed distance of the coin's last print to the wall of the last fresh mark row, on the blow's side; an order of a coin without a fresh row (an hour far from the wall) is last. Ties: the older order first.
- **Budget.** «Rest and stand» = open lots (kept fills, until their stored exit) and resting orders. Orders are taken nearest first while they fit; the fill is kept when its own order is among them. Size = 5 $ over the distance from the price to the stop with the fees (about 245 $ at 1.5 %, 470 $ at 0.5 %).
- Not modelled in a: an order sent again after a push-out being refused because a print already stood at its price (it then would not fill).
- **b. Arming.** The arming asks for both: the 1 % move of the page and the arming print within X % of the wall of the mark row known then (no fresh row = not armed). Because 5 and 8 % reach hours that step 0 did not fetch, the mark hours within 8 % of the true wall are fetched into a copy of the mark store; the three arming settings read that copy, everything else reads step 0's.
- **Messages** = send, move (every new price sent, also one overtaken on the way), cancel, stamped when decided. «A fill in such seconds» = the 10 s (or the minute) that ends at the fill holds more than 300 (1 200) of our messages. The first setting's messages leave out orders of far hours (no mark row there), so its counts are a lower bound.
- **c.** $ of the prints strictly beyond our price from the fill print to 1 s after it, either side's; «under size» = less than the order's size.
- **d.** A stop «touched before it stands» = a print at or beyond the stop within twice the flight after the fill (the fill is known one flight late, the stop flies another).
