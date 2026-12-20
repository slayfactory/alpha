# TK-1125 turbo-critic, 20.12.2026 — the NATR cut-off grid: attack of the plan and the mechanism for the spec

Brief: «пр отсечку по волатильности имел в виду какой натр лучше работает … >n >n*2 >n*3 >n*4 … больше 05 натр, больше 1 натр, больше 1.5 натр, больше 2 натр … или не больше а меньше … или И меньше И больше, если в диапазоне натра будут лучшие варики» · «нельзя делать процентили. потому что если рынок тихий мы берем верх процентиля и все равно это ТИХО» · «нет все хуйня. я про что то что сделает нормальную сетку и не будет таким же тупым как процентиль, потому что он очевидно тут не подходит» · «попроси турбокритика придумать в спеку механизм убежительный».

Read: the plan in `kb/task/TK-1125/retune/result/vol-cut/README.md` (branch `t3/tk1125-volatility-cutoff-grid` @ 38a45cd7a, lines 10 – 15), the prior record § 3 – 4, `SPEC.md` § 1, § 6, the NATR code (`src/wickfit/bars.rs:191-212`, `src/wickfit/events/bars.rs:87-118`, `src/wickentry/run.rs:992-998`), `result/run-h/wall.txt`, `run-h.md:41, 51`. Nothing ran; one local count over a stored table (`kb/task/TK-1125/data/setups/events.csv`, 3 779 catalogue wicks 12.2025 – 13.11.2026, NATR at the wick minute, the same 180-candle NATR). Verdict: **FIX** (the plan), mechanism below, spec text in § 4.

## 0. The scale, measured (item 1, last question)

NATR in the code = the mean true range of the 180 one-minute candles before the minute, a share of the price (`bars.rs:191`). At the catalogue-wick minute (the coin is in the top tenth of the cross-section there):

| NATR, % of the price | events above | share |
|---|---|---|
| > 0.18 | 3 778 | 100.0 % |
| > 0.25 | 3 687 | 97.6 % |
| > 0.35 | 2 910 | 77.0 % |
| > 0.5 (his) | 1 318 | 34.9 % |
| > 0.71 | 528 | 14.0 % |
| > 1.0 (his) | 196 | 5.2 % |
| > 1.5 (his) | 57 | 1.5 % |
| > 2.0 (his) | 25 | 0.7 % |

Median 0.43 %, largest 4.02 %. Per month: median 0.39 – 0.51 %; events > 1.5 %: 0 – 8 a month (Oct 5, Nov 1 – 13: 0); > 2.0 %: 0 – 5 (Oct 2, Nov 0). At fills the level is higher: P5c «1 NATR ≈ 0.75 %» (one month, 14.10 – 13.11). **So his 0.5 and 1 are reached; 1.5 and 2 are reached by 0 – 8 catalogue wicks a month.** The share of POSITIONS per edge at the decision second, per tune month: «не посчитано» — the count that decides is `natr3_pct` of `positions.tsv` of the three no-cut cells (`--dump-pos`, already coded).

Two physical marks of this strategy on the same axis (code, not data):
- **0.4 %** — the catalogue takes a wick of depth ≥ 2 % AND ≥ 5 × NATR (`events/bars.rs:116-118`, z = wick / (NATR × price); checked on 2 000 rows: depth / NATR / z = 1.000, 0.92 – 1.05). Below 0.4 % a 2 % wick is enough; above it the wick must be 5 × NATR deep: 5 % at NATR 1 %, 10 % at NATR 2 %. This is why the top of his ladder is thin, and the catalogue median (0.43 %) sits on the knee.
- **2.5 %** — the best book's floor under the rungs (E2). Floor / NATR = how many ordinary minutes deep the entry is: 10 at 0.25 %, 5 at 0.5 %, 2.5 at 1 %, 1.25 at 2 %.

