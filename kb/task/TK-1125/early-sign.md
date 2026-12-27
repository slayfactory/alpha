# TK-1125 H-617: a sign that is in time for the first part

Owner: «допустим первый выход там где 0 по гистограмме» · «попробуй потестить разные места» · «лучше макди покрути или еще какие такие идеи индикаторные» · «таймер мне совсем не нравится» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

**Thesis.** A lot that dies comes our way 2.1 - 2.2 % first and turns within half a second; the histogram's zero on 250 ms bars comes after 8 s, so a faster reading of the SAME histogram sees the turn while the price is still ours.

## Plan (written and pushed before any number)

Lots: the live list (cell 3404, fine step, all four grids, no deposit rule for the count), 1.02 - 31.07 and 1.10 - 18.12.2026. A dying lot = its stored exit is the stop; a colour lot = its stored exit is the colour. No clock is a rule anywhere; only MACD and the tape. h = the histogram, MACD 12 / 104 / 42 (bars), the engine's state; grid offsets of cell 1504 (taken modulo the bar on faster bars); h is read from the fill's bar on.

**Signs** (25 rows, and the limit's reference):

| row | what | bars |
|---|---|---|
| turn | the first bar with h weaker against us after h had grown our way at least once | 250 ms; 100, 50, 25 ms with the periods in seconds (12 / 104 / 42 bars of 250 ms rescaled) and with the same periods in bars |
| zero | h crosses zero to our side | the same 7 series (at 250 ms it is the page's Z1) |
| turn, zero on event bars | the same histogram, a bar = every N prints, N = 5, 20, 80, periods 12 / 104 / 42 in bars; no time at all; the fill sits at N/4 x grid inside its bar; warm-up 520 bars | 3 series x 2 |
| give back | the price gives back a third / a half of its best move our way since the fill, standing only after the price was +1 % / +1.5 % ours | the tape, 4 rows |
| reference | the limit at +2.5 % (the take's rule: a taker's print a whole step past it, from fill + 8 ms) | |

**Count first, no $.** Per row, for dying lots and colour lots apart, long and short apart, both ranges: the share that sees the sign while the lot is open (dying: at or before the stop's trigger; colour: before today's exit bar); when (ms after the fill, quartiles); at what price the market order meets the tape (order at the sign's moment + 4 ms, not before fill + 8 ms; % from the entry our way, quartiles) and how often above the fees.

**Reading rule.** A sign passes for a side (long, short) when on BOTH ranges the share of that side's dying lots that see it is at least the share of the same side's dying lots on which the limit at +2.5 % fills. Only passing signs get $.

**$ (only the passing ones).** The first part (a third, a half, two thirds) leaves at the sign, a market order as above, its price walked through the book, never better than our side's last print of that ms (the usual ruler); the rest on the colour. Against: no part, and the limit part of the exit split (long half at 1.5 R, short two thirds at 2.5 %). $ / fall / won / ratio of the mean plus to the mean minus / worst / months; long and short apart; the live list and the set. Bands by 3-day blocks; what is left without the three best coins; the number of rows read.

## Added after the count, before any $

- A control row, **at once**: no sign, the market order leaves at the fill (it stands at fill + 8 ms). A sign that fires in the fill's first milliseconds is worth only what it adds over this row.
- The passing signs (by the rule above, both sides give the same list): turn on 100, 50 and 25 ms bars (both kinds of periods), zero on 50 and 25 ms bars with the periods in bars, turn and zero on 5 / 20 / 80 prints, the four give-back rows: 18.

## Results

## State (27.12, context 270k)

A (the critic's 9 texts) is done (`exit-split.md`). B: the count is in `early-sign/count-{feb,seen}.tsv`. Next: the $ of the passing signs - srv `/data/tk1125/early-sign/usd.sh feb|seen <out>` (`tools/p42/tk1125/early-sign/usd.sh`), then the set `py/set.py py /dev/shm/tk1125-early fj|od` (pieces `early-pieces.tsv` as `fj.tsv` / `od.tsv`; the dumps of `saw.sh` are in /dev/shm/tk1125-early/{new,seen}); then Results here, CI on the head.
