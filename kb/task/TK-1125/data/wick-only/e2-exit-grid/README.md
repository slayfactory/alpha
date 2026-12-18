# TK-1125 E2 — the second exit list on the E1 composed base (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, a description, nothing registered, no critic record; every number is one coin or a count of coins, never a pooled claim).** One family beats the centre exit on more coins than it loses: **the centre frozen at the leg start** (10 / 30 / 60 s before the decision second): **37 / 38 / 37 coins above, 19 / 18 / 19 below, 0 equal, of 56** (net % up ≥ 1 pp: 28 / 30 / 32 coins, down 16 / 13 / 16; outside the P1a noise band: 22 / 21 / 22 above, 12 / 12 / 13 below). **It is a different trade, not a better exit of the same one:** the median hold goes from 70 s to 1 004 s (30 s variant), 716 of 1 998 fills (36 %) are held to the end of the tape at −561 bps on average (the same fills under the live centre: −137 bps), the maximum drawdown is higher on 32 coins and lower on 14, the worst trade is worse on 37 coins and better on 18, and **UAI 08.11 05:20 is not cut** (−1 472 $ against −1 459 $). **No other family, alone or paired with stop4d / cut2d / the trailing stop, has more coins above than below** (partial centre 20–24 above / 29–34 below; time cap 5–12 above / 10–33 below; fixed profit take 14–16 above / 26–40 below; risk-reward 3–17 above / 7–38 below; NATR exits 7–17 above / 8–42 below). UAI 08.11 is cut by small takes and by NATR stops, and UAI / SIREN / Q together by NATR stops (nstop2N, nrr_a1N_k0.5) — at the price of more coins below (§4).
Owner words: «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру» · «стопа и таймаута нет - что стопа нет это прикол конечно» · «причем тут 9 месяцев если я говорил вообще про один?» · «какой ёбаный абсурд что ты результаты даёшь в пнл … все нужно в ПРОЦЕНТАХ!».
Brief (coordinator): add (1) centre variants — frozen at the leg start, 25 / 50 / 75 % of the distance to the live centre, a time cap equal to the coin's own median time-to-centre; (2) a fixed profit take in % of the entry, 0.1 … 2 %; (3) risk-reward, take = k × stop distance, k = 0.5 / 1 / 1.5 / 2 / 3 over several stop distances; (4) NATR exits, take and stop in units of the coin's NATR at the entry; each alone and paired with the E1 best (stop4d, cut2d) and the trailing stop; per coin the percent metric set; the three named episodes and IRYS 23.10 23:10 under each family; inside / outside the P1a noise band.

## The caveats that change the decision
1. **The count is a count of signs.** Frozen-centre coins above gain a median 65 $ each (sum +6 834 $ over 38 coins), coins below lose a median 105 $ each (sum −6 268 $ over 18 coins; AGT −1 978 $, UAI −1 395 $, IRYS −897 $ against the live centre). Per coin: AGT +37.25 % → −28.69 % (max drawdown 2.35 → 62.60 %, worst trade −5.65 → −90.14 %), UAI −51.21 → −79.10 %, IRYS −0.33 → −45.16 %, but Q −7.41 → +26.28 %, SIREN −9.26 → +11.62 %. A fill that the live centre closes in ~70 s is, under the frozen target, held through a squeeze: 3 AGT shorts of 11.11 12:13:15 (GMT+4) are closed at the end of the tape at +90 % price (−9 014 / −8 929 / −8 846 bps; −6 / +39 / +83 bps under the live centre). `frozen-centre-anatomy.md`.
2. **The noise band is P1a's, from its base run** (the spread of the coin's net % over 4 grid phases, `p1a-noise-band-copy.csv`, a copy of the file the P1a executor produced on srv at the time of this run; the P1a card may revise it). A frozen-centre fill has a much fatter tail than a base fill, so its own band is wider than the base band used here: «outside» is optimistic for it.
3. **206 cells on ~50 fills a coin:** the best of them is partly luck by construction; no walk-forward was run.
4. Several definitions below are **my reading** of the owner's words (the leg start, the time cap's median, the NATR). The owner has not been asked.

