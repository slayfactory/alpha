# TK-1125 turbo-critic, 20.12.2026 — step 0 of the NATR cut-off study: is the count table right, and does it answer the owner

Verdict: **FIX** — the numbers of the table are right (recounted, 0 differences); the sentence over them and the explanation are not, and the table is not the statistic his question asks for.

Owner words: «а че за сделки на первых двух 025 и 035 почему статистика именно в таких метриках и параметрах? что за окна? что за доля окон? как мне это понять?» · «я чет нихуя не понимаю отдай это супер критику на разъеб какая то странная херня пусть проверит» · «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки».

Read: branch `t3/tk1125-vol-cut-r2` @ 0d485b4ed (`step0/step0-counts.md`, `step0-measure.md`, `guard.txt`, `README.md`, `prereg-amendment.md`, `prereg-amendment-2.md`, `tools/p42/tk1125/volcut/volcut_step0.py`, `volcut_labels.py:110`, `src/wickentry/retune/driver.rs:87-123, 470-475, 864-908, 1291-1327`, `src/wickentry/run.rs:349-364, 1070-1078`, `src/wickentry/engine.rs:442-449, 584`, `src/wickfit/bars.rs:143-153, 191-203`), the untracked money tables of the running executor (`tables-label/label-i-3h.md`, `tables-natr/summary-i.md`, head only). Recount: read-only Python over the dumps on srv `/data/tk1125/vol-cut/l-i/{positions.tsv,windows-nat.tsv}` and the NATR files `ctx-n24/<month>/natr/*.f32` (no engine, nothing written to the branch; one temp script `/tmp/tk1125-critic-market.py` on srv). Class i, phase 0, unless said.

## 1. Is the table right (item 1)

Recount of class i, run-H best (cell 1000), phase 0: all 9 bins × 3 months equal `step0-counts.md` (positions 372 / 312 / 187, armed windows 1 508 / 1 633 / 1 019, lowest armed window 0.236 / 0.242 / 0.270 %). The control book (cell 3000) equal as well.

