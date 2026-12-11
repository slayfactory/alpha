# TK-999 pre-registration — the stuck-short exit on a busy coin: one engine run

Written BEFORE the first engine number of the rule (the engine key is built and tested first; the run follows). Owner 11.12 (verbatim): «нахуй нам большой стоп. или нахуй нам вообще любой маломальсктй стоп если мы можем быстро капитулировать при локальной отмене сценария при сохранении идеи сетапа. с перезаходом например если сетап не кололся» · «такие стопы - по отмене локального сценария нужно расставлять с учетом дребезга» · «ну вот я думаю что мы в комбинаторике стопов еще найдём что то» · «в общем мой поинт там был такой - страховка не нужна потому что мы туда не собираемся идти».

## Row (VESSELS § 2)

- vessel: stops (a big stop becomes a small exit), paid by wins cut and small minuses added.
- reason: a short that is open 60 s, never went 10 bps our way, has not touched the level, is not under its entry, and sits on a coin that trades at its usual pace or faster is not the trade the return exit waits for; on the tape model it catches 34 of the 42 big stops at zero net.
- size of the move and price (critic's tape model, `docs/research/reviews/tk996-critic-2026-12-11.md` line 5 / claim 3, seen data): −0,22 / −0,07 / +0,02 pp a month (no re-entry / one re-entry / re-entry + the rule once more); 51 wins −35,6 % and 42 small minuses −6,3 % pay for 34 stops +38,5 %; big stops 42 → 8, trades losing ≥ 1 % 42 → 20 (one re-entry), worst month −2,14 → −0,72 %.
- ceiling (counted before any run, never-errs = the rule fires on every big stop and on no win or small minus): 42 stops × 1,13 % mean saving ≈ 47 % ÷ 15,44 months = +3,1 pp a month on the 2,5 % base; under a wide stop the same count replaces 9 tail trades (−5 … −10 %) by exits at ≈ 0. Both ceilings are above 0,2 pp, the task is allowed (VESSELS § 2).
- opposite direction (same pass): the quiet side (exit the quiet ones) −1,48 pp a month, the state alone (twin, always exit at 60 s) −1,70 (critic's count, no engine run); the key carries `skf = 0` (state alone) as a switch but it is NOT in the 32 cells.
- data: the engine on the proven tick store `/data/p42-tk599/tick-store` (quantity block = taker-sell notional per trade; the book is not stored for the whole period).

## First check, before any engine work (done on stored rows)

Of the 9 tail trades of the 10 % stop (XNY, HOLO, TURBO, SQD, CYS, H, SPACE, VELVET, TUT): how many does the rule fire on at 60 s, and how many of the 8 stops it misses are tail trades. Result in `kb/task/TK-999/data/tail-check.txt` and the card (seen data, a count, not a verdict).

## Rule (the key `sk`, off by default)

For a SHORT position, ke = the UTC second of the first lot's fill, N = `sk` = 60 s. At the first trade with time ≥ (ke + N + 1) · 1000 ms the position exits at market (engine exit path, kind `sb`, engine fills as-is) iff: the level was never touched; every 1-s close of the bars ke + 1 … ke + N is above entry × (1 − 10 bps) and the close of bar ke + N is not under the entry; and the coin is busy: the taker-sell notional of those N seconds ≥ the median of the rolling N-s sums of the 30 minutes before the fill second (the fill second excluded; X > 0; fewer than one window → not busy). The position-level reference is lot 1 (lot 2 and the far parts follow lot 1's decision; a lot 2 not yet filled when the rule fires is cancelled).
Re-entry `sre`: 0 none · 1 one re-entry through the engine's normal later signals of the same level (the level stays alive for 60 min after the rule exit, the second trade rides without the rule) · 2 the same, the second trade has the rule once more; no third entry. Deviation from the tape model, known before the run: the engine's cooldown `cool_min` = 5 min applies after every exit, and the re-entry is the engine's own entry (zone signal of a later minute), not «the entry line E at once»; the base cells carry `fu = 1` (`fu` requires `zn = 0`, so the `zn` machinery is not used).

## Cells: 32 = 2 lines × 16 (the 8 `off` cells are the stored cells, re-run as the byte-equal gate)

Lines K0N + e (`fa=s0004`) and K5N + e (`fa=h3n`); rule {off · `sk=60 sre=0` · `sk=60 sre=1` · `sk=60 sre=2`} × hard stop {2,5 % (base) · 10 %} × take {base m 1 · the stored far take m 2 (`t_low=2 t_high=10`)}. Names: `<stored cell>` (off), `<stored cell>_sk`, `_sk1`, `_sk2`. Stored cells: `x_e25_cn`, `cn_s2p5_m2`, `cn_s10p0_m1`, `cn_s10p0_m2` / `k5n_e25`, `k5_s2p5_m2`, `k5_s10p0_m1`, `k5_s10p0_m2`. Stored period: the 16 windows of `/data/tk985/p3/run` (y08 … y12 = Aug–Dec 2025; m01 … m06, wa, wb, wc, n1, fwd = 2026), months 5 / 11 as `part3.md`; the same engine binary lineage, the same keys otherwise. Number of cells looked at: 24 new + 8 reruns; no other cells after the read.

## Gates before any reading (a failed gate stops the reading)

G-off: each of the 8 `off` cells byte-equal (`short-trades.csv`; `fwd`: the stored list is a byte prefix) to `/data/tk985/p3/run/<window>/<cell>/` in all 16 windows — proves the key off changes nothing. G-eng: the fired exits carry kind `sb` only in cells with `sk > 0`; in a `sk` cell no trade of kind `sb` exits before ke + 61 s.

## Output per cell

Three lines — stops n · Σ %, small minuses n · Σ %, wins n · Σ % (stop = the engine's hard-stop exit `stop`; a rule exit `sb` is a win if pnl > 0, else a small minus; its n · Σ is printed as a fourth line «rule exits») — plus «tail» (trades worse than −2,5 % of the deposit: n · Σ %); by month, 2025 and 2026 apart; position = deposit, first-come as `part3.md` (В-274); key metrics: перехай (max days between new highs), win rate, Sharpe, max stops in a row, max minuses in a row, R:R, worst month; pp a month (Σ ÷ months) against (a) the same stop and take without the rule and (b) the 2,5 % base cell of the line; beside: the tape-model numbers of the critic (engine vs tape agreement) and the fill-line correction of TK-989 (K0N + e 500 $ 3,25 → 2,38; engine fills as-is, the correction is a print, not a change of any cell).

## Verdict rule (fixed now)

1. **Works against the same stop / take:** Δ pp a month > 0 against the matched `off` cell in 4 of 4 periods (K0N 2025, K0N 2026, K5N 2025, K5N 2026) — «in both years on both lines».
2. **Works against the 2,5 % base:** Δ pp a month > 0 against `x_e25_cn` / `k5n_e25` in 4 of 4 periods (read separately; for the 10 % + far take cells this is the ledger of VESSELS § 5 plus the rule).
3. A cell that is > 0 in 4 of 4 against the base but not against its own `off` cell is reported as «the stop and the take pay, not the rule»; a cell that fails 1 is «не работает» only for this exact rule, state and 60 s, with the list of what was not checked.
4. Both cost lines (stops n · Σ, small minuses n · Σ) beside wins; best working cell first, one caveat line (В-264, п. 46); best of 24 new cells is flagged; the day-block 90 % interval of every Δ is printed beside; a plus rests on its top 5 setups → print the number without them.
5. «Stops cut» is not the bar (п. 46 of preferences: judged by money and the stop enrichment: stops cut as % of all stops against trades cut as % of all trades).

## Second arm (description only)

The critic's book flag (bids at the touch not thinner than at the fill) on top of the rule: skipped. The engine reads no order book (the book exists only around the paper-bot signals, `/data/book-keep`), so it cannot read the flag without new data; the tape-model result of the critic (best of 12 cells +0,33 pp, 2025 +0,79 / 2026 +0,11, one year, p 0,20 inside line 5) stays a lead.

## Weak points known before the run

Seen data (the rule and the busy flag were picked by the critic among 6 flags and 15 cells on these trades; the engine run is the first look WITH the real engine, not a forward test); first-come slot model on stored rows (the engine has p = 3 places); the re-entry is the engine's, 5 min cooldown; lot 2 follows lot 1; the 4 ms exit latency and engine fills as-is; 2025 is 5 months (a big stop is 20 trades a period). A verdict on this exact state at 60 s, not on the idea of local capitulation.
