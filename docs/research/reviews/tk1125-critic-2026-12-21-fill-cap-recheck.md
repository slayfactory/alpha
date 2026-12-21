# TK-1125: critic re-check of the per-lot fill cap after the FIX (21.12.2026)

Object: `t3/tk1125-fill-cap-fix` @ 58bd28394 (`kb/task/TK-1125/fill-cap/README.md`, `tables.md`, `top-lots.tsv`, `check.txt`, `with-lyn/`; `src/wickentry/engine.rs::cap_exit`; `kb/decision/В-356.md`), against my FIX `docs/research/reviews/tk1125-critic-2026-12-21-fill-cap-reading.md` (F1 – F6) and the reading rule `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md` § 7. My own counts: the cap-100 cells of `/data/tk1125/fill-cap/dump-nolyn/{fills,fills-cap}.tsv` (srv) joined lot by lot to the no-key cells and to `kb/task/TK-1125/fill-realism/liquidity-lots.tsv` (every lot, every window; LYNUSDT left out). Labels: «measured» = a count of dump / table rows; «model» = a sensitivity of ours, not a run.

Owner words: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «лин не может быть в выборке. это неторгуемо» · «лин убираем не потому что он плохой. а потому что там так мало объёма что видишь движения большие а денег нет. это свойственно пустым монетам».

Scope vs owner words: his question is whether the extremes that remain could be traded on the volume there. In scope: closure of F1 – F6, the false-negative explanation on lots, the uncapped stop exits, the top wins / losses of the primary (no-LYN) book against the volume. Not done: any run; the stop slippage itself (no depth in the prints).

Speed first: n/a — a reading; the pass itself 50.4 s against the 62 s base (README).

False positive: 0 / 0 / 0 / 0 lots (off / stop / c2 / c4), measured (`check.txt` B / B2, no LYN).
False negative: 3 / 3 / 7 / 8 entries, all 21 explained on lots below (measure counts a cut or refused neighbour at full 500 $); on the exit side the stops are unchecked: 448 stop exits over 100 % of the matching $ of their second (X2).
Drop basis: 3 conditions (cap 100 %, cap 25 %, coin ban P), 1 checked as a detector (cap 100 % on entries, A / B / B2), 2 only label (cap 25 %: no queue data; P: a label row); the LYN exclusion is the owner's decision (В-356), not a detector.

**Verdict: FIX** (text items and one count; the engine change itself holds). F1, F4, F5 are closed; F2, F6 are superseded by В-356; F3 (the § 7 labels) is still not printed, and the stop exits carry a loss understatement that can move the stop label at cap 25 %.

## The earlier FIX, item by item

- **F1 — closed.** `cap_exit` (engine.rs 1076 – 1100) now gives a rest piece that ends by `how` 1 after a split the taker role and grants it against `matching_usd` of its own side and price, every next second, until filled (max 60 pieces of 1 000). Measured effect matches the README: split lots by last piece, off with LYN `how` 1 465 → 256, cap 100 % net −44 / −2 / 0 / 0 $. A rest that re-walks into the stop, the MACD exit or the tape end is still uncapped (role `None`): off 3 tape-end lots +36 $, stop 3 tape-end +36 $ and 6 stops −1 $, c4 2 MACD +6 $ (D) — immaterial.
- **F2 — superseded by В-356.** LYN is out of the primary universe; the with-LYN line is a reference (`with-lyn/`). The README shows the LYN lot extremes under the cap (win +173 → +54 $, the +54 a rest piece with 1 096 $ matching). Rule § 7's «LYN December > +100 $» no longer governs a quoted number.
- **F3 — open.** No § 7 label is printed in the README or `tables.md`. Measured ratios, no LYN (capped / none): cap 100 % 0.963 / 0.967 / 0.947 / 0.930, cap 25 % 0.845 / 0.851 / 0.880 / 0.868 — all «real at 500 $» at the engine end. The labels at cap 25 % moved over 0.8 (0.79 → 0.85 for off, stop, c2) by removing LYN, not by the fix: say so. The model end (`check.txt` C: rest valued at 0) gives stop 5 316 / 8 882 = 0.599; after F1 the engine end is the checked one for the maker-exit rest, so the model end is now the pessimistic bound, not the reading. The stop label is conditional on X2.
- **F4 — closed.** `top-lots.tsv` and the README bullet give top-3 wins and losses per book and row. Minor: «the cap does not move them» holds for cap 100 % only; at cap 25 % TAKE 12-05 09:02:16 (+87.86 $, #1 of off and stop) leaves the top 3 (X4).
- **F5 — closed.** AKE is stated as «volume there, ten lots in one second, a size-axis question».
- **F6 — moot** (no LYN, no December cut to explain).

## The false-negative explanation, on lots (brief item 2)

For each of the 21 whole lots the stored measure flags > 100 % (no LYN), I listed the stored lots of its window `[t, t + 1 s)`, same book, coin and side, as deep or deeper, and their fate in the cap-100 cell (measured):

- **21 of 21** have at least one such neighbour that the engine cut (`w` 0.12 – 0.55) or refused; the lot's own pool on the capped book is ≤ its matching $ in all 21 (max 1.000, 12 exactly full).
- **12 of 21** neighbours sit at **+0 ms** — a deeper rung filled by the same print — and **9** are later (+1 … +267 ms). So «the later neighbour» is, in 12 cases, the deeper rung of the same print, which the engine serves after the shallower one (the order the price walks through them): the explanation holds, the wording «later» should read «later or deeper».
- In 1 case (BULLAUSDT, off / stop / c2 / c4, neighbour +81 ms `w` 0.123) the lot's own pool is 0.646 of its matching $: the neighbour was cut by another window, not this lot's. The measure flags the lot only because it counts that neighbour at 500 $. Same effect, other window.
- B2's line for whole lots is check A restated (a whole lot's pool on the capped book is ≤ M by construction); its line «every cut lot the measure does not flag sits in the full window of an earlier lot» is vacuous without LYN (0 such lots). The lot listing above is the evidence; cite it, not B2 alone.

