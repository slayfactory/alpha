# TK-1125 / H-586: best bid and ask by the millisecond at the tip of a stick

**Result: not read yet. Items 1 and 2 are done blind to the outcome; this commit freezes the rule before any outcome is joined.**

Owner: «а почему у нас такие данные?» · «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «проверь еще с ебаным шагом цены монеты».

**Thesis.** At the tip a print 2 % back is often one sale at a hollow book, not a return: if both best quotes came back the stick is over, if only the print did it still flies. False if the share in flight is the same in all thirds of the mark.

Code `looks/src/tipquotes/` (`alpha-look tip-quotes`), driver `tools/p42/tk1125/tip_quotes.sh`, tables `tip-quotes/`, srv `/dev/shm/tk1125-quotes/` (in memory: gone on a reboot). No engine run, no money rule.

## 1. Quotes (measured)

1 Oct, 1 Nov, 1 Dec: Tardis free first-of-month `book_ticker` and `trades` (124 coin-days, none missing). 8 and 9 Dec: our recording (`book*.tsv.zst`). Kept: 60 s each side of each stick of `marks25.tsv`; LYNUSDT out, all other contracts are crypto (exchangeInfo `underlyingType`).

| day | sticks | covered | lost to a silence of the shard > 1 s | no quotes |
|---|---|---|---|---|
| 1 Oct | 213 | 213 | 0 | 0 |
| 1 Nov | 178 | 178 | 0 | 0 |
| 1 Dec | 259 | 259 | 0 | 0 |
| 8 Dec (recording ends 21:52) | 313 | 301 | 10 | 2 |
| 9 Dec (00:11 - 13:37) | 216 | 158 | 28 | 30 |

**Gate: the clocks meet at the quote stamped before the print's ms.** First print of each side in each ms, +-5 s of `t0`, share of 100 at / inside / beyond the best (`tip-quotes/gate.tsv`, all lags -20 ... +20 ms):

| day | quote up to the ms before | quote up to the print's own ms | 2 ms older |
|---|---|---|---|
| 1 Oct | 66 / 17 / 17 | 38 / 52 / 10 | 45 / 27 / 28 |
| 1 Nov | 64 / 18 / 18 | 39 / 50 / 10 | 45 / 28 / 27 |
| 1 Dec | 67 / 17 / 16 | 42 / 49 / 9 | 47 / 26 / 26 |
| 8 Dec | 77 / 11 / 12 | 30 / 61 / 9 | 53 / 23 / 24 |
| 9 Dec | 75 / 12 / 14 | 34 / 57 / 9 | 54 / 23 / 23 |

Read: the book of the print's own ms has already moved (the print looks "inside"), so the brief's clock «quotes with exchange time at or before the send's ms» sees the book **after** the print that sends. A machine cannot know that book at the send; the Tokyo clock and the 4 ms older reading are the honest ones.

## 2. Marks at the send, blind

Moments: the first print back from the running extreme (a) by 2 %, way 5 % and more ("live's", moment 2), (b) by a third of the way, no less than 0.5 % ("third", moment 3). One of each per stick. Full counts, percentiles (fifths = p20 ... p80), correlations: `tip-quotes/blind.md`.

| | live's (2 %) | third of the way |
|---|---|---|
| moments, four days | 303 | 925 |
| moments, 9 Dec | 51 | 150 |
| fine step (< 0.01 %), four days | 145 | 438 |
| `both`: median; borders of its thirds | 0.59; 0.366 / 0.842 | 0.44; 0.244 / 0.666 |
| `both`: rank corr. with the way / with the price step | 0.02 / 0.02 | 0.20 / -0.03 |
| `both`, seen 4 ms older: rank corr. with the clock-0 value | 0.76 | 0.71 |
| `both` by Tokyo's clock (three days): another third | 46 of 204 | 191 of 633 |

- At 190 of the 925 third-of-way moments the middle had not come back at all (`both` = 0 or less): only the print had.
- The mark is not the price step: rank corr. -0.03.
- **The Tokyo clock changes the named mark**: at the third-of-way moments it is the same number in 206 of 633, in another third in 191, rank corr. 0.75, median 0.45 -> 0.40. Reading (2) as the brief asks: only quotes whose `local_timestamp` is at or before the arrival (`trades` file) of the bounce print itself. 8 and 9 Dec have exchange time alone.

**Frozen rule (before any outcome):** skip the send when `both` < **0.244** (clock of the brief). It is the lower third at the third-of-way moments of the four days; the same number is applied to live's moments. One border, no other choice later. The named mark's worst third is the lowest one, named now.

**Prediction (guess):** the lower third flies more than the rest, about 1.1 - 1.3 times, under the bar of 1.4; on the fine step no different.

**Bar (the brief's):** over 53 of 100 of live's orders left out die within 1 s, or the share in flight in the worst third is at least 1.4 times the rest.

## Definitions

- Way = `|extreme - ref|` (`ref` of `marks25.tsv`); `d` = the stick's direction. Eaten side: asks of a rise, bids of a fall.
- `both` (named) = the return of the middle of the best quotes from its own extreme (since `t0` - 1 s) over the return of the print.
- Others: `back` = the eaten best's return over the way; `spread` over the way; `usd` at the eaten best; `last` = its last change went on (+1) or came back (-1); `air` = how far the eaten best went beyond the extreme print, over the way; `mid_back` = the middle's return over the way. Controls: `way`, price step.
- Flight (item 3): our limit at the extreme; the first print beyond it from the send + 4 ms fills it; then a quarter of the way further before a quarter back, inside 60 s of the send. Never beyond = not in flight. "Would fill" = that print within 5 s.
