# TK-1125 verifier: three risk levers in one book (H-601), `t3/tk1125-risk-set` @ 314940322

**Verdict: RETURN, for one wrong number on the staged page and small texts.** Every $ , fall, minus, count of trades and share of won lots I recounted is equal. The numbers of the study need no new run.

Owner words: «я про новое. что снизит рисковую нагрузку» · «на сайт сделки выведены новые?» · «мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что»

- Scope vs owner words: the first question is answered with the levers he has and a comparison with live made smaller; the second by a staged book. The third (where in the stick to buy) is not touched here, and the page does not claim it. Nothing beyond his words.
- Speed first: no engine turn. 624 missing book hours fetched in 104 s (2-minute windows, 0.5 GB in memory, deleted), the eight rows and their variants in about 15 s on 4 threads, both old books exported again side by side in under 2 minutes.

Own Rust `kb/task/TK-1125/risk-set-verify/rsv.rs` (plain `rustc`, no crate of the project, own tape and book decoders). Outputs beside it: `rows-seen.txt`, `rows-week.txt`, `site.txt`; `again.sh` = the export test. Measured, on seen days, unless labelled. My reader starts from the stored lots (`lots.tsv`: fills, exits, own-side exit price), which it does not rebuild.

## 1. Order of commits: holds
The plan (03f28c450) reached GitHub at 18:36:56 UTC, the first joined table was written at 19:02:42. The plan's text was not changed later. After the first table the code changed only in the zero-size count, a column name of the size gate and lints; the table made again by the last binary is byte-equal.

## 2. The numbers: equal
All 48 rows of `rows.tsv` (eight sets, two steps, all / long / short): $, fall, trades, won %, minuses, worst lot and lots with a take differ by 0.05 at most, which is my rounding.

| | $ | fall $ | trades | won % | minuses $ |
|---|---|---|---|---|---|
| fine: base | 948.9 | 52.4 | 406.25 | 56.0 | -1 001.6 |
| fine: life + size | 915.1 | 32.0 | 288 | 60.8 | -602.9 |
| fine: all three | 905.4 | 32.0 | 288 | 68.4 | -441.5 |
| every: base | 1 259.1 | 143.2 | 1 142 | 48.7 | -3 081.4 |
| every: life + size | 1 212.9 | 68.0 | 810 | 49.7 | -1 719.6 |
| every: all three | 1 261.5 | 79.5 | 827.5 | 58.6 | -1 401.1 |

Live made smaller to a fall of 32.0: 579 $. 19 - 25 December is equal too: fine 12.7 / 10.5 $ on 2 trades, every contract 23.1 / -9.4 $.
On the fine step the fall is the same number in all four grids (52.4 four times, 32.0 four times): it is one path, not four.

## 3. The joint walk: no look ahead, three small leanings to the take
Fills only by the right aggressor, a full step beyond, from fill + 8 ms on; fees 0.014 % twice on the half. No print is given to two lots. The half is not filled whole for lack of printed $ in 1 lot a grid (fine) and 3.5 (every contract).