## X — what is still open

**X1 (F3 carried).** Print the § 7 labels beside the table: engine end per row, model end for off / stop, and the reason the cap-25 labels crossed 0.8 (LYN out).

**X2 (brief item 3; changes the stop label at cap 25 %). The stop exits: 448 of 1 944 (23 %) are over 100 % of the matching $ in their exit second, net −3 688 $** (measured, `liquidity-lots.tsv`, stop book, `how` 4, no LYN; every stop print is `valid`, 0 `other`). By bucket of ours / matching $ in the second: ≤ 10 % 568 lots −4 775 $, 10 – 50 % 711 / −5 759, 50 – 100 % 217 / −1 295, 100 – 300 % 229 / −1 745, 300 – 1 000 % 128 / −1 203, > 1 000 % 91 / −740. They are 167 stop events (lots of one position that stop on one second): ours 224 k$ against 87 k$ that other sellers / buyers took at our price or better, an **excess of 137 k$** the engine fills at the stop print. All 448 are ≤ 100 % of the same-side $ of the whole minute, so the excess is fillable, at worse prices. Their mean loss −152 … −188 bps is no worse than the fillable stops (−119 … −168 bps): the engine charges them nothing for the excess — the understatement the brief named. Sensitivity (model, not measured): extra slippage of 20 / 50 / 100 bps on the 137 k$ = −275 / −687 / −1 375 $ on the stop book (8 590 $ at cap 100 %). The stop label flips below 0.8 at **≥ 108 bps** extra at cap 100 % and at **≥ 33 bps** at cap 25 % (0.8 × 8 882 = 7 106 $). Fix: this count in the README's «Not measured», and the next step one prints-only pass: walk each stop event's excess through the following same-side prints (price order of arrival) until covered, the VWAP gap to the stop print = a lower bound of the slippage.

**X3 (pre-existing, but it bounds the c2 / c4 label). The MACD taker exits carry the c2 / c4 money and are uncapped.** Measured, no LYN: c2 4 776 MACD exits +5 364 $; 2 583 priced at the other side's print (`other`, +3 672 $; spread not charged) and 1 228 of the 2 193 `valid` ones over 100 % in the exit second (+2 361 $); c4: 2 360 `other` (+2 251 $), 1 084 of 1 993 `valid` over 100 % (+1 843 $). 0 over 100 % in the minute. The c2 / c4 «real at 500 $» label is therefore an entry-side label; the exit side is not read. One line in the README.

**X4 (minor, F4).** Say «the cap 100 % does not move them»; at cap 25 % the off / stop top win TAKE leaves the top 3.

## The remaining extremes against the volume (brief item 4; AKE line)

Top-3 wins and losses per book at cap 100 % (no LYN), entry and exit $ in the fill second (measured, `liquidity-lots.tsv`):

