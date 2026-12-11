# TK-992 — one re-entry after the return exit while the setup is alive: the ceiling stops it (11.12.2026)

Row and definitions: `kb/task/TK-992/defs-v1.md` + `defs-v2.md` (critic round 1 PASS @ 909ea0221, edits F1–F6 in before the count). Data: stored engine cells `x_e25_cn` (K0N + e 0,25) and `k5n_e25` (K5N + e), `fc = 1` trades of windows y08 … n1 (2025-08 … 2026-11, 15,8 months); phase-1 signals of the SAME cells re-dumped with `P42_SIGSX` (no key changed; G-dump PASS in 30 of 32 cell-windows; y07 DIFF, out); ticks of the tick store. Code `tools/p42/tk992/` (`dump.sh`, `count.py`, `report2.py`), raw `kb/task/TK-992/{count,report2}.txt`. Money: pp a month = Σ engine pnl $ / 2 500 / months × 100; base of the same population: K0N 3,49, K5N 4,07 (the TK-990 block-T 3,22 / 3,71 includes y07 and ends 13.11; not a tie, same function both sides).

## Answer

**The rule «one re-entry after the return exit while the level is not stabbed» has almost no cases: 5 of 454 K0N and 5 of 382 K5N return exits (0,32 a month). The never-errs bound is 0,14 pp a month against a rung gap of 0,45–0,96. Stop (F6 a); no engine cell, no key.**

| | K0N + e | K5N + e |
|---|---|---|
| return exits (final kind Return, fc = 1) | 454 (wins 207 · +1,93 pp, small minuses 247 · −1,94 pp, net −0,01) | 382 (178 · +1,76, 204 · −1,60, net +0,15) |
| S1 not stabbed (depth ≤ engine tolerance, 1 tick) | 50 = 11,0 % (wins 2 · +0,00, small minuses 48 · −0,50) | 44 (1 · +0,00, 43 · −0,45) |
| S1 with a later phase-1 signal of the level | 20 (15 only inside the 5-min cooldown) | 20 (15) |
| **S1a eligible (later signal ≥ exit + 5 min = engine cooldown)** | **5 (2025: 2, 2026: 3), 0,32 a month** | **5, 0,32 a month** |
| S2 stabbed (depth > tolerance; ≤ 5 bps 30 / > 5 bps 368) | 398 (+ 6 without ticks); **later signal on 0 of 404** | 333; 0 of 338 |
| F6 (a) never errs = n a month × mean win ($ 10,94 / 11,29) | **0,14 pp a month** | **0,14** |
| F6 (b) as a first entry = n × mean net per trade | 0,03 | 0,04 |
| gap to the next rung (E + Δ): K0N 500 $ 0,45–0,62 · 2 500 $ 0,65–0,78; K5N 500 $ 0,80–0,83 · 2 500 $ 0,67–0,96 | 0,14 < 0,45 | 0,14 < 0,67 |

G-alive 2×2 printed first (`count.txt`): the cell (S2, signal ≥ exit + 5 min) is 0 in both lines in both years, as the rule requires.

## Why so few (the mechanism, found in the data)

