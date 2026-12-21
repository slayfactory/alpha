# TK-1125: MACD exit with two settings (H-465) — pre-registration after the critic's 8 fixes (22.12.2026)

Not coded, not run. Critic: FIX, 8 items, all taken: `docs/research/reviews/tk1125-critic-2026-12-22-macd-two-set-prereg.md`.

**Owner words.** «до середины макди - одни настройки а после середины, именно на трейле другие настройки, чуть пошире чтобы тренд шел медленнее чем первоначальный импуль» · «середина это 0 да. смена цвета» · «выход должжен был быть как только тренд зеленых прервется» (В-354) · «ну вот мы сейчас изучаем ТОЛЬКО макди стратегию с импульсами» (22.12).

## 1. Thesis

The bounce after a wick is fast, the trend after the colour change is slower. One setting fits only one of them: 2 / 39 / 15 reads the bounce, but on the trail its histogram breaks on the first small dip and the exit is too early. A wider second set breaks later and holds more of the trend.
Wrong at this definition if, on the same first entries, the second set read from the middle on is not better than 2 / 39 / 15 alone, or not better than a timer with the same median hold. Known before the run: the slower set used alone (x2.5) gives −0.5 bps a lot against x1 (SE 2.6).

## 2. The rule (new rule Z)

For a long (a short is the mirror):
1. Before the middle: histogram F = the first set, 2 / 39 / 15. Nothing exits here except the stop (and the centre limit in the OrTake mode).
2. The middle = F changes colour into the position's favour (red → green), as the arming of rule P today: an entry already in the favourable colour waits for a new change.
3. After the middle only S is read (F no longer matters). Exit at the end of the first bar after the middle bar where S is lower than its previous bar (a short: higher), whatever the colour of S. With S = F this is rule P bar for bar (unit test: every lot of a hand tape and of one real window).
4. «S starts at once, not when S turns green» is our reading; the other reading (wait for S green) equals the second set used alone on 88 % of lots (stored x2.5), so the «alone» cells show it. No extra closer: a lot without a break lives until the stop or, in the OrTake mode, the centre.
4a. Labels per lot, nothing removed: S's colour at the middle; the entry already in the favourable colour; seconds from the middle to the exit; S made a new high after the exit.
5. All bars closed; both series warm up as today; the decision at the bar's end, the fill after the delay.

## 3. Cells (one host H-J, phases 0 / 250 / 500 / 750 ms, Oct 1 – Dec 18 2026, LYNUSDT out)

Mode «MACD only», bars 0.1 s, first set 2 / 39 / 15, second sets x1.5 = 3 / 58 / 22, x2 = 4 / 78 / 30, x2.5 = 5 / 98 / 38 (the stored neighbour).
A. Paired part, one fill per rung per window: x1 = rule P (1) · rule Z with each second set (3) · each second set alone, rule P (3) · timers of 13, 16, 20, 25, 30 bars from the fill (5; `mk=t`, `mw=100`).
B. Live book with the re-entry rule below: x1 and rule Z with each second set (4).
16 cells × 4 phases. Not run: x3, OrTake (in the stored C4 book P still closes 93 – 97 % of lots), rule T (stored).

C. Secondary, label only, no part in § 4: rule Z with each second set and the other break, S back at zero after the middle (the zero line of rule T instead of one lower bar): 3 cells, part A form. Reason: the stored T x2.5 points up against P x2.5 in all three months (+3.8 bps, SE 2.6), the one lower bar is noise on about 60 % of bars. In all 19 cells.

Common: stop 0.1 % beyond the window extreme with 10 s of grace, 500 $ a limit, every taker exit +100 ms and 2 ticks, fees, fill not above the traded second.
The stop cannot act in the first 10 s, and the stored x1 lots all closed before 10 s: it is expected to be inert. Its exits are counted per cell.

Re-entry. Owner: «да если был новый импульс мы пока такое рассматриваем». Part A: one fill per rung per window (pairing only). Part B: a rung may fill again in the window only on a new impulse. OUR definition: after any exit of the rung's lot, a print at or through the live centre comes first; the rung is armed from the next print. A repeat inside the same impulse is not named by the owner and is not taken until he says so; the number of refused repeats is printed per cell and month, with the stored reference (851 of 1 354 on C2, phase 0). Label beside: 120 s passed since the exit. Check before relying on it: 5 – 10 repeats shown to the owner, passed and refused.

## 4. Reading (labels, no closure)

- Statistic: the difference of net bps of the same first lot (all lots, also those without a middle), mean over the four phases together; band = 5 – 95 % of a day-block bootstrap. Before the middle both arms are the same position, so this IS the change of the captured move after the middle.
- Three comparisons for each second set: Z − x1 · Z − the timer with the nearest median hold (chosen by hold, never by money) · Z − the same set alone.
- Then the live book: return %, marked drawdown %, days without a new high, per month; worst position in % of its margin; liquidations.
- «Supports»: for x1.5 and x2, or x2 and x2.5, the band of Z − x1 and of Z − timer is above 0. «Two settings matter»: also Z − alone above 0. «Against»: the upper end of Z − x1 is below 0 for all three sets. Otherwise «not visible», printed with the smallest visible effect (2.8 × SE of that comparison; about 7 bps on the stored x2.5 pair). Months, phases, the best day and the two best coins are printed beside, they decide nothing.
- In-sample: these days already chose the entry and 2 / 39 / 15. The result picks what the owner looks at on the charts, not a proof. No other month is read (В-358).

## 5. Drop basis (В-350)

| condition | whose | formula | checked | removes |
|---|---|---|---|---|
| LYNUSDT out | his (В-360 spec) | coin | — | one coin |
| one position per rung per window (part A) | ours, for pairing only | first fill by `win_d_ms` | — | repeats: 1 764 of 5 194 lots (x1, phase 0); they stay in part B |
| new-impulse rule (part B) | ours | § 4 of the critic record | not checked on his episodes: label only | see there |
| fill not above the traded second | fact of the tape | cap on the second's traded $ | fill-cap record | count per cell |
| entry waits for a new colour change | ours (В-354) | — | not checked: label only | 0 (23 % labelled) |

## 6. Cost

19 cells × 4 phases; model 36 s + 0.75 s a cell per pass = 50 s, about 3.5 min in all. New code: rule Z with the second set's three keys (`macd.rs`, `run.rs`) and the re-entry value «new impulse» (`engine.rs`, both places that re-arm a rung). Gate: CI, and x1 with Z = rule P byte for byte.
