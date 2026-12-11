# TK-985 amendment 11 — EVENT SPEC calculator: the yardstick for every arm-3 event rule — written 10.12.2026 BEFORE any number of it is computed

Coordinator 10.12: an arithmetic yardstick beside the price-alone twin (amendment 9): what precision an event rule needs to pay, and what precision the trade sample can prove. Stored rows only, no engine, no tape.

## 0. Basis

Lines K0N + e (`x_e25_cn`) and K5N + e (`k5n_e25`), periods Aug–Dec 2025 and Jan–Nov 2026; first-come rows of the Part 3 batch (`data/tk985/p3/rows-<cell>.csv`, byte-equal to TK-960 by G3), lot-2 events from `data/tk985/lot2-<cell>.csv` (joined on sym + entry ms). Position = deposit, L1; $ ÷ 25 = % of the deposit; simple month %.

States (amendment 5 §0): **P** = lot 1 open alone at some moment = every trade except immediate lot-2 fills (`l2dt = 0`); rows with lot 2 rejected (lot 1 alone for life) are inside P and their count is printed. **Overall** = every trade. Classes = the trade's final class (win / small / stop), whatever happens after the event (a P-trade that later fills lot 2 and stops is a future stop).

## 1. Base rate

Per line-period and state: N trades, stops n (n / N per 100), wins and small losses n; stops that happen while still in P printed beside.

## 2. Saving and cost of an exit at the event (ladder, no tuning)

Exit at the event at a loss of x of the price from lot 1's entry, x ∈ {0,2; 0,3; 0,5; 1,0} %. Size at the event: in P = lot 1 = half the position (loss in % of the deposit = x ÷ 2); overall = the trade's final size (notional ÷ 2 500; approximation, labelled). Counterfactual result per trade: cf = −x × size − fees, fees = the trade's own fee $ × (size share), entry + exit at taker (the exit replaced by a market exit: the measured fee per trade is used as is; stated). Per trade and class: **saving per caught stop** = mean over stops of (cf − pnl); **cost per false alarm** = mean over wins of (pnl − cf) and mean over small losses of (pnl − cf) (negative = the small loss was worse than the exit). C̄ = cost of a false alarm weighted by the period's win / small mix.

## 3. Break-even precision and the targets

Rule = a set of firings with precision p (share of firings that are future stops) and recall r (share of stops caught); false alarms split win / small as the period's mix. Net gain per firing = p · S − (1 − p) · C̄. **Break-even precision** p* = C̄ ÷ (S + C̄) → «of 100 firings N must be future stops», lift = p* ÷ base rate. **Targets** (business-plan sheet, §8): month +4 % and +5 %, R:R 2 and 3 — for r ∈ {0,25; 0,5; 0,75; 1,0} the minimum p that reaches the target (vessels recomputed: caught stops → cf, false alarms → cf, the rest unchanged); «not reachable» if p = 1 does not reach it. Ladder x = 0,3 % is the headline; the others in the data file.

## 4. MDE — what the sample can prove

Per line-period: stops n over the period; firings k = r · n ÷ p. A rule's measured precision is distinguishable from the base rate b at 2 SE if p − 2 · √(b (1 − b) ÷ k) > b, and shown to pay if p − 2 · √(p (1 − p) ÷ k) > p*. Print, for r ∈ {0,5; 1,0}, the smallest p that passes each test, and state plainly where no p ≤ 1 passes (the sample cannot prove any rule). Both periods are read separately; «proves» needs both.

## 5. Output

`tools/p42/tk985/evspec.py` → `kb/task/TK-985/data/evspec.md`; one summary table in the findings and the card. Coordinator's rough numbers (exit −0,3 % vs −1,55 % saves 1,25 % per stop, a false alarm on a win ≈ 0,48 %, break-even ≈ 28 of 100 vs base ≈ 7) are checked, not used.
