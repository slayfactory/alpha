# TK-1125 critic: the reading of the two-setting MACD run (H-465, PS-1460) — FIX

Date 22.12.2026. Object: `two-set.md` and its tables in srv `/data/tk1125/two-set/read/` (command @ 7cbee796b), the stored lots of `p0 … p750`, the coordinator's candidate sentence. Protocol: `kb/task/TK-1125/macd-exit/two-set-prereg.md` + `two-set-amendment-1.md`.
All numbers are measured on the same 13 971 first lots (four phases of 1 271 windows, 103 coins, 79 days, Oct 1 – Dec 18 2026), bps a lot after costs, bands 5 – 95 % by a day-block bootstrap. Everything outside the table of the command was **found after the look**. My recount gives the registered numbers again (Z − plain P, Z − timer, T − timer). No engine run, no other month opened.

**Verdict: FIX.** The label «not visible» is right in both blocks. The candidate sentence is partly right: its last clause («the longer hold, not the second setting») is wrong for the wide set alone, and it leaves out the second block.

## Corrected sentence

> Not visible in both blocks. On 6/52/21 a wider second set adds 4.1 … 4.7 bps a lot to plain P, mostly in October and November, and this cannot be told from simply holding as long (+0.65 / −0.49 / −2.42; the check sees about 5 bps). On 2/39/15 it adds nothing (−1.3 … −0.6) and is worse than the same hold. The wide set ALONE is 9 … 14 bps above plain P, and 12/104/42 alone beats its own hold by 4.2 bps [1.5 .. 7.1] (October +7.6, November −0.6, December +5.9; found after the look, best of ten). Rule Z loses to it because on 26 – 44 % of lots it leaves on a dip before the wide set has turned colour. That detail of the rule is ours, not the owner's.

## Item 1. The label

Right as registered, both blocks.

| block | Z − plain P, lower end above 0 | Z − timer, lower end above 0 | Z − plain P, upper end below 0 | label |
|---|---|---|---|---|
| main | 3 of 3 | 0 of 3 | 0 of 3 | not visible |
| second | 0 of 3 | 0 of 3 | 1 of 3 (3/58/22) | not visible |

- «Not visible» here means «cannot be told from the same hold». The check sees 5.4 / 4.6 / 4.7 bps in the main block. It does not say the second set is useless.
- The label hides one visible fact: in the second block all three Z are BELOW their timer (−3.55 / −2.91 / −2.25, all three bands below 0). Amendment item 3 wants the second block beside the main line always; the candidate sentence drops it.

## Item 2. The candidate sentence, clause by clause

**«Adds +4.1 … +4.7 over plain P»: true, uneven.**

| Z − plain P | all | Oct | Nov | Dec |
|---|---|---|---|---|
| 9/78/32 | +4.21 | +6.87 | +2.30 | +2.37 |
| 12/104/42 | +4.73 | +6.91 | +5.12 | −0.07 |
| 15/130/53 | +4.10 | +6.17 | +5.77 | −2.61 |

More lots get worse than better (37 – 47 % against 33 – 39 %, the rest equal): the gain is in the size of the better ones. For 9/78/32, phase 0, the book on the site, shows +8.0 where the other three show +2.3 … +3.4.

**«No more than a timer of the same hold»: true, and not an artefact of the match.** I replaced the median match by the whole distribution of holds:

| arm − its own hold | median match (registered) | whole distribution of holds |
|---|---|---|
| Z 9/78/32 | +0.65 | +0.87 [−1.96 .. 3.70] |
| Z 12/104/42 | −0.49 | −0.67 [−3.31 .. 1.96] |
| Z 15/130/53 | −2.42 | −2.87 [−5.35 .. −0.25] |
| plain P | not in the table: −0.97 | −0.84 [−3.33 .. 1.66] |

November is the weak month for plain P (−5.8), Z (−5.6 … −6.7) and 9/78/32 alone (−5.2) alike. It is a feature of that month's moves, not of the second set.

**«The wide set alone is better by 5 – 9 bps»: true against Z.** Against plain P it is +9.2 [5.1 .. 13.3] / +13.7 [8.7 .. 18.7] / +12.9 [7.4 .. 18.6].

**«So the gain is the longer hold, not the second setting»: true for Z − plain P, false for the wide set alone.**

| alone − Z | total | explained by the longer hold | rest |
|---|---|---|---|
| 9/78/32 | +4.95 | +2.32 | +2.63 [−0.46 .. 5.74] |
| 12/104/42 | +8.92 | +3.92 | +5.00 [1.76 .. 8.11] |
| 15/130/53 | +8.84 | +4.97 | +3.87 [0.61 .. 6.88] |

