# TK-1125 / H-572: the open lot and the mark - what was measured

Page: `mark-open-lot.md` (committed before any $). Seen days, 1 Oct - 18 Dec 2026, cell 3404, four grids / 4, $ a grid on 500 $. No verdict. Verifier 25.12: LAND, his seven texts are in (`docs/research/reviews/tk1125-verifier-2026-12-25-mark-open-lot.md`).
Code `looks/src/openlot/`, glue `tools/p42/tk1125/mark_open_lot.sh`; tables `mark-open-lot/` (`rows.tsv`, `diffs.tsv`, `blind.tsv`, `replay.tsv`, `hand.txt`).
Gates: live comes back as stored (948.87 $ book, 1 309.84 $ tape); colour and stop replayed to the stored print on every lot; the run's stored books cover 99 % of every way's exits.

## Fine step, the tape's own-side print (headline)
Live: 1 310 $ (262 %), fall 34.3 $, Sharpe 12.84, won 60.1, plus over minus 1.79, worst -13.57, 406 lots, long / short 622 / 688.

| cell | lots left elsewhere | on losers | on winners | $ | less live [band] | control less live | cell less control [band] | fall (control) | $ at live's fall | won | plus/minus | long / short |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| L1 | 246 | +396 | -849 | 901 | -408 [-630; -208] | -445 | +37 [-100; 186] | 40.8 (48.9) | 757 | 63.5 | 1.53 | 430 / 471 |
| L2 | 295 | +486 | -1 000 | 815 | -495 [-777; -238] | -472 | -23 [-121; 76] | 33.4 (50.3) | 835 | 63.7 | 1.56 | 334 / 481 |
| L3 | 55 | +59 | -167 | 1 201 | -109 [-200; -23] | -494 | +386 [135; 680] | 39.7 (45.5) | 1 036 | 57.2 | 1.95 | 533 / 669 |
| L4 | 77 | +406 | -1 064 | 685 | -624 [-839; -434] | -598 | -27 [-91; 21] | 18.1 (25.1) | 1 299 | 61.3 | 1.66 | 332 / 354 |
| E1 | 74 | 0 | -13 | 1 297 | -13 [-36; 6] | -4 | -9 [-38; 19] | 34.6 (34.2) | 1 285 | 59.9 | 1.80 | 609 / 688 |
| E2 | 260 | +386 | -857 | 853 | -457 [-698; -229] | -358 | -99 [-184; -12] | 36.4 (32.4) | 804 | 70.7 | 1.08 | 322 / 531 |

- Differences are from 1 310 $ (tape); from 949 $ (book): L1 -408, L2 -477, L3 -111, L4 -392, E1 -12, E2 -440.
- "On losers / winners" = the paired change on the lots live closed in minus / plus. L4's two columns are mostly the half size: every lot is halved.
- **L4's -624 is the half size.** Against half of live on the same lots (verifier): tape -4 $ [-37; +31], book +49 [-5; +114]; its control +23 [-22; +72] and +89 [+20; +168]. A lead for the futures' move, not for the mark.
- L3's mark forecast can differ from zero only after a capped row, so it fires on 55 lots and its control on 293: "cell less control" there measures rarity, not the mark.
- Worst lot: -13.57 $ in all but L4 / cL4 (-6.78, half size). MFE / MAE, months and Sharpe of every way: `rows.tsv`. Every cell and control is above zero in each of the three months.
- Without the largest coin / day of the difference: L1 -343 / -362, L2 -422 / -418, L3 -77 / -87, L4 -511 / -576, E1 -7 / -7, E2 -391 / -406.

## Where in the stick the lot was filled (owner: «хотяб верхнюю/нижнюю треть четверть пятую»)

The tip is known only afterwards: the table says where the money goes, not which lot to cut.
Change of R against live, a grid, fine step, R = 5 $; "rest" / "last third" as `rest, third`. Tip A = the furthest price until half of the way back, B = until the whole way; 60 s; start = `marks25.tsv` `ref`. Live lots only (lots the deposit adds under a rule are left out). Live: A last third 313.5 lots +336 R tape / +281 book, rest 92.75 lots -74 / -91; B last third 256 lots +316 / +291, rest 150.25 lots -54 / -101. No lot without a stick.

