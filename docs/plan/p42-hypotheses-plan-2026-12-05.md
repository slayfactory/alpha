# P-42 — hypotheses plan to boost the base (05.12.2026)

Owner (verbatim, 05.12): «мне нужно нагенерить каких нибудь гипотез для прокачки стратегии. глянь на все что мы уже сделали / посмотри на все что когда либо давало плюс и предположи что может еще бустануть / можешь этим вдохновляться https://www.youtube.com/watch?v=pCAV89Niux8&t=101s / состоавляй план и как составишь я сделаю клир»

Base = В-254 + В-255 (R2 keys L-567, nc24 = 190 000, s = 2,5, lev 5): 436 trades, +763 $, Sharpe 2,39, dd 112 $. Money structure (TK-865, lev 5): wins 246 · +2 473 $, losses 155 · −433 $, **stops 35 · −1 277 $ (1,7× the profit)**; lots exit by return-to-level 528 of 680, trail 113, stop 39; rt fees ≈ 164 $ (TK-817).
Video transcript: `C:/visual projects/speechless/output/youtube/01 - Как РАСКАЧАТЬ депозит НА СКАЛЬПИНГЕ … [pCAV89Niux8]/` (.md, .guide.md with screenshots). Inventory of everything tried: coordinator reader report 05.12 (sections A–D) — summarised in «Already done» below.

## What the video says that maps onto our engine

1. «Сам боковик неактивный … активность появляется прямо перед самим моментом пробоя» — tape activity at the boundary just before the break. Our TK-849: break within 60 s 70,3 % vs 58,6 % (p 0,007, ~12 cells), phase 2 never run.
2. «заходим, сделка идет сразу … нам сразу нарисовало плюс, мы его закрыли» — a good breakout pays at once; no progress = wrong trade. Our median trade is 51 s.
3. «если монета просто запилом растет, но нет там 100 миллионов оборота, натро нету … участника нету, это бесконечный запил» — select coins by $ turnover + volatility + a visible participant. Ours: quiet coins (NATR30 ≤ 3 %) ≈ 0 $ in TK-863 / 866 / 867 / 869 — three times; NATR alone failed A2; $ turnover never tested (nc24 is a trade count).
4. «стоп переставлял сразу безубыток» after a timeframe transition; «заранее ставить лимитки на закрытие, потому что импульс бывает секундный».
5. «на 15 секундке, на 5 секундке это может выглядеть как небольшой треугольник» — compression before the break.
6. Cascade: «чтобы между этими хайами и лоями не было огромной процентной» gap.
7. Densities (плотности) at / beyond the level: «участник ставил плотность … стоп сразу ставлю за плотность».
8. «скальпить одну монету … собирать разные ситуации на одной монете» — repeat setups on the same coin after a win.

## Hypotheses, ranked (expected $ × mechanism × cheapness)