**Where the gap comes from.** § 2 item 4 lets S act at once, even while S still has the wrong colour («our reading»). Split by S's colour on the bar before the Z exit, which is known at that moment:

| second set | exits with S not yet in favour | alone − Z on them | alone − Z on all others |
|---|---|---|---|
| 9/78/32 | 26 % (3 679) | +18.4 [5.8 .. 30.2] | +0.2 |
| 12/104/42 | 36 % (5 001) | +24.0 [14.0 .. 33.0] | +0.5 |
| 15/130/53 | 44 % (5 985) | +19.9 [10.6 .. 28.4] | +0.6 |

- These exits carry 96 – 98 % of the whole gap, in each of the three months with the same sign.
- The other reading, «the first set gives the middle, then wait until the wide set itself turns, then its break», gives the exit of the set alone on 99.8 – 99.9 % of lots where both signals exist. So that version of his idea is already on disk: cells 4004 – 4006. In it the first set decides almost nothing.
- Only the main block shows this. In the 0.1-s block the same split gives +0.1 … +0.4, nothing.

## Item 3. Timing information

**«T against its hold −9.0»: the sign holds, the size depends on the match.** T's holds are spread wide (7.6 – 16.9 s in the middle half), 40 % are longer than the longest timer (14.3 s). With the whole distribution, cut at 14.3 s, it is −4.9 [−8.9 .. −0.7]. Say «5 to 9 bps worse than its own hold». T is the return to the zero line, not the break: it says nothing about the break rule.

**The count that decides (made, stored lots):** the move AFTER the exit minus the move of lots still open at the same age. Below 0 = the exit knows something.

| exit | next 1.3 – 2 s | next 2.8 – 4 s | months, longer window |
|---|---|---|---|
| plain P 6/52/21 | −2.9 [−8.9 .. 3.0] | −5.9 [−14.3 .. 2.6] | −12.8 / +7.1 / −8.0 |
| Z 12/104/42 | −1.5 [−4.3 .. 1.3] | 0.0 [−4.3 .. 4.3] | +0.2 / −0.2 / −0.9 |
| 9/78/32 alone | −4.5 [−9.0 .. 0.4] | −7.0 [−13.5 .. −0.3] | −10.9 / −1.9 / −5.9 |
| **12/104/42 alone** | **−4.1 [−7.2 .. −0.9]** | **−6.6 [−11.5 .. −1.9]** | −3.1 / −7.8 / −8.4 |
| 15/130/53 alone | +0.1 [−2.8 .. 3.3] | −3.6 [−8.4 .. 1.2] | +1.6 / −5.7 / −6.2 |
| T | −0.2 [−3.4 .. 2.8] | −1.2 [−7.0 .. 4.5] | +3.3 / −5.1 / −7.9 |

- Plain P and Z: no visible timing; the same hold does as well within about 4 – 5 bps. The stored delayed orders agree: 4 s after the P break the price has moved +8.9, against +7.8 for any lot over those ages.
- 12/104/42 alone: yes, some.

**Extra question: does the wide set alone (4005) beat its own hold? Yes, by 4.2 bps, in two of three months.** Paired lots, $ a phase:

| 4005 minus | all | Oct | Nov | Dec |
|---|---|---|---|---|
| 4012 (8.3 s) | +7.5 [3.5 .. 11.5], +1 312 $ | +15.6 | +0.9 | +3.4 |
| 4013 (10.3 s) | +3.4 [0.7 .. 6.2], +586 $ | +5.5 | −1.0 | +6.6 |
| its own hold, 9.9 s (between them) | **+4.2 [1.5 .. 7.1], +738 $** | +7.6 [4.2 .. 11.3] | −0.6 [−5.8 .. 4.7] | +5.9 [0.5 .. 11.1] |

- Holds under the whole distribution (+4.3 [1.8 .. 6.9]), holds of the same day (+3.5 [1.1 .. 5.9]), a straight line through six timers (+4.2), without the two best coins (+3.1), and in all four phases (+2.2 … +7.1).
- Against it: chosen after the look. As one test p = 0.002; as the best of the ten MACD exits of the main block p = 0.02. The neighbours are +3.9 [−0.4 .. 8.1] (x1.5) and −0.5 [−3.1 .. 1.9] (x2.5): a hump around x1.5 – x2. More lots are worse than better (52 against 47 %). These days also chose the entry.
- Of its 4 088 $ a phase about 738 $ is timing; the rest a plain hold would give too. The timer is only the control here (owner: «таймер мне совсем не нравится»).

