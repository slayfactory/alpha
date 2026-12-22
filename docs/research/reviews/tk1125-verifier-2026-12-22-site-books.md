# TK-1125 verifier: site :8090, the two books of the new exit

RETURN t3/tk1125-site-books 42e818b3f70c5a59887c2c81b3762231ce71aed6

The one reason: the page states a wrong exit rule for the third book «Плюс ведём», and does not show the break that really closes a position led on in plus (item 2 of the task). Numbers, layers, switch and CI hold; no engine pass and no trade export is needed for the fix.

## Finding (what the owner would see wrong)

1. `tools/p42/tk1125/macd_site/index.html:77` (tooltip), `README.md` (section "Three books"), `tools/p42/tk1125/wick_trades_export.py:85` and `:140` say that a position in plus is led on `до первого бара в минусе`. Cell 4224 is `hs=1;zf=16;zs=64;zg=21;zq=f;hx=1` (no `zn`, no `zx`): it leaves at the first WEAKER bar of the order-flow histogram, any colour (`src/wickentry/macd.rs`, `keyed`, `run2`), and earlier only if the position itself is at or below zero at a bar close. Measured over the 1 113 positions that left later than the break bar: 929 left on the flow histogram's own break, 160 before it (minus at a bar close, or the stop), 24 not matched to either by my 1-s tolerance; 903 of the 1 113 closed in plus. The owner validating a trade reads "to the first bar in minus" and sees an exit in plus.
2. `index.html:462` (note of the gear): `плюс дальше вёлся по 16 / 64 / 21` leaves out that this pair reads the order flow. The gear counts a PRICE MACD only. Set to 16 / 64 / 21 it breaks at the real exit in 390 of 1 113 positions, so about two exits of three would look wrong to him.
3. `index.html:367`: the orange line is the 6 / 52 / 21 break for every position. The second pair's break, which was asked for a position in plus, has no line and no label; the exit is an unlabelled grey dashed line. The engine's own time is stored: `mx_t_sig_ms` of `macd-shape.tsv` equals my flow break on the 3 positions compared.

Smallest fix: correct the sentence in the four places, add `потока заявок` to the gear's note, and add the second break (`mx_t_sig_ms`) as a labelled line for led positions through `books.sh breaks`.

The brief's pair 12 / 104 / 42 is not cell 4224: the stored cell has 16 / 64 / 21 on the order flow. The executor's label follows the cell, and that is right.

## What was checked, with my own code

| check | result (measured) |
|---|---|
| trades and $ against `state-exit/p0/fills.tsv` | 4220: 1 713 / 2 315.13; 4224: 1 712 / 3 105.99; equal |
| by month and side | all 12 groups of both books equal |
| lots | all 3 908 of each book, not 20: entry, exit, prices, side, $ equal; position composition equal |
| files | 0 missing tick files, 0 missing lot files; every exit of the third book is inside its tick files |
| volumes | equal to the served book on 1 619 and 1 618 common trades (difference 0) |
| break line | own 6 / 52 / 21 on 0.25-s bars: 1 712 of 1 712 positions agree (1 711 breaks, 1 without a break: `AGTUSDT`, end of tape) |
| switch | the served script on a stub DOM (node): 9 states (three books, volume filter 300 M$ carried over, two fast double clicks); 144 cells of the table in each state equal my own metrics, 0 differ |
| served = branch | `index.html` and both fonts: same sha256 |
| served book's layer | 4 769 files, last mtime and ctime 21.12 23:20 UTC, before this work |
| CI | GC and Quality: success on the head SHA |
| merge with master | a trial merge changes only the branch's 7 files; nothing of master is lost (the other files differ because the branch is behind) |

- Third book, November shorts: -75.47 $ (330 trades); second book: -239.03 $ (331). Both small minuses stand as separate lines in the page's table.
- The switch keeps the volume, coin and grade filters; grades are kept per book.
- The page has no reinvesting mode, before or after this branch: only 500 $ a limit order. Nothing to check there.
- 24 tick files in `data/book/` were rewritten with a wider window; the served book uses the same 24. By the export's rule the window only widens.
- `test_wick_trades.py`: the same 6 tests fail on master and on the branch, 17 pass. CI runs no Python tests, so nothing there shows it: `test_tab_texts_equal_the_app`, `test_band_integers_round_trip_and_the_rung_formula`, `test_band_check_counts_a_resting_fill_on_its_rung`, `test_fix_kinds_reads_a_reaction_fill_as_a_maker_exit`, `test_margin_level_names_a_position_by_the_smallest_isolated_leverage_and_checks_that_the_lines_nest`, `test_retune_episodes_rows_labels_and_the_money_check`.