1. A return exit needs a touch of L, and almost every touch is a stab: **S2 = 89 % of return exits** (S2b > 5 bps: 368 of 454). The engine kills a level on a minute pierce (В-197 / `pp`), so after a stab **no phase-1 signal of that key ever comes: 0 of 404 K0N, 0 of 338 K5N**. Re-entry on «not stabbed» (the owner's rule) therefore cannot reach the stabbed class C that holds the fat ones (TK-990).
2. S1 is where the return exit is a scratch: 48 of 50 are small minuses (−0,50 pp a month), 2 wins. Of 20 S1 with a later signal, 15 come inside the 5-min cooldown (`cool_min`, unchanged by C6) and are lost; R-all (cooldown removed — another key, not this task) would be 20 re-entries, never-errs 0,55 pp, first-entry mean 0,11 pp.

## The fattest, one by one (K0N; TK-990 block T, fc = 1)

70 fat traded by K0N: exits rt 49 · trail 19 · stop 2. **Of the 47 fat Return exits in y08 … n1: S1 4, S2a 3, S2b 40; later signal ≥ 5 min on 0 (even ALPINE, S1, 2 546 s hold, has none).** So the engine re-entry catches 0 of the 47; the list with stratum, depth, hold, MFE is `report2.txt`. Reach after OUR exit (≥ 670 bps beyond L within 60 min after the exit, of 100 return exits): all 10,3 (2025 9,3 · 2026 10,9), S1 6,0 (3 of 50), S2a 10,0, S2b 10,9, against 9,8 of 100 confirmed breaks: **the moment of the return exit carries no enrichment of the far move** (counts, base beside; the K5N table is in `report2.txt`). The S1a eligible five: 0 reach 670 bps after the exit.

## S2 return exits: did the price break through again after our exit? (D4, counts, from `count.json`)

«Largest excursion in the 60 min after our exit, not before a new return; volatility twin not computed» — a count of what the path did, **not an edge**. E = the deepest print beyond L between entry and our exit; «new low beyond E» = the 60-min post-exit low is deeper than E.

| S2 return exits | n | back below L | new low beyond E (of 100) | 2025 | 2026 | beyond E by > 50 / 100 / 200 / 670 bps | median excess |
|---|---|---|---|---|---|---|---|
| K0N + e | 398 | 377 | 343 (86) | 124 of 148 | 219 of 250 | 289 / 241 / 169 / 39 | 193 bps |
| K5N + e | 333 | 316 | 286 (86) | 105 of 126 | 181 of 207 | 243 / 204 / 143 / 30 | 199 bps |

The engine has no signal after a stab (0 later signals on these 731 exits), so none of this is reachable by the engine entry; it is the size of the S2 object for a new row, with the volatility base still to be counted.

Join note: the K5N rows are joined to the `x_e25_cn` phase-1 dump (phase 1 is identical for both lines; critic check on srv: own-signal self-match 781 of 781 K0N, 665 of 665 K5N).

## Facts for a new row (S2, counts only; not a verdict on the idea)

The idea «keep us in the fattest» lives in the stabbed class (43 of 47 fat Return exits are S2). The engine has no signal there by design; an entry after the stab is the В-246 «перепробой после закола» family (TK-832: three attempts, 10 variants, «not seen» / «refuted, that implementation»; entry at the re-break of E on the tape 47,3 / 50,3 of 100 against 50,0). A new row would need: a re-break rule on the tape (the object is seen by ticks), its own ceiling count, and the price of every failed re-entry (2 legs, TK-989 Δ, 0,50–0,69 pp a month per 1 bp). Not started.

## Weak points (В-264, п. 45)

- **False− (the «no»):** this is «does not reach the rung under the owner's rule and the engine's cooldown», NOT «the idea does not work». Untested: cooldown shorter than 5 min (R-all never-errs 0,55 pp, a first-entry mean 0,11 pp: still below every gap by (b)); S2 re-break entry; the long side; signals no stored cell traded; re-entries by a rule other than «the same entry on the same level».
- **Bound direction:** (a) is generous (every re-entry earns the mean win, no fills, no filter `fa/fo/fv` applied, no entry-zone rejection, no displacement) and is already below the gap; Δ of TK-989 would lower it further.
- **Population:** y07 out (G-dump DIFF: 6 days missing in the y07 tree; 36 / 27 trades re-run against 38 / 29 stored); fc = 1 only (634 / 542 of 781 / 665 stored trades); 6 K0N and 5 K5N return exits have a tick gap in the day files (no stratum, listed as NA); base 3,49 / 4,07 vs published 3,22 / 3,71 (window set), so no «tie» is claimed.
- **Definitions:** S1 = depth ≤ `tol_e8` from the stored `tick` setup row over [entry, exit], ticks; later signal = phase-1 dump of the same level key (`sig_ms` > exit), eligibility ≥ 5 min; one side (short), one engine binary (`alpha-tk903.ecd4e417`), 2025-08 … 2026-11, no parameter chosen, no grid, trials: 1 count.
- **Cost lines:** stops are not in the Return-exit population (kind stop = out by F5); the small-minus line of the population is −1,94 / −1,60 pp a month (K0N / K5N), wins +1,93 / +1,76: the re-entry would add to the small-minus line more often than to the win line in S1 (48 of 50 S1 exits are scratches).
- **Gates:** G-ext (engine as the exit instrument) and the engine cell were NOT run: the stop rule fired first. No new key written, no code change in `src/`.
