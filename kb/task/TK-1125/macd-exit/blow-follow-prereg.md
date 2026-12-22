# TK-1125: the entry WITH the blow, a short stop and the size from the risk - pre-registration (22.12.2026)

Written before the run. No dollar of these cells has been seen by anyone; known are the counts of three gate cells on one grid (`blow-follow-keys.md`). H-486.

**Owner words.** «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «профессиональные скальперы выдерживают огромный риск ревард при просто убожеском винрейте, торгуя с коротким стопом …» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «короче покрути по всякому необязательно заходить прям на сведующей свече где все уже кончилось можно на этой заходить когда откат пошел» · «лонги надо отделить от шортов»

**Thesis.** A blow of 4 % in a second that breaks its own extreme after a bounce is fed by forced orders (stops, liquidations) and goes on further than a short stop costs: few wins, each several times the risk. **Against it:** 71 % of the lots of the gate cell leave by the 1 % stop; the entry against the same blows was the one with 57 – 63 % wins; the fill is a taker's in the worst second of the day. If the mean result in units of risk is not above 0 at the model price, the thesis is out, since the book only takes from it.

## 1. Cells
Entry: `bs=f`, blow `be` % inside 1 s, on the site's coins and hours, one price (`np=1`), taker 50 ms after the trigger, print + 2 ticks, 3.5 bps on both ends. `x bb` = the order goes at the first print beyond the extreme after a bounce of `bb` %, while the 6/52/21 wave lives; `n` = at the blow itself. Stop `ihs` from the fill, always awake. No clock in the exit; the order itself dies when no print of its side comes within 1 s after the flight. Exit: the break of the wave the lot RIDES (`pa=1`): entered in the favourable colour, it leaves at the first weaker bar; entered in the other colour, it waits for the cross as rule P does. `r6` = 6/52/21, `r12` = 12/104/42. `e12` = rule P as it stands (В-354), which waits for a new cross: 74 % of these lots enter inside the wave (against the blow: 8 %), so it leads them by the NEXT wave. `pa=1` is ours; В-354 was said about entries against the move.

| | cell | question |
|---|---|---|
| **MAIN 1** | `be4-x1-s1-r12` (blow 4 %, bounce 1 %, stop 1 %, slow exit) | does the break of the extreme pay the risk |
| **MAIN 2** | `be4-n-s1-r12` | the same at the blow, no waiting |
| delay | MAIN 1 and 2 with `bf=150` and `bf=300` | the owner's robot is slower than 50 ms, by how much is not known |
| map | blow 3 / 4 / 6 / 8 × bounce 0.5 / 1 / 2 / `n` × stop 0.5 / 1 / 1.5 / 2 × `r6`, `r12`, `e12` = 192 | where, if anywhere |

196 cells on bar grids 0 and 500. Days 1 Oct – 18 Dec 2026, LYN out. No other month is opened (В-358). The main cells were taken for the middle of the map and the 1 % stop of В-368's example, not from a result.

## 2. Unit
Risk 5 $ a trade (1 % of his 500 $): size = 5 $ / (stop % + both fees), at most 500 $; one position at a time on the account, first come. **R** = the result / 5 $. The sum of the grids / 2. Band: 3-day blocks, 4 000 draws. Longs and shorts by the ORDER's side, two strategies; the sum is a reference line.

## 3. Gates before a number is read
- (a) the gate cells of the card repeat (1 813 and 1 316 fills on grid 500); `bs` off byte-equal (done, the verifier).
- (b) no fill later than 1 s after the flight; every fill at or after the trigger + flight, at a print of its own taker side or worse; no fill at the trigger's price unless a print stands there: counted on all lots of MAIN 1 and 2, 0 exceptions.
- (c) a stop fills at the first print beyond it + 2 ticks: the mean loss of a stopped lot in % is printed beside the stop. More than 1.5 × the stop → the word «стоп 1 %» is not used, the real loss is.

## 4. Reading, in two steps
**Step 1, model price** (prints + 2 ticks). Known before the run: this price is too good. Against the stored real book the whole entry is 10.5 – 17.6 bps dearer at the blow and 12.0 – 19.1 bps dearer at the break (verifier, 1 543 and 1 219 orders of grid 500), about 0.10 – 0.18 R of a trade with a 1 % stop. So step 1 can only throw out: a side that stands there with less than 0.2 R a trade is not named as a hope. A side of a main cell whose band is not above 0 → «not visible at the model price»; its book is not walked. Both main cells not above 0 on both sides → the direction gets the label «not seen with these entries», the map is printed, and the next step is a new trigger, not a new setting.
**Step 2, real book** on both ends (`book walk --entry taker`): only for the sides that stood in step 1, and for the map's cells whose WIDENED band (sup-t over 192 cells and 2 sides) is above 0. The reading of a cell is step 2 only.
Labels of a side after step 2:
1. band above 0 AND mean win / mean loss ≥ 1 → «проходит его планку 1 к 1», with the ratio, the share of wins and R a trade; ≥ 1.5, ≥ 2 and ≥ 3 are named as such;
2. band above 0 AND ratio < 1 → «в плюсе, но планку 1 к 1 не проходит»; not offered;
3. band across 0 → «not visible»;
4. share of wins ≥ 90 % in any cell with at least 100 trades → named, with МПУ and the ten worst beside it, since a far stop is the usual way to such a share (В-363).
The word «зарабатывает» is not used: the days are seen, though not with this entry.
- **Delay:** a main cell above 0 at 50 ms and across 0 at 150 ms → its sentence says «держится только на 50 мс».
- **Without the best ten trades**: a strategy of rare big wins rests on them by construction, so this line is printed with the count of trades that make half of the plus and by month; it decides nothing, but a cell whose ten best are more than the whole result says so in its first sentence.
- Printed beside: exits by kind; МПУ and МПП; the ten best and ten worst by name (GMT+4); months; best three coins; the longest run of losses in a row and the drawdown in % of 500 $; the same trades at a fixed 500 $; messages a second (taker orders only, no resting limits).

## 5. What the bar can see
No noise of this entry is known. As a scenario: 1 000 trades of 5 $ risk with a spread of 1.5 R a trade and a block factor 1.3 give SE ≈ 310 $, so 2.8 SE ≈ 860 $, or 0.17 R a trade; a side with half of the trades 0.25 R. A smaller edge is «not visible», which is not «absent». The run's own 2.8 SE stands beside each label. His bar «реально охуевше» is far above that.

## 6. Trials
196 cells × 2 sides here. The same days carried thousands of cells of the ladder and of the entry against; none with the move. Two main questions by side, Holm printed beside, decides nothing.

## 7. Drop basis
| rule | whose | cost |
|---|---|---|
| site's coins and armed hours | ours, the engine's | the same blows as the entry against: 1 819 on grid 500 |
| volume cap `fc=100` | ours | 6 of 1 819 |
| one position at a time | his 500 $ | counted in the run |
| wave dead before the break | ours | 438 of 1 819 (`bb=1`) |
| LYN out | his | – |

## 8. Speed
The entry against took 62 s a grid for 48 cells (measured); the book only for what stood in step 1. Rust throughout.
