# TK-1125 critic: protocol of the other list for the blow entry at the real price (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/new-list-prereg.md` @ 840d393ed (draft, not registered). Counts from the stored orders and fills of PS-1477 and the wick table of all coins (`/data/tk1125/win/in-c18/events.tsv`, 388 coins since December 2025); model price, seen days, no book.

**Verdict: FIX, 5 edits.** The question is right and small. But list B is read from the wrong file, the queue rule refuses fills that are certain, and the stop line is decided before the run.

Scope vs owner words: «туда в любом случае не получится ни заходить ни выходить хорошо, но на бумаге давать будут хорошо» - this is what the test must measure, so the cost becomes the main number (edit 4).
Speed first: stored tables, two scripts of under two minutes; edit 2 takes 262 trades out of the book fetch.
Drop basis: 4 conditions, 3 checked as detectors, 1 only label (checked: 24 h, 30 days, the queue; label: LYNUSDT).
False positive: the added plus is November and December (+226 $); October gives +21 on 95 trades.
False negative: the drafted queue rule would throw out fills that the tape proves.

$ a grid = four grids / 4, one deposit by the first order, blows of 5 % and more.

## The four questions
**1. Is B a synthetic? As drafted yes, twice.**
- «No window for 30 days» is not «no wick known for 30 days». A window needs six known wicks and a rank; of the 303.5 fills in the drafted B 49 had a known wick within 30 days, 18 of them within 24 h. The part with a wick 1 – 30 days old: −46 $ on 26 trades. This was my own shortcut in the last record.
- It is not a quiet coin either: three quarters of B's fills come after another blow of 2.5 % in the 24 hours before.
- The 30 is ours. By the age of the last wick, every fill, without 4 December: under 1 day +1.74 $ a trade; **1 – 3 days −0.96, 3 – 7 days −0.61**; 7 – 14 +1.54, 14 – 30 +0.48, 30 – 90 +1.92, more or none +1.24. So B is «not 1 – 7 days after a wick» in disguise, seen on these days, without a reason. As an object for a cost test it is fine; as a rule it is not.

**2. Is C a fair control? No.** The list was cut on these same days, its minus is known (−138 [−352..66] on 262.5, `a` −241 [−619..120]) and the line «if C is not worse, the list is dropped» cannot come out by itself. It also shares 7 trades with the old list. The fair neighbour is the old list at the same price and the same queue.

**3. Is the stop line right? No: win / loss 1.5 fails before the run.** The added trades have 1.39 on X3 and 1.51 on `a` in the model, and the book only takes away. The band above 0 is as unlikely: 1.04 $ a trade with an error of 0.44, before the cost. What this run can measure well is the cost itself, in pairs.

**4. What does the queue test miss?**
- **Price goes before time.** Once enough is traded beyond our price, our order is filled whatever stood in the queue. Beyond by a step went the price, at some moment of the trade, in all added trades of X3 and 95 % of those of `a`. The draft compares with everything resting «at our price and better» at arrival: that is eaten or taken away before the touch, not in the second after. Known for the stopped added lots: 9 985 $ at the median against a lot of 291 $; how many would fail is not counted.
- **On thin coins the doubt is another one: is there 290 $ behind our price at all?** One print beyond of 40 $ fills 40 $.
- **The fills in doubt are the best ones.** Where the price goes less than 0.1 % beyond: 3 % of X3's added trades, mean +8.38 $; without them +246 → +179. On `a` 8 %, +10.15 $: +331 → +128 [−216..470].
- **The exit is thinner than the entry:** within 0.5 % of the best price a tenth of the stopped added lots have under 105 $, a quarter under 605 $ (old list 1 407 and 2 950).

## Edits, ready text
1. **§ 2, lists.** «Known wicks come from `events.tsv` (388 coins, since December 2025), not from the windows. **A:** a known wick of the coin in the last 24 h, any rank. **B:** none in the last 30 days or ever. B is an object of the cost test, not a rule: the loss of these days sits 1 – 7 days after a wick, we have no reason for it. All three months are read, no «history short».» Known before becomes: +246 $ [44..462] on 238 (X3), +331 [5..676] on 240 (`a`), twin +224 [45..416] on 263; A alone +83 on 60, B +206 on 182; months +21 / +75 / +151.
2. **§ 2, C.** «C (last wick 1 – 30 days ago, not in the old list) at the model price only, for the record: −138 $ on 262.5. No book is fetched and nothing hangs on it. The neighbour is the old list at the same real price and by the same fill rule.»
3. **§ 3.1, the fill.** «From the arrival of the order until it is taken away or the lot is closed. Filled when the $ printed beyond our price reach our lot, or when the $ printed at our price reach what rested **at our price** on arrival plus our lot. Exit moment and price stay. An order that is not filled by this rule holds the deposit until it is taken away. Printed: the share not filled, their model $, the share filled in part.»
4. **§ 4, MAIN and stop line.** «MAIN: the cost, real less model, $ a trade, in pairs, on the added trades (A and B together), X3 and `a`; beside it the same for the old list. **Stop line:** the added trades by the fill rule and the book not above 0 on X3 or on `a` → «на бумаге», the list stays. Above 0 on both → «держит стакан (виденные дни)», the trades go to the site as a second list, A and B marked apart. Win / loss is printed against 1.5 and decides nothing: in the model it is 1.39 and 1.51, so the bar of `В-369` is not expected.»
5. **§ 3.2, the exit on thin coins.** «Beside the $: the share of exits where less than our lot rests within 0.5 % of the best price, by volume band, and the $ of these lots. A lot the stored depth cannot take whole is priced at the last level seen and counted, never at the model.»

## Development
Nothing to add to this test. If it holds, the proof is only forward (`В-358`): A and B as marked trades on the site. If it falls, the $ of blows on thin coins are paper, and the old list stays.
