# TK-1125 verifier: the live page at the 6 ms road - LAND with texts

Branch `t3/tk1125-site-6ms` @ 3af95c981e43d93330956d68acc637fbbb921fa1. GC and Quality: success on that SHA, read by me. No engine run. August - September are described only; nothing is chosen on them.

**Before landing:** `kb/task/TK-1125.md` conflicts with `origin/master` b38ed05e8 (`git merge-tree`; that file alone), and `tools/land.sh` refuses a text conflict. Merge master in, put the texts below into the same commit. The new head needs a look at the card only.

Scope vs owner words: «Да под реальнуб задержку» -> versions 1 - 4 count at 6 ms, one hint on the page, nothing else changed; «глянь цифры … надо доебаться» -> the fall is opened lot by lot below.
Speed first: stored lots and the page's feed; my own Rust programs (srv `/tmp/vf6`: `vf.rs` the counter, `tape.rs` lots against ticks, `boot.rs` redraws), about 1 s a count, 18 s for all 2 450 lots against the tape.

## 1. The lots: hold

- Cells 2506 / 9106 of all four ranges carry `bf=6` and `ml=6` in both key strings and `bx=4`.
- My own comparison of rows, 4 ms cells against the live site's old lots, live order | near limit: February - July 3 234 | 3 502, August - September 1 395 | 1 555, October - November 885 | 920, December 575 | 603: 0 different.
- 6 ms version 4 = stored 3506: 3 382 and 1 424 lots, 0 different in pass 1; the final list moves 1 lot of February - July, as the card says.
- **No leg left at 4 ms.** No stop leaves earlier than the fill + 12 ms. The earliest print of the third is the fill + 12 ms (at 4 ms: + 8). Signal exits begin 6 ms after the bar. The limit at the stop and its late sale are read at 6 and 112 ms.
- `ml=4` in the walk's `--signal` (`site-6ms/srv.sh`) only sets the mark «the signal came first» (11 lots of version 4); it moves no price.
- 22 | 28 | 13 stops leave less than 6 ms after the walk's own trigger print. The same happens at 4 ms (25 of 1 625): the print is found after the news, the order counts from the news.

## 2. The numbers: hold

The live feed over HTTP is byte-equal to the counted one, all four books; so is the page file to the branch's. My counter, written from the rules ($ / largest fall / risk-reward):

| row | page | mine |
|---|---|---|
| version 4, opening view | 8 954 / 612 / 1.33 | 8 953.82 / 611.75 / 1.331 (2 531 trades) |
| fixed 500 $, share 10 % | 4 267 / 164 / 1.55 | 4 267.25 / 164.49 / 1.552 |
| fixed 500 $, share 100 % | 5 782 / 60 / 1.83 | 5 782.19 / 60.33 / 1.831 |
| March, December, opening view | 238 / 42 / 1.43, 35 / 74 / 1.15 | equal |
| versions 1, 2, 3, opening view | 3 045 / 970 / 1.27, 4 819 / 817 / 1.28, 6 919 / 940 / 1.18 | equal |
| versions 1, 2, 3, fixed 500 $ | 1 923 / 215 / 1.39, 2 564 / 205 / 1.40, 3 720 / 250 / 1.33 | equal |

Every one of the 2 450 lots (fixed, 10 %) has a print at or past its limit in its own ms, and its $ past our price in 100 ms equals my count from the page's ticks.

## 3. The fall of 26 August - 13 September (fixed 500 $, share 10 %, 164.5 $ = 33 %)

**127 lots, 54 coins: 47 won +216.8 $, 80 lost -381.3 $. Won 37 % against 57 % over the whole run. It is the market, with one price that is our guess; no broken book.**

| the same days, $ | share 100 % | share 10 % |
|---|---|---|
| 4 ms | +163.8 | -26.4 |
| 6 ms | -2.4 | -164.5 |

