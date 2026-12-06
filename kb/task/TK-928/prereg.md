TK-928 (P-42): e 0,25 first-lot zone (TK-879 c2) under the microscope — В-261 stage 1, both years. Filed BEFORE any number of this task is computed. Owner 07.12 «да» to: check it without November 2025 and look at the trades one by one.

Cells. Bases K0 (`c0`), K0N (`cn`), K5N (`c5n`) = the TK-921 cell lines; rule cells `c0e25` / `cne25` / `c5ne25` = the same lines with e=0.25. ONE engine batch, binary `/data/tk903/bin/alpha-tk903.ecd4e417`, `--ftab @hot --keep-orders`, 6 threads, `/data/p42-engine.lock`, bot excluded: 2025 windows y01–y12 (TK-904 trees, P42_TICKS25), 2026 windows m01…n1 + fwd (TK-903 fixed trees). Gate: the three bases byte-equal to `/data/tk921/y25|y26/<w>/<c>` and 2025 `cne25` / `c5ne25` byte-equal to `/data/tk925/run/<w>/a`, else the batch is void. 2025 = 01.01–31.12.2025; 2026 = 01.01–04.12.2026 (fwd forced exits after 03.12 dropped, TK-921 loader). Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L; day = UTC entry day.

Matching of setups base ↔ cell: key (coin, level price `px_e8` from short-setup role=level), nearest signal within 24 h; removed = base setups without a cell twin, added = cell setups without a base twin, kept = twins; kept «deeper fill» = entry price of the cell twin differs.

Reads (all per base × year):
1. Trade lists: removed (coin, date, exit kind, takes, $), added, kept with changed $ (base $ / cell $ / entry Δ in bp, + = better for the short), by month.
2. ΔΣ with day-block bootstrap 95 % (block ⌈n^{1/3}⌉, 10 000, seed 928); ΔΣ without Nov 2025; without the best 3 / 5 Δ days; months table per year: three lines (stops, small minuses = non-stop $ ≤ 0, wins) base n·$ → cell n·$, and removed-set lines vs expected (removed share × base line); Sharpe (√365, UTC days), dd $, longest days to a new high, compounding % (500 × Π(1 + day $ / 500)).
3. Kept deeper fills: Δ split into (a) same exit kind and takes — price effect, (b) exit kind or takes changed — outcome change; listed trade by trade with the top contributors.
4. В-261 order: stage 1 = K0, then K0N / K5N (rule on the current bases). Stage 2 = the alive В-259 levers are listed only (none adopted; not run in this task). Framing check п. 48 on every claim.

Verdict on the claim «e 0,25 earns on unseen 2025» (stage 1):
- **holds** if ΔΣ > 0 in both years on all three bases, ΔΣ 2025 without November > 0 on all three, and the pooled two-year ΔΣ interval excludes 0 on K0 and K5N;
- **фрейминг** if ΔΣ 2025 without November ≤ 0 on ≥ 2 of 3 bases, or ΔΣ ≤ 0 in either year on K0;
- **не ясно** otherwise.
The stop-cut mechanism (stops removed vs expected, hypergeometric P) is reported beside the label, not part of it. Trial counter: 3 rule cells × 2 years (+ TK-879 / TK-886 / TK-888 / TK-925 earlier looks at e 0,25 / 0,20 / 0,35, cited).
