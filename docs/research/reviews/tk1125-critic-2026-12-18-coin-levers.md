# TK-1125 — critic record: pre-registration draft of the coin levers (trade stop, stop list, shortlist)

Object: `kb/task/TK-1125/coin-levers-prereg.md` on `t3/tk1125-coin-stop-shortlist-levers` @ 5174f135f (read with `git show`, not checked out); code read: `src/wickwalk/coin.rs` (same SHA), `src/wickfit/bars.rs` (`hour_series_look`, `natr_one`), `src/wickfit/natr.rs` (`natr_at`), `src/wicknull/` (modes). Critic, 18.12.2026. No run exists; nothing here is a verdict on the levers.

Owner words (brief): «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард».

**Verdict: FIX** (edits F1 – F9 below; F1 – F3 change what the run means, the rest are text). After the edits the draft is runnable; a re-read of F1 – F4 only is enough.

Scope vs owner words: 3 of the 7 levers named («стоп торговлю, шортлист, стоп лист»); «цель по достижению прибыли рискревард» is in neither the coin nor the size draft.
Speed first: walker base about 40 s per part call (measured by the executor); the block null must be a Rust pass over stored rows, measured at 1 cell x 8 parts x 1 000 draws first.
False positive: the main risk; a scattered null drawn per part on its own gives q_c too small (about 0.06 vs about 0.3 for a 5-of-8 pass, модель) — F1.
False negative: a cut on the middle coins is invisible on the worst-coin metric (not counted, F3 adds the count of coins that fall vs rise).

## Answers to the six questions

### (1) Causality — the rules are causal in code; two inputs are not fully causal

Checked in code, holds:

* closed stacks are folded only at `close print + lat` (`CoinGate::apply(t_ms - lat)` before every verdict, `pending` sorted by close time): a decision never sees its own future close;
* `q24[h]` = sum of the minute quote volume over `[T0 + h·1 h − 24 h, T0 + h·1 h)` (prefix sums, `bars.rs:225–231`), and `q24_at(dec_ms)` takes `floor((dec_ms − T0)/1 h)`: the boundary at or before the decision, strictly past minutes;
* `natf` = mean true range of the 180 candles strictly before the decision minute (`natr.rs` module doc, `natr_one` with prefix sums): causal;
* no coin name in any rule; the bar and the pause read the coin's own realised sum only.

Not causal, or causal only in form:

* **V1's floor F is the median of this month's own fills' `natf`** (§ 3). No money is read, but the threshold is a quantile of the future of the decision (fills from 13.11 set the floor applied on 14.10). With month B (14.09 – 13.10) now prepared on srv for R7 (`t3/tk1125-r7-second-month-prereg`, 883 windows, 43 coins), F can be taken from month B: causal and free → **F4**.
* **The lever family and its grid were named after PTBUSDT's episode was seen** (the previous critic's warning). The rule has no name in it, so this is not a look-ahead in the code, but the bar levels x ∈ {3, 6} R and k ∈ {2, 4} R are round numbers chosen by people who know PTB's realised path. The draft discloses this (§ 7.2) and sends a pass only to the second month: correct, keep. Add one line: print, per bar / pause cell, the time it fired on PTBUSDT vs the time of PTB's worst MTM trough; a lever that fires only after the trough cannot be carrying PTB's cut, one that fires before it is the case to re-test on month B → **F8**.
* Stack closed «at the end of the window's tape» (§ 7.5): the walker's forced close is folded as realised, while in the market the position would still be open. It is causal (the time is known) but it feeds the gate a realised loss that no trader would have booked at that time. Print the count of gate firings caused by such a close → **F8**.

### (2) The null — wrong kind for a lever that removes whole coin-periods; and its draws across parts are independent while the cell's parts are not

Two separate defects, both make a lever look more selective than it is (false positive):

