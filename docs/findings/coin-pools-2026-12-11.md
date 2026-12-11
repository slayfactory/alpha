# Coin pools at the entry — the losses do not sit on a part of the coins (TK-1003, PS-1370)

Owner 11.12.2026 (verbatim): «вот эта новая механика она по твоему давала прибыль но не везде. очевидно что эта механика скорее работает как пост стратегический фильтр. я думаю что нам надо попробовать фильтрацию на входе на самом. если мы попробуем выяснить почему же хуйня происходит н каждой монете в 2025 году, мы сможем еще до всех больших торгов срезать часть монет или статы. мне кажется что нельзя торговать весь рынок. мне кажется должны быть пулы».

## Owner table — five pools, each fixed in the Chronicle before it was read (K0N + e, position = deposit, % of the deposit, money a month against trading everything)

| we skip, before the trade | trades kept of 639 | Δ pp a month 2025 · 2026 · 14.11–10.12 | same on K5N 2025 · 2026 | stops cut / trades cut, 2025 · 2026, % | result |
|---|---|---|---|---|---|
| **A1** coins that were flat to slightly up over the last 24 h (−3,4 … +6,3 %) — the worst kind of 2025 | 488 | **+0,97** (picked on it) · **−0,32** · +3,00 | **+1,10** · **−0,86** | 40 / 25 · 15 / 24 | does not work: gives the 2025 gain back and more in 2026 |
| **A2** four kinds picked on 2025: the least liquid quarter, the third volatility quarter, coins 90–179 days old, the flat 24 h kind | 213 | −0,07 · −2,50 · +4,45 | −0,33 · −3,39 | 60 / 58 · 58 / 73 | does not work: cuts two thirds of the trades |
| **R1** a coin that hit our stop in the last 3 months | 606 | −1,03 · −0,42 · 0,00 | −1,01 · −0,43 | 0 / 7 · 0 / 4 | does not work: 0 stops among the skipped trades |
| **R2** the same, last 12 months | 586 | −1,03 · −0,91 · 0,00 | −1,01 · −0,68 | 0 / 7 · 0 / 9 | does not work: 0 stops among the skipped trades |
| **R3** a coin whose own last 6 months are negative (≥ 2 trades) | 590 | −0,84 · −0,38 · +0,26 | −0,71 · −0,53 | 5 / 8 · 4 / 8 | does not work |

Trading everything (the base): K0N 2025 — 247 trades, stops 20 · −29,60, small minuses 99 · −12,53, wins 128 · +57,39 = **+15,26 %** (+3,03 pp a month); 2026 — 392 trades, stops 26 · −42,05, small 152 · −18,34, wins 214 · +90,25 = **+29,85 %** (+2,64); 14.11–10.12 — 24 trades, 4 · −6,35, 12 · −1,36, 8 · +2,35 = −5,36. K5N 2025 — 220 trades, 17 · −24,54, 88 · −11,23, 115 · +55,00 = +19,23 (+3,82); 2026 — 325 trades, 16 · −25,38, 120 · −14,35, 189 · +81,07 = +41,35 (+3,68).

## Answer

1. **No pool works.** All five lose money against trading everything in 2026 on both lines (K0N −0,32 … −2,50 pp a month, K5N −0,43 … −3,39). The one pool picked on 2025 (A1) gains in the year it was picked on — by construction, the best of 33 kinds — and loses in 2026: its skipped trades hold 15 % of the 2026 stops for 24 % of the trades (enrichment 0,65) and +11,76 % of the non-stop trades' result. Random cuts of the same size beat it in 29 % of draws (2026).
2. **The losses are not on a definable part of the coins.** 46 stops lie on 45 coins; one coin (USELESSUSDT) has two, where chance expects 3,3 (shuffle of the stop label over the 639 trades; P(≥ 1) 98 %). The 16 stops of Aug–Oct 2025 sit on 16 different coins: the 10 worst coins hold 66 % of the minus of the loss-making coins, exactly the 66 % [59; 74] that shuffled results give. A coin that lost does not lose again: 59 coins traded in both years, Spearman of their per-trade result 2025 against 2026 −0,07 (p 0,62); the 23 coins that lost in 2025 earned +4,82 % over 41 trades in 2026.
3. **No kind of coin keeps its sign between the years.** Of the 32 kinds (10 features, bins with ≥ 20 trades in both years) none is negative in both years (shuffle expects 0,8 [0; 2]); the per-trade results of the kinds, 2025 against 2026, Spearman −0,05 (shuffle band ±0,36). Even a pool that knew the year in advance (the one worst kind of the same year) would add +0,94 pp a month in 2025 (flat 24 h coins, 8 stops) and +0,33 in 2026 (beta quarter 3, 4 stops) — a ceiling, not a rule.
4. **The opposite direction (trade only the skipped coins) is worse in money for every pool and both years** (K0N −0,14 … −3,86 pp a month against everything) because it keeps 5–67 % of the trades; per trade it is better for the history pools: the 34 trades on coins that stopped within 3 months have 0 stops and +0,31 % a trade against +0,07 (n = 34, 0 stops where 2,4 are expected, P(0) = 0,08 — «фрейминг», not a finding).