Open, one line to the owner (not blocking, no cell depends on it): his 0.5 / 1 / 1.5 / 2 fit a five-minute-candle NATR better than ours («модель» √5: his ladder on five-minute candles ≈ 0.22 / 0.45 / 0.67 / 0.89 % of ours = 99 / 45 / 17 / 7 % of the wicks above). Question: «твой NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?» Until answered: ours (1-min, 180), the five-minute equivalent printed beside each edge as «модель».

## 1. The plan attacked

| # | part of the plan | finding | count |
|---|---|---|---|
| A1 | ladder ×1.5 from 0.1: 0.1, 0.15, 0.22, 0.34, 0.5, 0.76, 1.1, 1.7, 2.6 | a constant ratio is right for a volatility ruler; the START and the 9 values are arbitrary. 5 of 9 edges border ≤ 1.1 % of the wicks each (0.1: 0, 0.15: 0, 0.22: 28 below; 1.7: 40 above, 2.6: 13 above); 4 edges work | 5 of 9 idle |
| A2 | same | it does not contain his numbers: «больше 1 натр» is answered by a cell «> 1.1», 1.5 by 1.7, 2 by 2.6. An «ours» in place of his words | 1 of his 4 edges present (0.5) |
| A3 | 55 forms a centre | the 55 are sums of 10 bins, not 55 looks; read as 55 cells and picked by the best, they are a garden of forking paths with no noise measure over the pick | 165 cells, 10 bins |
| A4 | merge bins with < 30 positions in ANY tune month | (i) the surviving edges follow the sample: a quiet month fills the low bins and merges the high ones — the percentile through the back door; (ii) the counts differ by centre and class (per month ≈ 370 / 302 / 204 the best book, 288 / 188 / 130 the centre, `run-h.md:41, 51`), so each centre gets its own grid and «≥ 2 of 3 centres» compares different bands; (iii) Dec holds ≤ 204 / 30 = 6 bins (the centre 4), so the ladder collapses to 4 – 6 bins whatever is written; (iv) 30 positions is not a noise measure: 3 coins carry 37 % of the money (Nov 48 %), 30 positions can be 3 coin-days | 10 bins → ≤ 4 – 6 |
| A5 | pass 2, ×1.2 around the best band | an overfit machine: placed after the look, bins ≈ ⅓ of an already thin bin (≈ 14 positions a bin in Dec before the zoom), 12 + forms added where the noise maximum lives | — |
| A6 | «works better» = 3 of 3 months + leave-one-month-out | a form with no effect passes «better in 3 of 3 months» with chance 1 / 8; over 55 forms (≈ 10 independent bins) at least one false label is expected in pass 1 alone. The 4-phase band is the same market at 4 clock offsets: it measures clock fragility, not sampling noise | 1 / 8 a form |
| A7 | 3 h vs 24 h chosen by eta² in 9 of 9 (`README.md:14`) | the ruler is picked by which one separates the money better = a fork on the outcome; and eta² of per-position net $ is driven by the few largest positions | — |
| A8 | «NATR at the moment the window arms» (`README.md:10`) vs the code | the bound ANDs the armed SECONDS (the minute NATR at the decision second), the dump has two different moments (`positions.tsv` first fill; `windows-nat.tsv` first armed second). One must be named primary before the run | 2 moments |
| A9 | class-i windows only | every class-i window already passed two RELATIVE filters (catalogue rank ≥ 90 %, top 20 / 25 by rank): his objection «все равно это ТИХО» applies to them, and they truncate the absolute axis from below. The absolute ladder must be read on the open set as well, and the absolute floor those filters imply printed per month | V1, V3, V4 |

What survives of the plan: absolute edges in % of the price fixed before any money; the same ladder for 3 h and 24 h (same unit); the label table before any cell; the NATR bound code (`nlo` / `nhi` / `nsrc`, `--dump-pos`).

Which NATR. **Primary: 3 h (180 one-minute candles) at the decision second** — it is the ruler already inside his «топ 20 монет по волатильности» list and the catalogue, it is stored per minute per coin, a live order can read it, and it was blind-checked for look-ahead (P5c: 1 067 fills, equal within 6e-8, every candle ends before the decision minute). The run-up of the same move is inside the 180 candles: a 2.5 % approach adds ≥ 2.5 / 180 = 0.014 % (3 % of the median) — stated, not corrected. **24 h: a second column at the same edges, never a second search.**