| check | result |
|---|---|
| shares add to 100 % | yes, 100.00 % in each month; denominator = windows with status 0 and ≥ 1 armed second; left out: 11 / 2 / 13 windows that never armed (status 5), 0 other |
| coin-days | right as defined (coin × UTC day of the position's CLOSE, `volcut_step0.py:48`); by the day of the entry they differ by ≤ 1 in one bin (Oct 0.71 – 1: 52 against 53) |
| look-ahead in the ruler | none found: NATR of minute m = mean true range of candles m − 180 … m − 1 (`bars.rs:191-203`), read at the minute of the fill's decision second (the fill print minus the latency, `engine.rs:442`, `driver.rs:115`); windows read the same series at the first armed second (`driver.rs:868`) |
| same NATR, same moment? | **NO.** Same series, two moments: a window is binned once, at its first armed second; a position at its own first fill, up to 2 h later. Of the positions, 58 / 61 / 61 % are in the bin their window armed in, **31 / 26 / 26 % in a higher bin**, 11 / 13 / 12 % in a lower one (Oct / Nov / Dec). The fill comes on a sharp move, and the minutes of that move are already inside the 180 candles: the position ruler is pushed up by the event itself. Not look-ahead; it makes «share of positions» against «share of windows» a comparison of two different measurements |
| what a window is | 120 minutes in 1 505 of 1 508 (October); the order stands in it for a median of 78 seconds of the 7 200 (a tenth of the windows under 37 s, a tenth over 166 s) |
| windows as the exposure | a window count is not time at risk: windows armed above 1 % are 22.1 / 20.7 / 29.5 % of the windows and **30.0 / 23.0 / 31.2 % of the armed seconds** |
| several positions per window | yes, it inflates the high bins. October: 270 of 1 508 windows hold a position (198 one, 52 two, 13 three, 5 four, 1 five, 1 six). Bin > 2 %: 69 positions at the fill ruler; by the arming ruler 58 positions from 33 of 63 windows (1.76 a window with a position; bin 0.25 – 0.35: 5 from 5, 1.0). Top 3 coin-days hold 24 of 69 (35 %); one coin (QUSDT) 20 of 69 (29 %) over two days. Nov: top 3 coin-days 15 of 32 (47 %); Dec 10 of 26 (38 %) |
| overlapping windows | 31 / 29 / 14 positions (8 – 9 %) have their entry inside two windows of the same coin: the window count counts that coin-time twice |
| month of a row | position = the month of its close, window = the month of the context; 1 position of 871 without a window in its month (Nov). Negligible |
| phase | the table is phase 0 only; positions per phase Oct 372 / 347 / 380 / 367, Nov 312 / 292 / 288 / 311, Dec 187 / 209 / 217 / 199 |

Errors in the numbers: 0. Errors in what the columns are said to be: the header «positions / coin-days / armed-window share %» puts two moments and two units in one row with no word about it; `volcut_labels.py:110` prints the money table's row header as «NATR at arming», while the positions in it are binned at the first fill.

## 2. The two claims and the explanation (item 2)

**«NATR above 1 % holds 22 % of the windows but 56 % of the positions (210 of 372)»** — the arithmetic holds for October, phase 0 (333 of 1 508 = 22.1 %; 210 of 372 = 56.5 %). As a sentence it overstates, four ways:

| the same question, measured | Oct | Nov | Dec 1 – 18 |
|---|---|---|---|
| positions above 1 % at the FILL (the claim) | 56.5 % (210 / 372) | 47.1 % (147 / 312) | 53.5 % (100 / 187) |
| the same over the 4 phases, lowest – highest | 50.7 – 59.2 % | 41.8 – 47.1 % | 47.7 – 54.5 % |
| positions whose WINDOW armed above 1 % (same moment as the windows) | 48.1 % (179) | 41.2 % (128) | 48.1 % (90) |
| windows-with-a-position that armed above 1 % (no repeats) | 44.1 % (119 / 270) | 37.3 % (93 / 249) | 45.7 % (69 / 151) |
| windows armed above 1 % | 22.1 % | 20.7 % | 29.5 % |
| armed seconds in those windows | 30.0 % | 23.0 % | 31.2 % |

Fair sentence: windows that armed above 1 % are 22 % of the windows and 30 % of the armed time and give 44 – 48 % of the positions (October); the excess is ×1.5 – 2, not ×2.5, and it is October's number (Nov ×1.8 on windows, Dec ×1.6).

It is a property of the run-H best book, not of the market. The control book (live R2 `ctrl:1`, cell 3000) on the same windows: positions above 1 % 35.5 / 24.6 / 34.5 % on 31.2 / 25.8 / 34.2 % of the armed seconds — proportional, no excess. Share of windows that give a position, by the NATR at arming (October): run-H best 6.6 % (0.25 – 0.35) · 7.9 · 12.1 · 19.9 · 27.3 · 43.4 · 52.4 % (> 2); control 15.4 · 21.2 · 26.4 · 27.5 · 31.5 · 45.5 · 46.8 %.

**«The lowest armed window is 0.236 %»** — holds: one window (MOVRUSDT, October); 2 of 1 508 windows are at or below 0.25 %. Nov 0.242 %, Dec 0.270 %.

**The explanation («the catalogue requires depth ≥ 2 % and ≥ 5 × NATR, plus the NATR rank ≥ 90 %»)** — partly right; it names the smaller two of three causes and omits the one that makes the positions column look as it does:

1. The floor near 0.25 % comes from the list of the 25 most volatile coins of the hour (his «топ 20 монет по волатильности», N = 25 in this book) — a second is armed only for a coin on that list. Measured over the coin-minutes of the month's window coins (141 / 123 / 114 coins, every 5th minute): the whole set is below 0.35 % in 86.9 / 82.4 / 77.6 % of the time; the coins on the list of 25 are at or below 0.18 % in 0.0 %, at 0.18 – 0.25 % in 0.8 / 0.6 / 0.2 %, at 0.25 – 0.35 % in 12.0 / 10.4 / 5.1 %. The list alone gives the floor.
2. The catalogue (rank ≥ 90 %, depth ≥ 2 % and ≥ 5 × NATR) takes the bin 0.25 – 0.35 % from 12.0 / 10.4 / 5.1 % of the list's time to 5.0 / 5.9 / 2.6 % of the windows, and lifts «above 1 %» from 15.3 / 15.6 / 21.3 % to 22.1 / 20.7 / 29.5 %. Which of its two rules does it: not counted (the dumps hold only windows that passed both).
3. Few positions PER WINDOW in the low bins is the book's own entry floor: run-H best puts the rungs no nearer than 2.5 % of the price (`r2:120:2.5:…`, tuned in run H: ours), i.e. 8 ordinary minutes of range at NATR 0.3 % and 1.25 at 2 %. The control book has a floor from the coin's own history (`p15`) and gives 2 – 3 × more positions per low window (15.4 % against 6.6 %). The coordinator's explanation does not mention this.

## 3. Is it the right statistic for «какой натр лучше работает» (item 3)

No. It is a count of pieces, registered before money on purpose (to show which bins are empty before anyone sees a dollar). «Лучше работает» is money, and the money does not follow the counts (run-H best, class i, phase 0, from `positions.tsv`):

| | Oct | Nov | Dec 1 – 18 |
|---|---|---|---|
| all positions, net $ | 372 · 4 860 | 312 · 3 002 | 187 · 2 269 |
| above 1 %: share of positions · share of the net | 56 % · 40 % (1 922 $) | 47 % · 66 % (1 980 $) | 53 % · 87 % (1 965 $) |
| net per position, above 1 % · at or below 1 % | 9.2 $ · 18.1 $ | 13.5 $ · 6.2 $ | 19.7 $ · 3.5 $ |
| at or below 0.5 %: positions · net | 28 · +395 $ | 35 · +95 $ | 15 · −296 $ |
| October «above 1 %» share of the net in the other 3 phases | 35 % · 35 % · 31 % | | |

October and the two later months point opposite ways for «above 1 %». This is a reading of the dump, not a verdict: the registered reading (PS-1433 read rule (a) – (f), Z / Z′, the re-deal) is the executor's, still running.

Missing for him to read it, all of it already asked for by PS-1433 «Tables» and partly on disk (`tables-natr/table1-i.md`, `summary-i.md`): his four edges 0.5 / 1 / 1.5 / 2 as «>», «<» and the six bands; per row and month «kept / thrown»: positions, net $, win rate, net per position, month drawdown with a reset; the spread over the 4 phases; the best coin's share. To add to that table, because of § 1: (i) the bin of a row named by its moment («at the entry»); (ii) the exposure as armed seconds, not windows; (iii) windows with ≥ 1 position beside positions; (iv) the control book beside the run-H best, since the skew is the book's.

«Ours» conditions that shape the table (В-350): the step-0 table drops nothing (372 = 372, 0 unknown). Upstream, unchanged and label-only in PS-1433 row N8: the catalogue rank ≥ 90 % and its depth rule (ours, V1 / V4) and the list of 25 (his notion, N ours). Together they leave the study blind below 0.25 % (0 positions) and thin at 0.25 – 0.35 % (1 – 5 positions a month), where the window coins spend 78 – 87 % of their time: no row of this study can say «low NATR works» or «does not». Not in the Drop basis table at all: the 2.5 % entry floor of the run-H best book — ours (a run-H tuned value), it removes low-NATR positions (28 against 99 at or below 0.5 % in October, run-H best against control; the books differ in more than the floor, so the split by the floor alone is не посчитано) and has no one-axis profile in Part 3 (only top-N, the range gate, the sigma floor).

## 4. For the owner, in Russian (item 4)

> 1. Окно — 2 часа по одной монете после глубокого прокола из каталога. В октябре таких окон 1 508.
> 2. Окно «в работе» — если хотя бы секунду робот держал в нём заявку: монета в списке 25 самых волатильных за час и прошла фильтры. Обычно заявка стоит 78 секунд из 7 200.
> 3. Позиция — одна сделка от первого входа до полного выхода. В октябре их 372; в 82 % окон нет ни одной, в остальных от 1 до 6.
> 4. NATR — средний размах минутной свечи за последние 3 часа, в процентах цены. У окна он взят в момент первой заявки, у позиции — в момент входа. Это два разных момента: у 31 % позиций NATR к входу уже перешёл в строку выше.
> 5. «Доля окон» — сколько окон из 1 508 началось при таком NATR. Строка 0.25–0.35 %: 76 окон (5 %) и 5 позиций.
> 6. Внизу пусто по двум причинам. Робот берёт только 25 самых волатильных монет часа, у них NATR почти не бывает ниже 0.25 %, хотя все монеты с окнами вместе 87 % времени стоят ниже 0.35 %. И вход этой книги стоит в 2.5 % цены от уровня: при NATR 0.3 % это 8 обычных минут хода, при 2 % — чуть больше одной.
> 7. Таблица считает штуки, не деньги. На вопрос «какой NATR лучше работает» она не отвечает.
> 8. Деньги (один из четырёх прогонов): выше 1 % в октябре 210 позиций из 372, но 1 922 $ из 4 860 $; в ноябре 147 из 312 и 1 980 $ из 3 002 $; в декабре 100 из 187 и 1 965 $ из 2 269 $.
> 9. Смотреть надо таблицу по вашим порогам 0.5 / 1 / 1.5 / 2: «оставили / выкинули» — позиций, долларов, доля прибыльных, просадка за месяц с обнулением.

## FIX list

| # | fix | where |
|---|---|---|
| X1 | do not put «share of positions» against «share of windows» in one sentence: name the moment of each, and give the same-moment pair (positions by the window's arming NATR) and the armed-second share | the coordinator's message; README label section |
| X2 | row header «NATR at arming» of the money table → «NATR at the entry (first fill)» | `volcut_labels.py:110` (the executor, text only, no rerun) |
| X3 | every «above X» sentence carries the three months and the phase spread, never October alone | the coordinator's message |
| X4 | the explanation of the empty low bins names the three causes of § 2 with their counts; the 2.5 % entry floor is said to be ours | the coordinator's message; README |
| X5 | beside positions print windows with ≥ 1 position and the top coin-day share per bin (repeats: 35 – 47 % of the bin > 2 % in 3 coin-days) | README table 2 (from the dumps, no engine) |
| X6 | show him money, not counts: table 1 of PS-1433 on his four edges, with the control book beside the run-H best | the executor's report |

Not a FIX of the registered step: L-1052 stays as measured; nothing in it is a wrong number.

## Record lines

Scope vs owner words: his questions are answered as asked — «что за окна», «что за доля окон», «почему именно в таких метриках» (a count registered before money, not the answer to «какой натр лучше работает»), «как мне это понять» (§ 4, 9 lines); «странная херня» checked by a recount: 0 wrong numbers, 2 wrong labels, 1 overstated sentence, 1 incomplete explanation. Ours inside the measure, named: the 3-h one-minute ruler, the moment of each bin, the 2.5 % entry floor, the catalogue rules.
Speed first: n/a — read only, no engine; the recount is three Python passes over two dump files (< 10 s each) and one sampled pass over the NATR files (< 90 s) on srv.
Drop basis: 11 conditions, 0 checked as detectors, 11 only label (PS-1433 / PS-1434; step 0 removes 0 positions and 0 cells); outside the table, ours and unchecked: the 2.5 % entry floor of the run-H best book — no row, no profile, its count against the control 28 vs 99 positions at or below 0.5 % in October (floor alone: не посчитано).
False positive: «above 1 % = 56 % of the positions on 22 % of the windows» is October, phase 0, two moments mixed; same moment 48 %, by armed time ×1.6, control book ×1.1; 3 coin-days hold 35 – 47 % of the bin > 2 %.
False negative: «the low bins are empty» is the list of 25 and the book's 2.5 % floor, not the market — the window coins are below 0.35 % in 78 – 87 % of their time; the study cannot see whether low NATR works.

## Development

- What works: the ruler is clean (no look-ahead, 0 unknown), the bins are fixed and his edges are in them, the dumps let every table be rebuilt without an engine.
- Why the picture looked strange: two moments in one row, windows used as exposure, and a book whose entry distance is a fixed percent of the price.
- Next, by cost: (a) from the dumps, no engine — table 2 with the arming-moment bin, armed seconds, windows with a position, top coin-day share; (b) one engine profile — the entry floor (2.5 % against 1.5 / 2 / 3 % and `p15`) per NATR bin, to split «low NATR does not work» from «this book does not enter there»; (c) his answer to «NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?» (README Next 5) before any edge is read as his.