## 1. What was run
One pass over the E1 composed base (1 998 fills, 56 coins; entries are `wick_e1_kernel.gen_candidates` unchanged: one rung — one fill per window, target guard, one order per price across the coin's windows, no cap, no re-entry), **206 rules** (`wick_e2_kernel.walk_rule2`): base, the three E1 companions alone (stop4d, cut2d, tstop a 0.5 / b 1 — the trailing stop is the least bad of the E1 trailing stops by the E1 count rule, 5 / 30 / 21), 59 E2 rules alone, 143 pairs (each alone rule × stop4d / cut2d / the trailing stop; a rule that has its own stop is not paired with stop4d).

| family | rules (alone) | definition (mine where marked) |
|---|---|---|
| CTR frozen | `ctrfrz10s / 30s / 60s` | the resting limit sits at the centre value of the second `lag` before the decision second, held for the whole life, rounded to the passive side (the leg start = the start of the 10-s window that makes the rung: lag 10; 30 and 60 are the curve) **(mine)** |
| CTR partial | `ctrpart25 / 50 / 75` | the limit at entry + f × (live centre − entry), re-pegged every second |
| CTR time cap | `tcapIS1x / 2x / 3x`, `tcapC1x / 2x / 3x` | m × the coin's own median time-to-centre (t_exit(base) − t_in of the coin's base fills): IS = the median over all the coin's month fills (seen data), C = the causal median over the coin's fills already closed at the entry (≥ 5, else no cap: 275 of 1 998 fills); after the cap a market order, arrives 4 ms later, the first print at or after is the exit (taker, how 14) **(mine)** |
| PCT | `takepct0.1 … 2` (0.1, 0.2, 0.3, 0.5, 0.75, 1, 1.5, 2) | a maker take at entry × (1 ± x %), one resting order = the nearer to the entry of the take and the live centre |
| RR | `rr_s{0.5,1,2,4}d_k{0.5,1,1.5,2,3}` | stop at s × d (d = entry-to-centre distance at the decision) and a maker take at k × s × d; where k × s ≥ 1 the take is beyond the live centre and the row equals the stop alone |
| NAT | `ntake{0.25,0.5,1,2,4}N`, `nstop{0.5,1,2,4,8}N`, `nrr_a{1,2,4}N_k{0.5,1,2}` | NATR = the project's: the mean true range of the 180 one-minute candles before the minute of the decision second, a fraction of the previous close (`setups.coin_bars`); take b × NATR × entry, stop a × NATR × entry (taker, arrives 4 ms later), risk-reward = stop a × NATR and take k × a × NATR **(mine: the owner did not define «по натру»)** |

Month, windows, coins, latency 4 ms, fees 1.4 / 3.5 bps as E1. Per-coin metrics = `wick_e1_metrics.coin_metrics` (capital = the most positions open at one instant across windows × 500 $; net %, gross profit / loss %, max drawdown %, Sharpe on the 31 GMT+4 days, best / worst %, losses in a row, win %, MFE / MAE %; $ last), one row per rule and coin in `exit-grid-per-coin.csv.gz` plus the change of the coin's net % against the base, the P1a band and the mark inside / outside.

## 2. Coins above / equal / below the centre exit, per family (`family-summary.md`, `exit-grid-counts.md`, `curves.md`)
Equal = |Δ net $| ≤ 0.5. «Outside» = the change of the coin's net % against the base is larger than the P1a band of that coin.

| family (alone) | rules | above | below | rules with above > below | best by the E1 rule (≥ 10 coins changed) | above / equal / below | net % up ≥ 1 pp / down | outside band above / below |
|---|---|---|---|---|---|---|---|---|
| CTR frozen 10 / 30 / 60 s | 3 | 37–38 | 18–19 | **3** | ctrfrz30s | 38 / 0 / 18 | 30 / 13 | 21 / 12 |
| CTR partial 25 / 50 / 75 % | 3 | 20–24 | 29–34 | 0 | ctrpart50 | 24 / 3 / 29 | 17 / 15 | 10 / 7 |
| CTR time cap (IS, causal) × 1 / 2 / 3 | 6 | 5–12 | 10–33 | 0 | tcapIS3x | 9 / 37 / 10 | 1 / 3 | 0 / 0 |
| PCT 0.1 … 2 % | 8 | 14–16 | 26–40 | 0 | takepct2 | 14 / 16 / 26 | 6 / 10 | 4 / 0 |
| RR | 20 | 3–17 | 7–38 | 0 | rr_s4d_k0.5 (= stop4d) | 3 / 46 / 7 | 3 / 4 | 0 / 1 |
| NAT take / stop / RR | 19 | 7–17 | 8–42 | 0 (nstop8N: 8 / 40 / 8 = 0) | nstop8N | 8 / 40 / 8 | 7 / 7 | 1 / 3 |
| E1 reference: stop4d / cut2d / trailing stop | 3 | 3 / 9 / 5 | 7 / 14 / 21 | 0 | — | — | — | 0 / 1, 0 / 1, 0 / 3 |

Pairs (`family-summary.md`): 12 of the 206 rules have more coins above than below, all with a frozen centre — alone 37–38 / 18–19; + stop4d 33 / 23; + cut2d 36–39 / 17–20; + the trailing stop 29–31 / 25–27. The stop and the trailing stop take coins away from the frozen centre; the cut changes it least. No pair of a non-frozen family beats the centre exit on more coins than it loses.

## 3. The frozen centre (`frozen-centre-anatomy.md`)
Same 1 998 fills under the live centre and under the 30-s frozen centre: 1 274 fills close at the frozen level (mean +328 bps, the same fills under the live centre +81 bps), 8 are taker at arrival, **716 are held to the end of the tape** (window end + 10 min + 60 s) at −561 bps (the live centre: −137 bps). Median hold 70 s → 1 004 s, p90 5 809 s, longest 7 856 s. Median over the 56 coins: net % 1.58 → 2.40, max drawdown 0.56 → 1.41 %, worst trade −1.08 → −5.29 %. The three variants differ little (10 s: 660 held to the end, 60 s: 755). The partial centre (f < 1) is the reverse: a nearer target than the live centre, drawdown lower on 25–35 coins, net $ below the base on 29–34 coins.

