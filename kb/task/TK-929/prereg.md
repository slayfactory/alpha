### TK-929 stage 1–2 (В-261): far take H10 — new drawdown remedies, alone on K0, then K5N + K0N (prereg)

Written before any number of these cells. Executor «исп · TK-929 · far-take-dd · v1», coordinator `thr_ty6ae9r46y`.

**Seen data.** 2025 and 2026 are SEEN for the far take (L-710 / TK-865, TK-914 L-769, TK-918 L-774, TK-924 L-782, TK-925 L-783). Everything selected here is «найдено на этих данных»; the out-of-sample check is 2024 (TK-916), the cells below are frozen for it.

**Question.** H10 (50 % of each lot held to a 10 NATR take, 24 h, the lot's 2,5 % stop, no trail, no return exit; cell `f50s25t24`) adds ≈ +1 000 $ / yr on K0N / K5N in both years (K5N pooled +2 358 [+384; +4 379], TK-925), but the max drawdown grows ×2–4 to 88–95 % of the 500 $ margin. Can a NEW remedy keep ≥ 70 % of the H10 gain with dd ≤ 1,5 × the base dd?

**Already tried — excluded here.** Far share fp 30 / 50 of every lot, far stop 1,5 / 2,0 / 2,5 %, hold 6 h / 24 h (TK-918, 0 / 24 pass); far take 10 / 15 / 20 NATR, fallback trail / 60-min time / hold (TK-865); X-coin-only and 08–12-only derived cells (TK-914, descriptive); a cap on concurrent far parts / pause after N far stops (TK-918 verifier: misaimed — the 2026 episode is a far-hit drought, not a stop cluster).

**Mechanism behind the remedies (TK-918 verifier, TK-924).** The far part is a 24-h short with a 2,5 % stop = short alt beta; misses come when a +2,5 % squeeze comes before the 10 NATR fall, concentrated in signals followed by an alt-market bounce (Nov–Dec 2026 K5N 0 / 10 takes when alt ↑ > +1 % in 24 h). Remedies: (L) put the far part only on lot 2 (the deeper, better-priced entry; lot 1 and the lot-2 decision stay base); (B) protect a far part that already moved in favour (stop to breakeven / to the take-1 price after X NATR) — a squeeze after a partial fall then costs 0 instead of −2,5 %; (Y) exit the far part when the alt market bounces from its low since the entry (the TK-924 miss pattern, causal); (M) hold the far part only when the alt market already fell over the 24 h before the entry (pre-entry, the regime where hits sit).

**Engine (new keys, `breakout tick`, all require `fp > 0`, all off by default = byte-equal):**
- `fpl=2` — the far split only on lot 2; lot 1 (and line / ladder lots) run as the base lot (the lot-2 decision then uses the base lot-1 exit).
- `fzb=X` (NATR ×1000, the take unit) + `fzbl=L` (NATR ×1000, 0 = entry): once the far part's best price reaches entry − X·NATR (short), its hard stop moves to entry − L·NATR (only tightens; effective from the next trade, as the lot's breakeven). L = 1 NATR = the lot's first take price (`t_low` = 1 NATR).
- `fzy=Y` (% of the index): alt index I = chained median over all Binance USDT-M contracts in `/data/bars/m42` of the minute log return ln(c_m / c_{m−1}) (contracts with close > 0 in both minutes). Running low L starts at I of the last closed minute before the entry minute; for each later minute m (closed at (m+1)·60 s): L = min(L, I_m); if I_m − L ≥ ln(1 + Y %) the far part exits at the market on the first trade at or after (m+1)·60 s (kind `tx`). Horizon = the far part's 24 h.
- `fzm=T` (%, T < 0): alt24 = median over contracts of c(m₀−1) / c(m₀−1−1440) − 1 at the last closed minute before the entry minute m₀ (contracts with both closes > 0); the far split is on for this lot only if alt24 ≤ T; else the lot is the base lot. No index value → base lot.
- The alt series is a precomputed file (env `P42_ALT`), built once from `/data/bars/m42` by `tools/p42/tk929/altidx.py`.

