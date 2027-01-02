# TK-1129 verifier: the hands under load (2 January 2027)

**RETURN t3/tk1129-hands-under-load 7251a3d447cc5c398a9eefb7a45c0b133c73fd78.** The position is safe in every run: nothing sold twice, no position of the other side, calm behaviour byte-identical. Returned for two new costs at the worst moment: refused cancels have no cap, and with the network gone the new road closes later than today's.

GC 53257308476 and Quality 53257308413: success on this head. Old = master 079d62097, new = the branch merged into it (clean). Diff read in full: 17 files, 856 lines.

Scope vs owner words: «Больше всего беспокоит очередь на вход и выход конечно» - the branch does the exit's half (refusals, a silent stream, no connection) and measures the entry (`orders-DATE.tsv`); nothing outside his words.
Speed first: a print of a held coin costs 18 - 19 ns against 16 - 19 before (20 m prints each, no difference beyond noise); a refused sale goes again at once instead of after 50 … 800 ms.

## Repairs asked (before the landing)

1. **Cap refused cancels like the closes** (20, then 1 a second). Ten lots under a lasting `-1008`: 1 263 order messages in 10 s (283 before), 6 393 in a minute (1 273 before), of them 5 640 refused cancels; three lots 1 920 a minute. The address has 2 400 weight a minute, a cancel weighs 1 (documentation, not measured): the new build alone can draw a 429 / 418 while lots are open.
2. **Tell the core at once of a REST close that surely did not go** (no connection made, 429, 418), set `desk.born` for an order sent by REST, and give it an age limit in the lane. Today `Got::Failed` tells nothing, so the core waits for its question. Table «Cut» below: 250 - 950 ms later than the old build when REST is gone too, which is the likely shape of a network failure.
3. **Words of the page.** «Stay under 300»: ten lots make 290 closes in 10 s, 293 with the dummies; an eleventh lot, or entries and own stops in the same 10 s, pass it; cancels are not in that count. «Whether our closes are exempt is not known»: the exchange's USDS-M General Info counts LONG + SELL and SHORT + BUY as reducing, and names cancels as exempt too (read through a search, the page itself did not open for me). So `-1008` on our closes should be rare; the live file must show it.

## Offered, not asked

- One connection answers `-1008`, the other is well: 5 634 ms unsold before, 5 556 after. Neither build changes over, since a seat that answers is not suspect. After 3 refusals in a row take the other connection. (The page's «the 4th on goes by the other connection» did not show in my runs of the old build.)
- Lines cut 10 s, REST well: one lot in ten is still flat only after 11 070 ms in both builds. By my reading a cancel sent into the dying line has no reply, and the question has no road without a connection. A cancel is safe to send twice: repeat it by REST.
- The doc comment «50 ms doubled to 1 s» stands over `overload_pause` now; it belongs to `pause`.

## The brief's five questions

**1. Sold twice, or the other side opened?** No. Made exchange in hedge mode (own stops, takes, part fills, lost replies, late or lost stream words, REST carried out with a lost reply), 40 seeds × 29 worlds × 2 lots on each build: sold never passes the position. A sale too many gets `-2022` and nothing else. A new lot on the same coin right after the exit (13 worlds × 40 runs): an old close sold its coins 0 times. World 11 (closed by another) leaves the books holding in both builds alike: my exchange sends no word of that close.

**2. Limits.** Repairs 1 and 3. Orders in 60 s: 653 before, 793 after, of 1 200.

**3. The question after a print through the price.** 400 prints through the price, the stream late by 20 ms … 3 s, five answers (open with nothing, a part, no such order, filled, reply lost): no question while the stream speaks within 100 ms, else one early question an entry. Second entries 0, closes 1, the lot holds 3 of 3 in all runs. A wrong early answer never kills the entry; the whole fill is then learnt at 982 ms as today (1 981 after «no such order», 1 983 before). A right answer: 101 ms against 982.

**4. Hot path.** A few compares a print of a held coin; the lot is as large as before (5 072 bytes); the order rows are copied into 64 places made at the start; prints are counted on the disk thread. By reading, no allocation an event.

**5. Equal when calm.** 800 calm runs (200 seeds × flatten / stop × with / without own stops): every byte sent by both roads identical. Check days through `alpha-bot-replay`: 28.12 68 rows, 14.04 220 rows, files byte-identical.

## Refusals: ms from the exit to position zero (40 seeds, 2 lots)

| world | before: middle / p90 / max | after |
|---|---|---|
| `-1008` 300 ms, all | 386 / 386 / 386 | 376 / 376 / 376 |
| 503 «Service Unavailable» 300 ms | 2 012 / 2 012 / 2 012 | 376 / 376 / 376 |
| `-1008` 2 s, half of the orders | 136 / 794 / 2 784 | 28 / 52 / 468 |
| a stop, overload, late stream | 260 / 1 544 / 1 602 | 52 / 148 / 468 |
| part fills, overload half | 224 / 1 184 / 4 725 | 60 / 148 / 4 140 |
| `-1008` that was carried out | 12 / 70 / 70 | 12 / 12 / 12 |
| `-1008` 5 s, all | 5 634 | 5 556 |
| unknown 503, lost replies | 32 / 3 070 / 10 153 | the same |

## Cut: both order connections gone

| world | before: middle / p90 | after |
|---|---|---|
| 300 ms, REST well | 1 070 / 2 012 | the same (best tenth, 4 seeds: 765 → 16) |
| 3 s, REST well | 3 568 / 4 070 | 3 016 / 4 070 |
| 10 s, REST well | 10 575 / 11 070 | 3 016 / 11 070 |
| 1 s, REST silent, not done | 2 012 / 2 070 | 2 020 / 2 070 |
| 3 s, REST silent, not done | 3 568 / 4 070 | **4 020** / 4 070 |
| 10 s, REST silent, not done | 10 575 / 11 070 | **11 070 / 12 004** |
| 3 s, REST any of these | 3 626 / 4 070 | **4 012** / 4 070 |
| 1 s, REST 1.5 s late | 2 012 / 2 070 | 2 020 / 2 070, one `-2022` a run, nothing oversold |

All ms are made time with a reply some ms after the act; a live road adds its round trip.

## First 10 minutes of the restart

- No new settings line. `orders-DATE.tsv` appears only with the first real order, after the warm-up of some 17 minutes.
- One line an order: `conn` 0 or 1 (2 = REST, only with both connections lost), `prints_10ms` not -1, `code` 0.
- No alarm `Refused` with `-1008`; any `-1008` on a sale or a cancel means the exemption does not hold for us.
- `inside_p50_us` and `inside_p99_us` as before; at most one early question (`q`) an entry.

## Not checked

The real exchange's handling of `-1008` for hedge-mode closes, the weight of a cancel, a cold REST handshake; how often ten lots are open at once. Two of my builds overlapped on srv for a few minutes, against the brief's «one at a time».
