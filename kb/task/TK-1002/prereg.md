# TK-1002 pre-registration — the stuck-short exit with chatter: one brief move our way must not switch it off

Written 11.12.2026 BEFORE the first number of any variant (only row counts of the stored cells were looked at: 626 rows a cell). Owner (verbatim): «такие стопы - по отмене локального сценария нужно расставлять с учетом дребезга» · «нахуй нам большой стоп … быстро капитулировать при локальной отмене сценария» · 11.12 on the December drop: «это че за хуйня в декабре».

## What was seen (this is NOT a clean test)

- RIVERUSDT 10.12.2026 motivated the question (seen, TK-1000 critic): a second closed 11,8 bps our way at second 16, which switched the rule off; −10,15 % under the 10 % stop. The six old stops the rule leaves alone (MYX, XPIN, BLESS, YB, BEAT, UB) are seen too.
- The whole period is seen: 01.08.2025–13.11.2026 was used to choose the rule (TK-996 critic), 14.11–10.12.2026 was read by the TK-1000 critic. Every number here is «found on these data»; sizes and candidates, not proofs. Forward months decide.

## Row (VESSELS § 2)

- vessel: stops (the tail of the 10 % stop; the 2,5 % stops), paid by the small minuses and the wins the looser clause cuts.
- reason: «never closed a second 10 bps our way» is switched off by one brief dip, so a short that chattered and then fell back under the wall is left to run to the stop; a clause that needs the move to HOLD keeps the rule on such trades. Who pays: the wins that chattered first and then went on to win.
- ceiling (counted before any run, never-errs, from the critics' records, no new compute): the clause can touch only trades the rule leaves alone: 7 trades of the 497 days that ended at a big stop (MYX, XPIN, BLESS, YB, BEAT, UB under the 2,5 % stop; RIVERUSDT under the 10 % stop); the only tail trade among them is RIVERUSDT −10,15 % → ≈ −0,2 % at 60 s = +9,9 % in 16,3 months = +0,6 pp a month at position = deposit; the six old ones came back under the 10 % stop (+1,36 % in total), so the same exit there gives at most the 2,5 %-stop saving. Ceiling > 0,2 pp, the task is allowed. The price (wins cut) is what the run measures.
- opposite direction (same pass): the clause stricter than «never» does not exist (a). The opposite action on the same object — keep the position when chatter is seen — is the variant (a) itself, printed beside.
- data: the 1-s tape of the proven tick store (taker-sell notional per second, closes, lows) — it SEES the object (a close of a second 10 bps our way, the level touch, the sells of the minute). Not a proxy.

## Variants of the clause at the 60-s decision (the other conditions unchanged: level untouched in bars ke+1…ke+60, short open at the end of bar ke+60, busy flag, the fill is the first trade after the decision)

«our way» = a 1-s close ≤ entry × (1 − 10 bps); bars ke+1 … ke+60 as in `stuck.rs`.

- (a) as now: no 1-s close our way in the 60 s, and the close of bar ke+60 ≥ entry (not under the entry). The engine's rule `sk=60`.
- (b) no RUN of ≥ 5 consecutive 1-s closes our way; the close of bar ke+60 ≥ entry.
- (c) no RUN of ≥ 15 consecutive closes our way; the close of bar ke+60 ≥ entry.
- (d) as written by the owner's coordinator: «at the 60th second the price is not ≥ 10 bps our way», the other conditions unchanged, i.e. with «close of bar ke+60 ≥ entry» kept. **(d) is identical to (e) by construction** (a close at or over the entry is never 10 bps our way). Printed as «d = e», no separate cell.
- (e) no clause at all: only «close of bar ke+60 ≥ entry», level untouched, busy.
- (f) added by the executor (deviation, stated here before any number): the reading of (d) that does not collapse — the condition «close of bar ke+60 ≥ entry» is replaced by «close of bar ke+60 > entry × (1 − 10 bps)» (the price may sit up to 10 bps under the entry, not more); level untouched, busy.
Ladder (each contains the one before, same exit moment): (a) ⊂ (b) ⊂ (c) ⊂ (e) ⊂ (f). Distinct variants: 5 (a, b, c, e, f). A variant fires on every trade (a) fires on, with the same exit, so (a)'s rows are used as they are; only the NEWLY fired trades are modelled.

## Cells

3 stop shapes × 5 variants × 2 lines (K0N + e, K5N + e) = 30 cells + the 2,5 % base of each line. Stop shapes (the owner's three of TK-999): S1 = 2,5 % stop + base take + ONE immediate re-entry at the entry line (engine key `sre=1`); S2 = 10 % stop + base take, no re-entry; S3 = 10 % stop + far take (`t_low=2 t_high=10`), no re-entry. Trial count of this task: 30 cells (the 5 variants are nested; one is the engine's own); best-of-many flagged.

## Data and the model

- Window: 01.08.2025–10.12.2026. Engine rows: the TK-999 batch (windows y08…wc, n1 to 24.11) and the TK-1000 engine run `fwd` (25.11–10.12, K0N cells only). Print 01.08.2025–13.11.2026 and 14.11–10.12.2026 apart; the year split for the verdict is 2025 (5 months) and 2026 (the whole 344 days, old part and new days printed apart).
- Newly fired trades are modelled on the stored 1-s tape exactly as the TK-996 critic's tape model (`tools/p42/tk996/critic_count.py` `state_exit`, `tools/p42/tk991/counts.py` `cap`, `tools/p42/tk985/ev_cf.py`): exit at the first trade after the decision + 4 ms, engine formulas, +1 bp a market leg; S1: ONE re-entry at the entry line (`stall_count.reentry`), then the original trade rides to its original exit; re-entry after the original exit or a pierced level = no re-entry. Rows get first-come recomputed (one position at a time, position = deposit, as TK-999).
- K5N for 14.11–10.12 has no engine rows (TK-1000 ran K0N only; no engine run here): K5N = the K0N rows whose candidate has `h3n = 0` in `ftab-live.csv`, a model labelled so, after the gate «this rule reproduces the stored K5N trade set in the old windows».
- Gates, before any variant is read: G-fire: the model's (a) fires equal the engine's `sb` exits trade by trade in every stop-shape cell (K0N and K5N); G-K5N above; G-tape: every decided trade has its 1-s tape (no «no quantity» drop; a drop is counted and printed). A gate that fails stops the read and is reported.
- Not run here: the engine, a download, any find / du over big directories. srv units `tk1002-*`.

## Output per cell

Three lines — stops n · Σ %, small minuses n · Σ %, wins n · Σ % — and the tail (trades worse than −2,5 %); by month; key metrics (перехай = the longest wait for a new high, win rate, Sharpe by day, max stops in a row, max minuses in a row, worst month, drawdown, minus months, stops n, minuses n, R:R); pp a month against variant (a) and against the 2,5 % base, per period (K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026) and 2026 split into 01.01–13.11 and 14.11–10.12.

## Verdict rule (fixed now)

A cell (variant × stop shape) PASSES iff net money against (a) is > 0 in all four periods (K0N 2025, K0N 2026, K5N 2025, K5N 2026, 2026 to 10.12) AND the adjacent variant on the ladder (b ↔ c ↔ e ↔ f; for (b) the neighbour is (c), for (f) it is (e)) has the same sign in all four periods (a plateau, not a peak). A plus that disappears when the single best trade is removed is labelled «one trade». A variant that passes names ONE engine cell to run (no engine run in this task). Not passing is a finding: «the chatter clause adds no money» with the lists of what was not checked (hold lengths other than 5 / 15 s, ages other than 60 s, other windows of the run, the busy flag on / off).