## 2. The mechanism: a fixed ruler, additive bins, one re-deal null

1. **Ruler.** NATR3 = mean one-minute true range over the 180 candles before the minute, % of the price, at the decision second of the position's first fill. One unit, every month, class and coin.
2. **Edges — eight numbers, fixed now, never moved, never merged: 0.18, 0.25, 0.35, 0.5, 0.71, 1.0, 1.5, 2.0 %.** Rule that produces them: his four numbers verbatim (0.5, 1, 1.5, 2); where two neighbours differ by more than ×1.5 the geometric middle is inserted (0.71); below his lowest the ladder continues by ÷√2 (0.35, 0.25, 0.18) to the last edge with a catalogue wick under it (1 of 3 779 below 0.18). Why a ratio: what NATR changes in this strategy is floor / NATR and wick / NATR, both ratios; √2 is the coarsest ratio that keeps his 0.5 / 1 / 2 on the ladder with one edge between each pair. Not finer: the sample (≈ 130 – 370 positions a month over 9 bins), not the ruler, is the limit. An empty bin prints 0 and stays.
3. **Ruler guard (one count, no money).** The NATR of the odd minutes against the even minutes of the same 180, at every position's decision minute: the typical relative difference s (= two standard errors of a full 180-candle reading). If s > 41 % (the ladder step), the three half-step edges 0.18, 0.35, 0.71 are dropped before any money is read; no other change is allowed. Expected 15 – 20 % («модель»: TR spread ≈ its mean).
4. **Bins before cells.** `positions.tsv` of the no-cut cell of each centre → 9 bins × calendar month × phase: positions, coin-days, coins, net $, win rate, worst position. Every «>», «<» and band is a sum of adjacent bins: 8 + 8 + 28 = **44 forms**, by addition.
5. **The form is not chosen by eye.** For a form R and month m: S(R, m) = − (net $ of the positions outside R) per 30 days = the money the cut saves. **Z(R) = the smallest S over the three months.** Z > 0 = the thrown-away part lost money in every month.
6. **Noise = re-deal.** Blocks = coin × UTC day. 1 000 times: the positions stay in their blocks with their money, the NATR values (kept in their own block order) are dealt to other blocks of the same month; all 44 forms are recomputed and the LARGEST Z of the re-deal is kept. This one number pays for the whole search over «>», «<» and bands; a thin form cannot pass it, so no minimum-sample number is needed.
7. **Read rule (written before the numbers).** A form is labelled «cuts a loss» only if all hold: (a) Z > 0 in each of the 4 phases; (b) its median-phase Z is above the re-deal maximum in ≥ 950 of 1 000; (c) plateau: each one-step neighbour (an edge moved one ladder step) has Z > 0; (d) the same direction with edges within one step in ≥ 2 of 3 centres; (e) leave one month out: the largest-Z form of two months has S > 0 in the third, 3 of 3 folds; (f) the engine cell of the form has net ≥ the no-cut cell in 3 of 3 months. Second label «cuts drawdown»: the same six with Z′ = the smallest over months of (net / month drawdown of the kept book − the same of the whole book), month drawdown from 0 each month. (a) – (e) hold and (f) fails → «slot-driven». Otherwise «not distinguishable at this step»; the no-cut book stays.
8. **His four edges are printed whatever the labels say** (table 1: > and < at 0.5 / 1 / 1.5 / 2 and the six bands between them), with, per row and month: positions kept / thrown, coin-days, net $ kept / thrown, win rate kept / thrown, the worst month of each part, month drawdown whole / kept, the best coin's share of the kept net, the 4-phase min … max.
9. **Engine cells** = the 44 forms × 3 centres (`nlo` / `nhi`, `nsrc=3`) + 3 no-cut dumps = 135 a window set; they show the one-position effect (positions taken because the slot was free) and feed (f) — they are not ranked. 24 h: the label table only, same edges; a form that passes on 24 h and not on 3 h is reported as «slow ruler only», no label, a path.
10. **Trials.** One family of 44 forms a centre, paid by the re-deal maximum; every label reads «best of 44 forms × 3 centres, on 3 tune months, 0 untuned days»; 132 engine cells a window set join the Chronicle counter. Nothing is dropped: a cut becomes a rejecting condition only at a value he names after table 1.

