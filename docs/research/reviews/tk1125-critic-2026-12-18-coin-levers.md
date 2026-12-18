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

## Re-read after the FIX (critic, 18.12.2026)

Object: `kb/task/TK-1125/coin-levers-prereg.md` v2 on `t3/tk1125-coin-stop-shortlist-levers` @ a9f309d4b (commits 8f5603c9f, a9f309d4b); code read with `git show` at 2d7e98657: `src/wickwalk/blocknull.rs` (`placed`, `part_null`, `eval`, `money_ok`, `worst3`), `src/wickwalk/coin.rs` (`fold`, `floor_hour`, `blocks`), the timing log `logs/blocknull-timing-synthetic.log`. Not checked out; nothing run. No lever result exists; nothing here is a verdict on the levers.

**Verdict: FIX** (G1 changes what the null means; G2 makes code equal text; G3 is speed; G4 – G6 are text). F2 – F9 hold; F1 holds in form, not in size (G1). After G1 – G3 the draft is runnable; a re-read of G1 – G2 only is enough.

Scope vs owner words: 3 of 7 levers here, 3 in the size draft; «цель по достижению прибыли рискревард» was run as a description in E2 (`kb/task/TK-1125/data/wick-only/e2-exit-grid/`: families RR, NAT `nrr_*`, RR+CU) on the E1 base, NOT on S (`stk-rgk0.25-offw`); name E2 in § Scope with that base; a re-run on S is the coordinator's call.
Speed first: null 1.20 s for 1 cell x 8 parts x 1 000 draws (measured, synthetic 5 x 4 h pauses per coin, 270 blocks per part); wall 49.4 s, of which about 42 s is reading caches and fills; the floor cells are not timed (G3).

### F1 – F9 checked

| # | status | where / note |
|---|---|---|
| F1 | **form yes, size no** | block null in Rust over stored rows; one pattern per draw keyed on (draw, coin symbol, j), shared by the 8 parts (`placed`); money-match fallback is the default, fill-thinning kept as a second column; § 7.7 states the mechanics differ. The placement is uniform over the CALENDAR month, which is my F1 wording; the lever's blocks are not (G1) |
| F2 | yes | 1 000 draws; Σ q_c; «a screen for the second month, not a result» (§ 4) |
| F3 | text yes, code differs | § 5 F3 written; `eval` counts it otherwise (G2) |
| F4 | yes | F from month-B fills only; V1 waits; the count stays 13 (conservative) |
| F5 | yes | order as written; top coin ≤ 50 % in the first two labels; S money ≤ 0 rule (`money_ok`: `x >= s`); equal = «unchanged» (strict `<` in `eval`) |
| F6 | yes, one left | «worse»: «the cell is off the list» is a closure (G5) |
| F7 | yes | Scope line; pre-count from `gate.f64` before money; the Q2 > 50 % sentence |
| F8 | yes | `fires_before_trough` / `after` on S's worst ex-UAI coin; `eot_fires` counted in `fold` |
| F9 | yes | `S+off` vs the STORED G56 rows by `cmp`; § 7.7. The «base re-walk equals the stored m.f64, `eq_max_diff_usd` = 0» line has no committed artefact: the timing log has no such field (G6) |

### New findings