**The brief's sentence «a print of the ms in which the stop's price prints is not given to the take» is not what the code does.** The code pays every print before the stored exit ms. The page says so («the exit's flight included»); the size of it is not on the page:

| all three | fine $ / minuses | every $ / minuses |
|---|---|---|
| as on the page | 905.4 / -441.5 | 1 261.5 / -1 401 |
| no take once our closing order has arrived (the stored exit ms is the next print after that) | 905.0 / -441.5 | 1 258.0 / -1 404 |
| the take's own arrival ms does not pay | 888.2 / -447.2 | 1 232.1 / -1 413 |
| no take from the ms on in which the stop's order goes out | 878.5 / -456.2 | 1 226.9 / -1 420 |

The fall does not move in any of them (32.0 and 79.5). The reading stands.

## 4. The size rule: reads the book before the send
Last message at or before send - 1 ms, own decoder. Lots a grid that keep their size: no book 2, stop past 10 % 32 (fine) and 115 (every contract), all three levers on; size cut on 27 and 246.5. Equal to the page.

## 5. The 500 $ rule: right, and it explains one line of the page
With the half's $ held to the last exit the take alone has 406.25 trades and 927.5 $: the 3.75 lots and 22.7 $ are the money rule. On every contract the same rule makes the fall of all three **larger**: 79.5 $ with it, 66.3 $ without it (1 239 $, 810 lots). So «LS 68 against LST 80» is not the take adding risk, it is 17.5 more lots a grid (text 4).

## 6. The life of 1 s: cell 9430 is `bl=1000`, with one word missing
The clock starts at the blow's print, not at the send: all 1 927 expired orders of grid 0 leave 1 004 ms after the blow. They stood 21 - 1 000 ms on the book, 894 on average (text 3). No stop order leaves before fill + 4 ms.
`data.log` prints `DIFFER` for cell 3404 on all four grids and the page does not say it. Only the best and worst move columns differ (53 of 1 325 rows in grid 0); the other 20 columns are equal on all four.

## 7. Shared files: the old books come out the same
«Мелкий шаг» and «4 мс» exported again by the branch's exporter and by master's: 1 584 files, all equal but the time stamp `v` of the two indexes. Against the served page: every trade file equal, the indexes equal but `v`. 473 tick files differ from the served ones, with master's exporter too: the served ones are older and were left in place. The served files now still have the hashes taken at the install, 73 474 of 73 474.

## 8. The site
- `index.html` is unchanged and equal to the one in git. `next.html` equals the branch's file; it differs from `index.html` in 6 lines, all for the new book. Look unchanged. The Russian words are plain.
- The four countings are the book's own: 290 lots each, 918.69 / 1 760.31 / 2 364.49 / 9 058.17 $, every lot, size and exit price equal to mine. The first book has 954 / 1 798 / 2 264 / 6 013.
- Take moment and price are right in all 181 trades. **The $ in the hint are not:** the trade file keeps the $ of the fixed 1x counting, and the page shows them in all four. In the default view (reinvested, 1x) 174 of 181 are wrong, for example 150 $ where 848 $ were taken (text 1).
- «Половина» is not a half in 1 / 2 / 3 / 10 of the 181 trades (fixed 1x / 2x, reinvested 1x / 2x): the printed $ were not enough (text 1).
- **The old `next.html` was written over without a copy, and git never had it.** It was the staging page of the 21 - 22 December rework: last opened 22.12 00:27:39, and `index.html` was replaced two seconds later. So it most likely lives on as `index.html.pre-vol`, the next backup and the first one with the MACD gear (inference, not provable). Nothing refers to it.

After text 1 is mended and `site.sh install`'s last step has put the new `next.html` up:
- live: `cd /data/pages/ml && cp -p index.html index.html.pre-risk && cp next.html index.html`
- back: `cd /data/pages/ml && cp -p index.html.pre-risk index.html`

The data of the book are already served, both ways need only this file. The first book stays the default.

## 9. CI
GC (ubuntu, windows, one worker) and Quality are green on 314940322. **`looks/src/riskset/` has no test at all**: CI shows that it builds and passes the lints. No test covers the walk of the take, the size rule, the 500 $ rule, the four countings, the exporter's `take.tsv` branch or the page's script. The gates and this recount stand in for them.

## Texts to mend
1. `tools/p42/tk1125/macd_site/next.html:295`, **blocks**: the chip and its hint become
   `chip('часть по +2,5 %',price_(L.tk[1]),'','Лимитка на половину объёма, изредка исполняется не вся; остаток вышел по '+price_(L.tk[3])+'; «выход» — средняя двух частей')`;
   line 438: `'половина: '` becomes `'часть: '`. Then put the file up as `next.html`.
2. `tools/p42/tk1125/wick_trades_export.py:98-99`: the note of the new book still says «снимается в конце волны (bl=w)» beside «заявка живёт 1 с». Replace the first by «снимается через 1 с после выноса (bl=1000)» and drop the second. The page does not show this note, so no new export is needed for it.
3. `risk-set.md`, lever L, add: «The second is counted from the blow's print, not from the send: an expired order stood 894 ms on the book on average (21 - 1 000).»
4. `risk-set.md`, «The thesis against the pairs», add: «The 80 against 68 on every contract is the money rule: with the half's $ held to the last exit all three have 1 239 $ at a fall of 66 $.»
5. `risk-set.md`, «What is not checked», the line on the joined walk becomes: «The joined walk has a second count (the verifier's), equal. It leans to the take: without the take's own arrival ms all three have 888 $, without the time from the stop's order on 878 $ (fine step); the fall stays 32 $.»
6. `risk-set.md`, gates, add: «`data.sh` prints DIFFER for cell 3404: only the best and worst move columns, no fill, exit or $.»
7. `tools/p42/tk1125/macd_site/README.md`: no row for `wk-risk`; add it, and name `index.html.pre-risk` when the page goes live. `macd_site/index.html` in git must change in the same step.
8. `tools/p42/tk1125/risk-set/site.sh`, `install`: copy a `next.html` that is there to `next.html.pre-<name>` before writing over it.

## Not checked
The bands, Sharpe, worst day and 7 days, months, МПП / МПУ, the rows without 22 - 24 October, the open mark at 2x, the own-side exit prices, the engine's own run. The page in a browser: files and `curl` only.

---

# Second reading @ d8094568413967598d6670d22eb82b81b07c4181: LAND

Only the change since 314940322. Every number holds; two texts are left (below), to be mended before the page goes live.

Scope vs owner words: «зачемвкладки. просто настройки такие сделай» - the take is a setting of the one new book, not a second book in the list. «я про новое. что снизит рисковую нагрузку» - the late clock says which part of the set stays on a slower line. «а дай сайт» - the page is staged, not live; the commands are in item 7.
Speed first: no engine turn and no engine lock; my own reader on 2 threads under 2 GB, three flights in 284 s with the fetch of 35 missing book hours. Nothing under the February - July directory was opened.

## 1. Texts
All eight of mine and the critic's eight are in, with the right numbers. Two were done another way: the $ of the taken part were removed from the hint (the brief says they follow the counting), and the old note stays in the served `wk-risk` file, which the page does not show.

## 2. The first reading's rows
`rows.tsv` is byte-equal at both heads (md5 771006cd793308fc27643baedb914acd), and so is the branch's repeat with the new code on srv.

## 3. The late clock
Counted by my own path at 5, 6 and 8 ms: the take stands 2 d after the fill, the size reads the last book before the send of that flight, the stop leaves after the news. All live / LS / LST / LST-with-the-sell's-ms-dead rows, fine step and every contract, equal `late.tsv` in $, fall, trades and minuses.

| fine step, $ / fall / minuses | 5 ms | 6 ms | 8 ms |
|---|---|---|---|
| live | 813.2 / 48.5 / -974.4 | 650.4 / 53.3 / -1 021.8 | 523.6 / 51.6 / -1 003.7 |
| LS | 742.9 / 32.8 / -570.6 | 653.3 / 36.3 / -590.8 | 534.2 / 33.2 / -531.8 |
| LST | 703.7 / 32.8 / -466.7 | 609.5 / 34.5 / -479.0 | 446.6 / 29.5 / -476.2 |

**The 1.4 - 1.6 % gap of the 1 s life to its page is partly explained.** Lots, sizes and exit ms are the same in both readers. Against the stored walk of grid 0 at 8 ms the life is 497.8 $ here and 505.8 $ there; the 8.0 $ sit in 25 of 226 lots, the six largest all stops with another exit price (BTWUSDT -17.5, QUSDT +6.9, IDOLUSDT +6.4). At 5 ms it stays open: the stored walk (778.0 $) is not the page's final price, so it cannot be compared. The gap cannot move the rule: LS and LST share their lots and exits here and differ by 88 $ at 8 ms. The page's own words («not traced lot by lot») are honest.

## 4. The rule
Pushed at 20:20 UTC (0fc0939c3), before the late engine finished (20:25) and the first late table (20:44); its words did not change after. Applied as written: at 8 ms LST's minuses are under LS's (-476 against -532) but the $ are fewer (447 against 534), so a slower line takes LS. Every contract the same way (647 against 756 $).

## 5. The site (files and curl)
- Served `next.html` = the branch's file (md5 e5cd40deb8d248bfde1a2079d20f5bbf); `index.html` unchanged (f04d4276718f3b5caa4caffcb9128b47).
- 290 lots in each counting, every lot's $, size and exit price equal to mine: with the take 918.69 / 1 760.31 / 2 364.49 / 9 058.17, without 927.64 / 1 769.32 / 2 365.72 / 9 303.06.
- The first book is the default and unchanged: all 73 474 files of the first install have the same hash.

## 6. The tests
Run in CI on ubuntu, windows and one worker. I broke the code on purpose in seven ways (the branch's walk and money rule cut out with its tests, unbroken copy green):

| break | caught |
|---|---|
| a print at the price itself fills | yes |
| the take stands one flight early | yes |
| the take stands one ms early | yes |
| any aggressor fills | yes |
| the half's $ are freed at the last exit | yes |
| the take is the whole lot, not a half | **no** |
| a print in the exit's own ms fills | **no** |

Also without a test: the short side, a flight other than 4 ms, the size rule, the four countings, `late.rs`. My own count covers all of these for this state, so it does not block; it is a gap for the next change.

## 7. The two commands
- live: `cd /data/pages/ml && cp -p index.html index.html.pre-risk && cp next.html index.html`
- back: `cd /data/pages/ml && cp -p index.html.pre-risk index.html`

`macd_site/index.html` in git takes `next.html` in the same step.

## Texts to mend
1. `tools/p42/tk1125/macd_site/next.html:86`, the setting's title: «просадка та же» holds without reinvesting only (32.0 = 32.0). In the default view (reinvested, 1x) it is 102 $ with the take and 146 $ without; reinvested 2x 765 and 1 083 $. Right words: «Есть: половина снимается лимиткой на +2,5 %. На мелком шаге за 1.10 – 18.12 без реинвеста просадка та же, плюс к минусу 1,41 против 1,63 без тейка». Then put the file up again.
2. `kb/task/TK-1125/risk-set.md:264`: 865 / -513 stands beside 888 / -447 (lines 269 and 330), both called that ms dead. Both are right, by different rules. Right words: «47 of the 179 takes a grid fill in the ms the sell arrives; if such a lot gets no take at all, LST is 865 $, minuses -513 (the critic); if a later print may still fill it, 888 / -447».

## Not checked
The bands of the late rows, the 5 ms part of the life's gap, the page in a browser.

Outputs: `kb/task/TK-1125/risk-set-verify/rows-5.txt`, `rows-6.txt`, `rows-8.txt`, `site.txt`, `site-ls.txt`; reader `rsv.rs`, launcher `late-v.sh`.

---

# The page goes live @ 4f42330e1154235abe65e2235fb8a10abacdad01 (branch `t3/tk1125-risk-live`): LAND

Six files, no Rust, base origin/master 04e2efa77.

Scope vs owner words: «на сайт сделки выведены новые?» - yes, «Меньше риска» is on the live page and its trades answer. «нахуй писать что модель если мы не выходили за контур беков» - this branch adds no such word; one older chip has it (note 1).
Speed first: files, `curl` and `git` only, about ten minutes; nothing run on the server but `ls` and `md5sum`.

1. **The page.** `index.html` and `next.html` are one blob in git; `/`, `/index.html` and `/next.html` at port 8090 serve the same bytes (62 939, md5 8af515567d04b33babf306dc83fb36d7). The way back is there: `index.html.pre-risk` = the old page (f04d4276718f3b5caa4caffcb9128b47).
2. **The books.** `trades/index.json`, `volumes.json` and the first trade answer 200 for `wk-step`, `wk-risk`, `wk-risk-ls`, `wk-line4` and the three `wk-macd-*`. The index of the default book is still e151350f.
3. **The two repairs** are my words. Numbers equal to `risk-set.md`: fall 32 and 32 $, win over loss 1.63 and 1.41 (LS, LST), 865 / -513 and 888 / -447.
4. **The cards.** В-382 amends В-380: right, В-380 has the line that kept February - July closed. `kb.py check` on the branch: 0 errors.
5. **CI and merge.** GC and Quality are success on the head SHA; a trial merge onto origin/master 04e2efa77 has no conflict.

Notes, none blocks:
1. `next.html:308` and `index.html:308`, behind «ещё»: the chip «по модели» was there before this branch. It shows the $ at the tape's exit price beside the $ by the book. By В-381 a better word is «по цене ленты».
2. `macd_site/README.md`, row «Меньше риска»: the go-live command still stands there. Run again, it would write the new page over `index.html.pre-risk`. Keep only the way back: `cp -p index.html.pre-risk index.html`.

Not checked: the page in a browser.