**Cells (10 remedy cells per base; all = H10 `fp=50 fz=10000 fza=-1 fzf=-1 fzt=1440` plus):**

| name | keys | remedy |
|---|---|---|
| L25 | `fp=25 fpl=2` | far part = 25 % of lot 2 only |
| L50 | `fpl=2` | far part = 50 % of lot 2 only |
| B3e | `fzb=3000 fzbl=0` | far stop → entry after 3 NATR |
| B3t | `fzb=3000 fzbl=1000` | far stop → take-1 price after 3 NATR |
| B5e | `fzb=5000 fzbl=0` | far stop → entry after 5 NATR |
| B5t | `fzb=5000 fzbl=1000` | far stop → take-1 price after 5 NATR |
| Y1 | `fzy=1` | exit on alt bounce ≥ 1 % from its low since entry |
| Y2 | `fzy=2` | exit on alt bounce ≥ 2 % |
| M0 | `fzm=-0.001` | far part only if alt fell over the 24 h before entry (alt24 < 0) |
| M1 | `fzm=-1` | far part only if alt24 ≤ −1 % |

Shorter far time cap — not run: TK-918 6 h vs 24 h kept dd within 10 % in 27 / 36 pairs and cut ΔΣ in 28 / 36.

**Bases and order (В-261).** Stage 1 (rule alone) on K0 (`c0`) — reported; the same cells on the current base K5N (`c5n`) and on K0N (`cn`) — the verdict (coordinator brief). References per base: the base and H10 (`f50s25t24`), gate byte-equal to TK-918 in 22 / 22 history windows, forward prefix-equal. Stage 3 (combinations) only of passing cells: the best passing cell of each passing family (L, B, Y, M; best = highest min over the 4 base-years of ΔΣ / ΔΣ_H10), all pairs + all together, the same rule, a second small batch; no combination if ≤ 1 family passes. В-259 bank levers (stage 2) not in this task.

**Data.** 2025 = y01–y12 (entry days 01.01–31.12.2025); 2026 = m01…n1 + forward (01.01 – last bot day; forward rows «forced» after 03.12 dropped). A trade belongs to the window that owns its entry day; daily P&L by the exit day (UTC).

**Money.** $ = engine net × 5 (500 $ margin, lev 5, p = 3) as TK-914 / TK-925; dd also in % of the 500 $ margin; × 3 / 5 for the 1 500 $ position.

**Rule (fixed).** A cell PASSES if on K5N AND on K0N, in 2025 AND in 2026: ΔΣ_cell ≥ 0,70 × ΔΣ_H10 (Δ against the base of the same base and year) AND max dd_cell ≤ 1,5 × max dd_base (the year's daily curve). The remedy works if ≥ 1 cell passes; best-of-10 flagged; a passing cell with no passing neighbour in its family on both bases is «isolated». Nothing else changes the verdict.

**Step 0 (descriptive, H10 vs base, every base × year).** Loss per new far-part stop $, gain per far hit $, break-even hit rate vs actual; the dd episodes of H10 (peak → trough dates, changed trades n·$, far hits / new stops n·$).

**Reported, not in the rule.** Σ, ΔΣ with the day-block bootstrap 95 % interval (block ⌈n^⅓⌉, 4 000 resamples, seed 929), Sharpe (daily, √365), dd $ and % of margin, longest re-high (days), three lines (far hits n·$, new stops n·$, base small minuses n·$ before → after), wins / non-stop losses / stops n·$, months Δ per year, compounding % (100 % reinvest by day on 500 $), the п. 48 framing check of every claim.

**Trial count.** This batch: 10 cells × 3 bases (20 verdict cells). Before it on the same data: TK-865 (225), TK-914 (≈ 252 subgroup looks + 6 cells), TK-918 (36 cells), TK-924 (2 splits), TK-925 (1 recount).

**Frozen for 2024.** `tools/p42/tk929/cells.txt` at the run commit, the binary md5 in the card, the same rule.