**One lot is a third of it: `ROBOUSDT`, long, 4 September 12:30:11 UTC, -57.5 $** (-151 $ in the opening view).
- Bought at 0.01088, stop 1.3 % away. The bids went in 20 ms. After the limit's wait 10.8 $ stood within 10 % of the best price, against our 380 $.
- The page sells it at 0.00924 = 12 % under the best bid, our rule for an empty book. The tape printed 0.01048 - 0.0105 in that ms, for 11 $ in all, so the empty book is real. The lowest print of the file is 0.00977.
- At that print the lot loses 14.2 $, and the fall is 121 $ (opening view 498 $). Without the lot: 104 $ (461 $). The truth lies between. The lot is the same at 4 ms, where it ends the 85 $ fall; without it 4 ms reads 61 $.
- It is the only one of the 237 late sales of the run that goes past the stored book.

**The share rule, -162 $ (100 % -> 10 % at 6 ms). Its own cutting of won lots is about a third of that:**
- -104.8 $: other lots found room in the deposit. At 100 % the earlier orders of the same second are larger and `ROBOUSDT` is refused for want of deposit. 12 lots only at 10 %: -91.8 $; 2 only at 100 %: +13.0 $. So the 60 $ at share 100 % rests on a refusal, not on a better rule.
- -57.4 $: the same 115 lots. The 45 won keep 69 % of their size (298 -> 215 $), the 70 lost keep 93 % (-313 -> -287 $). Over the whole run: 86 % and 94 %.
- The entry's share does all of it: with 10 % on the entry alone the fall is 157 $; on the exits alone 63 $.

**The 6 ms road, -138 $ (4 -> 6 ms at 10 %):**
- -85.5 $: 16 lots are no longer filled, all 16 had won. Over the whole run 197 are gone, 162 of them won.
- -56.4 $: 126 lots filled at both roads (`龙虾USDT`, `LSKUSDT`, `SOPHUSDT`, `BULLAUSDT` turn from a small plus to a stop).
- +3.9 $: 1 new lot.

**Coins, sides, exits:** `ROBOUSDT` -57.5, `龙虾USDT` -34.6 (13 lots), `BULLAUSDT` -27.6 (21), `AKEUSDT` -12.6 (11), `4USDT` -11.4 (3). Long -97.5 (81 lots; -40 without `ROBOUSDT`), short -67.0 (46).

| how the rest left | lots | $ |
|---|---|---|
| signal | 43 | +200.7 |
| limit at the stop, whole | 33 | -134.6 |
| limit in part, then market | 6 | -33.4 |
| market after the limit's wait | 12 | -140.1 |
| stop with no limit of ours | 33 | -57.1 |

No lot of the window lacks a book. Beside `ROBOUSDT` only `LABUSDT` is charged over 1.2 $ below the prints near its exit (4.0 $).

**Luck or a stretch:** the same lots with the days drawn again (20 000 draws) fall 164 $ or more in 0.3 % of draws by single days, 1.0 % by 3 days, 5.7 % by weeks. The losses come together. Won share by month: May 71 %, September, October and December 49 %.

**With the launch brake (half from 4 %, a quarter from 7 %):**

| row at 6 ms | without: $ / fall / risk-reward | with |
|---|---|---|
| fixed 500 $, share 10 % | 4 267 / 164 / 1.55 | **3 794 / 60 / 1.64** |
| fixed 500 $, share 100 % | 5 782 / 60 / 1.83 | 5 217 / 39 / 1.89 |
| opening view | 8 954 / 612 / 1.33 | 8 594 / 473 / 1.36 |

- Best working row for his «13% просадка мне не нравится»: fixed 500 $ with the brake, 12.0 % at share 10 %, 7.9 % at share 100 %.
- Caveat: at share 10 % the braked path passes the launch page's switch-off line of 8.6 % in the second of `ROBOUSDT` (that lot at half: -28.7 $). At share 100 % it never does. The line was counted on the engine's own fills, not under the 10 % rule.
- In the opening view the brake reads losses against the grown deposit, so `ROBOUSDT` goes at full size and the brake helps little.

**What to try, on the open days only:** (a) count the switch-off line under the 10 % rule; (b) the limit at the stop waits 100 ms, and buyers were back over this stop 200 ms after the fill: a longer wait as a row for all lots; (c) a cap on orders sent in one second (two moments, 4 September 12:30 and 9 September 22:08, hold 24 of the 127 lots).