Caveat that changes the decision: the stops are spread over coins as chance spreads them, so a coin pool cannot take them out without taking the wins with them; the wide-coin lead (H-371) cuts 77–80 % of the stops but also removes +28,20 / +36,58 % of non-stop trades' money (2025 / 2026, below).

## Key metrics, whole window 01.08.2025–10.12.2026 (K0N; K5N in `kb/task/TK-1003/data/summary.md`)

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 639 | 53,5 | 2,82 | −5,88 | 8 of 17 | 48 | +2,76 |
| A1 kept | 488 | 56,4 | 2,08 | −3,09 | 7 of 17 | 61 | +2,84 (the 2025 selection year included) |
| A2 kept | 213 | 56,8 | 1,16 | −3,61 | 3 of 17 | 214 | +1,01 |
| R1 kept | 606 | 54,1 | 2,82 | −5,88 | 8 of 17 | 74 | +2,15 |
| R2 kept | 586 | 53,4 | 2,82 | −5,88 | 7 of 17 | 100 | +1,81 |
| R3 kept | 590 | 53,9 | 2,69 | −5,88 | 7 of 17 | 53 | +2,24 |
| only the skipped: A1 / A2 / R1 / R2 / R3 | 157 / 430 / 34 / 54 / 50 | 45,9 / 52,1 / 44,1 / 55,6 / 50,0 | 0,73 / 1,65 / 0 / 0 / 0,12 | −2,87 / −4,55 / −0,20 / −0,20 / −0,05 | 1 / 6 / 2 / 2 / 0 of 17 | 298 / 129 / 109 / 45 / 89 | +0,08 / +1,79 / +0,64 / +0,98 / +0,55 |

Three lines of the kept sets by year, both cells: `kb/task/TK-1003/data/summary.md`; every pool × cell × period with the cut, the random-cut p and the freed-slot sum: `step2.md`. Months of K0N for every set: `months_k0n.csv`.

## Step 1 — causes (description; K0N + e, 639 first-come trades, 295 coins)

- **Per coin** (`coins.csv`, all 295): 132 coins have a negative net over the window (260 of 639 trades); 137 coins traded once, 80 coins three times or more. The worst coins lose one stop each: SQD −2,72 (3 trades), SIREN −2,62 (6), NEIRO −2,60 (2), ARX −2,55, SUN −2,50; USELESS (2 stops) −1,99 over 5 trades, GUA −1,96 over 5.
- **Concentration against chance** (shuffle of the same trade results over the same trades, 5 000 draws): Aug–Oct 2025, 147 trades on 90 coins — 45 coins negative, Σ −23,48 %; 10 worst 66 % (shuffle band 59–74), 20 worst 90 % (86–91). 2026 — 10 worst 44 % (shuffle band 43–54), 20 worst 71 % (70–79). Whole window — 10 worst 33 % (33–42), 20 worst 53 % (52–62). The losses are no more concentrated than chance makes them.
- **Kinds, three lines in both years** (all 35 bins × 2 years: `step1.md`; K5N: `kinds_k5n.csv`). The kinds that were negative in 2025 and what they did in 2026: least liquid quarter −1,17 → +16,03 (160 trades); volatility Q1 −1,38 → +10,02; volatility Q3 −1,39 → +9,58; age 90–179 days −0,99 → +7,07; age 180–364 −0,81 → +7,72; flat 24 h coins −4,75 (8 stops of 61, 13,1 %) → +5,44 (4 of 93, 4,3 %). The kinds negative in 2026 were positive in 2025: range Q1 (calm coins) +2,31 → −2,39, beta Q3 +2,68 → −3,69, two or more earlier setups on the coin in 90 days +4,70 → −2,62 (13,6 % stops in 2026). The Aug–Oct 2025 stops lean to flat-24 h coins (7 of 37 trades against 4,0 expected) — a stretch, and 2026 says the opposite.
- **H-371 (found on these data) as a pool**: skip the calm coins (24 h range < 35,1 %), keep the wide ones. K0N 2025 / 2026 / 14.11–10.12: 77 / 141 / 7 trades, stops cut 80 / 77 / 75 %, but the skipped calm trades carry +28,20 / +36,58 / +0,12 % of non-stop money → **−1,03 / −0,50 / +5,66 pp a month**; K5N −1,72 / −1,64 / +1,36. The shape of the months improves a lot (whole window: stops a month 2,82 → 0,61, win rate 53,5 → 60,6 %, worst month −5,88 → −0,62 %) and the money and the wait for a new high get worse (months ≥ 3 % 8 → 5, перехай 48 → 71 days). Per trade the wide coins are better; the calm coins still add +10,73 % (2025 +5,04, 2026 +5,69). A lead for risk shape, not a money pool.

## The four cells (В-264)