* **Shape.** `alpha-wicknull` thins the reference at random per fill or per episode (`Mode::Fill` / `Mode::Episode`), spread over all coins and all time. The metric is the WORST SINGLE COIN's MTM drawdown, a maximum dominated by one episode (PTB). Scattered thinning removes a small share of that one episode in every draw, so its p5 sits close to S; a lever that removes a contiguous coin-period removes the whole episode or none of it. Any block refusal that happens to sit on PTB's trough beats the scattered null — a lever is then credited with what any coin-time block of the same size would do. The right null refuses **random coin-periods of the same shape**: per draw, the same number of pauses with the same durations (trade stop), or the same number of bars with the same remaining-month length (stop list), on the same coins, at start times drawn uniformly from that coin's month (circular shift); for the floors Q / V: the same refused coin-hours re-placed at random hours of the same coin. Money matching stays as a second printed column → **F1**.
* **Independent draws across parts.** § 4 draws each part «the same way» but separately. The 8 parts are 2 bases x 4 grid phases 250 ms apart: the same month, the same coins, nearly the same fills; a lever that cuts PTB's trough in one phase cuts it in all four. Under independent per-part draws the chance a draw reaches «≥ 5 of 8» is a binomial tail (per-part p = 0.3 gives ≈ 0.06 — модель), while a real cell passes 8 or 0 together. So `q_c` is too small: anti-conservative. Fix: one random block pattern per draw, keyed on (coin, time), applied to all 8 parts → **F1** (the block null does this by construction).
* **Money match may be impossible.** A pause that refuses the fills after losses can RAISE money above S; random refusal cannot raise money on average, so «refusals chosen so that the draw's money matches» has no solution. Write the fallback before the run: match the refused coin-hours (block null) and print the money gap → **F1**.
* The null thins S's stored rows; the lever cells re-walk (a refused rung changes the deepest filled rung and so where `rgk0.25` puts the stop). The two are not the same mechanics; disclose it in § 7 → **F9**.

### (3) Multiple looks — the count of 13 is right, the arithmetic is not

* 13 lever cells, each read once against the thesis: 13 looks is the right count (the 8 parts are one look per cell, not 8).
* `1 − Π(1 − q_c)` is an upper bound only under positive association of the 13 events; the safe bound valid under any dependence is Bonferroni `Σ q_c`. Use `Σ q_c` → **F2**.
* 200 draws resolve `q_c` in steps of 0.005; `0.05 / 13 ≈ 0.004` cannot be resolved. The stored nulls ran 1 000 draws and the Rust null is cheap (§ Speed first): use 1 000 → **F2**.
* The bar «q_c < 0.05 AND family < 0.20» is a screen, not a test; acceptable ONLY because the best label sends the cell to a pre-registered second month, not to the engine. Write that sentence into § 4 so «selective» cannot be read as a result → **F2**.
* The 8 parts are ≈ 2 effective units (2 bases), not 8. The independent units of this question are the coins (≈ 57): add a coin count — coins whose MTM drawdown falls vs rises under the cell, with a sign test, printed next to A → **F3**.

### (4) Labels — not exclusive and one is a closure

