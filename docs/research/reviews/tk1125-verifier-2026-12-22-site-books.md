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
