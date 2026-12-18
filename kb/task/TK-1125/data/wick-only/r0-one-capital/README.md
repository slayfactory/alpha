# TK-1125 R0 + R0b — the E1 / E2 / P1a / P1b / N2 tables on ONE capital per coin, and the fill model on the stored fills (18.12.2026)

**Result (label: измерено on stored per-coin files, ONE month 14.10–13.11.2026 UTC; a recount, nothing registered, no critic record yet; my reading, a direction).** On one fixed capital per coin (the base's: most positions open at one instant × 500 $, 56 coins) the spec v2 readings change on **at least 3 coins in every table**, and the critic's rule for «different» sorts the 670 cells looked at as follows: **E1 exits 162 of 212 differ BELOW the centre exit, 0 above; E2 114 of 205 below, 2 above (the frozen centre 10 s / 30 s); 25 of 120 gate / cap cells below, 0 above; re-entry above in 10 of 78 cells (7 of reading (a), 3 of (b)), none below; P1a 1 below / 2 above (the K1 re-entry references); P1b 1 below (q50) / 1 above (the K1 reference); N2 0 of 23** (the rule needs ≥ 3 more outside coins among the 17 coins with ≥ 30 trades, with the sign kept after UAI is out and after the six heaviest are out). **Ranked by the largest drawdown among the cells that keep ≥ 90 % of the ex-UAI money (101 of 669 cells): the best exit is E2 `ntake4N` at 39.3 % (98 % of the money), the best E1 exit 48.8 %; nine gate cells reach 13.7 – 18.3 %** (approach share ≥ 0.2 / 0.33, depth ≤ 12 / 15 V, pre-sweep $ — flags on the base, a refused fill dropped, nothing re-armed), none of them «different» by the rule. R0b: **the 1 159 fills under 3 % of the price (58 % of 1 998) bring 68 $ of 276 $ pooled (25 %), 64 of 2 836 $ ex-UAI (2 %)**; without them the base keeps 98 % of the ex-UAI money, its largest drawdown stays 53.5 % (UAI) and falls from 22.6 % to 13.7 % without UAI; **the printed size and the messages a minute with those rungs removed are NOT measured on the base** (§R0b).

Owner words (brief): «отдай супер критику на разъёб и дальше продолжишь» · «все нужно в ПРОЦЕНТАХ!» · «а нужно чтобы он не денег добавил а идиотизма сократил». Source of the rule and of the run plan: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §1, §4.

## What was done

- **One capital** = `e1-exit-grid/base-per-coin.csv` `capital` for every variant of every table (E1 exits, gates, re-entry, latency; E2; P1a; P1b; N2). A stored per-coin row on its own capital C is rescaled exactly: net %, gross profit / loss %, max drawdown % × C / base capital (they are linear in 1 / capital); Sharpe, best / worst trade, losses in a row, win rate, MFE / MAE do not depend on it. Check: the base's net, gross, drawdown, best / worst, win rate reproduce from the 1 998 stored fills to the printed digit.
- **Band on that capital** = (max − min of the coin's net $ over the four P1a phases) / the base capital, pp (`band-one-capital.csv`). **The counts of «outside the band» do not depend on WHICH fixed capital is used** (the change and the band are divided by the same number); only the % levels and the drawdown % do. What the spec did wrong was a different denominator per variant.
- **Rule for «different»**, the critic's, verbatim: «a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the ≥ 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest drawdown subject to ≥ 90 % of the ex-UAI money. Every cell looked at is counted. The headline count stays over all coins, with the ≥ 30-trade count beside it and the episode count per coin.» My reading of «direction holds» (written before the numbers): the sign of (above − below) over the ≥ 30-trade coins is unchanged and non-zero after UAI is out, and after the six heaviest are out. ≥ 30 trades = the base's 17 coins (N2: its own 26-coin reference). Six heaviest = AGT, AIN, BULLA, UAI, Q, SIREN (the critic's list); by |net $| LYN replaces Q — **no verdict of the 669 cells changes** (`differs_alt6`).
- **References:** E1 / E2 exits → the centre exit (base); gates → the same exit with no gate (money and ranking against the base); re-entry → the same exit rule WITHOUT re-entry (E1's own reference was the re-entry base); latency → 4 ms; P1a → phase +0; P1b → `W10 p15`; N2 → its `base` column (`h6c` / `nr+Gd`).
- **Left out of every % and count:** 15 coins (all USDT: ACT, AIOT, AVA, BEAT, B, CLO, DUSK, HMSTR, LAB, NOM, PLAY, SOLV, SOPH, VELVET, ZIL) traded in P1b but have no fill in the base, so no base capital. **7 of them also traded in P1a — BEAT 3 trades (+25.5 $), B 25 (+43.4 $), DUSK 3 (+18.3 $), HMSTR 2 (−5.6 $), SOLV 7 (+12.6 $), SOPH 3 (−0.2 $), ZIL 2 (+1.1 $)** (trades and $ summed over the P1a cells where the coin traded: 1 – 9 cells each); N2 has none. Only B is a row of `band-one-capital.csv` (the 57th, no base trade, band 0.71 pp on its own capital 1 500 $); the other six have no band. Their trades and $ are in the `extra_*` columns of `cells-all.csv` and, per table and coin, in `extra-coins.csv`.
- **Episodes** (the open stack, not a 60-s gap: a fill opens a new episode when no earlier fill of the coin is still open; the 60-s chain beside it): per coin for the base, for every P1b and N2 cell (`episodes-per-coin.csv`, `base-per-coin-one-capital.md`). E1 / E2 exit rules keep the same 1 998 entries, so the base's entry-chain count applies to them; per-rule fills are not stored.
- **Cells looked at in this task:** 669 recounted from stored files (E1 exits 212, E2 205, gates 120, re-entry 78, latency 6, P1a 11, P1b 14, N2 23) + 1 new flag cell (the base without the rungs under 3 %) = 670, all on the same month; the critic's running count was above 700 before.

## The denominator and the band

| table | (cell, coin) pairs on another capital than the base | coins that change capital in at least one cell |
|---|---|---|
| E1 exits | 18 % of 11 928 | 26 of 56 |
| E1 gates | 44 % of 6 276 | 47 of 56 |
| E2 exits | 19 % of 11 536 | 36 of 56 |
| P1a | 47 % of 641 | 55 of 56 |
| P1b | 52 % of 798 | 56 of 56 |
| N2 | 49 % of 624 | 22 of 26 |

P1a phases: 42 of 57 coins change capital between the four phases. Band, 17 coins with ≥ 30 trades: median 6.51 → 6.42 pp; **15 of 57 coins move by more than 1 pp, 25 by more than 20 %**: AGT 21.05 → 9.43, EVAA 6.00 → 3.59, AKE 4.64 → 2.99, PARTI 1.85 → 0.96, UAI 15.37 → 19.31, SIREN 6.51 → 7.23 (full list: `tables.md` §B).

## Spec v2 readings against one capital

| spec v2 said | on one capital | coins |
|---|---|---|
| G2 «cap 1: drawdown lower on 0, higher on 39» (own capitals, 500 $ against 2 000 – 5 000 $) | lower on 29, higher on 0, equal on 27; largest drawdown 7.6 % against 53.6 % — and 33 % of the ex-UAI money is left | 29 |
| §4.4 cap 1: UAI −64.0 %, AGT +79.3 % | UAI −6.4 %, AGT +13.2 % | 2 named |
| cap 1 outside the band above / below (own capitals) | 15 / 7 → 2 / 15 | 28 relabelled |
| §2.4 P1b W3 inside / above / below (56 coins) | 48 / 4 / 4 → 37 / 13 / 6 | 13 |
| §2.4 P1b W60 | 45 / 7 / 4 → 47 / 2 / 7 | 12 |
| E2 frozen centre 30 s, outside the band above / below | 21 / 12 → 25 / 13 (≥ 30-trade coins 8 / 5; UAI out 8 / 4; six out 6 / 2: **YES above** by the rule) — still 83.1 % largest drawdown, worst trade −90 % | 7 |
| «no exit beats the centre exit on more coins than it loses» (0 of 212) | the sign count is unchanged (net $ does not depend on the capital): 0 of 212; by the rule 162 of 212 differ below | — |
| «best» exits stop4d / cut2d (the rule written after the first look) | 82 % / 86 % of the ex-UAI money: under the 90 % bar; the ranking by drawdown does not contain them | — |
| the headline had no drawdown column | exits with ≥ 90 % money: largest dd from 39.3 % up (E1: from 48.8 %; the frozen centre 83 %); gates with ≥ 90 % money: 13.7 – 18.3 % (nine cells) | — |

Coins relabelled between the spec's method (each cell on its own capital, band as written) and one capital: ≥ 3 coins in 180 of 212 E1 exit cells, 108 of 120 gate cells, 151 of 205 E2 cells, all 11 P1a and all 14 P1b cells (`tables.md` §L). Method check: the spec's published marks are reproduced by the spec's method (E2 frozen 21 / 12; P1b W3 4 / 4, W60 7 / 4; the 13 P1b rows of §2.4 exactly on 10 and within 1 coin on 3).

## Ranked by the largest drawdown, cells with ≥ 90 % of the ex-UAI money (top 10 of 101; `tables.md` §D has 30)

| cell | trades | outside the band above / below, all coins | same, ≥ 30-trade coins | largest dd % (coin) | same, UAI out | worst coin % | ex-UAI money % | ex-six money % | by the rule |
|---|---|---|---|---|---|---|---|---|---|
| gate approach share ≥ 0.33 | 1 357 | 3 / 9 | 3 / 3 | 13.7 (LYN) | 13.7 | −13.7 | 91 | 80 | no |
| gate approach share ≥ 0.2 + cut2d | 1 737 | 2 / 3 | 2 / 1 | 15.5 (LYN) | 15.5 | −15.5 | 100 | 85 | no |
| gate pre-sweep $ + cut2d | 1 169 | 3 / 4 | 3 / 1 | 15.8 (UAI) | 12.0 | −14.2 | 91 | 93 | no |
| gate approach share ≥ 0.2 | 1 737 | 3 / 3 | 3 / 1 | 16.9 (LYN) | 16.9 | −16.9 | 122 | 93 | no |
| gate pre-sweep $ | 1 169 | 3 / 5 | 3 / 2 | 16.9 (UAI) | 12.0 | −15.4 | 103 | 97 | no |
| gate depth ≤ 12 V + cut2d | 1 867 | 1 / 2 | 1 / 1 | 17.1 (LYN) | 17.1 | −17.1 | 96 | 74 | no |
| gate depth ≤ 15 V + cut2d | 1 919 | 1 / 1 | 1 / 1 | 17.3 (LYN) | 17.3 | −17.3 | 90 | 82 | no |
| gate depth ≤ 12 V + stop4d | 1 867 | 1 / 2 | 1 / 1 | 17.3 (LYN) | 17.3 | −17.3 | 95 | 79 | no |
| gate approach share ≥ 0.2 + stop4d | 1 737 | 2 / 3 | 2 / 1 | 18.3 (PTB) | 18.3 | −15.7 | 94 | 82 | no |
| re-entry (b) + trailing take (i) 4 V | 2 398 | 2 / 0 | 1 / 0 | 19.5 (LYN) | 19.5 | −19.5 | 92 | 68 | no |

The base: largest drawdown 53.6 % (UAI), 22.6 % without UAI (Q), worst coin −51.2 %. Best exits at ≥ 90 % money: E2 `ntake4N` 39.3 % (ex-UAI 24.5 %; money 98 %; 7 / 31 / 18 coins above / equal / below, outside the band 0 / 0 on ≥ 30-trade coins); E1 `ttakeII_f1_k1V` 48.8 % (98 %). Exits that cut the tail further cost more than 10 % of the money and differ below by the rule: trailing stop a0 b0.25 11.4 % (ex-UAI money −19 %; outside ≥ 30-trade coins 3 / 8), trailing take (i) 4 V 17.6 % (67 %, 1 / 4), % take 0.5 % 13.9 % (36 %, 1 / 5), 2 N stop 10.3 % (28 %, 2 / 6). Gates: cap 1 7.6 % at 33 % (differs below, 2 / 6), cap 2 14.8 % at 57 %, wick age ≤ 3 h 8.0 % at 31 % (no).

## R0b — the fill model on the stored fills

**Depth in % of the price** (|entry − centre| / centre; 1 998 fills, 56 coins). A coin's part = its net $ in the bin ÷ its ONE capital; parts are counted over coins, no pooled mean of bps or %, the pooled $ is the last column. Per coin and bin (net %, gross profit / loss %, win %, best / worst trade %, $ last): `r0b-depth-per-coin.csv`, `r0b-per-coin-tables.md` (all 56 coins × 6 bins and × 10 rungs); parts: `r0b-depth-parts.csv`, `r0b-rung-parts.csv`; `r0b-tables.md`.

| depth | fills | share of fills % | coins with fills | coins part > 0 / < 0 / = 0 | of the 17 coins ≥ 30 trades: with fills, up / down | worst coin part % of its capital | best coin part % | net $ (last) |
|---|---|---|---|---|---|---|---|---|
| < 1 % | 320 | 16 | 24 | 12 / 9 / 3 | 13: 5 / 6 | −2.83 (LYN) | 1.96 (DODOX) | −147 |
| 1 – 2 % | 499 | 25 | 37 | 31 / 6 / 0 | 16: 11 / 5 | −5.80 (LYN) | 2.65 (EVAA) | 252 |
| 2 – 3 % | 340 | 17 | 36 | 27 / 9 / 0 | 16: 12 / 4 | −9.96 (Q) | 2.91 (EVAA) | −37 |
| 3 – 5 % | 434 | 22 | 39 | 32 / 7 / 0 | 16: 11 / 5 | −3.10 (LYN) | 9.51 (AGT) | 1 271 |
| 5 – 10 % | 312 | 16 | 34 | 24 / 9 / 1 | 16: 11 / 4 | −36.14 (UAI) | 16.42 (AGT) | −540 |
| ≥ 10 % | 93 | 5 | 12 | 5 / 7 / 0 | 9: 3 / 6 | −13.61 (UAI) | 10.67 (AGT) | −523 |

By rung index (0 = shallowest of the 10 of a side; `r0b-tables.md`, same columns plus the coins whose own median depth is under 3 %): rung 0 has 646 fills on 53 coins (part > 0 on 33, < 0 on 20; of the 17 coins ≥ 30 trades up 7, down 10; $ −22), rungs 1 – 2 are above zero on 35 and 30 coins ($ 222, 286), rung 9 has 10 fills on 5 coins (2 up, 3 down; $ −127). No bin and no rung has the part above zero on every coin: every bin and every rung has at least 2 of the ≥ 30-trade coins below zero (2 – 10).

- **Shallow rungs (< 3 %): 1 159 fills, 48 of 56 coins; per coin the share of fills runs 0 – 100 % (17 coins with ≥ 30 trades: 4 – 100 %; the shallow rungs are at least half of the fills on 9 of them, under a tenth on 2).** Their part of the coin's net % is below zero on 13 coins and above on 34 (Q −11.28 % of 4 000 $, LYN −11.98 %, BTR −2.51 %, IDOL −0.36 %); **without them Q goes from −7.41 % to +3.87 % and ICNT from −0.07 % to +1.50 %: 2 coins change sign.** Per-coin table with the executor metric set (trades, net %, gross %, drawdown %, Sharpe, best / worst, losses in a row, win %; MFE / MAE not in the fill file): `r0b-per-coin-shallow.csv` (`*_deep` columns).
- **The base without the rungs under 3 % as a cell (by the rule): 839 fills, coins above / equal / below the base 13 / 9 / 34, outside the band 2 / 9 (≥ 30-trade coins 1 / 1), largest dd 53.5 % (UAI) — 13.7 % without UAI (the base 22.6 %), dd lower on 27 coins, higher on 1; ex-UAI money 98 %, ex-six 79 %; «no: < 3».** The shallow part is a message and fill-model load for 2 % of the ex-UAI money; it is not the tail.
- **Printed size at the level against 500 $ — NOT measured on the base.** The base's fills carry no printed size; the only stored one is layer H7 (`h7-printed-size`), the OLDER v2 ladder, 830 fills on 66 coins (187 under 3 % of the price). Fills whose counted size (10 % × P) is under 500 $, by depth < 1 / 1–2 / 2–3 / 3–5 / 5–10 / ≥ 10 %: 2 of 8, 23 of 82, 29 of 97, 86 of 233, 51 of 297, 10 of 113 (month only: 1 of 6, 4 of 14, 6 of 17, 11 of 32, 9 of 54, 2 of 33); of them not counted at all (< 50 $): 1, 6, 11, 25, 19, 1. Counts of coins per bin and per coin: `r0b-printed-size-h7.csv`, `r0b-printed-size-h7-per-coin.csv`; no pooled median of P or size. It is another base and does not stand for the base's shallow 58 %. The base's P needs one tape lookup on srv for 1 998 fills (H7's pass of 830 fills was 270 s wall, 3 shards).
- **Messages a minute with the rungs under 3 % removed — NOT measured; a model (модель / догадка).** A9 counted messages per coin and class, never per rung (its README: «Messages per rung were not counted»). Uniform load per rung and a rung shallow when (the pooled median depth in V of its fills) × (the coin's V in %) < 3 %: keep share 0.2 – 1.0 per coin (26 of the 35 coins lose at least one rung), **33 % of the 1.29 M messages of the month removed; the account's peak minute 1 373 → 926 at the message-weighted ratio (range 275 – 1 373, because the coins of that minute are not stored)** against 1 200. A9 itself says 97.8 – 99.7 % of the cancels are the gate going off, so the load follows the gate, not the rung depth, and the model is not evidence that the shallow rungs are most of the messages. The exact count needs the A9 pass with a per-rung message class (srv).

## Attacked, and not checked

- **Artefacts.** One month; UAI is one event, all six heaviest are among the 17 ≥ 30-trade coins; the base's largest drawdown 53.6 % is UAI, and every gate / exit row that keeps ≥ 90 % money is also scored without UAI in its own column. The rule needs a 3-coin gap among 17 coins (18 %); with the six out only 11 coins remain, so «direction holds» can fail by one coin. The band is the base's range of four draws, applied to variants with other tails (a wider band moves more cells inside). The gate and cap cells are flags: a refused fill is dropped, nothing re-armed, the one-price ledger is not re-run (N2 ran only the 10 V gate and cap 1, on the other window set, 26 coins).
- **«Below» is measured on net % only.** 162 of 212 E1 exits differ below the centre exit; the same exits cut the largest drawdown (the owner's thesis is the tail, not the money). The rule judges the net and ranks by the tail; it does not say an exit is bad.
- **Blind checks done.** The critic's own recount reproduced with his band: 16 of 17 rows equal (outside counts, drawdown, worst coin, money; the one that differs is a flag he recounted from fills, 91 % against 95 %, 1 357 against 1 363 kept fills) — `tables.md` §I. The spec's published band marks reproduced with the spec's method (§L).
- **Not checked:** the kernels and look-ahead of the stored runs (stored per-coin files and fills taken as they are); the drawdown definition (cumulative net by exit time per coin, peak from zero — reproduces the base to the digit, not re-derived for every rule); Sharpe of the deeper-only variant (mine, 31 daily buckets by exit day, ± 0.02 from the file's on the base); a stack-level (per-stack) exit, the walk-forward choice per coin and a second month (R7) — not part of R0 / R0b.

## Deviations

1. Python 3.11 on this PC has numpy 2.2.6 with pandas 2.1.4 (binary mismatch, `import pandas` fails): the scripts ran under Python 3.12 (pandas 2.2.2); nothing was installed or changed.
2. R0b item «printed size» and «messages a minute» are not measured on the base (above): the data is not stored; the brief's lever was stored fills only, no engine run, nothing started on srv.
3. Re-entry reference changed from E1's (the re-entry base) to the same exit without re-entry; 15 P1b coins (7 of them also in P1a: BEAT, B, DUSK, HMSTR, SOLV, SOPH, ZIL) have no base capital and are outside every % (extra columns, `extra-coins.csv`).
4. **Wall: 23 s** (R0 13 s, tables 6 s, R0b 4 s; measured, PC) against the brief's base 8 s (2.9×); **Slow:** the brief's base is one table pass; this is three scripts over 680 cells × 56 coins and the episode count reads 64 k stored fills (P1b, N2).
5. Revision after the verifier (second commit): the R0b depth and rung tables first pooled «net bps a fill» across coins (removed: `r0b-depth-bins.csv`, `r0b-by-rung.csv`); now per coin in % of the coin's capital with parts as counts and $ last. The H7 printed-size table and the message-model sentence lost their pooled medians (counts instead). The «1 P1a coin» in this README was wrong: 7 P1a coins have no base capital (above).

## Files

`cells-all.csv` (one row per cell: counts above / equal / below, outside the band all / ≥ 30-trade / UAI out / six out, drawdown lower / higher, largest dd and ex-UAI / ex-six, worst coin, ex-UAI and ex-six money, `differs`, `differs_alt6`, episodes where stored) · `per-coin-one-capital.csv.gz` (every cell × coin, metric set on the one capital, $ last) · `band-one-capital.csv` · `capital-changes.csv` · `episodes-per-coin.csv` · `base-per-coin-one-capital.md` · `tables.md` (§A capital, §B band, §C families, §D ranking, §E the critic's rows, §F P1a / P1b / N2 / latency / re-entry, §H named coins on one capital — corrects spec §4.3 / §4.4, §I reproduction, §L relabelled coins) · `r0b-depth-per-coin.csv`, `r0b-rung-per-coin.csv` (coin × bin / rung), `r0b-depth-parts.csv`, `r0b-rung-parts.csv` (counts), `r0b-per-coin-tables.md`, `r0b-per-coin-shallow.csv`, `r0b-shallow-cell.csv`, `r0b-printed-size-h7*.csv`, `r0b-messages-model.csv`, `r0b-tables.md`, `extra-coins.csv`. Code: `tools/p42/tk1125/r0_one_capital.py`, `r0_tables.py`, `r0b_fill_model.py`, `r0_extra_coins.py`, test `test_r0_one_capital.py` (5 tests, 1 s: the rescale, the band, the rule, the invariance of the counts to the fixed capital, the critic's recount) (`python r0_one_capital.py <data/wick-only> <out>`; then `r0_tables.py <out> <data/wick-only>` `r0b_fill_model.py <data/wick-only> <out>` and `r0_extra_coins.py <data/wick-only> <out>`; seconds, pandas).