**G1 — the block null matches time, not exposure (false positive; changes what `below-null` and `q_c` mean).** The lever's blocks sit where the coin trades by construction: a pause starts at a stack close (`fold`: `blocks.push((1, ms, len))`, `ms` = the close print), so its H hours follow an active stretch of that coin; a floor block (`floor_hour`) is written ONLY for an hour in which a fill was being decided. `placed` re-puts them at `ms0 + h % (ms1 − ms0)`, uniform over the whole month. A coin trades only inside its selected windows, so a uniform block lands on S's fills with a probability near the coin's active share of the month (не посчитано: active share per coin and refused fills per draw; the null prints `coins_hit_p50`, not refused fills). The null then refuses far fewer fills than the cell, its p5 sits near S's drawdown, `below-null` is easy and `q_c` is near 0 for every cell, so Σ q_c < 0.20 is met by default — the same false positive F1 was meant to close, now through size. For the floors it is certain in direction (every cell block holds a fill, a re-placed one mostly holds none). Edit, before the run:
  * draw `u` from (draw, coin, j) as now, and map it into the coin's ACTIVE time of the part (the union of its windows' tape spans, from the cache), not the calendar month; the bar keeps its calendar length from the placed start;
  * the floors: merge consecutive refused coin-hours into runs and re-place runs, not single hours (the low-volume stretch is contiguous);
  * print per part the refused fills of the cell and the null's p5 / p50 / p95 of refused fills; a part where the null's p50 is below half of the cell's refused fills is printed «size unmatched» and does not count toward below-null (rule written now);
  * optional, a stricter column: start each pause / bar at a RANDOM stack close of the coin (any sign) — this isolates «after losses» from «after a close».

**G2 — the code counts F3 and A otherwise than § 5 says.** (a) `eval` counts `rise_cnt` only in PASSING parts; § 5 says risers = a rise ≥ 1 pp in at least 3 parts (any part). A cell with A < 3 then has 0 risers by construction, so «carriers net of risers» cannot show a lever that adds drawdown on the mid coins. Count risers over all 8 parts. (b) `n_fall` / `n_rise` take the MEAN change over parts with sign at 1e-9; § 5 says ≥ 1 pp. Use the mean ≥ 1 pp (or change the text; one of the two, before the run). (c) A reads the worst coin **ex-UAI** (`worst3`[1]); § 1 says «the worst single coin of the part». Write «ex-UAI (G56 convention), the all-coins A (`a_all`) printed beside» in § 1.

