# The stuck-short exit with chatter: one brief move our way must not switch it off (TK-1002, 11.12.2026)

Owner (verbatim): «такие стопы - по отмене локального сценария нужно расставлять с учетом дребезга» · «это че за хуйня в декабре». Pre-registered before any number: Chronicle PS-1369 / L-930 (`kb/task/TK-1002/prereg.md`). Seen data throughout (RIVERUSDT 10.12 motivated it; 01.08.2025–13.11.2026 chose the rule, 14.11–10.12 was read by a critic): sizes, not proofs. % of the deposit, position = deposit, one position at a time; pp a month = Σ ÷ months (2025 = 5, 2026 to 13.11 = 11, new days = 27 / 30,44).

## 1. Owner table

| question | answer |
|---|---|
| Does a clause «the move our way must HOLD» (run ≥ 5 s or ≥ 15 s, or no clause, or «close within 10 bps») add money to the exit? | **No cell passes.** Against the rule as now, 2025 is negative in all 15 cells (S1 −0,52 … −0,67, S2 −1,16 … −1,36, S3 −1,11 … −1,28 pp a month, both lines); 2026 to 13.11 is negative in all (−0,21 … −0,41). |
| Where does the plus of 2026 come from? | **One trade.** The new days 14.11–10.12 give +2,55 (2,5 % stop) / +10,7 (10 % stop) pp a month on 0,89 month = RIVERUSDT 10.12: −10,15 % becomes ≈ −0,3 %, +9,87 %. Without it the sum of the newly fired trades is −6,4 … −13,1 %. |
| What the clause buys and what it costs (10 % stop, K0N, 16,9 months, (b) run ≥ 5 s) | newly fired 22 trades: stops 1 · +9,87 (RIVERUSDT) · small minuses 11 · −3,27 · wins 10 · −7,49 → Σ −0,89 %; (c) = (d) = (e) 27 trades: 1 · +9,87 / 14 · −3,63 / 12 · −9,46 → −3,22 %; (f) 37 trades → −2,46 %. It catches no other stop: the six old stops the rule leaves alone are not chatter cases (level touched, not busy, or under the entry). |
| Against today's base (2,5 % stop) | S3 (10 % + far take) with (c)/(e)/(f): +1,15 · +0,13 · +0,06 · +0,02 pp a month in K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026 — positive in 4 of 4, but the 2026 part is RIVERUSDT (one trade, labelled); rule (a) itself is +2,43 · −0,36 · +1,33 · −0,56. |
| Engine cell to run | **none** — no variant passes. |

Best cell first (least bad, nothing works): S3 (b) run ≥ 5 s — whole period 3,11 / 3,43 pp a month (K0N / K5N) against (a) 3,14 / 3,40, base 2,5 % stop in the same two lines `kb/task/TK-1002/data/report.txt` §4. One caveat line: the 2026 plus of every 10 % cell is the single trade RIVERUSDT; the 2025 minus is 11–14 wins and small minuses cut.

## 2. What was run

5 variants (a) as now · (b) run ≥ 5 s · (c) run ≥ 15 s · (d)=(e) no clause · (f) close within 10 bps (the non-collapsed reading of (d): (d) with «close ≥ entry» kept IS (e), a close at or over the entry is never 10 bps our way) × 3 stop shapes (S1 2,5 % + one immediate re-entry, S2 10 % no re-entry, S3 10 % + far take) × K0N / K5N = 30 cells, whole period 01.08.2025–10.12.2026. (a) = the engine rows (TK-999 batch + TK-1000 `fwd`); only trades that (a) leaves alone and a looser variant fires on are re-priced on the 1-s tape (TK-996 critic's tape model). Trial count 30 cells; nested, one of them the engine's own.

Gates (all passed): G-fire — model (a) = engine `sb` exits trade by trade in 6 of 6 stop-shape × line cells (S1 139 / 118, S2 141 / 119, S3 141 / 119 exits, engine-only 0, model-only 0, nothing undecided); G-money — the model's price of a 61-s exit against the engine's `sb` rows: 130–132 exits, Σ model −42,5 / −45,1 against engine −41,9 / −44,5 %, mean |diff| 0,0175 % a trade (`gmoney.txt`); G-K5N — `K5N = K0N rows with h3n = 0` reproduces the 542 stored K5N rows of the old windows 542 of 542; hot-hour flag from the store equals the stored one on 12 of 12.

## 3. Weak points (п. 45) — not checked

- K5N of 14.11–10.12 has no engine rows (TK-1000 ran K0N only): derived by the h3n rule (gate above), a model; RIVERUSDT is in K5N under it.
- S1 re-entry of a newly fired trade = `ride` (one re-entry at the entry line, then the original exit) — a model; the engine's own re-entry is not run; G-money covered the exits, not the re-entries.
- False-minus attack, untested: hold lengths other than 5 / 15 s, decision ages other than 60 s, the busy flag off, a different window of the run, chatter judged by distance instead of closes. Opposite direction (keep the position when chatter is seen) = (a), printed beside.
- 1-s closes: a dip shorter than a second is not seen, as in the engine's own definition.
- 27 new days: no rate; the four new-day trades fired are 2–3 per cell.

Tools `tools/p42/tk1002/` (`rows.py`, `tape.py`, `model.py`, `report.py`, `mech.py`, `gmoney.py`; srv units `tk1002-*`, out `/data/tk1002/out/`), data `kb/task/TK-1002/data/`.