| cell | A tape: rest, third | A book: rest, third | B tape: rest, third | B book: rest, third |
|---|---|---|---|---|
| L1 | +22, -113 | +25, -116 | +23, -114 | +27, -117 |
| L2 | +34, -137 | +39, -138 | +36, -138 | +43, -142 |
| L3 | +4, -26 | +5, -27 | -1, -21 | -0, -22 |
| L4 | +33, -164 | +42, -127 | +18, -149 | +44, -129 |
| E1 | -0, -2 | -0, -2 | -2, -1 | -2, -1 |
| E2 | +28, -122 | +31, -122 | +32, -127 | +39, -130 |
| cL1 | +29, -125 | +34, -121 | +33, -130 | +42, -129 |
| cL2 | +38, -142 | +43, -138 | +40, -144 | +48, -144 |
| cL3 | +40, -143 | +46, -138 | +41, -145 | +55, -146 |
| cL4 | +34, -160 | +44, -121 | +18, -144 | +50, -127 |
| cE1 | -0, -1 | -0, -2 | -1, +0 | -1, -0 |
| cE2 | +35, -116 | +39, -111 | +45, -125 | +52, -124 |

With tip A every loss cut saves on the rest (L2 +34 R, tape) and costs four to six times that on the last third (-137 R). The futures' control saves about as much or more on the rest. Every contract: `mark-open-lot/third.tsv`.

## The book (where stored), fine step
Live 949 $, fall 52.4. L1 541, L2 472, L3 838, L4 557 (fall 27.3, $ at live's fall 1 071), E1 937, E2 509. Controls: 551, 518, 512, 596, 941, 630. Cell less control: L1 -10, L2 -46, L3 +326, L4 -39, E1 -4, E2 -121.

## Every contract, the tape
Live 1 955 $, fall 111.9. L1 1 335 (fall 78.7), L2 1 153 (76.9), L3 1 776 (88.1), L4 1 008 (65.9), E1 1 967 (116.2), E2 1 170 (100.7).
Controls: 1 309 (69.6), 1 229 (79.7), 1 297 (79.9), 1 104 (58.6), 1 972 (111.3), 1 373 (74.0). E1 less live +12 [-88; 135].
The fall is smaller under the cuts here, and the futures' own move cuts it as much or more, except L2 (76.9 against 79.7).

## Why, as far as it is seen
- A row "against us" after the fill is mostly the mark catching up with the blow we fade. On 260 of the 295 lots L2 leaves, a row of 0.3 % against arrives while the lot is in plus (E2 touches 260).
- By hand: MAGMAUSDT long, filled at 0.48888; the row 2 s later moved -3 % while the price stood 4.6 % in our favour; L1 sold there, the colour sold higher 8.6 s later.
- The cuts do save on losers (+59 to +486 $ a grid) and lose two to three times as much on winners.
- Leaving at the first row known, whatever it says, costs -511 $ [-837; -228], L2 -514 on the same lots: the row's sign adds nothing seen, the price is leaving about 8 s early. A row known a second before its stamp still loses: L1 -177 [-402; +45], L2 -287 [-525; -62] (verifier, after looking).

## Attack
- A later row used by mistake: every send is the row's stamp + 95 ms (or the fill + 4 ms); the forecast reads only rows before it (unit test); hand lots show row then send.
- The row of the fill's second: a row stamped before the fill but known after it counts, on the page's words. L1: 15 of 246 lots a grid, L2: 21 of 295.
- Stop and row in one ms: 0 lots. Which came first: the earlier send; a tie is live's.
- The hand prints come from the same tick store as the run, not from the public zips.

## What 79 new days would show (difference at 80 of 100, model)
L1 301 $, L2 385, L3 127, L4 289, E1 30, E2 334 a grid. A loss like the one seen on L1, L2, L4, E2 would show; E1's -13 would not, L3's -109 would not surely.

## Count
6 cells and 6 controls, two prices, two sets; nothing tuned after the page. Under the page's Drop basis: LYNUSDT 0 lots in this run; fine step leaves 406 of 1 321 lots a grid as the headline; the 406 are the lots live's 500 $ let in; at least 27 of four grids more were refused and come in under the rules (+45 $ a grid of L1, +34 $ of L4); of every contract 179 a grid are refused; lots with no row at the fill 0; colour not replayed 0; no print after a send 0.

## Not checked
An order flight of 20 ms or a row later than 95 ms; other venues' marks; positions with several lots as one; the size of the exit at rows' moments beyond the stored books; L4's half size with the hard stop and no ask at all, as its own run.

## What to try next
1. The row less the futures' own move of that second (what the mark says that the tape does not): the catch-up is what spoiled L1 - L4.
2. The hard stop at two stops with no ask, half size (verifier, after looking, tape): 647 $, fall 25.5, half of live 655 and 16.1: no.
3. L2 only while the lot is in minus (the same): -219 $ [-375; -82], the futures' control -260: no.
