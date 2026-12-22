# TK-1125: the reading of the blow entry outside the list — reader and walk (executor 1 of 2)

Branch `t3/tk1125-elsewhere-read`. Protocol: `blow-elsewhere-prereg.md` on `t3/tk1125-runs` (§ 2 – 4b). No conclusion here: tables and gates.

## Command (after the run and the registration; O, N and H stay closed until then)

```
systemd-run --unit=tk1125-elsewhere-read --collect -p MemoryMax=16G bash /data/tk1125/elsewhere-read/read-elsewhere.sh /data/tk1125/blow-elsewhere/run /data/tk1125/elsewhere-read/new
```

Script `tools/p42/tk1125/read-elsewhere.sh` (copied beside the binary). `NAMES=<tsv cell, name>` if the run's cell ids differ from the map's.

Order: `--model-only` (step 0, no book) → the walk of `q-be4-w1000` and `a-be4-w1000` (hours the store lacks: fetched, answered from memory, never written) → the tables. Step 0 not above 0: only the stopped lots are walked and read (`--stops-only`).

`out/`: `step0.tsv`; `costs.tsv`, `entry.tsv` (before any $), `steps.tsv`; `gates.tsv`, `account.tsv` (orders standing together); `main.tsv`, `answers.tsv`, `main2.tsv`, `later.tsv`, `cells.tsv`, `splits.tsv`, `months.tsv`, `trades.tsv`.

## Choices

- Groups: I = inside an old window and armed and ranked at the blow: the engine's own selector through `blowgate::OldWins` (top 25, arm 2880:0, old `ctx`); H = a coin of some old window, this blow not I; N = a coin of no old window; O = N and H with one deposit.
- The rule: `max_1s` of the engine up to the bounce print (`t_bounce_ms`); a lot without a tape mark keeps the order's mark (counted in `gates.tsv`). `passed_in_flight`: blows whose order the price passed in flight.
- Account (main, column `account` = `order`): the first order sent holds the 500 $ until it is cancelled or its lot is closed; `fill` = the first fill holds it.
- Price: the book; without one, the model minus the mean of the worst quarter of the gaps of the volume band (of all, when the band has none). Above 15 % unknown: `counted` = `not counted`. `splits.tsv` `known books only`: the sums without the unknown.
- Entry (`entry.tsv`): (a) $ at our price and better when the order stands; (b) $ traded at our price and beyond within 1 s of the fill; (c) share with (b) < (a) + lot; (d) lot over $ within 0.5 % of the best price; (e) step over price. (a) and (d) come from the walk (`--entry-cols`), so an hour is fetched once.
- Price step (item 10): `step_e8` of the day of the blow (`days.tsv` of the list; equal to the context's `ticks.tsv` on all 41 233 coin-days both hold) over our entry price; bands under 0.01 % / 0.01 – 0.03 / 0.03 – 0.1 / 0.1 % and more, the lower edge inside. Cuts in `splits.tsv` after the 70 M$ line; `steps.tsv` (O, I): trades, $ a trade and band at the real price, the entry numbers, spread at the exit, bounce (2 %) and stop distance in steps; `answers.tsv`: MAIN 1 without the last band.
- MAIN 2 (`main2.tsv`): every stop exit, no deposit; the lot through the book at exit + 150 ms (`--later-ms 150`) less the book at the exit; `same_row` = both read one book row (given with and without).
- § 4b (`later.tsv`): trigger = `t_out_ms` − `mx_stop_gap_ms` (`macd-shape.tsv`); sale = the engine's `taker_fill_at_bm` at trigger + N. The trades are those of the account at 100 ms. A lot without a book at either moment takes the model's difference and counts as unknown. A lot whose signal (the engine's `BarSignals`, every grid's own `mo`: `--grid-mo`) would fill before the sale keeps the stop's price and is counted (`signal_first`).
- `main.tsv`, group O: a second set of rows without 4 December 2026 (GMT+4 day of the fill), out of the same account.

## Checks

- `--discard`: 60 lots of the map run, empty store directory: rows identical to the stored walk, 0 files written, 16 s.
- Mutation check, items 1 – 8 (`t3/tk1125-elsewhere-read-mutant`, CI run 51048669806, never land): 9 broken rules, 9 tests fail — discard writes; the bounce mark reads the order's time; 5 % exclusive; O without H; the band edge inclusive; "beside" counts the same coin; the run's delay ignored; `signal_first` reversed; grid offsets swapped.