* «not shown» has a catch-all («any of the above fails and none of the others applies») placed before «worse»: a cell with dd below S in 3 parts and above in 5 matches both «not shown» (3 – 4) and «worse»; with «first that applies» it gets «not shown», and the catch-all can swallow «worse» entirely. Put «worse» before «not shown» and make «not shown» the explicit residual → **F5**.
* A cell with A ≥ 5 and ≥ 3 carriers but > 50 % of its refusals on one coin gets «carried and selective» (first in order), while K calls it a «one-coin rule». Add «top coin ≤ 50 % of refusals» to the first two labels → **F5**.
* dd below S in 6 parts, money < 90 % in 2 of them: A = 4, «cuts by cost» needs > 3 → it lands in «not shown» «no direction», which is false (it cuts in 6). Define «cuts by cost» as «dd below S in ≥ 5 parts and A < 5» → **F5**.
* A part where the lever never touches the worst coin gives a drawdown EQUAL to S's (neither below nor above). Q1 / Q2 may refuse nothing on the worst coin. Add a label «does not reach» (the cell refuses no fill of the part's worst coin in ≥ 5 parts), before «not shown»; it has its own development path (the floor misses the coin that makes the drawdown) → **F5**.
* **S's money ≤ 0 in a part** makes «≥ 90 % of S's» meaningless (sign flip). Rule: when S's money (ex-UAI or all) ≤ 0, the money condition is «cell money ≥ S money» → **F5**.
* Closure: «not a lever on this count» («cuts, within luck») and «not a lever» («one coin») close the idea (В-282). Rewrite each meaning as «what the count shows» + its own next step (e.g. «one coin»: the cut is one coin's episode; next: the same cell on month B, where the worst coin differs) → **F6**.

### (5) A2 — at 1 M$ a control, and the draft already has the stricter floors as levers

* `S+A2-1M` refusing 0 is the right control (it checks that the hour convention equals the selector's). It is not a lever and must not be counted in the 13 — it is not.
* Q1 / Q2 (3 / 10 M$) ARE the stricter floors the question asks for; keep both. Before the run, print from the `q24` table alone (no money) the share of S's fills and the coins each floor refuses; if 10 M$ refuses > 50 % of fills, money < 90 % is near-certain and the cell can only land in «cuts by cost»: say so in advance → **F7**.
* «шортлист» in the owner's words can mean a list of coins, not a floor. A causal list exists now: the coins chosen on month B (prior month, prepared for R7). See Scope → **F7**.

### (6) The thesis vs the R7 bar

* The thesis («dd below S in ≥ 5 of 8, ≥ 3 coins, money ≥ 90 %») compares the cell with S only. A random refusal of the same money also lowers a maximum drawdown often, so «below S» is a weak bar; the R7 bar («below the random-refusal p5») is the one that separates a rule from refusing anything. The draft reads both (label 1 needs A ≥ 5 AND below-null ≥ 5 of 8), which is right; keep the thesis as the descriptive count and make the null count the deciding one for «carried and selective» — with the block null of F1, the shared draws across parts, and the same «≥ 5 of 8» so the two bars are comparable → **F1, F5**.
* The worst-single-coin metric over 8 nearly identical parts lets one coin's trough decide all 8 at once; the carriers rule (≥ 3 coins, fall ≥ 1 pp in ≥ 3 passing parts) is the guard and it is good. Also count coins whose drawdown RISES under the cell (a refused rung moves the rung stop): carriers net of risers → **F3**.

## Edits (FIX)

| # | where | edit |
|---|---|---|
| F1 | § 4 | Replace the fill / episode thinning with a **block null**: per draw, the cell's own refusal blocks (pauses: count and durations per coin; bars: per coin the remaining-month length; floors: refused coin-hours) re-placed at uniform random start times within the same coin's month, ONE pattern per draw applied to all 8 parts (keyed on coin and time). Money-matched thinning stays as a second printed column. Fallback when the cell's money > S's: match refused coin-hours, print the money gap. |
| F2 | § 4 | 1 000 draws; the family figure = `Σ q_c` (Bonferroni); the sentence: «a screen for the second month, not a result». |
| F3 | § 5 C | Add per cell: coins whose MTM dd falls vs rises (sign test over coins), and «carriers net of risers»; print next to A. |
| F4 | § 3 V1 | F from month B fills' `natf` (14.09 – 13.10, R7 context), fixed in the amendment before the run; the in-month median only as a printed sensitivity column. |
| F5 | § 5 labels | Order: carried and selective → cuts, within luck → one coin → cuts by cost (dd below S ≥ 5 parts, A < 5) → worse → does not reach → not shown (the residual). Add «top coin ≤ 50 % of refusals» to the first two. Money rule when S money ≤ 0: cell ≥ S. Equal dd = «unchanged», counted neither way. |
| F6 | § 5 meanings | Remove «not a lever»; each label: what the count shows + one next step. |
| F7 | § 3 / § 6 | Before the run, from `q24` alone: fills and coins refused by Q1 / Q2; and a Scope line on the owner's «шортлист» / «стоп лист» (see Scope). |
| F8 | § 5 report | Per pause / bar cell: fire time on the worst coin vs its MTM trough time; count of firings caused by an end-of-tape forced close. |
| F9 | § 6 step 4 + § 7 | `S+off` must equal the STORED G56 S rows (`/data/tk1125/wickwalk/g56/` output), not the merged branch's own S: the branch conflicts with master in `io.rs`, `kernel.rs`, `mod.rs`, `run.rs` and the stop cells are on another branch, so an error in the merge would show in both S and S+off. § 7: the null thins stored rows, the levers re-walk (rung stop moves). |

## Seven moves

1. **Speaker off the sentence.** «A coin pause is a fit on PTB's 21 episodes» (the previous critic) and «the rules are causal» (the executor): checked in code — causal in the timing (fold at close + 4 ms, trailing q24, natf strictly before); the fit risk is in the choice of the family and the grid, not the code.
2. **The question the number answers vs the question asked.** The thesis number answers «is the drawdown lower than S's»; the question is «does a rule cut it, beyond refusing as much». Only the null answers the second; the stored null answers it for scattered refusals, not for blocks (F1).
3. **The object and whether the data see it.** The object is a coin-period stop; one month, 2 bases, 4 near-identical phases: the data see ≈ 2 units and ≈ 57 coins. The coin count (F3) is the unit the data see.
4. **Whose words inside the measure.** «≥ 5 of 8», «≥ 3 coins», «90 %», R = 1 % are ours, not the owner's; the owner's words name the levers only. The draft calls the thesis «verbatim» — verbatim of the brief, not of the owner; fine, but do not quote it as his.
5. **What the bar could see.** A max-of-coins drawdown on 8 correlated parts can only see the largest episode; a lever that helps the mid coins is invisible (F3 counts them).
6. **Open the sum.** Per cell: refusals by reason and by coin, the top coin's share, fire time vs trough time (F8), money by part ex-UAI and all coins.
7. **Push the way it is not leaning.** The draft leans to «a pause cuts PTB». Against: a pause fired after PTB's trough cuts nothing; a pause that refuses rungs moves the rung stop and can raise the drawdown («worse» must be readable, F5); the money match can be impossible (F1 fallback).

## Scope vs owner words

The owner listed seven levers: «стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард». This draft covers three (trade stop, stop list, shortlist); the size draft (`t3/tk1125-size-levers`) covers volume cut, trail grid weights, volume from NATR. **«цель по достижению прибыли рискревард» (a profit target by risk-reward) is in neither draft as described** — the coordinator should place it. Reading: «шортлист» / «стоп лист» are read as dynamic in-month rules (a volume / NATR floor; a bar after a running loss); the owner's words also fit a NAMED list of coins chosen on the previous month — causal now that month B is prepared. Not a FIX of this draft; one line in § 2 stating the reading chosen, and the coordinator decides whether a month-B list is a cell (F7).

## Speed first

Measured base (the draft): the walker ≈ 40 s per call per part; 16 cells in one call, ≤ 3 threads; the run's wall is not measured — the executor reports `Wall:`. The null is the cost to watch: the Rust `wicknull` replaced a 6 – 12 min Python pass; the block null (F1) is new code and must stay a pass over S's stored rows (no re-walk per draw), Rust, threads over draws; measure one cell x 8 parts x 1 000 draws before the 13. No re-check of the tick store or the caches.

## False positive / False negative

* **False positive risk (main):** scattered null + independent per-part draws credit a block that hits PTB's trough by position, not by rule (F1). The seen month and the grid named after PTB add to it; the second month is the only exit.
* **False negative risk:** a lever that cuts the mid coins but not the single worst coin reads «not shown» on a max metric (F3 shows it); a 10 M$ floor read only against money ≥ 90 % may hide a real cut paid in money («cuts by cost» keeps it visible).