## 3. Cost (item 3)

Base, measured: `wall.txt` 162.0 s for 241 cells × 4 phases × 3 months, class i (4 190 windows), 8 threads; run G 5 cells 47.2 s class i, 109 s open (README facts). Model («мой расчёт», ±2 ×): fixed ≈ 45 s a class-i run + (162.0 − 47.2) / 236 = 0.49 s a cell; the open set ×3.03 by windows.

| design | cells a window set | class i | open | i + ii + iii + iv + open |
|---|---|---|---|---|
| the plan, pass 1 (+ pass 2 unknown) | 165 | ≈ 125 s | ≈ 350 s | ≈ 13 min |
| this mechanism | 135 | ≈ 111 s | ≈ 304 s | ≈ 12 min |

Reducers ≤ 31.1 + 28.7 s (measured for a 45 039-cell pool); bins, the 1 000 re-deals and leave-one-month-out are arithmetic over ≤ 874 positions × 4 phases × 3 centres: under 5 s («модель»). The 24-h series write and `--dump-pos`: «не измерено». A NATR bound only removes armed seconds, so a cut cell never costs more than its no-cut cell. Wall is not the difference between the designs; the trial count and the noise measure are.

## 4. Spec text to paste (amendment to PS-1432; English, the owner's words verbatim)

