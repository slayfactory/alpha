# TK-1125 verifier, 28.12.2026: the site's books by setting

RETURN t3/tk1125-site-sets e87084597627dd616ec85450c61fb9f1dd955869

Every number I counted holds. Three things about the page do not, all small: an older page lost tick files, the way back does not
open versions 2 - 4, the delay is not named.

## What to mend before LAND

1. **The older page cannot read the gzipped tick files.** `old.html` (its trades sheet, `tools/p42/trades-app/src/lib/book.ts:15`)
   asks for `data/book/<name>.json` only. The server answers 404 when only `<name>.json.gz` is there (asked over HTTP for six books:
   404 plain, 200 gz). 68 files, 475 trades in 37 older books (`wk-macd-*`, `wk-h9`, `wk-e1`, `wk-r1` ...) now say «тиков нет: для этой
   сделки файл не построен», which is untrue. Nothing is lost: all 179 files pass `gzip -t`. Mend: `tools/p42/ml_page_server.py`
   answers `<name>.json` from `<name>.json.gz` with `Content-Encoding: gzip`, or the same fallback in `book.ts`. The card
   (`site-sets.md`, «Disk») names only `tk780_review.py` as a plain reader.
2. **The way back opens the page, not versions 2 - 4.** `index.html.pre-final` asks for `sets/0-f10t.json`: 404, the old sets were
   replaced. Mend: say on the card that it brings back the older books alone. If item 1 is mended in the server, keep `sets/` out of
   it: else the old page shows the new 10 % numbers under the old rule's warning.
3. **The delay is not named for versions 1 - 4.** The page has «4 мс» only as the name of an older book. Mend: the line under the
   choice (`macd_site/index.html:178`) says that the order arrives 4 ms after the rebound.

## Texts of the card (not a reason to return alone)

- **The 2.12 $ have a cause.** By the page's months the engine's August - September is 1 339.64 + 11.85 (KOMAUSDT) - 15.13 (BTWUSDT)
  = 1 336.36 $; the counter has 1 336.21. The card took KOMAUSDT from the February - July difference (9.60 $), which already holds
  +2.25 $ of another thing: the counter fills the limit at the stop for the order's real, thinned size, the engine's table for the
  full size. TACUSDT (thinned to 0.281): share filled at the limit 0.206 in the table, 0.735 on the page, ratio 3.56 = 1 / 0.281. The
  counter's way is the right one.
- **May -139, October +127, November +121: only a difference to a lost hand count.** I counted the old lots again in 24 ways (which
  lots, the take cut or not, the ceiling before or after the thinning, the deposit held or not). None gives the hand count's October
  1 704 or November 914: mine are 1 815 - 2 041 and 1 047 - 1 070, the counter's 1 879 and 1 041. May: mine 1 838 - 2 118, hand 1 996,
  counter 1 733 (mine does not price a larger exit deeper in the book). No sign of a fault in the counter.
- **TAKEUSDT, 20.12:** the page says that there is no book at the exit and that the worst quarter is charged (behind «ещё»), true by
  the code (`flight.rs:709`). `open-week.md` does not say it. Its table has -1.96 $, the page -3.07 $ (the charge is 100 against 142 bps;
  it depends on the lots pooled, my reading, not recounted); so the week on grid 0 is -10.18 on the card, -11.29 on the page.
- **ROBOUSDT 12:30:11 is UTC**; the page shows 16:30:11 (GMT+4).
- `looks/src/assembly/read.rs:23` and `:54` say 20 000 $ of prints is more than any order. False for «полный компаунд» at 100 %: 554
  orders are larger at 1x (largest 44 344 $). The error is on the careful side; the other settings are not touched.

## 1. The numbers

The live page is byte-equal to the branch's. Sets taken over HTTP and summed by my script (grid 0, fixed 500 $, market 100 %):

| | February - July | August - September | October - 25 December | all |
|---|---|---|---|---|
| version 4, a third: $ / fall / risk-reward | 4 470 / 50 / 1.82 | 1 347 / 35 / 1.69 | 1 385 / 47 / 1.90 | 7 201 / 50 / 1.81 |
| version 1 | 2 166 / 56 / 1.55 | 571 / 119 / 1.44 | 921 / 71 / 1.49 | 3 658 / 119 / 1.51 |

The engine's numbers are means of four grids; the page shows one of them. My own count from the engine's lot dump, four grids:

- August - September, final list: version 4 1 339.64 / 35.24 / 1.725, version 1 603.03 / 106.05 / 1.474: the engine's to the cent.
- February - July and October - 18 December: the dump at hand is of the list before the final one, so lots were compared one by one:
  2 540 shared trades of version 4, their $ differ by 0.22 in all. The final totals (4 403.57, 1 365.86, 2 117.61) are the engine's tables.
- Version 4 by month: 278, 482, 1 195, 797, 1 058, 659, 747, 599, 769, 414, 202. Each month's own set equals the cut of the whole.

Both seals of August - September hold (66 and 88 files); four of the site's input files compared are byte-equal to the second.

## 2. «Частичный компаунд»

