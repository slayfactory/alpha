# TK-1001 — rules written BEFORE the market numbers were computed (11.12.2026)

Question (owner 11.12, verbatim): «и почему 2025 такой» · «короче мне надо обьяснение … и 2025-2026».
Claim under test (coordinator's, unchecked): our trades are SHORT breakouts; they earn when the market falls and collect stops when it stands or rises.

What was already seen before this text: the month P&L table of the base cell (TK-999 critic, 16 months: stops n per month, month % — e.g. Aug–Oct 2025 flat with 5 / 4 / 7 stops, Nov–Dec 2025 +10,46 / +7,16 with 2 / 2). What was NOT seen: any market number (BTC, coins, volatility) of any month, week or day.

Data. Result: first-come one-position rows of `x_e25_cn` (K0N + e, to 10.12.2026) and `k5n_e25` (K5N + e, to the last day its window holds), entry day UTC, % of the deposit = P&L / 25 (position = deposit, the TK-999 / TK-1000 convention). Market: the 539 contracts of `symbols-crypto-c539.txt`, 1-minute bars (`.m42` store to 24.11.2026, the TK-1000 window cache to 10.12.2026), UTC days; no download.

Market numbers per period (month / ISO week / day): BTC return = last close ÷ first open − 1; median return of the contracts that have a bar on the first and the last day and ≥ 90 % of the days; share of those contracts with a negative return; volatility = median over contract-days of (high − low) ÷ open (BTC alone beside).

Statistic. Spearman ρ (primary, rank: one huge month does not carry it) and Pearson beside; 90 % interval by bootstrap (10 000 draws, seed 1001): months — resample months; weeks — moving blocks of 4 weeks; days — moving blocks of 7 days. Permutation p beside (10 000 shuffles).

Rules (fixed now):
- C1 direction. ρ(result, median-coin return) < 0 with the upper end of the 90 % interval < 0 → «supported» at that level; interval covers 0 → «not shown» (at 17 months the interval half-width is ≈ ±0,4: a true |ρ| < 0,5 cannot be seen — «проверка слепа», not «нет связи»); ρ ≥ 0 → «contradicted». BTC return is the second market line, same rule.
- C2 stops. ρ(share of stops among the trades of the period, median-coin return) > 0 with the lower end of the interval > 0 → supported.
- C3 the named months, three yes/no facts: median-coin return of Aug, Sep, Oct 2025 ≥ 0 («stood or rose»); of Nov and Dec 2025 < 0 («fell»).
- C4 both years. Sign of ρ in 2025 (5 months) and in 2026 (12 months) alone: reported, no interval (n too small), labelled.
- Leave-out. ρ without the two months with the largest |result| (found on these data), and without Nov–Dec 2025.
- Verdict of the explanation as stated: «supported» only if C1 is supported at months AND weeks AND C2 supported at months; «partly» if C1 holds at one level only; «not shown» if every interval covers 0; «contradicted» if the sign is ≥ 0 at months and weeks. Any ρ is a description of 17 / 70 / 500 points, never a cause (preferences п. 43, 48).
- Looks counted: every variable × level pair printed is a look; the number is stated next to the table (best-of-many flag).
- Description only (no verdict): the other differences between good and bad months (setups n, share of stops, volatility, breadth), the same at day level, and the BTC move during each trade's hold against the trade's %.