> ### The NATR cut-off (ladder, forms, read rule) — written before any money is read
>
> **Owner words.** «пр отсечку по волатильности имел в виду какой натр лучше работает … >n >n*2 >n*3 >n*4 … больше 05 натр, больше 1 натр, больше 1.5 натр, больше 2 натр … или не больше а меньше … или И меньше И больше, если в диапазоне натра будут лучшие варики» · «нельзя делать процентили. потому что если рынок тихий мы берем верх процентиля и все равно это ТИХО».
>
> **Ruler.** NATR3 = the mean true range of the 180 one-minute candles that end before the minute, in % of the price (`src/wickfit/bars.rs` `natr_one`), read at the decision second of the position's first fill (`positions.tsv` `natr3_pct`; the engine bound `nlo` / `nhi`, `nsrc=3`, reads the same minute). NATR24 (1 440 candles, same unit) is a second label column at the same edges, never a second search. No percentile, rank or sample-derived edge anywhere on this axis.
>
> **Edges (8, fixed, never moved or merged): 0.18, 0.25, 0.35, 0.5, 0.71, 1.0, 1.5, 2.0 % of the price.** His four numbers verbatim; the geometric middle where two neighbours differ by more than ×1.5 (0.71); ÷√2 below his lowest (0.35, 0.25, 0.18). An empty bin prints 0. Beside each edge: floor / NATR (2.5 % / edge = 14, 10, 7, 5, 3.5, 2.5, 1.7, 1.25 ordinary minutes) and the five-minute-candle equivalent ×√5 («модель»).
>
> **Step 0, counts only (no money).** (i) Positions and coin-days per bin × calendar month × window class × centre. (ii) The share of armed windows per bin per month, and the lowest NATR3 that passed the catalogue rank ≥ 90 % and the top-N list in each month (the absolute floor the relative filters imply). (iii) Ruler guard: NATR of the odd against the even minutes of the same 180 at each decision minute, typical relative difference s (= two standard errors of a full reading); if s > 41 % the edges 0.18, 0.35, 0.71 are dropped. Nothing else may change after step 0.
>
> **Forms.** 9 bins; every «>», «<» and band is a sum of adjacent bins: 8 + 8 + 28 = 44 forms a centre. Centres (3): run-H best book, run-H rank 7, live R2 `ctrl:1`. Window sets: class i and the open set (classes ii – iv as run G, each alone). Tune months only: Oct, Nov, Dec 1 – 18 2026; Feb – Jul are not read.
>
> **Measure.** S(R, m) = − (net $ of the positions outside form R in month m) × 30 / days: the money the cut saves. Z(R) = min over the three months of S(R, m). Z′(R) = min over the three months of (net / month drawdown of the kept book − net / month drawdown of the whole book); month drawdown starts from 0 at each calendar month («не мы пока считаем по месяцам. с обнулением»); realised until the marked drawdown D1 of run I exists, then D1.
>
> **Noise (re-deal).** Block = coin × UTC day. 1 000 seeded re-deals a centre × phase: within each month the blocks keep their positions and money, the NATR values (each block's values kept together, in order) are dealt in sequence to the blocks in a new random order; the 44 forms are recomputed and the largest Z (and Z′) of the re-deal is kept.
>
> **Read rule.** A form is labelled «cuts a loss» iff: (a) Z > 0 in each of the 4 phases; (b) its median-phase Z exceeds the re-deal maximum in ≥ 950 of 1 000; (c) every one-step neighbour (one edge moved one ladder step) has Z > 0; (d) the same direction with edges within one ladder step in ≥ 2 of 3 centres; (e) leave one month out: the largest-Z form of two months has S > 0 in the third, 3 of 3 folds; (f) its engine cell has net ≥ the no-cut cell in 3 of 3 months. «Cuts drawdown» = the same with Z′. (a) – (e) without (f) = «slot-driven». Otherwise «not distinguishable at this step». A label on NATR24 and not on NATR3 = «slow ruler only», no label. No pass 2, no finer step, no merge.
>
> **Tables.** Table 1, always: his edges — «>» and «<» at 0.5 / 1 / 1.5 / 2 and the six bands between them. Table 2: the 9 bins. Table 3: the 44 forms with Z, Z′, the re-deal count, the neighbours. Per row × month × centre × class: positions kept / thrown, coin-days, coins, net $ kept / thrown, win rate kept / thrown, the worst month of each part, month drawdown whole / kept, the best coin's share of the kept net, the 4-phase min … max; from the engine cell: positions taken because the slot was free and their net $. Per coin: counts only.
>
> **Cells and trials.** 44 forms × 3 centres + 3 no-cut dumps = 135 cells a window set (`nlo`, `nhi`, `nsrc=3`; `--dump-pos` on the no-cut cells). The engine cells are not ranked. Every label reads «best of 44 forms × 3 centres, 3 tune months, 0 untuned days»; 132 cells a window set join the trial counter. The chosen form goes to Feb – Jul once, inside the frozen book.
>
> **Nothing is dropped by this study.** A NATR cut becomes a rejecting condition only at a value the owner names after table 1.
>
> #### Drop basis
>
> | # | condition | whose notion | formula, units | checked as a detector | removes |
> |---|---|---|---|---|---|
> | N1 | NATR bound at 0.5 / 1 / 1.5 / 2 («>», «<», between) | his: «больше 05 натр, больше 1 натр, больше 1.5 натр, больше 2 натр … или не больше а меньше … или И меньше И больше» | NATR3 in % of the price strictly above `nlo` and below `nhi` at the armed second | not checked; the measure is his own word, the candle and period are ours (question open) | per cell: positions outside the form, printed; 0 from any result book — a variant beside the no-cut cell |
> | N2 | NATR bound at 0.18 / 0.25 / 0.35 / 0.71 | notion his, values ours | as N1 | not checked | as N1; label only |
> | N3 | the ruler: one-minute candles, 180, read at the decision second | ours | mean TR / price, % | look-ahead blind-checked (P5c, 1 067 fills); as a detector of «волатильность» not checked | 0 |
> | N4 | NATR24 column | ours | mean TR / price over 1 440 candles, % | not checked | 0, label |
> | N5 | ruler guard | ours | s > 41 % drops edges 0.18, 0.35, 0.71 | n/a | ≤ 3 edges = 24 of 44 forms a centre (5 edges leave 20), before any money; counted |
> | N6 | re-deal bar, ≥ 950 of 1 000 | ours | count of re-deals whose largest Z is below the form's Z | n/a | 0; decides a label word |
> | N7 | 4 phases, neighbours, ≥ 2 of 3 centres, leave one month out, engine sign | ours (month reset his) | read rule (a) – (f) | n/a | 0; decides a label word |
> | N8 | relative filters upstream: catalogue rank ≥ 90 %, top 20 / 25 by hour rank | V3 his («топ 20 монет по волатильности»), V1 / V4 ours | prior record § 3, V1, V3, V4 | V1 as wick frequency only | unchanged; their absolute floor per month printed in step 0 (ii) |
>
> Drop basis: 8 conditions, 0 checked as detectors, 8 only label (0 reject a trade; N5 may remove ≤ 3 edges before money, counted).

## FIX list

1. `kb/task/TK-1125/retune/result/vol-cut/README.md:12` (branch `t3/tk1125-volatility-cutoff-grid`) → replace the ×1.5 ladder, the merge at 30 and pass 2 by the § 4 text (8 edges with his four verbatim, no merge, no zoom).
2. `README.md:14` → drop the eta² choice of the NATR source; 3 h primary, 24 h a label column.
3. `README.md:10` → name the moment: the decision second of the first fill (= the minute the bound reads); `windows-nat.tsv` (first armed second) only for step 0 (ii).
4. `README.md:15` → read rule: replace «lowest phase above the neighbour's highest in 3 of 3 months» by Z, the re-deal maximum and (a) – (f).
5. New Rust reducer (В-339; `src/wickentry/retune/` or `alpha-wick`): bins, 44 forms, Z / Z′, the seeded block re-deal, leave-one-month-out from `positions.tsv`; a test with a planted effect (a bin that loses in 3 of 3 months must be labelled; shuffled NATR must not, ≤ 50 of 1 000).
6. Step 0 (i) – (iii) before the registration is closed; the amendment text is registered with `psec add --prereg` before the label run.
7. To the owner, one line, not blocking: «твой NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?»

## Record lines

Scope vs owner words: the mechanism answers his question in his units and his numbers (0.5 / 1 / 1.5 / 2 as cells verbatim; «>», «<», band), with no percentile edge; ours inside it, each named: the candle and period of the ruler, four fill-in edges, the re-deal bar, the read rule. No run, no code, no check month.
Speed first: n/a — read only, one local count over a stored 3 779-row table; the design's wall is sized from the measured 162.0 s / 241 cells: ≈ 12 min for all five window sets, one engine.
Drop basis: 8 conditions, 0 checked as detectors, 8 only label (no trade rejected; the 19 conditions of the prior record carry over unchanged).
False positive: n/a — a protocol before a run; the chance this design must beat is counted: 1 / 8 a form for «3 of 3 months», 44 forms a centre.
False negative: n/a — no result; the risk is named: with ≈ 130 – 370 positions a month the re-deal bar can miss a real cut of a few positions (his «> 1.5», «> 2» hold 0 – 8 catalogue wicks a month) — table 1 prints them regardless.

## Development

- **What works in the plan, and why.** Absolute edges and a label table before cells: they separate «what a cut throws away» (exact, additive) from «what the engine takes instead» (the one-position slot). Kept.
- **Next variants.** (a) the ruler on five-minute candles if he says his numbers are from that screen — one more series, the same mechanism; (b) NATR at the hour boundary (the top-20 list's own reading) as a third label column; (c) the catalogue's relative rank ≥ 90 % replaced by an absolute NATR floor — the direct answer to «все равно это ТИХО», a new window build per level (LATER in the spec); (d) the bound crossed with the 1-s range gate V6, the largest remover by count, after its one-axis profile.
- **Outsiders kept alive.** The ×1.5 ladder: its four working edges (0.34 / 0.5 / 0.76 / 1.1) are within 10 % of four of the eight here, so its label table is not wasted. NATR24: may read the coin's character better than the moment — a column now, a search only on his word. «NATR over costs» and the wake-up ratio: rejected by him as answers to this question, alive as separate rows.
