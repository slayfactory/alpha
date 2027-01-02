# TK-1129 verifier: the hands under load, third reading (2 January 2027)

**LAND t3/tk1129-hands-under-load 634e292c4453003163ee27e3940cd32d3aa2d5e0.** The repairs are in, nothing is sold twice, calm behaviour is byte-identical, and on the made faults the branch leaves sooner than what trades now. What remains is small and named at the end.

GC 53276701756 and Quality 53276701761: success on this head; master 719822cc3 is inside it. My own harness (not the copy in the branch) at the end of the tapes of master and of this head: 33 worlds x 40 seeds x 2 lots and seven more tests, all passed.

Scope vs owner words: «избежать либо частично нивелировать хотяб» - refusals, a silent stream and a cut are each shortened; nothing beyond his words.
Speed first: base corrected: 22 s was at 12 threads. Now two builds 127 s, all runs on both 101 s at 3 threads, `nice -n 15`.

## 1. The budget

- Gone: cancels and questions are never held; entries stop at 240, closes at 290, by orders alone. A cancel the hands cannot send is told to the core (`-1001`), which paces it: 20 a minute, then 1 a second.
- Storm of 22 August with own stops, with and without dummies, and twice as dense: entries rest 1 004 ms at most, lots leave in 12 ms, as on master.
- Ten lots: all refused 300 ms 376 ms (master 386; the head before 10 442). Most messages: 290 orders and 570 in all in 10 s, 1 560 a minute of 2 400 weight.
- `h12_` and `h9_` run in CI (seen in the log of the GC job, both ok). Their bounds are 1.1 s and 12 ms for the storm, 1 s for ten lots. By my numbers of the second reading the old head breaks both (10 entries past 1.1 s; 10 442 ms). I did not build the old head again.

## 2. The deviations

- **Belief clock: the executor is right, my text was wrong.** A REST sale is written within 500 ms and lives 600 ms after that, so it arrives by 1 100 ms at the latest. «Not there» is believed of a question written 1 600 ms after the send or later, plus the clock's error: 500 ms to spare. My «now + age» meant 2 000 ms, and the question after that comes at 3 s.
- **An own stop's cancel in a 429 pause is silent:** the same line is on master. The coins go out beside the stop after 60 ms and the exchange refuses what is over the position. No new risk.
- **`gc.yml`: not weaker.** `faulted.rs` is a module of `tapes.rs` and runs with it; only that name is left out. With `autotests = false` a new file in `bot/hands/tests` that nobody names in `Cargo.toml` is still listed by the step, so cargo stops with «no test target»: loud, not skipped.

## 3. Better than what trades now?

Yes. How often each fault comes live is not counted, so I give the sum and where it would turn. Ms from the exit, weighted by coins (two thirds and the third), branch less master:

| group | change |
|---|---|
| refused 300 ms; bare 503 | -10; -1 641 |
| half refused 2 s; with part fills; a stop with a late stream | -185; -207; -331 |
| refused for 5 s, both connections or one | **+261** |
| cut 100 - 600 ms, REST silent or late | **+111 to +146** |
| cut 300 ms, REST well | -65 |
| cut 1 s, REST silent; well | +40; -136 |
| cut 3 s, REST silent; any; well | -23; -235; -476 |
| cut 10 s, REST silent; well | -202; -3 917 |

Of 33 worlds 15 are better, 8 worse, 10 equal within 9 ms. With equal weights the mean is -208 ms, and without the largest gain (10 s, REST well) still -92 ms. It turns only if total refusals longer than 1.5 s or short cuts with REST silent too are most of what happens.

His two cells:

- **Ten lots refused for 2 s, 3 556 against 2 610 ms: accepted.** Two thirds leave 46 ms sooner, only the last third 946 ms later. The same holds for one lot. By the exchange's text closes are exempt from this refusal (read through a search).
- **A silent 3 s cut, worst 5 012 against 4 070 ms: accepted.** On average it is 3 650 against 3 806.

The cell I like least is another: **a cut under 1 s with REST silent too**, 1 757 against 1 320 - 1 425 ms on average, since a short loss of the network takes REST with it. Small, so it does not stop the landing.

## Left for the next branch

1. Short cut: give a close to REST only when both connections have been gone for about 500 ms. Expected: short cuts as on master, long ones keep their gain less 0.5 s (not tried).
2. Total refusal over 1.5 s: an accepted cancel or sale clears the lot's pace, so the last third goes at once (not tried).
3. From the first reading: after refusals in a row take the other connection (one sick connection: 6 556 ms now, 5 634 on master).

## First 10 minutes

As before, with one correction of my own list: `orders-DATE.tsv` has no time of a cancel, so «no entry resting over 1.1 s» cannot be read from it; take the entry's end from the bot's own rows. Also: an alarm `Refused` with `-1001` on a cancel now means that the hands could not send it (both connections gone).

## Not checked

How often refusals and cuts come live; the two check days through the replay; the exchange's own treatment of hedge-mode closes.