- Opening view: +13 543.51 $, fall 369, risk-reward 1.42, 2 716 trades; version 1 +6 477. As the card says.
- Two stretches of 30 trades from the tick files of the page (the first 30; 30 around ROBOUSDT): deposit from the closed trades, 1 % over
  the stop + 0.049 %, thinning, 1 000 $, 10 % of the $ past our price in 100 ms. 59 of 60 sizes equal; the other is 1.02 against 1.16 $
  (BULLAUSDT, my count leaves out the fill-cap ledger).
- All 2 716 trades: no order over the rule or over 1 000 $ (1 258 stand at 1 000), the deposit at most 0.94 used at 1x, never over at any
  leverage, fixed or following. The deposit shown differs in 7 rows by up to 2.93 $: a set keeps only the first moment of a take.
- Leverage, fixed 500 $, market 10 %: 5 785 $ at 1.0, 9 820 at 2.0, largest order 385 to 770, a step each 0.1. With the partial compounding
  leverage 2 adds 397 $, all of it before May: the 1 000 $ ceiling holds after that.

## 3. Twelve trades by hand

One a month at random (seed 20261228) but December, ROBOUSDT 4 September, MANTRAUSDT and DIAUSDT of the last week. Entry, stop, exit moment and
net equal the lots in the ten that my dump holds; the last week is from the page and the walk. The $ recounted from the prices agree within 0.05.
Each fill has a print past the limit in its own ms and each exit ms has prints. MANTRAUSDT is the corrected +2.95 $ (tape 0.001145).

**ROBOUSDT: the exit price is not on the tape.** It is sold at 0.00924; the lowest print of the whole tick file is 0.00977, the prints of
that ms are 0.01048 - 0.0105. The price comes from the walk down the book of that moment, also in the sealed lot (-1 511 bps at 380 $). So the page's
worst trade (-151 $) is on the careful side; at the tape's price it is about -36 $.

## 4 - 6. The rest

- Every trade of the four books has its tick file and it holds 300 s before the entry to 120 s after the exit; every set row looked at
  (469 176) is in its index. No file of the older books changed; only their tick files were gzipped. `/data` has 431 MB free.
- No «модель», no ids, no worse fee on the page. Version names as in В-387. All 16 quotes of В-386 ... В-391 stand word for word in the
  transcripts' user turns.
- GC and Quality: success on e87084597. `kb.py check`: 0 errors. Merge with master 7035ca6a5: clean. The change in `src/` is the
  walk's `--quotes` output, not the engine's path.

Scope vs owner words: each month and all, fixed and compounding, leverage 1 - 2 by 0.1, every trade: all there; the market's share is an extra
of the coordinator's check and is shown as a setting.
Speed first: walks 488 + 208 + 216 s, the count of four books 1 348 s on 6 threads, no engine run; my checks: seconds each, stored lots only.

Not checked: how the page looks in a browser (none allowed); takes «нет» and «половина» beyond their files; the four grids of the final list for
February - July and October - December lot by lot.

# Second look, 28.12.2026: the mends (e87084597 to 5edbfbd78)

LAND t3/tk1125-site-sets 5edbfbd784d79a7c0094370a2fc975ccd74a0e2c

- **Older books:** all 68 gzipped files (475 trades) answer to their plain name, bytes equal to the file on disk; a client without gzip gets
  the text (7 of 7). A missing file and `sets/0-f10t.json` stay 404. The running server and the live page are byte-equal to the head.
- **Way back:** the card now says there is none to the page before the feed; `index.html.pre-final` is the page of e87084597, as said.
- **Delay:** «4 мс на вход и выход» stands before the line of versions 1 - 4.
- **Exits past the tape**, my own reader over the stored sets and tick files, four months of eleven. Fixed 500 $ | opening view:
  September 22 / -2.35 | 36 / -56.35 (ROBOUSDT -48.65), February 14 / -1.68 | 14 / -1.62, November 5 / -0.14 | 7 / -1.05, December
  13 / -4.42 | 16 / -9.17. All equal the card; none on the winning side. The page's own function on 134 trades marks the same 17 as my count.
- **One text left, not blocking:** `open-week.md:35` says that TAKEUSDT is charged «the mean gap of the unknown exits». By `flight.rs:709` it is the
  worst quarter of the gaps of the exits that have a book. The page says it right.
- **`publish.sh`:** the branch does not change it. It rebuilds `index.html` from the old template (`tk593_page.py:63`), so it has been able to
  overwrite the stick page since that page took the root address (after the last publish, 21.12 10:15 UTC). The page is in git, one copy brings
  it back. No guard is needed before landing; one line in `publish.sh` that refuses when the root page is the stick page is worth a task of its own.
  Landing helps: until then a publish from master would also put the old server back and close the 475 trades again.
- GC and Quality: success on 5edbfbd78. `kb.py check`: 0 errors. Merge with master 7035ca6a5: clean.

Scope vs owner words: only the mends asked and one mark on the page for exits past the tape.
Speed first: n/a - no run; sums over stored files, seconds each.

Not checked: the other seven months of the new count; the page in a browser.