## 4. The named episodes under each family (net % of the coin's base capital / net $)
Base: UAI 08.11 05:20 −29.2 % / −1 459 $ (9 fills from 05:20:35), SIREN 16.10 −11.6 % / −580 $ (10 fills from 12:10:01), Q 27.10 −6.9 % / −277 $ (2 fills from 10:28:07), IRYS 23.10 23:10 −2.1 % / −41 $ (1 fill from 23:10:23; the no-floor layer h6n is another thing).

| rule (coins above / equal / below; outside the band above / below) | UAI | SIREN | Q | IRYS |
|---|---|---|---|---|
| base | −29.2 % / −1 459 | −11.6 % / −580 | −6.9 % / −277 | −2.1 % / −41 |
| ctrfrz30s (38 / 0 / 18; 21 / 12) | −29.4 % / −1 472 | −4.8 % / −240 | −7.1 % / −283 | +4.5 % / +90 |
| takepct0.5 (16 / 4 / 36; 5 / 14) | +0.5 % / +26 | −6.7 % / −337 | −6.9 % / −277 | +0.1 % / +2 |
| nstop2N (10 / 11 / 35; 3 / 18) | −1.2 % / −62 | −4.6 % / −229 | −0.9 % / −34 | −3.2 % / −64 |
| nrr_a1N_k0.5 (15 / 0 / 41; 8 / 24) | −0.4 % / −20 | −2.4 % / −120 | −0.6 % / −23 | +0.8 % / +16 |
| nstop8N (8 / 40 / 8; 1 / 3) | −4.2 % / −211 | −10.4 % / −521 | −3.1 % / −123 | −2.1 % / −41 |
| stop4d (E1: 3 / 46 / 7; 0 / 1) | −24.8 % / −1 238 | −11.6 % / −580 | −3.0 % / −119 | −2.1 % / −41 |

Every rule's episodes: `exit-grid-counts.md` (last eight columns); the range over each family: `family-summary.md`. The pattern is E1's: the exits that cut UAI / SIREN / Q close early and lose on more coins than they win; the single exception in coin count is the frozen centre, which does not cut UAI. The two exits worth a look as «a stop that changes few coins»: **nstop8N** (a stop at 8 NATR: 40 coins unchanged, UAI −1 459 → −211 $, 8 above / 8 below, ≥ 1 pp 7 / 7) and stop4d.

## 5. Checks
- The base of this run = the E1 run: 1 998 month fills equal on key, exit time and net (0 only here, 0 only in E1; `reconcile-to-e1.txt`); X[base] = the base net of the candidates (max |diff| 0).
- 0 month fills without NATR; the causal time cap does not exist for 275 fills (fewer than 5 earlier closed fills of the coin).
- `test_wick_e2.py`: 23 tests pass on srv — `walk_rule2` with the new parameters 0 equals E1's `walk_rule` on random paths and random E1 rule rows (both sides), the frozen exit sits at the lagged centre value, the partial exit at entry + f × (centre − entry) (and f = 1 is the base), the % take at entry × (1 + x %), the NATR take / stop, a missing NATR = the rule off, the stop in d and in NATR (the nearer wins), the time cap exits at the first print at or after cap + 4 ms and never overrides an earlier centre exit.
- Layer `wk-e2` = the base entries under the best rule without a cut by the E1 count rule (ctrfrz30s alone; the tab draws one exit order): 1 998 fills, Σ 842.09 $ (a page check, not a result); the exit sits at the frozen level, the centre line the tab plots is the live one.

## 6. Not done / next
- The noise band is P1a's, not this base's own under each rule (a phase run of E2 rules).
- The owner's answers: what «leg start» means; whether «выход по прибыль» is a take in % (done) or a profit lock; whether the time cap's median is per coin (done) or per hour.
- A walk-forward choice of the exit per coin; the frozen centre with a stop at the squeeze (it is held 2 h at +90 %: the pair with a stop was run only at stop4d and the trailing stop, 33 / 23 and 29 / 27).
- Gates and the cap from E1 were not rerun on E2 rules.

## Files
`base-per-coin.csv`, `exit-grid-counts.{csv,md}` (206 rules: coins above / equal / below, dd, worst, ≥ 1 pp, outside the band, the four episodes), `exit-grid-per-coin.csv.gz` (rule × coin, the percent metric set + band mark), `family-summary.{csv,md}`, `curves.{csv,md}` (the alone rules in the order of their parameter; how the fills ended), `frozen-centre-anatomy.md`, `reconcile-to-e1.txt`, `p1a-noise-band-copy.csv`, `layer-run/` (`fills.csv.gz`, `per-coin-last-2-months.csv`, column `e2_usd`), `agg.log`. Code: `tools/p42/tk1125/wick_e2.py` (run), `wick_e2_kernel.py` (the walker), `wick_e2_agg.py` (tables), `test_wick_e2.py`, `run_wick_e2.sh`. Run: 4 procs, 205 s for 1 835 windows × 206 rules (srv, nice 19, with the P1a run live), tables ≈ 60 s.
