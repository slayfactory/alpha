# TK-1125 verifier: `t3/tk1125-site-whole` @ 9ce4fdf64, re-check of the RETURN (23.12.2026)

Head 9ce4fdf64c67b927c8c046a247f4bfe104a7b188, only the difference since bc69818b6: 5 files, one line each. GC and Quality: success, read by me. No conflict with master 14409d1cf. First record: `docs/research/reviews/tk1125-verifier-2026-12-23-site-whole.md`. **Verdict: LAND.** No verdict on the money, that is the critic's.

Scope vs owner words: «выгрузи пока сделки на сайт и эквити» - the same 367 trades and curve. «про роботов не понял» - the page says «программа» now, the word «робот» is nowhere left on it.
Speed first: stored files only, seconds; no build, no engine, no lock, no browser.

| asked | result |
|---|---|
| 1. the five sentences | true in all five: not cancelled at a new extreme, taken back at the end of the wave (`bl=w`, 6 / 52 / 21). «обычно в пределах 7 секунд» holds: 85 % of the 463 unfilled orders of grid 0 |
| 2. text only | yes: a page line, a README row, a card line, a shell comment, the string `what` of the exporter |
| 3. the site serves this head | `index.html` byte for byte (md5 83df7f15); 367 trades, +651.72 $, drawdown 38.88 $, Sharpe 8.26 by the page's own arithmetic |
| the book was exported again | with the old words and the old version number put back the index has its old md5 (38747b59), so nothing but the words moved. All 367 trade files equal the run in entry, exit, $, stop, send, arrival, price, rejections and size of the blow. No tick file was written |
| the other books | the three indexes are byte-equal (8f5e0e16, 0f943f37, 7038fc83) |

Left as it was, no reason to hold: the line of delays does not say that the exits differ (2 / 2, 8 / 4, 50 / 100 ms), nor that it stands beside a mean of 660 $, not the page's 652; the free-disk guard of `export` is 17 GB, not 19.

Not checked: the new line as drawn in a browser (text and markup read in the served file).

LAND t3/tk1125-site-whole 9ce4fdf64c67b927c8c046a247f4bfe104a7b188
