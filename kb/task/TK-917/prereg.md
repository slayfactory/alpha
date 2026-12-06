### TK-917 — per-coin dynamic size after real losses (owner «стоп лист монет с кулдауном … либо понижение объёмов … пока что то не случится» → «скорее динамическое ценообразование») — prereg, written 06.12.2026 BEFORE any number of these cells and before the serial-dependence numbers of this task

Owner 06.12 (verbatim): «слушай а прогоняли стоп лист монет с кулдауном на основании каких нибудь правил? типа либо стоп торговля по монете пока что то не случится либо понижение объёмов на монете пока что то не случится?» · clarification «ну условно стоп лист. скорее динамическое ценообразование». Frame: a per-coin size multiplier m, updated after each trade on the coin and by release events; the stop list (m = 0) is the extreme case. Card `kb/task/TK-917.md`, code `tools/p42/tk917/`.

**What was already seen (honest):** TK-871 (old 2026 base K0, 436 trades): losses on a coin random (p 0,48, «loss» = usd ≤ 0 mixing cosmetic −2,8 $ return exits), 35 stops on 35 coins, 24 cooldown cells ≤ 0. TK-882 / TK-903: repeat coin ×1,5 (R30) +, the previous trade's outcome does not matter (TK-882, K0). TK-904: R30 holds its sign in 2025. Counts seen before this section (no outcomes of following trades): base trades and stops per base × year; non-stop trades ≤ −10 $ are 1–2 per base × year, so «real loss» ≈ «stop» (the brief's «1 stop» and «1 real loss» triggers nearly coincide; one trigger is used). Nothing of the next-trade outcomes on these bases was computed before this section.

**Data (no engine run, В-213):** base trades K0N (`cn`) and K5N (`c5n`) of `/data/tk912/out/rows-202{5,6}.csv`, cell `none` (= TK-904 / TK-903 fixed data; 2025: 563 / 450 trades, 2026: 406 / 334), p = 1 twins = cell `p`. Money = `pnl` (engine net × 5, 500 $ margin, lev 5, p = 3), simple P&L. Years read separately: 2025 = 01.01–31.12.2025, 2026 = 01.01–04.12.2026. Coin state is carried from 2025 into 2026 (what a live bot would have); 2025 starts with m = 1 everywhere. Prices for releases: merged minute bars `/data/bars/m42` (to 24.11.2026; after that no bar release fires — state stays).

**Events (from the base trade's own outcome at size 1, applied at its exit ms):** RL (real loss) = exit kind `stop` OR pnl ≤ −10 $ (X = 10 $ fixed by the brief); W (win) = pnl > 0; cosmetic loss = non-stop −10 < pnl ≤ 0 → never moves m. A trade with m = 0 is a shadow trade: computed by the base, not taken (the skip consumes the signal as `fu`: the base list already consumed its level); its outcome still moves the state. Releases: T(d) = d days after the last RL; NL (new low) = the first 1-min bar after the RL exit with low < the 24-h low before the RL exit (shorts: the coin falls again); NA (NATR normal) = the first 30-min close after the RL exit with NATR30 (TK-863: mean true range of 14 closed 30-min candles / close) ≤ the coin's median NATR30 of the 30 days before that close; SW = a (shadow) trade on the coin closes with W.

**Rules (12; rungs 0 · 0,25 · 0,5 · 1 · 1,5; m at a trade's entry = state after all events with time < entry):**
- D1 half-T7: RL → m = 0,5; T7 → 1.
- D2 skip-T7 (stop list): RL → 0; T7 → 1.
- D3 skip-SW: RL → 0; SW → 1.
- D4 skip-NL: RL → 0; NL → 1.
- D5 skip-NA: RL → 0; NA → 1.
- D6 ladder-T7: RL → one rung down (1 → 0,5 → 0,25 → 0); every 7 d without RL → one rung up (cap 1).
- D7 ladder-W: RL → one rung down; W (incl. shadow) → one rung up (cap 1).
- D8 ladder-NL: RL → one rung down; NL of the latest RL → 1.
- D9 ladder-NA: RL → one rung down; NA after the latest RL → 1.
- D10 2RL-T7: 2 RL on the coin within 7 d → 0; T7 → 1.
- D11 symmetric ladder: RL → one rung down, W → one rung up (cap 1,5); no trade on the coin for 30 d → 1.
- D12 win-up: W → 1,5 until 30 d after that win; RL → 1.
Budget-neutral twins (resize rules only: D1, D6, D7, D8, D9, D11, D12): m × f, f = n trades / Σ m of the same rule and base in the OTHER year (frozen cross-year). Skip rules D2–D5, D10 have no neutral twin (a filter, not a lever). **Trial counter: 19 cells × 2 bases = 38 looks** (+ TK-871's 102, TK-882's ≈ 506 in the same family).

**Outcome rule (written now, the brief's):** a cell **holds** on a base = ΔΣ vs the base > 0 in 2025 AND in 2026, AND dd of the cell ≤ 1,2 × base dd in each year. Holds on both bases = a lever / filter candidate for the bank (the bot only by the owner's word); one base = «не ясно»; none = «не работает».

**Serial dependence (descriptive, before the cells' reading; per base × year and the two years pooled):** per coin sequences; for events RL / cosmetic loss / W: the next trade on the same coin — P(RL), P(stop), Σ $ and count (no means as the result), vs the base rate; within-coin permutation (outcome tuples shuffled inside each coin, entry / exit times kept, 10 000 draws, seed 917): count of RL → next-RL pairs and Σ $ of the next trades after RL; by gap since the event (< 1 d, 1–3 d, 3–7 d, 7–30 d, > 30 d); every trade within 7 d after an RL on the same coin listed (coin, date, $, exit).

**Context next to every cell (not part of the rule):** Σ, Sharpe by day, dd $ / %, longest gap to a new high; ΔΣ with a day-block bootstrap 90 % interval (block ⌈n^{1/3}⌉, 2 000 draws); placebo = the cell's multipliers permuted over the year's trades (2 000 draws), P(random ΔΣ ≥ actual); stop enrichment for skips (stops cut % of stops vs trades cut %, $ of the removed non-stops); p = 1 twin (п. 44: the same rule run on cell `p`); top 3 trades of the Δ and Δ without them; base max concurrent positions (freed-slot refill not modelled: a derived skip only removes).

**Report (owner: microscope, no averages):** months tables per year (base and the top cells: trades, wins, Σ $, % of 500 $, stops); for each top cell the full list of resized / removed trades (coin, date, m, $ base → cell, exit); what the Δ rests on (top 3 out).