| # | hypothesis | mechanism | what it attacks | source | cost |
|---|---|---|---|---|---|
| H1 | **Limit exit at the level instead of the taker return exit (rt)** | rt fires on 528 of 680 lots; a maker exit at L saves the taker fee and the spread | ≈ 164 $ fees (TK-817), up to +20 % of Σ | inventory D, video 4 | engine key + one batch |
| H2 | **Activity burst at the boundary right before entry** (TK-849 phase 2: Z0,6 / W5 (3, 10) / K3 (2, 5), 5 cells) | real breaks are preceded by a burst of taker sells in the zone; quiet approaches return | losses + stops | video 1, TK-849 | prereg + one batch (keys exist?) |
| H3 | **No-progress exit «сразу в плюс»**: if МПП < x NATR within T s (T 10…60 s, x 0,3…1), close; dissection first: do stops/losers show no progress in the first seconds vs winners? | a breakout that does not run at once is absorbed | losses 155 · −433 $ and part of 35 stops | video 2, TK-850/851 «time exit for the early lot» never run | tape dissection (cheap) → key → batch |
| H4 | **Skip must consume the setup** (engine fix) | filters «skip» currently re-enter the same level 0–27 min later (TK-867: 42/42) — every skip filter is mis-measured | infrastructure for H5, H6, H9 | TK-867 | engine key + test |
| H5 | **Quiet «запил» coin without a participant**: NATR30 ≤ 3 % AND low $ turnover 24 h (and/or no activity burst) → skip (with H4) | the video's selection rule; quiet coins are ≈ 0 $ in four of our tasks, NATR alone too blunt | ≈ 206 trades with Σ ≈ −69 $ | video 3, TK-863/866/867/869 | dissection of $ turnover × NATR → prereg → batch |
| H6 | **Quiet last hour before the signal** (L-685: winners follow a quieter last hour, p 0,001 A / 0,37 B) | a coiled spring: compression before a level break | entry selection | inventory B | prereg + batch (with H4) |
| H7 | **Breakeven after the first take / after a new 30m candle** (key `bm` exists: 2 = after the 2nd take, 3 = beyond the level); check the Chronicle first (В-213) | protect lot 2 once the move is confirmed | stops on trades that were in profit first | video 4 | Chronicle check → batch |
| H8 | **Compression before the break**: range of the last 5–15 min (5 s bars) narrowing into the level (triangle) vs wide chop | energy build-up; the video's 5 s triangle | entry selection | video 5 | dissection → hypothesis |
| H9 | **Cascade compactness**: % gap between successive lows of the setup; skip cascades with a big gap (TK-863 H7: 3+ pivots −113 $, C4 member cap «не ясно») | a stretched cascade has used its sellers | stops | video 6, TK-863 | static on TK-863 features → cell with H4 |
| H10 | **Densities at / beyond the level** (Binance depth from srv collectors, if history exists): big bid wall just below L = break blocked; wall eaten = go; stop behind the wall | the participant's orders decide the break | stops + losses | video 7 | feasibility (data) first |
| H11 | **Second setup on the same coin after a win** (p, cooldown, same-day) | a coin with a participant keeps giving moves | more trades on good coins | video 8 | dissection of re-signals |
| H12 | **$ turnover instead of trade count** as the activity key (nc24 vs 24 h $ volume, by coin category: mid {190, 225, 260}k, quiet {0, 100, 150}k — L-682 prereg never run) | trade count rewards micro-prints; $ turnover = money of the participant | coin selection | video 3, L-682 | static → prereg → batch |
| H13 | **Coin stop-list and cooldown after N stops / losses in a row on the coin** (owner 05.12: «попробуй поиграть со стоп листом монет и кулдауном на торговлю, если на монете N стопов/убытка подряд»; «я кстати даже не знаю часто ли вообще убыток повторяется на монетах или это священный рандом») | if losses cluster by coin (bad coin character, a defending participant), pausing the coin after N losses cuts the next ones | stops + losses | owner | **first: are losses serially dependent per coin or random?** (436 trades: P(loss after loss on the same coin) vs base rate, runs test / permutation of outcomes within coin, by N = 1, 2, 3 and cooldown 1 d / 3 d / 7 d / until a win; per coin table), then ≤ 4 cells (cooldown must consume the setup — H4) |
| H14 | **Premium to the index (mark/index, «справедливая цена») and funding at the entry moment — returned from the worked-out list** (owner 06.12: «нк короче верни из отработанных») | a contract far above/below its index = crowded side; the break into a crowded side may fail or run | entry selection + size lever | owner; earlier only TK-666 (old base h775, 01.07–13.11: premium «не работает», funding short «не ясно») and TK-709 (standalone dip-buy, «не работает») — never on the current base | after the K5N re-run on fixed data: dissection by premium/funding bucket (wins/losses/stops separately), then skip cells + lever cells on K5N 01.01–04.12, A1 fit / A2 frozen; data `/data/p42-premium` (01.01–23.11, refill to 04.12) |

Already tried and dead (do not repeat): trail variants W3/S1/C14, take-ladder T1–T5, early lot / slope lines J/V, 30 stop protections, structure stops S1–S8, stop 3,5 / 4,5 / 6 %, round numbers rnt/rns/lvs, re-break after zakol, BTC / ETH features and hedge, quiet-coin 4 h drift (L-712), level quality fx / far-first / 4h collapse (L-708), tf = 60, far take (L-710), price step (TK-869), CatBoost (L-677/678). Gave a plus but not adopted (candidates to revisit only with a new mechanism): rs = 15 (A +478, B −45), e = 0,2 / 0,25, w2 = 40, member cap n_mem ≤ 2 (A1 +105 / A2 +6), skip ETH 60-min ≤ −1 % (+122 $, 4 stops).

## Waves (≤ 3 children at once; executor Sonnet xhigh, verifier/critic Opus medium; causes first, prereg before any run, A1 = 01.01–30.06 / A2 = 01.07–24.11 both-halves rule as in PS-1160)

- **Wave 1 (H1 CLOSED «no» TK-870: maker exit −31…−4 $; H4 fu MERGED; launched 05.12 06:37; H3 + H13 CLOSED «no» — TK-871 merged: no-progress exit −550 $ best, losses on a coin random p 0,48):** (H13 serial-dependence check is cheap — fold it into executor 2 together with H3, both are dissections on the 436 trades)
  1. H1 + H4 — one engine executor: key «rt by maker limit at L» and key «skip consumes the setup», tests, `vps-check all`; then prereg + one batch for H1 (H4 is infrastructure: gate = old skip cells reproduce minus the re-entries).
  2. H3 — tape dissection «сразу в плюс»: МПП/МПУ in the first 5 / 10 / 30 / 60 s for winners / losers / stops (436 trades, tick store), then ≤ 4 cells.
  3. H2 — TK-849 phase 2 (5 cells, prereg, one batch).
- **Wave 2 (05.12: H7 CLOSED «no» TK-873 — stops never took, bm Δ 0; H2 CLOSED «no» TK-872 — burst does not separate; TK-874 H5/H12/H6/H9 → one effect «hot last hour», critic next):** H5 + H12 (turnover × NATR dissection, then cells with H4), H6, H7 (Chronicle check first), H9.
- **Wave 3 (05.12 CLOSED «no» — TK-875: wall opposite signs, repeat pool 15 signals; H8 answered by TK-874):** H8, H10 (data feasibility first), H11. **Plan done 05.12: base unchanged; TK-874 hot-hour skip = forward-observation candidate (owner asked).**
- After each wave: critic on survivors, verifier, merge; the owner gets results in $ (lev 5), Sharpe, dd, stops; nothing replaces the base without the owner's word.
