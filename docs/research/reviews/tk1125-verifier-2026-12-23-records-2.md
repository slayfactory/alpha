# TK-1125 verifier: records-2 @ 616922a59, 23.12.2026

**RETURN, card only: H-470 calls 42 $ a ceiling and it is none (half of the exits alone give 34 - 44 $), and item 18 of the landed card lost its condition in the merge. The freeze page, the Bybit draft, the registered drafts and all copied records are right.**

Scope vs owner words: «перепроверить заново весь пул чем у нас есть по этой страте» · «не забывай проверять себя в спеке на хуйню» - an idea of the pool is closed here by a bound that does not hold; the rest of the branch says what its sources say.
Speed first: stored tables and stored books only, own scripts under 40 s; no engine, no lock, network off for the book reader; on srv 2 threads, 1 s.

## 1. To repair
1. **Card item 19 (line 44), H-470: «at most 42 $ of 1 001 on the fine step (fee 13, spread 29), closed by the ceiling».**
   - **The object:** 13 + 29 is every fine lot of the file (413 a grid, 1 058 $). `all-deposit-lots.tsv` holds all lots; the deposit's are `first_come` = 1. On the fine step's own deposit (406 lots, 1 000.7 $, 215.8 MACD exits a grid): fee 13.2, last print less our price 26.9, together **40**. Every contract: 30.6 + 91.7 = **122** of 1 334, not 35 + 142 = 177 (the note of H-470 in the Chronicle).
   - **«At most» is false.** `tape_px` is the last print of any side. A resting sale earns the ask, not the last print. Asked from the stored books at the moment of the exit (105 of the 216 exits a grid, book 13 ms old at the median):

   | fine step, the 105 exits with a stored book | $ |
   |---|---|
   | last print less our price (the card's measure) | 11.9 |
   | far side less our price | **37.4** |
   | the same, the far side held to the last print plus one spread (a careful row for stale books) | 27.6 |
   | fee saved on them | 6.7 |

   So half of the exits already give 34 - 44 $ against 42 for all. Carried over to all by the last-print sum (model): 62 - 84 $ and 13 of fee, **about 75 - 100 $ of 1 001**. Every contract, 241 of 524 exits: 96 - 123 $ against 36 by the card's measure.
   - This is still not what the order makes: a price that runs away leaves it unfilled, the first print after the exit is 28 $ worse than the last one before it. No fill model was run. It may well not pay; that is a guess, not a count.
   - Put: «H-470, leaving by a resting order: fee 13 $, last print less our price 27 $ of 1 001 on the fine step; the far side of the book is worth more (37 $ on the half of the exits with a stored book); no fill model run, not decided». The status «не работает» of H-470 rests on the same bound.
2. **Card item 18 (line 43)** is the branch's older text put over the landed one (lost in the merge f4c1936e3). Lost against master: «**not in the engine before new days**», the pointer to `kb/task/TK-1125/calm-before.md` (now nowhere in the card), «8 ms +0.24, p 0.06». Take master's sentence back; the clause «1 197 against 1 215 $» may stay, it is in the note (by the day's own step).

## 2. Slips, no blocker
- Card item 19, H-507: «draft with the critic» - his eight texts are in and it is registered as PS-1513. `bybit-draft.md` still calls itself a draft in its title.
- `who-makes-the-blow.md:86`: «1.02 on the blows with `wave` 1+ (above 1 in 65 % of 500 draws)» has no source on the branch. The record who-blow-3 has 1.02 for the blows with 4 times more prints and up. Name the source or use that one.
- Card item 19, H-506: «half of the profit goes at the stops» stands in quotes and is found nowhere else in the repository; say whose sentence it was.

## 3. Checked and right
- **Freeze page against the critic, word for word:** texts 1, 4 - 9 are in to the letter; texts 2 and 3 too, but for the two places his second reading changed (bybit record § 2, lines A and B), and both of those are in to the letter. The quote in the head is «есать». Against the old page nothing is lost that he did not take out: P13 is a row, «under 200 lots» and the mean charge are gone.
- **§ 2, own lines:** key string equal to `cells.in` of cell 1504 on four grids, `mo` 125 / 187 / 0 / 62; both sha256 equal to the files; b1e4e8cca to d88777c3e: under `src` only `book/`, `whoblow*.rs`, `mod.rs` and the command file, Cargo files untouched. Gate: my own deposit on `walk-run-db.tsv` gives 1 000.7 $ and 406 lots; drawdown 52.4 as in `thin-window.md`.
- **Bybit draft:** the eight texts to the letter; the two rows he missed are in the drop basis.
- **Registered pages:** `blow-money-draft.md` = PS-1511, `stop-hole-draft.md` = PS-1512, `bybit-draft.md` = PS-1513, but for the title line.
- **Copied records:** six of the critic and eight of the verifiers equal their originals.
- **Card item 17:** 3 / 2 / 3 / 6 rules, 500 $, 957 $ and 32 (critic, recheck-amend), 1 334 for 1 361, 1 001, -0.09, +0.21, +0.80 on 199, 793 / 30, +0.56 / 0.00: each has its source. Item 19: +0.19, p 0.003 and 0.06 - 0.20, 69 %, 5.00 $ a stop: too. Item 22: passes 4 / 5 as in `retune/SPEC.md`.
- **`blow-money.md`, own count:** slopes on the fine step +0.35 [-0.03..0.70] and +0.17; medians 33 lots +0.55 against 33 at +0.30, 84 %; at 100 k$ 29.2 lots +0.49 against 35 at +0.38; steps +0.35 and +0.29: equal.
- **`meta-label.md`:** 0.72 / 0.82 and the reason as in my record of that branch.
- `kb.py check` on the head: 0 errors. GC 51248615637 and Quality 51248615560: success on exactly 616922a59. Documents only, master c062394da inside.

Not checked: the exits without a stored book (111 a grid); that the engine file was built from b1e4e8cca (the critic: by its time); the counts inside the critic's own records.
RETURN t3/tk1125-records-2 616922a59d71f16cc8bc731811b7e23c8b8ac935