## Cell on the two axes

- Z over plain P: a plus made by the hold, near false+ as evidence for «the second set».
- 12/104/42 alone over its hold: a lead, near true+, not proven: same days, best of ten.
- «The second setting does not matter»: would be a false− if said. The run tested one reading of it, and the exits of that reading are where the money is lost.

False positive: 12/104/42 alone − plain P: last quarter of the days 14 %, best month (October) 57 %, top-10 lots 5 %, top-10 windows 34 %. Its edge over its own hold: 33 %, 70 %, 8 %, 59 %. Z 12/104/42 − plain P: 13 %, 61 %, 15 %, 66 %.
False negative: 15/130/53 alone makes 3 % less than 12/104/42 alone (3 968 against 4 088 $ a phase), with WR 62.8 against 62.6 % and the worst lot −1 256 against −1 427 bps; it must stay. 9/78/32 alone makes 19 % less, with fewer stops (177 against 525 lots) and a shorter hold (7.6 against 9.9 s).

Drop basis: 6 conditions, 1 checked as detectors, 2 only label. Checked: fill cap. Label: entry waits for a new colour; «no timer match» (3 zero-line cells of each block are not read against a timer). Rejecting: LYNUSDT (his); one fill per rung per window (ours, pairing only, repeats are in part B); new-impulse re-entry (ours, not checked on his episodes: 3 739 of 19 643 lots, shown with and without: 22.8 % free, 22.4 % with it, mean of four phases). Not a filter, but ours and decisive: «S starts at once», § 2 item 4, sets the exit of 26 – 44 % of Z lots.

Scope vs owner words: the run answers «после середины … другие настройки, чуть пошире» in one of two readings. The other one, the wide set waits for its own colour, was named in § 2 item 4 and is on disk, but the candidate sentence does not say that it is a version of his idea. «Слом» as one weaker bar is still open with him.
Speed first: no run. Four stored passes read once (6.5 s), then scripts of 1 – 7 s, `nice 19`; the run itself was 64 – 72 s a pass.

## FIX list

1. Candidate sentence → replace with the corrected sentence above.
2. `read/two-set.md`, Labels → keep as is; beside it say «cannot be told from the same hold, sees ≥ 5 bps».
3. Any line with «T −9.0 against its hold» → «5 to 9 bps worse than its own hold, 40 % of its holds are longer than the longest timer».
4. Verdict entry in the Chronicle → add the split by S's colour and the 4005 result as «found after the look», and to the trial counter: 10 exits against their own hold, 6 splits by colour, 16 after-exit counts (8 exits, two windows).

## Item 4. Development, ranked

No timer is proposed; it stays the control. Costs are a model: 36 s + 0.75 s a cell for one pass.

1. **The wide set alone as a live book** (9/78/32, 12/104/42, 15/130/53, new-impulse re-entry). It has only paired lots now, no return %, drawdown or days without a new high. Reference on disk, mean of four phases over 79 days: plain P 22.4 %, Z 31.5 / 34.2 / 33.1 %, T 36.9 %. Keys exist, no new code; 3 cells × 4 phases, about 2.6 min.
2. **Show him 10 – 15 trades** where Z left before the wide set turned, with the exit of the wide set beside it. It asks both open words at once: does the second set wait for its own colour, and is «слом» one bar or the turn of the hump. Lots are on disk; no run.
3. **A break with weight.** On 55 – 65 % of P-type exits the hump makes a new high later: one weaker bar is too touchy. Exit when S has given back a share of its peak (for example 15 / 30 / 45 %), on the two sets x1.5 and x2. One new key in Rust, its own protocol; 6 cells × 4 phases, about 2.7 min of runs.
4. **A smart synthetic: a MACD that slows down by itself** (my guess, not counted). Bars by traded volume instead of time: in the impulse the volume is high and bars are short; when it fades they become long. One setting then does what he asks of two, «чтобы тренд шел медленнее чем первоначальный импуль». A new bar type in Rust and a protocol; the run costs the same, the code is the main part.
5. **A noise-scaled break** (guess): the histogram's drop counts only when larger than its own usual bar-to-bar change. Close to 3; take it if 3 shows that the size of the drop matters.
6. **Outsiders kept:** the zero line with wide second sets (+6.5 and +8.7 bps over the first set's zero line, December −1.3 and −4.1, no hold control yet); the 0.1-s block, where neither reading helps.

What none of this settles: all of it is on the days that chose the entry. Proof needs days not yet read, and these stay closed until the owner opens them.

1: done. 2: done. 3: done, with the extra question on 4005. 4: done.