| lot | net $ | entry ours / matching $ (1 s) | exit ours / matching $ (1 s) | reading |
|---|---|---|---|---|
| off / stop TAKE 12-05 09:02:16 short | +87.86 | 500 / **749** (1 min: 500 / **1 043**) | 828 / 9 233 | thinnest; LYN's pattern in small: 48 % of the minute's matching $; prior-day 2.9 M$ (4 941 $ / min) |
| off AIN 10-30, stop TAKE #3, AIOT 11-16 | +83 … +85 | 500 / 7.2 k – 150 k | AIOT exit 2 152 / 1 520 (142 %, split, capped) | fillable at entry; AIOT exit rest now capped |
| c2 / c4 IRYS 10-23 19:16:56 short (wins #1 – 2) | +86 / +83, +95 / +91 | 500 – 1 000 / 203 – 539 k | c2 831 / 35.7 k; **c4 815 / 593 (137 %, `other`)** | entry deep; c4 exit priced at the other side, uncapped |
| c2 PTB 10-22 08:35:20 long (losses #1 – 2) | −65 / −64 | 2 500 – 3 000 / 14 – 15 k | **2 666 / 1 679 (159 %, `other`)** | loss likely understated (taker exit, uncapped) |
| off IRYS 10-23 19:10 short (losses #1 – 3) | −342 / −328 / −324 | 500 – 1 000 / 30 – 137 k | 3 253 / 57 k (6 %) | volume there; −68 % of a lot on a maker exit is the no-stop risk, not liquidity |
| stop IRYS 10-24, PORTAL 11-28; c2 AGT 10-16 | −63 … −69 | / 122 k – 2.06 M | AGT 3 291 / 191 k | fillable |
| c4 AKE 11-28 05:45:59 long (losses #1 – 3) | −68 … −70 | 4 000 – 5 000 / 1.24 – 1.26 M | 4 417 / 62.4 k (7 %); c2 4 512 / 9 012 (50 %) | volume there; concentration, the size axis |

No remaining top lot is impossible by volume the way LYN's was (45 $ in the second against 500 $). The nearest is **TAKE +87.86**: fillable under the 100 % cap at entry (67 % of the second) but 48 % of everything that traded at its side and price in the minute — the owner's «пустые монеты» pattern, one step milder; it is the off and stop top win. AKE: volume there at both ends (entry 0.4 % of the second); its extreme is ten rungs in one wick-second.

Push the other way on «пустые монеты»: by median prior-day traded $ on its trade days LYN (13.1 M$) is the 55th of 100 coins, so 54 coins trade less per day; their lots carry +3 451 / +2 269 / +1 183 / +1 062 $ (off / stop / c2 / c4). Daily volume is not what made LYN untradeable — the seconds and minutes around its events were (12.9 k$ in 5 minutes in December, design § 2). The cap reads exactly that per lot; the LYN exclusion by name (В-356) is the owner's decision and needs no statistic, but «no other coin is excluded» should not be read as «no other coin is thin»: the per-second cap is what guards the rest.

## The seven moves (short)

1. Speaker off: the README's numbers reproduce from the dump and `liquidity-lots.tsv`; the FN explanation was checked on the 21 lots, not taken from its argument.
2. Question vs number: he asks about the extremes and their volume; the new top-lots table answers it, the book net does not.
3. Object and data: the cap sees entries and maker / taker rest pieces of the exit; it does not see the stop, MACD and tape-end exits, where −15.3 k$ (stop) and the c2 / c4 money sit (X2, X3).
4. Whose words: the 0.8 / 0.5 bounds and the 25 % are ours (§ 7); «LYN out» is his; «later or deeper» is the engine's order, ours.
5. What the bar could see: B2 cannot see why a lot is flagged (it restates A); the lot listing can. Nothing measures the depth behind a taker exit.
6. Sum opened: FN by neighbour timing (12 same print, 9 later); stop exits by participation bucket; MACD exits by print class.
7. Pushed the other way: the stops that the cap ignores only add losses (wins 0 $ among the 448), so the stop book can only be worse, by 33 bps of slippage enough to move its cap-25 label; on the other side the excess is all fillable within the minute, so «impossible» does not apply to them.

## What works, what next

The per-second cap of the split-exit rest works as designed and closes F1; the false negatives are the measure's full-size neighbour, 21 of 21 on lots; without LYN no top lot is impossible by volume, TAKE +87.86 is the thinnest. Next, in order: (1) X1 labels and X2 / X3 lines into the README (text); (2) one prints-only pass for the stop excess (137 k$, 167 events) to put a lower bound on the stop slippage, then re-label the stop book; (3) the same walk for the 1 228 / 1 084 `valid` MACD exits over 100 %, if c2 / c4 go to the owner as a number.