**G3 — speed of the floor cells is not measured.** `refused` scans all placed intervals for every fill (`iv.iter().any`), O(fills x blocks) per coin per draw. The timing used 5 blocks per coin; Q1 / Q2 / V1 write one block per refused coin-hour (G1's runs cut this, not to 5). Before the 13: time one draw set with the block count of Q2's pre-count (`--synthetic N,1` with N = Q2's refused coin-hours per coin), or sort the placed intervals and binary-search per fill (lever). Second lever, not a FIX: 13 calls each re-read caches and fills (≈ 42 of the 49 s); one call over the 13 cells cuts ≈ 9 of ≈ 11 min.

**G4 — line 77 of the prereg is not UTF-8.** a9f309d4b wrote «измерено» in cp1251 (bytes `e8 e7 ec e5 f0 e5 ed ee`) and a cp1252 dash (`0x97`); the file does not decode as UTF-8. Re-write those two spots in UTF-8.

**G5 — «worse» closes.** «the cell is off the list» → «what the count shows: the lever adds drawdown here; next: the F8 columns say why (fired after the trough / rung stop moved); the lighter variant (larger N, shorter H) on R7's month».

**G6 — artefacts and a stale doc.** Commit the timing run's `block-null-parts.csv` (it holds `eq_max_diff_usd`), or drop the «= 0.000000» claim from § 4. `coin.rs` module doc still says skipped fills keep a `-1, 0, 0, …` row; § 2 says they are dropped as on master — fix the doc.

### The new control and the bar

* **`S+never`** (N = 1 000, H = 1 h): sound. `S+off` is an all-zero line, which is «no gate»; only `S+never` runs the pending fold, the members and the blocks on the real month. Add «`gate.f64` pauses = 0 and `blocks.f64` empty» to its pass condition, so a never-firing gate is checked as never firing, not only as equal rows.
* **Bar and looks for 13 cells:** 13 lever cells, controls not counted, V1 waiting does not lower the count: right. 1 000 draws resolve `q_c` in 0.001 steps; 0.05 / 13 = 0.0038 is 4 draws: resolvable. Σ q_c < 0.20 with `q_c` < 0.05 is a screen to R7 and is written so. It is only meaningful after G1: with uniform calendar placement every `q_c` is near 0 and the family bar cannot bind.
* **One pattern for 8 parts:** starts are shared by j; the number and lengths of a coin's blocks come from each part's own `blocks.f64`, so block j can differ in length across phases (pauses: same H, same length; floors: counts can differ). Acceptable; say it in § 4.

### Does any lever read the future?

No, in code: pauses and the bar fold a close at `close + 4 ms` (`apply(t − lat)`); `q24` and `natf` are strictly before the decision; V1's floor now comes from month B and V1 waits for it. The end-of-tape close is folded at its print time and counted (`eot_fires`). The month end `ms1` and S's trough time are read only by the null and the F8 report, not by a lever.

### Seven moves

1. **Speaker off the sentence.** «834 draws/s» checks against the log (8 000 / 1.199 s / 8 = 834); «base re-walk equals G56» has no committed line (G6); «causal» checked in code (holds).
2. **The question vs the number.** `below-null` should answer «beyond refusing as much»; with calendar placement it answers «beyond refusing as many HOURS», mostly empty ones (G1).
3. **Object and whether the data see it.** The object is a coin-period of trading; the null's unit is a calendar period. Map the draw into active time (G1).
4. **Whose words inside the measure.** «≥ 1 pp», «3 parts», «50 %», «half of the cell's refused fills» (G1) are ours; the owner's words name the levers only.
5. **What the bar could see.** Risers counted only in passing parts cannot see a lever that hurts mid coins while missing the worst one (G2a).
6. **Open the sum.** Per part: refused fills cell vs null (G1), blocks per kind, coins hit; per coin: fall / rise over all 8 parts.
7. **Push the way it is not leaning.** The draft now leans «the null is strict»: it is lax in size (G1); the floors are the most exposed (every cell block holds a fill).

### Scope vs owner words

Owner words: «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард». Covered here: «стоп торговлю» (L, D), «стоп лист» (B), «шортлист» (Q, V1; the named month-B list left to the coordinator). «цель по достижению прибыли рискревард»: the executor's deviation stands — not a new cell here; § Scope should name E2's RR / NAT-RR families and that their base was E1, not S.

### Speed first

Measured: null 1.20 s / 8 000 part-draws on 5 synthetic blocks per coin; setup 6.7 s; wall 49.4 s per cell call (mostly reading). Not measured: the floor cells (G3) and the 8 walk calls with 17 cells (`Wall:` in the run report). Levers: sorted intervals + binary search; one `blocknull` call over all 13 cells.

### False positive / False negative

* **False positive (main):** calendar placement under-refuses, so `below-null` and `q_c` favour every cell, the floors most (G1).
* **False negative:** risers in passing parts only hide a lever that hurts mid coins (G2a) — that is a hidden «worse», not a hidden cut; a lever cutting mid coins stays visible in `n_fall` once G2b fixes the threshold.

## Third read (critic, 18.12.2026)

Object: `kb/task/TK-1125/coin-levers-prereg.md` v3 and `src/wickwalk/blocknull.rs` on `t3/tk1125-coin-stop-shortlist-levers` @ 02c7edf77 (commits 2500d6b26, 02c7edf77), read with `git show`; the logs `logs/blocknull-timing-synthetic-13cells.log`, `logs/timing-synthetic-5x4h-block-null-parts.csv`. Not checked out; nothing run. No lever result exists; nothing here is a verdict on the levers.

**Verdict: FIX — one text edit (G7), before the run.** G1 – G6 are applied as asked. The active-time placement leaks nothing into a lever, and «size unmatched» cannot make a cell pass. The § 4 addition («≥ 4 size-unmatched parts → `q_c` not read») is sound for the cell itself. It leaves Σ q_c open, and that is the one way out (G7). After G7 the draft is runnable. No further re-read is needed if G7 is applied verbatim.

Scope vs owner words: 3 of 7 levers here, 3 in the size draft. «цель по достижению прибыли рискревард» is now named in § Scope as E2's RR / NAT-RR families on the E1 base, not on S. A re-run on S is the coordinator's call. Nothing in v3 widens or narrows the scope.
Speed first: measured (synthetic blocks, srv, 3 threads, 13 cells in one call): 5 × 4 h pauses per coin take a null of 1.77 s per cell (564 draws/s over 8 parts) and a wall of 70.9 s. 300 × 1 h blocks per coin take 5.9 s per cell (170 draws/s) and a wall of 118 s, peak 5.5 GB. The 13 separate calls of v2 took ≈ 10.6 min. The 8 walk calls with 17 cells are still not timed; they go in `Wall:` of the run report.

### G1 – G6 checked

| # | status | where / note |
|---|---|---|
| G1 | yes | `placed`: start = `at_active(active, h % tot)`, h keyed on (draw, coin, j); `active_of` = merged `[first, last]` of each window's tape from the cache; length kept in calendar ms, wraps at `ms1`. `merge_floors` merges touching kind-3 hours into runs. `cell_refused` (Σ pause / bar / A2 / NATR skips of `gate.f64`) is printed beside `null_refused_p5 / p50 / p95`. `size_unmatched` = `r50 < 0.5 × cell_refused` and gates `below` (`write_cell`). Data: `active_share_p50` 0.008 – 0.009 (the log), so the calendar placement would have missed by ≈ 100 : 1. G1 is confirmed on the data |
| G2 | yes | `eval`: `rise_cnt` in any part; `n_fall` / `n_rise` on the mean change at `PP` = 1.0 pp; A on `worst3[1]` (ex-UAI), `a_all` printed; § 1 and § 5 say so |
| G3 | yes | sorted, merged intervals and `in_iv` binary search; one call over 13 cells; measured above. 300 × 1 h per coin bounds the floors (a coin is active ≈ 7 h of the month) |
| G4 | yes | the prereg decodes as UTF-8 (`iconv` clean) |
| G5 | yes | «worse» → F8 columns + the lighter variant on R7's month |
| G6 | yes | the parts csv is committed with `eq_max_diff_usd` 0.000000; `coin.rs` doc says a skipped fill is DROPPED |
| `S+never` | yes, in text | § 3: 0 pauses, 0 bars, 0 refusals, `blocks.f64` empty, printed. The unit test (`coin_tests.rs:95`) checks 0 skips, not 0 blocks; the run-time check in § 6.4 holds it. Add «and `blocks.f64` empty» to § 6.4's control line (wording only) |

### Attack on G1's matching

**Does «active time» read the future?** Not for any lever. `active_of` reads the cache's window tapes. They are the same for every cell, fixed before any lever, and read only by the null. No lever's `verdict`, `fold` or `apply` touches them. The null may use the whole part: it is a counterfactual over the same month, like the calendar version it replaces. One note, not a leak. The cache drops the warm-up before a window's first fill (`cache.rs:3`), so a span starts at S's first fill of the window. «Active» therefore means «S holds or adds», which is tighter and closer to the cell's exposure. The asymmetry is the test itself: the cell's blocks start after a close and cover the NEXT windows' first rungs, while a null start inside a span has already passed that span's first fill. The size check prints how far that moves the refused count.

**Can «size unmatched» exclude parts selectively?** Not toward a pass. The flag reads only `cell_refused` and the null's refused-fill distribution. Neither is the cell's drawdown or money, so the flag is not chosen on the outcome. It only removes below-null credits, so the cell's below-null count can only fall. The rule is one-sided on the lax side only (the null refuses too little). Over-refusal, which lowers the null's p5 and is conservative, is not flagged. That is right.

**Is the executor's § 4 addition sound?** For the cell, yes, and it is nearly redundant. With ≥ 4 unmatched parts, below-null is ≤ 4 < 5, so the cell cannot be «carried and selective» whatever `q_c` is. The way out is elsewhere:

**G7 — Σ q_c with unmatched parts (false positive for the OTHER cells; text, before the run).** `q_c` = the share of draws that pass A / carriers / PTB-out (`Eval::pass`). Size matching does not enter it. In a size-unmatched part the null refuses less than half the cell's fills, so a draw rarely cuts the worst coin there, and `q_c` is biased LOW. A «not read» cell then either drops out of Σ q_c or enters it at a deflated value. Both lower the family sum and relax Σ q_c < 0.20 for every other cell. The 8 parts are near-identical, so unmatched-ness will mostly be all 8 parts or none: whole cells, not single parts. Edit, § 4:
  * «A «not read» cell stays one of the 13 looks and enters Σ q_c at 0.05 (the per-cell bar; its own `q_c` is printed beside, marked a lower bound). A cell with 1 – 3 unmatched parts enters with its `q_c`, marked a lower bound, and `parts_size_unmatched` is printed in the same row.» (The alternative is a size-scaled null for those cells only: block lengths × k per part, k = cell_refused / null_p50, ≈ 6 s a cell. Choose one before the run; the 0.05 charge needs no code.)

### Recommended (not a FIX)

* **R1 — the 0.5 bar is lax in size.** In the synthetic run the null's refused fills span p5 – p95 = 220 – 288 around a p50 of 253, so the spread is narrow (±14 %). A cell refusing 1.9 × the null's p50 still counts as «matched» and sits above every draw in size; its below-null may be size. Print `size_ratio` = null_p50 / cell_refused per part. In the README, name the below-null parts with a ratio < 0.8 as «size-lean». Tightening the binding bar to 0.8 is the other way. It would turn a lever that works by hitting busy losing stretches into «not read» (a false negative), so leave it as a printed column.
* **R2** — the optional «random stack close» start column is still unbuilt. It is the only check that separates «after losses» from «after a close». Build it if a cell reaches «carried and selective».

### Seven moves

1. **Speaker off the sentence.** «170 / 564 draws/s», «0.8 – 1.1 %» and «eq = 0» check against the committed log and csv. «S+never passes only with empty blocks» is text plus a run-time print; the unit test does not check blocks.
2. **The question vs the number.** below-null now answers «beyond random blocks in the coin's trading time that refuse at least half as many fills». `q_c` still answers «random blocks of the same shape, whatever their size» (G7).
3. **Object and whether the data see it.** The null's unit is now a coin-period of trading time (window tape spans), the cell's object. It is seen per coin and per part.
4. **Whose words inside the measure.** «half», «0.8», «≥ 4 parts → not read», «0.05 charge» are ours. The owner's words name the levers only.
5. **What the bar could see.** The size flag sees only under-refusal in the part sum over coins. A coin-level mismatch is bounded because blocks stay per coin with the cell's own count and lengths.
6. **Open the sum.** Σ q_c over 13 = matched cells + unmatched cells. The second group's terms are lower bounds (G7). Per part: cell_refused vs the null's p5 / p50 / p95; per cell: parts_size_unmatched.
7. **Push the way it is not leaning.** v3 leans «the null is now matched». It is matched in time and checked in size at 2 : 1, the family sum is not (G7), and a 0.8 bar would be a false-negative trap (R1).

### Scope vs owner words

Owner words: «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард». Here: «стоп торговлю» (L, D), «стоп лист» (B), «шортлист» (Q, V1). In the size draft: «снижение объёма», «смена весов в сетках трейлов», «зависимость объёма от натра». «цель по достижению прибыли рискревард» was run as E2 on the E1 base and is named so in § Scope; a run on S is not in either draft.

### Speed first

Measured: 13 cells in one call, wall 70.9 s (5 × 4 h) to 118 s (300 × 1 h), ≈ 10.6 min before. Not measured: the 8 walk calls with 17 cells. Lever if the floors' real run count exceeds the synthetic bound: none needed (binary search is already in).