## Not checked

- The look in a real browser (none on the owner's PC); from the diff the style is unchanged except the new button group and the volume text in the button row.
- The break check used the page's own tick files, not a second decode of the tick store.
- The served layer has no older checksum to compare with; "unchanged" rests on the file times.

Scope vs owner words: the switch, the untouched default book and the kept look are the minimal version of «мне надо провалидировать вообще то что у нас есть»; what is missing is the true exit of the third book, which is what he validates.
Speed first: no engine run; the trade check took seconds, the break check over all 1 712 positions 94 s on 4 processes of srv, the switch check under 10 s on the PC.

# Re-check after the RETURN (22.12.2026)

LAND t3/tk1125-site-books 5919873100dda5bfd2f43cee8f7d560b7b6c836e

## The three findings: closed

1. The exit rule is worded as the cell runs it in the four places (`index.html:77`, `README.md` "Three books", `wick_trades_export.py:85` and `:140`), and in the description inside the served `wk-macd-s/trades/index.json`.
2. The gear's note names the order flow and says that only the price MACD is counted there. It shows for the third book only.
3. A led position has a second orange line with its reason. `breaks.json` equals the engine's columns (`mx_hs_t_ms`, `mx_t_sig_ms`, `mx_hs_minus_s`) on 1 712 of 1 712 positions.

## The count: the executor is right, mine was wrong

The engine's columns are the judge. A position is led when `mx_hs_hand_ms` is set. `mx_kind` is 9 for both reasons, so the reason is read from `mx_hs_minus_s` > 0 (cell with `hx=1`).

| led positions of cell 4224, phase 0 (measured) | positions | closed in plus |
|---|---|---|
| flow break on the 6 / 52 / 21 break bar itself | 85 | 80 |
| flow break on a later bar | 865 | 850 |
| back at zero on a later bar | 201 | 40 |
| all led | 1 151 | 970 |

- The number for the owner: 950 of 1 151 led positions left on the order-flow break (not 929 of 1 113), 201 left at the return to zero, 0 on the stop. Of the 1 066 held past the break bar: 865 and 201.
- My own flow MACD agrees: the engine's signal is on my first weaker bar in 950 of 950.
- Why I had 1 113: I took every position whose last exit PRINT came more than 350 ms after the break bar's end, without the engine's led flag. That let in 43 positions that were never led (closed at the break, their next print came late) and 5 of the 85; it left out 1 later exit printed at exactly 350 ms. 1 065 + 5 + 43 = 1 113.
- Why I had 929: 843 later flow breaks + 5 on the break bar + 8 never led + 73 returns to zero whose bar was also the first weaker flow bar (the engine reads zero first, so they are returns to zero). 22 real flow breaks fell in my "not matched" because the exit print came over 1 s after the order.
- Positions with several lots are not a cause: in no led position do the led lots carry different signals, and the last lot out is always a led one.
- "903 of 1 113 closed in plus" and "390 of 1 113" (price MACD 16 / 64 / 21) above stand on the same wrong set. The first is 970 of 1 151; the second was not recounted.

## Lines and labels (served script on a stub DOM, node)

- Ten random positions of each kind (not led, left on the break bar, later flow break, back at zero) with their real tick and lot files, at 1 200 and 420 px: line at the engine's ms and the right label in 40 of 40 at both widths; the two break labels overlap in 0, and a buy / sell label touches a break label in 0.
- All 1 712 positions on a synthetic tape at 1 200 px: 0 wrong lines or labels, 0 overlaps. The labels sit on rows 18 px apart and are 16 px high, so two close lines cannot make them overlap.
- The second book draws no orange line.

## The rest

- Diff since `42e818b3f`: the fix (6 files of the site and the card) and a merge of master. A trial merge into `origin/master` is clean and changes only the branch's 7 files.
- Served `index.html` and both fonts: same sha256 as the head. The served book's layer: untouched (last ctime 21.12 23:20 UTC). Both new layers still equal the stored cells lot by lot (3 908 each).
- CI on the head: GC success, Quality success.
- Not checked: a real browser. Label widths on the stub are an estimate (6.2 px a character).

Scope vs owner words: only the three findings were changed; the look he likes is kept («мне очень сильно нравится что ты сделал на сайте!»), and the third book now shows what closed each trade.
Speed first: no engine run and no re-export; the count check took 63 s on 6 processes of srv, the drawing of all positions was finished in 3 parallel parts on the PC.
