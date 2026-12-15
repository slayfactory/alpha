# TK-1107 · Wave 2 · 2B — wins and small-minus readers on the path table P-PATH

Eight rows read on the stored path table of 1D (639 K0N first-come trades: 615 seen to 13.11.2026 = 16 buckets, 24 trades of the 27 read days 14.11 – 10.12 = the 17th bucket, «seen, used up»). **Read only**: the per-trade `path/<id>.npz`, `path_trades.csv`, `trades.csv` on srv; no engine, no tick re-decode, no download. Every number is «seen, not pre-registered» (the critic's record on the plan is not final): a direction, never a verdict. Counts are измерено on the stored table; money of a rule is модель (below).

Read first: `card-lines.md` (one table, the reading, the weak points, the paths), then the row files.

## Files

| file | row |
|---|---|
| `w18.md` | W-18 state at +60 / +180 s: progress bins, hold states, tape twin |
| `w07.md` | W-07 trail on the held far part after the +10 % touch (fixed-distance twin, bar-close structure, SMA20, hold, bound) + the reader check of the far-part model |
| `w14.md` | W-14 climax candle (move in NATR × volume ratio; twin = move alone), cover a third |
| `w15.md` | W-15 impulse candle (3 / 5 / 7 %), absorbed low / dying sell tape / twin = no new low |
| `w11.md` | W-11 counts of the touched trades only (no outcome) |
| `sm18.md` | SM-18 tape in the 200 ms after the return trigger: burst / spike |
| `sm19.md` | SM-19 compression classes of the base (terciles) |
| `r1.md` | R1 through-print count of a resting sell limit above the signal print |
| `w2b_pertrade.csv` | 639 rows × 402 columns, every per-trade number behind the tables (the tables are a function of it) |
| `cells_by_month.csv` | row · cell · bucket · n · Σ pp for every Δ cell (16 months + 17th) |

Code: `tools/p42/tk1107/w2b_read.py` (the reader), `tools/p42/tk1107/w2b_tables.py` (the tables). Rerun on srv (≈ 16 s wall, 4 jobs, no engine):

```
systemd-run --unit=tk1107-w2b --collect --wait -p MemoryMax=20G -p Nice=10 /bin/bash -c \
 "cd /data/tk1107/w2b && /data/tk592/venv/bin/python -I code/w2b_read.py out --jobs 4 && /data/tk592/venv/bin/python -I code/w2b_tables.py out/w2b_pertrade.csv out/md"
```
(srv `/data/tk1107/w2b/` holds the code copy and the outputs; inputs `/data/tk1107/path/out/`.)

## Frame and models (all labelled модель)

- Window 01.08.2025 – 13.11.2026 = 16 buckets for every «pp a month» (÷ 16); the 17th = 24 trades of 14.11 – 10.12 printed beside, never mixed in. Fee: engine VIP 3 (maker 1.4 / taker 3.5 bps); one taker exit on both sides of a Δ, so it cancels; R1 books the maker fee gain 2.1 bps a filled leg.
- Class: stop = engine stop; win = net > 0; small minus = the rest (42 · 239 · 334 on the 615). Money = engine net, % of the deposit; a rule's Δ = pp of the deposit at position = deposit, no leverage.
- **Far part** (W-07 / W-14 / W-15): the A-pre sleeve of the plan (p10k4), rebuilt on the 1-s path: take at −10 % from the entry price, stop at +6 % (a tie in one second counts as the stop), pre-empted at the next entry of the first-come list, else the 24-h cap. Weight FP = 0.0745 of the deposit, **calibrated on the stored line** (135 takes +503 $ on 500 $ → 0.745 % per +10 % take). Reader check: this model gives stops 223 · takes 140 · pre-empted 217 · caps 35 on the 615 against the stored 239 · 135 · 202 · 34 (610 keys): −6.7 % · +3.7 % · +7.4 % · +2.9 %, a model band of about 7 %; the engine's own far-stop / pre-empt clock is not read here.
- Exit-side rows (SM-18, R1): position = deposit, 1 bp = 0.01 pp per trade (the plan's D6 / SM scale: an upper edge).
- «Without its 10 best trades» = the Σ minus the 10 largest per-trade Δ of the cell. «Months < 0» = of the buckets where the cell fired. Hindsight bounds are by construction and stand beside the plain always-fires number.
- Only counts and sums by bins are printed (the owner's rule of 15.12).

## Deviations and things found while reading (written, not silent)

1. **SM-18 first version was an artefact.** Measured from the trigger print, waiting on every return exit «gained» +22 … +33 pp: the trigger print is the top of the sweep, so any later price is lower in both groups. The final cells measure both groups from the same moment and price (the last buyer print at or before +204 ms); the read delay vs the trigger is printed separately as «not counted» because the engine's own exit price (book walk, the 1B gate of 37 … 66 bps) is not read. A last-print variant (spread bounce) was also biased; the buyer-print price is used.
2. **R1 was re-cut twice.** (a) Verifier returns: p0 is the last print at or before the **signal** ms, not the entry ms (4 ms later; the first version read a print the signal had not seen: +1.88 → +1.15 pp a month at p0 + 5 bps, 60 s). **A fill after the base exit is no fill of that trade, so the leading line is the one with those fills not credited: +0.62 a month (+0.35 strict tick-grid through), +0.25 (−0.01 strict) without the 10 best trades, 6 of 16 months below zero**; the second line, marked «counts fills after the base exit», is +1.15 (+0.92 strict). The strict tick-grid through forms (E rounded up / nearest / down on the gcd tick of the day's prints) and the list of the 51 fills after the engine exit are in `r1.md` (the last column of every R1 table carries the uncredited pp a month). (b) First grid was meaningless: The engine entry price e8 sits 0 – 5 bps below the last print p0 in 549 of 639 trades (the book walk of the sell), so a limit at e8 is marketable; a limit at the level L sits below the entry (the entry is above L by about 24 bps in 631 of 639 trades). The final grid is E = p0 + 0 / 2 / 5 / 10 / 25 / 50 bps. The through form (> E) equals the touch form (≥ E) except at E = p0, printed there only.
3. **Added after the look** (labelled «found after the look», own check needed on days not yet seen): W-14 at 6 and 8 NATR (at 2 – 4 NATR 413 – 551 of 615 trades have such a candle); W-15 impulse thresholds 3 % and 5 % (7 % touches 20 far parts); W-18 hold states at progress 30 and 80 bps; SM-19 tercile cuts (set on the 615 by count).
4. SM-18 trigger ms = exit ms − 4 (the modelled order delay); for part of the exits no print stands in the 30 ms before the exit ms (the trigger is not a print), so the 200 ms read is «the first 200 ms after the exit order is live».
5. W-11 reads counts only; no outcome of an add is printed (the owner's word on leverage is open).
6. W-18 prints no Δ: a ladder switch needs the engine cell (1C-style batch); the money printed is the base's own, inside a state (a pool).

## Trial counter (cells looked at, this task)

W-18 22 (10 bins + 12 hold states) · W-07 9 (7 rules + hold + bound) · W-14 15 · W-15 18 · W-11 8 count rows (no outcome) · SM-18 24 (9 spike + 3 twin + 9 opposite + 3 plain) · SM-19 12 (4 measures × 3 terciles) · R1 72 (6 E × 4 W × 3 forms; 28 printed in full) → **180 cells**, plus 144 R1 tick-grid cells of the verifier return (6 E × 3 roundings × 2 forms × 4 W) = **324 stored cells**. Added after the look: W-14 6 cells (6 and 8 NATR), W-15 12 cells (3 % and 5 % impulses); grids replaced after the first look: SM-18 (reference price) and R1 (E grid) — the first versions are described in the deviations above and were not kept in the tables.

## Caveats the reader must keep

- 1-s path: a second that holds both the stop level and the take level counts as the stop; trail triggers are tested against the extreme of the previous seconds (a trigger inside the second that makes a new low is read as the old extreme + d); exits at the trigger price (no slippage, no gap): the trail cells are optimistic by that.
- The far-part rows take the far part from the entry price, not from the base exit; the base trade's own money is not touched by any Δ.
- R1 counts a tape fact (a buyer print at or above E), not a queue position; a later fill changes the base trade's own path (its stop and takes were set from e8 at the entry ms), which the net does not model: an upper edge. The gate (book-versus-tape offset 37 … 66 bps, 1B) is not explained here.
- SM-18 prices are prints, the engine exit is a modelled fill; the Δ of a wait is a difference of prints.
- Pre-entry bars of SM-19 are bars 0 … 14 of the 30-min / 1-h table (nothing at or after the signal); the plan's «24-h range proxies are flat» twin is the 15-h range of the 1-h bars.