## 4. `BABYUSDT`: the card names the wrong place

- `looks/src/fastturn/load.rs:448` does not ask for the exact millisecond: it takes 1.5 s either side. At 6 ms the row is out too (`broken_out 1` in `count.log`).
- The fault is in the charge pool: `src/wickentry/book/recheck.rs`, `price()`. It takes every walked lot of cell 1504 and has no filter. At 4 ms that lot leaves 5 ms after its fill, at 0.03625. At 6 ms it leaves after 11 ms, at the broken 0.9298, which is 669 000 bps in the worst quarter.
- **Another lot in the trap: none.** Of all walked rows of the four ranges at 6 ms one is priced over twice or under half its own print, this one. The next largest of the pool, `SOONUSDT` 17 April (0.30 against 0.208), is on the tape.
- **The one-line repair**, in the loop of `price()` that fills `gaps`:

```rust
if let Some(w) = r.walked.filter(|_| r.real_px.is_none_or(|x| { let print = r.lot.p_in * (1.0 + f64::from(r.lot.sd) * r.model * 1e-4); (0.5..2.0).contains(&(x / print)) })) {
```

- It needs no name and no time, at 6 ms it drops what the script drops, and at 4 ms (ratio 1.27) nothing moves. Not compiled by me. The critic of 28.12 found the same line («twice the print»).

## 5. Gzipped tick files: hold

- 376 of 376 listed names have their `.gz`, all pass `gzip -t`.
- Eight samples through the server, two of them from the PC: 200 and whole. Six were compared with the file on disk: five the same, the sixth is served from its newer plain copy.
- 40 of the 376 stand twice: the publish wrote a new plain file beside the `.gz` (69 MB; 632 MB free on `/`). The server gives the plain one. In 33 the ticks are identical; in the other 7 the stored text differs, and in the 2 of them I opened prints, times, prices and coins are equal (only the number of decimals kept differs). The 40 plain ones can be gzipped over.

## 6. The way back: holds

The tar has `index.html` (equal to the branch's base), `sitecount.wasm` (7b6c25c6...), and the four books with feed, index and trade files (2 271, 2 455, 3 258, 3 023 entries). The feeds are byte-equal to the 4 ms count; my counter reads 13 894.03 / 343.39 / 1.442 from the tar's version 4. Not unpacked over the live page.

## Texts (none blocks; exact words)

1. `site-sets.md`, deviation (2): «`BABYUSDT`'s broken-book lot is out of the rows at 6 ms too (`fastturn/load.rs` takes 1.5 s either side). It poisoned the charge pool, which `price()` in `src/wickentry/book/recheck.rs` builds without a filter: at 6 ms cell 1504 leaves 11 ms after the fill, at the broken 0.9298 (at 4 ms after 5 ms, at 0.03625); fall 257 $ against 60 at share 100 %. Its row is dropped from the walk (`site-6ms/srv.sh`); the Rust is not changed.»
2. `TK-1125.md`, Next: «open: 6 ms against 7 ms (В-396), the charge pool's missing filter (`src/wickentry/book/recheck.rs`, `price()`)» for «the exact-millisecond BABYUSDT filter in `fastturn/load.rs`».
3. `site-6ms/srv.sh`, the comment over the `awk` in `walk`: «the charge pool (cell 1504) has no filter for it, and at 6 ms it leaves at the broken price».
4. `site-sets.md`, deviation (3): «Crossed sends the last pass did not know: February - July 6, August - September 4, October - 18 December 2, December 0.»
5. `site-sets.md`, after «its largest fall is 26.08 - 14.09»: «; `ROBOUSDT` of 4 September is 151 $ of it, sold into an empty book at 12 % under the best bid (our rule); at the print of that ms the fall is 498 $.»
6. `site-sets.md`, «Disk»: «40 of the 376 have a newer plain copy beside the `.gz` (69 MB).»

## Not checked

The 12 crossed sends of text 4 by an engine pass; versions 1 - 3's fall lot by lot; the clicks (the executor's 27 / 0 and 160 / 0 were not repeated); 7 ms (В-396); `/tmp/vf6` is not kept.
