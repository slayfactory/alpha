# TK-1125 H-564: the pierced order

## The critic's episodes again (open half, 38 contracts, 4 ms)

| D % | episodes | with a print within 1 s | without | print fills (deep not silent) | coins / coin-days of those without | the critic's |
|---|---|---|---|---|---|---|
| 1 | 269 | 61 | 208 | 232 | 30 / 116 | 269 / 61 / 208, 232 fills |
| 0.5 | 1604 | 583 | 1021 | 1970 | 36 / 353 | 1 604 / 583 / 1 021, 1 970 fills |

- Good fills at D 1 % (500 $+, not gone half of D): 114 (the critic's 114); gone half of D and more: 25 (his 25).
- Books asked: 208 episodes at D 1 %, 300 drawn at D 0.5 % (seed 1); mean depth past our price at the first cross: -0.154 % and -0.134 %.
- At D 1 %: an earlier move was already on its way (arrives in under 4 ms) in 140; the fair passed our price before it was 0.1 % through in 29.
- Books: 360 coin-hour files of 35 contracts, 0 absent at the vendor, 1093 MB held in `/dev/shm/tk1125-usdc-books`.

## The books, blind (no quote is compared with our price)

- Coin-hours asked 359, held 359, absent at the vendor 0.
- First snapshot, ms after the hour's start: median -220, worst -123; hours without one: 0.
- Between two book messages, ms: 1st percentile 3, 10th 15, median 38, 90th 149, 99th 593; chain breaks: 0.
- D 1 %: 208 episodes; no book in the 1 s before: 15 (0 of them with no hour at the vendor); age of the book at the pass, ms: median 26, 90th 129.
- D 0.5 %: 300 episodes; no book in the 1 s before: 14 (0 of them with no hour at the vendor); age of the book at the pass, ms: median 28, 90th 137.
