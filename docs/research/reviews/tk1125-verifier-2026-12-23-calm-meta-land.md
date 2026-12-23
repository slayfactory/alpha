# TK-1125 verifier: calm-before with meta (PS-1509, H-504; PS-1498 ff., H-492), re-check, 23.12.2026

Object: `t3/tk1125-calm-before` @ 78de8a67595550fb91ba2eb0c2a02858e5f2ff4a. Inside: `t3/tk1125-meta` 75c0a9eb6, `t3/tk1125-site-step` 1befb76fe, `t3/tk1125-recheck-map` 28d5ca319, master 2397ad20d. Seen days, 1 Oct - 18 Dec 2026.
**Verdict: LAND, for both notes.** Every point of the two RETURNs that touches a number or a word is repaired and equal to my own count. On the overshoot this branch is right; the record of meta was not. Three lines of text are owed (§ 5).
Scope vs owner words: «а че ты концепции лопеса де прадо и прочих ивент дривенов не разбираешь?» - the second model is read by its rule and stays out of the engine; «про волатильность монет понял. ты тестил другие рычаги тут?» - one lever, the ten minutes before the blow, one test, no new run.
Speed first: no engine run; 2 447 events from raw prints in under 2 min on 3 threads, the three cells from stored lots in under 2 min side by side.
## 1. calm-before: the points of my RETURN @ 4281c2784
| point | now | my count |
|---|---|---|
| one 500 $ deposit in the money rows (`calm/read.rs`, `taken`) | all / under / over 984 / 875 / 117 $, drawdown 52 / 37 / 75, 27 lots refused | 984.4 / 874.6 / 116.9, 52.4 / 36.8 / 74.8, 27 |
| step of the day before as the main row | +0.42 R, p 0.006; no copy +0.47, p 0.017 | +0.4228, p 0.006 - 0.008; +0.4716, p 0.019 - 0.022 |
| «firm on rises only» | gone; «by side nothing can be said» | rises over the border -44 $ on 70, falls +188 $ on 63: equal |
| the two shares in the sentence of the word | in the note's first sentence and in card item 18 | read |
| neighbour delays | 2 ms +0.30, p 0.041; 8 ms +0.24, p 0.059; 1 501 and 562 $ | +0.304, p 0.045; +0.241, p 0.061; 1 501 and 562 $ |

- Profit factor, share won, months and the coarse step (788 trades, 358 $) are equal too. Drawdowns of the 8 ms cell differ by up to 1.4 $: the branch adds up by blow in order of the sends, I by exit.
- PS-1509 names the day's own step; the note says so and shows it beside (+0.43, p 0.0057, the same word). «No gain at an equal drawdown is shown» fits: 1 189 against 939 by one step, 1 197 against 1 215 by the other.
- `taken` has a real test: three lots of one millisecond, the return of the money at the exit, a second grid. The five tables in git equal those on srv.
## 2. The overshoot: which count is right
Own decoder, raw prints, all 2 447 events, three starts:

| start of the count | rises: mean, changed | falls: mean, changed |
|---|---|---|
| first print of the millisecond of the send (the old row) | 0.553 | 0.802 |
| **first print 2 % off the extreme AFTER the extreme (the branch)** | **0.721, 450** | **0.818, 250** |
| first print 2 % off the extreme in that millisecond, the extreme printed or not | 0.713, 291 | 0.802, 0 |

- **The branch is right (0.721 with 451, 0.819 with 251; one event a side apart, not traced).** The record of meta (0.71, 291, no fall) is the third row to the digit: its start took prints that stand 2 % off an extreme not yet printed. A bounce cannot come before its extreme.
- It matters where the extreme falls into the millisecond of the send: 475 rises and 649 falls. On falls the wrong start does not end the count, it takes a price from before the extreme for the furthest point: 138 of 250 were too low, 112 too high. So «it cannot happen on falls» was wrong.
- By size, rises 0.507 / 0.747 / 1.417, falls 0.567 / 0.833 / 2.004: equal. Against the bars: rises 0.72 to 0.75, falls 0.82 to 0.82. «No word on the market from this row» stands.
## 3. meta: the other points
Edits 7 and 8 carry the new figures and say the critic read the old row. «No better than chance» is now «an edge of its own is not shown (+496 $ against +358 $ by chance, p 0.14)». Months of the plain rule: 606 / 467 / **-87 $** on 491 / 321 / 225 events, by side and beside the other steps: equal to my count. `step` is named. The new test holds a print at the extreme in the millisecond of the send; none holds the case of a fall.
## 4. Merges and CI
Of eight merges compared seven equal git's automatic merge. In the eighth (78de8a675) only the card had a conflict; both sides are kept, nothing else changed. Merged with master 2397ad20d the tree is the tree of this head, so CI compiled what master will be. **GC 51224259873 (ubuntu, windows, one worker) and Quality 51224260071: success on exactly this SHA.**
## 5. Owed, no reason to hold the landing
1. Card item 15 (all contracts) is still the old one: 1 363 $, 433, «eight edits are under repair»; the paragraph above it has the landed 1 360 and 436.
2. `meta-label.md`, overshoot: «the verifier counted 0.71 and no fall changing» gets its reason (§ 2); «ended the count early» holds for rises only.
3. H-492 in the Chronicle has no verdict and the next step of before the run.
Not checked: MAE, MFE, Sharpe, weeks; the bars of the overshoot; site-step and recheck-map (own records, LAND).
LAND t3/tk1125-calm-before 78de8a67595550fb91ba2eb0c2a02858e5f2ff4a