- **True positive** — would need Δ > 0 in 2025 and 2026 on both lines and a random-cut p ≤ 0,10 and stops cut above trades cut. **Not met by any of the five**: 2026 Δ −0,32 … −2,50 (K0N), −0,43 … −3,39 (K5N); stop enrichment above 1 only for A1 in 2025 (1,62, the selection year) and A2 in 2025 (1,04).
- **False positive** — the only plus is A1 in 2025 (+0,97 / +1,10): by construction (the cell with the lowest 2025 sum among 33), the same cell gives +5,44 in 2026; its random-cut p is 0,03 in 2025 and 0,29 in 2026. A1 / A2 on 14.11–10.12 (+3,00 / +4,45) rest on 24 trades with 4 stops and 17 / 6 trades kept — not a vote, not a result. The wide-only pool's +5,66 on the same 27 days is the same kind of number.
- **True negative** — checked before saying «no»: both years; both cost lines and wins for every pool (stops n · Σ, small minuses n · Σ, wins n · Σ, kept and skipped); months (key metrics, 17 months); the opposite direction (only the skipped coins) for every pool; K0N and K5N (not independent: 85 % of the trades are the same); current data to 10.12 (K5N to 08.12); a random cut of the same size; the walk-forward order (A1 / A2 chosen on 2025 only; R1–R3 use only the past of the coin).
- **False negative** — what could make the «no» false and was NOT checked: other cuts of the same features (the five pools are the pre-registered ones; a different quartile edge, two features at once, thresholds in absolute dollars); sector and the coin's listing date (no sector data; the minute store starts 12.12.2024, so «age ≥ 365 days» is a lower bound); the coin's funding history, open interest and order-book depth as kinds; a smaller position on the bad kind instead of a skip (a size lever; every kind that was bad in 2025 was good in 2026, so it inherits the same sign problem — not run); a history longer than the 16 months we hold. The check sees an effect of the size the ceilings give: a never-errs single kind +0,94 / +0,33 pp a month; the rolling rules' ceilings are 0,00 (R1, R2) and +0,16 / +0,08 (R3).

## Weak points (Слабые места)

- **Seen data.** The base series and its months were seen (TK-1001, TK-1002); the five pools and the verdict rule were written in the Chronicle (PS-1370, L-935) before any per-coin, per-kind or pool number; A1 / A2 are a mechanical rule on the 2025 trades and were not changed after step 1 was printed. Everything in «Step 1» beyond the 2025 columns, `after.md` and the wide-coin pool were read after step 2 (labelled).
- **Trials:** 35 kinds × 2 years in step 1 (the pre-registration says 36 bins — one counted twice, the n/a bins are never cut; amendment in the Chronicle), 33 kinds with ≥ 20 trades in the 2025 choice, 5 pools, 2 cells, 3 periods; best of many only for A1 (2025).
- **Memory of the rolling pools starts at 01.08.2025:** in the first months a coin has no past, so R1–R3 can act on 17–20 trades in 2025; their never-errs ceilings are below the 0,2 pp bar of VESSELS § 2 (0,00 / 0,00 / 0,16) and they were run for the record only.
- **14.11–10.12** is 24 (K5N 17) trades: reported, not in the vote.
- **First-come re-run:** a skipped trade frees its slot; the freed-slot trades add 0 … +1,77 % to a pool's sum (`step2.md`). The random-cut null drops random rows, not whole coins.
- **K0N and K5N** share most trades; «both lines» is one sample read twice.
- Features: liquidity and volatility are empty for coins younger than 10 days (42 trades in 2025, 17 in 2026: net +3,29 / +3,85, never cut); funding is empty for 52 trades of 2026.

Algorithm: variants — features from the tick store (trade-level) against the stored 1-minute bars + the funding stamps; measurement — the table of 1 202 rows × 11 features from the minute bars took 23 s on one unit, the day sums and the 30-day medians need only OHLCV; chosen — the minute bars, because nothing is downloaded and every feature uses only minutes before the entry minute.

## Reproduce

```
ssh srv 'systemd-run --unit=tk1003-feat --collect --wait --pipe -p MemoryMax=8G -p CPUQuota=200% -p Nice=15 /data/tk592/venv/bin/python -I -' < tools/p42/tk1003/feat.py > kb/task/TK-1003/data/rows.csv
scp tools/p42/tk1003/*.py srv:/data/tk1003/code/ ; scp kb/task/TK-1003/data/rows.csv srv:/data/tk1003/rows.csv
ssh srv '/data/tk592/venv/bin/python -I /data/tk1003/code/{ceiling,ceiling2,step1,step2,after,wide}.py /data/tk1003/rows.csv /data/tk1003/out'   # step1 / step2 / after / wide take the output dir as the 2nd argument
```
Data: `kb/task/TK-1003/data/` (`rows.csv` all stored rows with features, `ceiling.txt`, `step1.md`, `step2.md`, `summary.md`, `after.md`, `wide.md`, `coins.csv`, `kinds_k5n.csv`, `months_k0n.csv`). Pre-registration: `kb/task/TK-1003/prereg.md` (PS-1370).
