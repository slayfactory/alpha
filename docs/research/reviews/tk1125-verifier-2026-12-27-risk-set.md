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
