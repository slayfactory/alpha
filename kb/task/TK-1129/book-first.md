# TK-1129, H-667: does the book's best price speak before the trade print?

Owner: «ну в общем ты понял что наш основной враг не маленькие деньги а rtt и очереди с бурями. надо в эту сторону сильно копать» ·
«Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать хотяб».

## Answer (measured)

**Partly: 0 ms in the middle, about 1 ms in one bounce of ten.** At the 5 %, the extreme and the 2 % give-back the first
`bookTicker` and the first print arrive together: both carry the same exchange `T` and `E` (middle difference 0 ms). In a crowd
the middle lead is −0.15 / 0.00 / +0.08 ms, under the 1 ms at which money was to be counted. Not a closure: a second
connection in a storm is not in this tape.

Lead = print's arrival less quote's, ms (above 0 = book first); 10 / 50 / 90 of 100; quote = bid **or** ask has the price.

| moment | calm | crowd (> 294 prints of the coin in 10 ms) | late second (news > 8 ms), 5 only | long · short, middle |
|---|---|---|---|---|
| 5 % (759) | −0.48 / −0.02 / 0.51 (350) | −1.51 / −0.15 / 0.00 (407) | −3.60 / −0.61 / 0.00 | −0.09 · −0.07 |
| extreme (672) | −0.12 / 0.00 / 0.22 (279) | −0.14 / 0.00 / 0.07 (392) | −0.17 / −0.03 / 0.01 | 0.00 · 0.00 |
| 2 % back (672) | −0.54 / −0.01 / 1.64 (347) | −0.10 / 0.08 / 1.05 (324) | 0.43 / 3.06 / 4.36 | 0.01 · 0.00 |

| book first by over, % of moments: 1 / 2 / 4 ms | calm | crowd |
|---|---|---|
| 5 % | 9 / 7 / 5 | 0 / 0 / 0 |
| extreme | 7 / 5 / 4 | 0 / 0 / 0 |
| 2 % back | 14 / 10 / 7 | 11 / 2 / 1 |

- Bid **and** ask at the price is later than the print: middles −3.9 (5 %), −7.2 (extreme), −1.4 ms (back). No use.
- The print is first by over 1 ms at the 5 % in 18 of 100 crowd moments.

## False starts (a quote that spoke before any print heard did; bid or ask)

| signal | sticks with one | not confirmed by a print in 50 ms, % of shows: all · crowd · calm | unconfirmed: quote from the last print, bps 50 / 90 | confirmed: quote from the confirming print, bps 50 / 90 |
|---|---|---|---|---|
| 2 % back (421 shows) | 304 of 672 | 9 · 4 · 17 | 6 / 225 | 0 / 83 |
| 5 % (137 shows) | 115 of 759 | 14 · 0 · 18 | 7 / 14 | 0 / 6 |

In a crowd the unconfirmed give-back shows stand 2 % from the last print (middle 212 bps): the bid left and nothing traded there.

## Money

None counted: the crowd's middle lead is under 1 ms. A gain here would be hearing, not the exchange's queue, so the rate that
applies is news and road (424 $ a year a ms, model), not the crowd's wait (350 $).

## What the tape is, and limits

- Raw Tardis `bookTicker` and `trade` with arrival stamps, their recorder, 2 - 10 November 2026: 2 014 sticks of `marks25`, 159
  coins, 759 reached 5 %, 672 gave back 2 %. Not counted before: `tip-quotes-nine.md` compared exchange stamps only.
- **One connection or two: the tape does not name it** (Tardis' page not read). Arrival keeps the exchange's order across the two
  streams (`E` goes back by over 2 ms in 0.002 % of neighbours), news 2.8 (trade) and 2.7 ms (quote) in the middle. So the lead is
  the order the exchange writes the two, not what a second connection with its own queue would give.
- Their recorder never queued (arrival less `E`: 99 of 100 under 4.7 ms), so the bot's storms (43 ms) are not here.
- Arrival is their program's stamp, not a kernel stamp. The extreme's level is known only afterwards: measured, not a signal.

## The probe a next pass would need (not run)

10 minutes in Tokyo, kernel stamps as `addr-probe`: **5 busy coins, three connections**: `trade` alone, `bookTicker` alone, both on
one. A 5 % stick will hardly fall into 10 minutes, so the lead is taken at every print that moves the best price. Bytes of these
coins in seconds round sticks: a coin 12 (trade) + 27 KB (quote) a second in the middle, 326 + 315 KB at 99 of 100. Each stream
twice on 5 coins: 0.4 MB/s usual, 6.4 MB/s (51 Mbit/s) if all peak at once, under the 70 Mbit/s already reckoned for the
machine (`lines.md` § 2). Ten coins would double it: not on the live machine.

## Files

`book-first/book_first.rs` (the reading; srv, 132 s, 4 threads under nice), `tables.md` (all classes), `moments.tsv` (a row a moment).
