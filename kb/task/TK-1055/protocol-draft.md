# TK-1055 — protocol DRAFT v1 (13.12.2026): A-pre far-part sleeve — share dial fp 5 / 10 / 20, the opening-hole fixes, the take as a concentration control

DRAFT for the critic; nothing registered, nothing run. Child of H-419 / H-383, family PS-1389 (TK-1053, critic PASS). All numbers are seen data (16 months) unless marked; every label «seen only». What is not restated (data sheet, frozen set, A-pre reading rule, nulls, ladder, P bars) is **PS-1389 verbatim** (`kb/task/TK-1053/protocol-draft.md` §3–§11, `protocol-addendum.md` §16).

**His words.** «остальное в целом делай прикольное» (В-301) → develop the sleeve on its working accounting A-pre. «скорость не цель а аксиома блять» (В-305) → one `--jobs` call per window, wall and engine idle share reported. В-274: one place, whole deposit, no leverage → A-pre is the record; gross ≤ 1 + fp / 100 for the overlap seconds (1.05 / 1.10 / 1.20×) is printed beside every cell. В-299 «меня слабо интересуют метрики авг меня интересуют устойчивость стратегии и помесячные метрики» → the opening hole is read as a STOP STREAK, every hole number printed with and without 2025-08.

**Row and thesis.** Long profit; after the base closes we hold fp % of each lot (6 % stop) to the next first-come base entry (or a +kR take): money comes from dumps that continue. TK-1053 p10k6: +1.11 pp a month [−0.34; +2.51], but 80 % sits in the 10 best paired trades (+$79 of +$98), 73 % in 5 coins, перехай 90 = the opening window 31.07–29.10.2025 (2025-08: 16 of 30 far parts stopped, month −5.4 against −2.1). Opposite direction: far stops 258 · −$535 of 608.
**What a size sweep shows (corrects the brief's framing).** A-pre is per-trade linear in fp (G0-f, deviation 0.004 pp), so Δ(fp) = fp / 10 × 1.22 − 0.11 (7 lost keys; model +0.50 / +1.11 / +2.33) and the top-10 share is the SAME at every share. The sweep shows the risk dial (DD, worst month, перехай, exposure) and checks the engine; it does not separate signal from noise. That is read from the take dose (column C), R1 and the forward days.

## Gates (money = pp a month of the whole deposit, $500, no leverage; fee Bybit VIP 3 maker 1.4 / taker 3.5 bps, delay 4 ms, engine fills; 14 windows y08…wc, entries ≤ 13.11.2026; days 14.11–10.12 used up, 11–13.12 reserved for PS-1384: never run)
**G1-a** binary = the `--jobs` build of master (TK-1054 part 1, `0fee3deeb`; md5 printed): base, p10k6, p10h0 byte-equal to the stored TK-1053 cells, 14 of 14 (diff stops the run). **G1-b** engine Δ at fp 5 / 20 within ±0.10 of +0.50 / +2.33, per-trade mean |dev| ≤ 0.01 pp, main ladder = base sizes (m02 smoke, `--keep-orders`); fail → printed, cells read as they are. **G1-c** maker `fz` + pre-emption row `xx` 42 together (unproven): m02 smoke, take fills strictly through the limit, the rest close at the row. **G1-d** producer (`tools/p42/tk1055/`, imports `apre_rows53`): rows 41 / 42 equal the stored `xe53.csv`; ids 43–45 touch = first print ≤ fill × (1 − k × 2.5 %).

## Variants (columns in trade order; values = run arguments; `FAR(s) = fp=<s> fza=-1 fzf=-1 fzs=6 fzt=1440`)

| cell | fp | far exit | args tail | xx | trial | group |
|---|---|---|---|---|---|---|
| base, p10k6, p10h0 | 10 | +6R market / none, or next entry (replication) | `FAR(10) fz=0 xx=41` / `xx=42` | 41, 42 | gates | G1-a |
| p05k6, p20k6 | 5, 20 | +6R or next entry | `FAR(5\|20) fz=0 xx=41` | 41 | 87, 88 | A dial |
| p05h0, p20h0 | 5, 20 | next entry only | `FAR(5\|20) fz=0 xx=42` | 42 | 89, 90 | A dial |
| p10k6s3, p10k6s4 | 10 | as p10k6, far stop 3 / 4 % | `FAR(10) fzs=3\|4 fz=0 xx=41` | 41 | 91, 92 | B hole |
| R1 (reading, MODEL) | 10 | far part kept only if the base row has ≥ 1 take leg at its exit (known at that moment), else closed with the main: Δ = 0 | stored p10k6 rows | — | 93 | B hole |
| R2 (reading, MODEL) | 10 | after 3 far stops in a row no far part opens for 24 h of entries (Δ = 0); count resets after | stored p10k6 rows | — | 94 | B hole |
| p10k4, p10k8, p10k10 | 10 | take +4 / +8 / +10R (10 / 20 / 25 %) or next entry | `FAR(10) fz=0 xx=43\|44\|45` | new | 95–97 | C take dose |
| p10n30 | 10 | resting maker take at 30 NATR, or next entry | `FAR(10) fz=30000 xx=42` | 42 | 98 | C take dose |

13 cells in 3 jobs per window (A + gates · B · C): 10 engine + 2 reading trials = **12, numbered 87–98**; k 4 is mine (the other side of the cap; the critic named k 8 / 10 and the maker); fp 33 and R1 / R2 at other shares stay model rows. **Step 0** (stored rows, before any engine cell, written into the registered text as PS-1389 §16 was): R1 / R2 and the base-kind table (kind, take legs, n, Σ paired $) on the stored p10k6 / p10h0 = ONE counted look; R1's «≥ 1 take leg» and R2's «3 stops, 24 h» are fixed now from counts alone (take legs 0 / ≥ 1 = 365 / 405 of 770 stored base rows, 144 of them from the used-up days; no money seen), never tuned.

## Reading
Metric set = PS-1389 §6 verbatim, A-pre only, per year / month / coin: monthly table and the В-299 block first, **перехай first** (exit-day axis), then DD $ and %, WR, Sharpe, max stops / small minuses in a row, avg win / avg loss with counts, stops n·$ and small minuses n·$, far-kind lines, overlap seconds, always beside the base (49 d, 8.0 %, 3.12, +3.15); every hole number with and without 2025-08. Ladder M 1–6 and P1–P8 as PS-1389 §10 (comparator of a k cell = its h0 twin at the same share; B and C cells «lead — null not evaluated»). Three registered columns:
- **C concentration:** top-10 paired share, Δ without them, top-5 coin share. «spread» iff share ≤ 50 % and Δ without them ≥ +0.5 pp a month at fp 10 (× fp / 10), else «tail» (measured: p10k6 80 % / +0.24, p10h0 > 100 %: both tail). Read along none → k 10 → 8 → 6 → 4 and the maker cell.
- **H hole** (vs p10k6, same share): «hole closed» iff P2 and P4 held, Δ vs base > 0 and Δ 2026 vs p10k6 ≥ −0.3 pp a month; «hole closed, money paid» iff P2 and P4 held but Δ ≤ 0 or Δ 2026 < −0.3; else «hole open». Designed on the hole it fixes: **found after the look, in-sample by construction**; the check is forward.
- **D dial:** per share the P count and the highest share with P1–P4 held (a count, not a pick; model: fp 10 6 / 8, fp 20 4 / 8).
Falsifiers (labels, not closures): G1-b; «no money at this definition» (ladder 4); the take does not spread the tail if p10k4 is «tail»; R1's mechanism is not supported if the base-take keys carry < 50 % of Δ.

## Null, trials, bar, cost, forward
**Null:** `affected` 400 month-stratified same-count draws against each take cell's h0 twin, seed fixed, python only; per-touch statistic for take cells (K − T not repeated, TK-1053 has +19 / +22 bps). **Trials:** PS-1389 counted 86 + 48 looks (DSR N 134); here 87–98 and +5 looks (step 0 + the result critic's 4 concentration tables) → **DSR N = 151**; Holm / DSR info only. **Bar (guess, linear in fp):** p10k6 half-width 1.43 → sees ≥ 1.2 / 2.4 / 4.9 pp a month at fp 5 / 10 / 20 against expected +0.50 / +1.11 / +2.33 (ratio 0.41 / 0.46 / 0.48): **«expected unclear (sees ≥ X)» on money at every share**; the share changes units, not the ratio. Dumb rule beside: the h0 twin and the base.
**Cost (В-305):** `--jobs`, one process per window, THREADS 8, TK-1054 part 2 driver if on master, else `run45.sh` with a `JOBS=` switch; lock `/data/p42-engine.lock`. Basis (measured, TK-1053 `run.log`): 40 cells in 3 calls × 14 windows = 523 s, 5–12 s per call-window; TK-1054 part 1: 32.9 → 8.3 s on 34 cells. **Model: engine ≈ 14 × (5–8 s + 13 × 0.5–1 s) = 150–250 s; reader, null, producers ≈ 5 min (guess); chain ≈ 10 min against 46 min.** Reported: wall per window, engine idle share.
**Forward (В-185, on his word):** the same 13 cells frozen, days ≥ 14.12.2026 (D0); descriptive until ≥ 100 far parts (≈ 11 weeks), an M label after ≥ 3 full months, take claims after ≥ 20 take-fired far parts (k 6: 3.1 a month ≈ 6.5 months).

## Weak points; questions for the critic
- The dial is linear by construction; at fp 20 the overlap gross is 1.2× for up to 30 s at 259 of 608 entries (live: close with the entry, ms).
- Hole variants are designed on seen months; R1 / R2 are reading models (the engine has no «keep if the base took» key: ≈ 40 lines of Rust if either earns); far stop 3 / 4 % raises the stop count while halving each loss, sign unknown; maker + pre-emption unproven (G1-c).
- 16 months, two years, half-width ≈ 1.4 pp at fp 10: money stays «unclear» whatever the cells show; 13 cells ≈ 8 pieces of information.
- Q1: is the «spread» bar (≤ 50 %, ≥ +0.5) fair? Q2: R2 untuned, one setting enough? Q3: fp 33 and a market twin on A-pre left out, agree?

**Development paths.** Works so far: A-pre holds the far part without displacement (5 of 6 quarters); the take caps wins at ≈ $7.5 spread over 8 months. Next: the dose line C (tail = the take or the structure), R1 as the cheapest hole fix (an engine key), forward days. Outsiders kept: fp 33, reading B, s20k5, C1 / C2.
