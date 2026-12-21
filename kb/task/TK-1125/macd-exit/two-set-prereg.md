# TK-1125: MACD exit with two settings (H-465) — pre-registration DRAFT for the critic (22.12.2026)

Not registered, not coded, not run. Coordinator's draft.

**Owner words.** «до середины макди - одни настройки а после середины, именно на трейле другие настройки, чуть пошире чтобы тренд шел медленнее чем первоначальный импуль» · «середина это 0 да. смена цвета» · «выход должжен был быть как только тренд зеленых прервется» (В-354) · «ну вот мы сейчас изучаем ТОЛЬКО макди стратегию с импульсами» (22.12).

## 1. Thesis

The bounce after a wick is fast, the trend after the colour change is slower. One setting fits only one of them: 2 / 39 / 15 reads the bounce, but on the trail its histogram breaks on the first small dip and the exit is too early. A wider second set breaks later and holds more of the trend.
Wrong if: on the same entries the wider second set does not raise the captured part of the move after the colour change, or gives it back in the exit price.

## 2. The rule (new rule Z)

For a long (a short is the mirror):
1. Before the middle: histogram F = the first set, 2 / 39 / 15. Nothing exits here except the stop (and the centre limit in the OrTake mode).
2. The middle = F changes colour into the position's favour (red → green), as the arming of rule P today: an entry already in the favourable colour waits for a new change.
3. After the middle: histogram S = the second set. Exit at the end of the first bar where S is favourable and lower than its previous bar (the break of the trend, В-354).
4. S may still be red at the middle, being slower. Main variant: wait until S is green too, then rule 3. **Open point for the critic:** what closes a lot whose S never turns green (proposal: F back to the opposite colour closes it, so the lot is never left without a signal).
5. All bars closed; both series warm up as today; the decision at the bar's end, the fill after the delay.

## 3. Cells (one host H-J, phases 0 / 250 / 500 / 750 ms, Oct 1 – Dec 18 2026, LYNUSDT out)

- Bars 0.1 s. First set 2 / 39 / 15 in every cell.
- Second set: x1 = 2 / 39 / 15 (control: must be rule P to the byte), x1.5 = 3 / 58 / 22, x2 = 4 / 78 / 30, x3 = 6 / 117 / 45.
- Mode: MACD only; MACD or the centre limit.
- 4 x 2 = 8 cells. References beside them: rule T and rule P with 2 / 39 / 15 in both modes (P = the x1 control), and each second set used ALONE from the entry (rule P with x1.5 / x2 / x3): it answers whether TWO settings matter or only a slower one.
- Common: stop 0.1 % beyond the window extreme with 10 s of grace, 500 $ a limit, re-entry OFF, every taker exit +100 ms and 2 ticks, fees, fill not above the traded second.

## 4. Reading (labels, no closure)

- Main, on the SAME entries (paired, first position of a rung): the change of the captured move after the middle, in bps of the entry price, x1.5 / x2 / x3 against x1, by month and by phase; the median hold; the share of lots where S never turned green.
- Then the live book: return %, marked drawdown %, days without a new high, per month; worst position in % of its margin; liquidations.
- «Supports»: the paired change is above 0 in all 3 months and in at least 3 of 4 phases for two NEIGHBOURING second sets, and also against the same set used alone. «Against»: at or below 0 in all 3 months for all sets. Otherwise «mixed».
- In-sample: these days already chose the entry and 2 / 39 / 15. The result picks what the owner looks at on the charts, not a proof. No other month is read (В-358).

## 5. Cost

About 18 cells x 4 phases; a stored 57-cell pass took 93 – 96 s, so under 7 min in all (model). New code: one rule in `src/wickentry/macd.rs` plus the second set's keys in `run.rs`.
