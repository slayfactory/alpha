# TK-1125 verifier, H-604: what regime December is

`t3/tk1125-december-regime` @ cd8c4a4bb2964ed775a8d868512f4f4d69be57d5, page `kb/task/TK-1125/december-regime.md`, reader `looks/src/december/`.

**Verdict: LAND.** The critic's ten texts are in, the four numbers that carry the page come out the same from my own count, GC and Quality are green on the head, it merges with master 1f63577f7 without a conflict.

Scope vs owner words: «выяснить что  за режим такой в декабре» gets one plain sentence (a crash, one coin, silence) and each of his guesses its own line; no filter, no advice.
Speed first: stored files only, no engine, no lock; the list out of 639 coin files 28 s on one thread, the sticks and trades a few seconds.

## My count against the page

| | mine | page |
|---|---|---|
| trades a week, 1 - 18 December | 102 in 18 days = 39.7 | 39.7 |
| trades a week, other days | 1 119.75 + 220.25 + 84 in 242 days = 41.2 | 41.2 |
| POWERUSDT, 1 - 18 December | 105 of 212 listed sticks, 52.25 of 102 trades, 0.135 R | 105, 52, 0.14 R |
| listed sticks 19 - 25 December, sent, filled | 19, 16, 2 | 19, 16, 2 |
| list a day: October, November, 1 - 18, 19 - 25 December | 97.5 / 64.8 / 48.5 / 48.7 (114 on 1 October, 53 on 25 December) | 97 / 65 / 49 / 49 |

Beside them, the table of pieces: 3 - 6 December 434 / 175 coins, 17.9 %, 89 sticks a week (87 without POWERUSDT), 20 trades, 0.36 R, 36 $; 7 - 18: 126 / 37, 6.8 %, 85 (24), 76, 0.18 R, 68 $; 19 - 25: 110 / 26, 6.4 %, 19 (14), 2, 1.27 R, 13 $. All equal. The median day of guess 1 too (134.5 / 37, 95 / 25, October 103 / 29), and 4 December: 515 of 521 coins.

## The ten texts

1 - 9 are on the page, 10 in the card. The main sentence is «three markets in one month», the old one is named as the first version and why it was wrong. Guesses: half yes / yes from 7 December by money / yes, through the list, as in the critic's record; the verdict of the rule written before stays beside them. The plan above the results was changed in one place only, how 1 - 2 October join the first week; it is the reader's real rule.

## Texts to repair at the next touch (none changes a reading)

1. «From the 19th it went silent»: by sticks yes (5 in the week against 104 in twelve days), but both trades of 19 - 25 December are POWERUSDT's. Without it the week has none.
2. The three pieces leave out 1 - 2 December: 6 trades, 56 listed sticks a week, 0.31 R, an ordinary pair of days.
3. In the guess table the owner's words stand without «…».

## Not recounted

The numbers marked «critic» other than the ones above: the bands by coins and by days, the three big lots, 42 - 44 % by the three coins, turnover ranks of 91 - 92 %, 7 % / 93 %. They come from the critic's Python on srv (`/data/tk1125/december-critic/`), not from the crate. Of the opening lines two lean on them: «not told apart from chance» (the page's own draws, 13 and 15 of 100, say it too) and the coins that got cheaper (the reader's `finestep.tsv` has 52 of 55 left by the price alone). R 0.24 against 0.42 on all other days is equal in my sum.

By reading: the reader refuses bars of closed days (a test holds it), sticks are one row a (coin, side, print) of a grid, no Python in the diff. `kb.py check`: 0 errors.
Own code: `kb/task/TK-1125/december-push-verify/li.rs`.

LAND t3/tk1125-december-regime cd8c4a4bb2964ed775a8d868512f4f4d69be57d5
