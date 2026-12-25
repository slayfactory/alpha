# TK-1127 verifier: which data can still be had (`t3/tk1127-data-sources`)

Object: 3c0e46d8a0ef602d5fa82ce6e5de7bbaccf052e6, 2 files, documents only, base = master 175ae68fb. 25.12.2026.
**Verdict: RETURN, texts only.** The probes hold. Three things do not: the $700 plan does not hold the index's parts, the owner's words on Sofia are taken for recording, and nothing says that Bybit's liquidations may not be traded on.
Scope vs owner words: «выяснить какие данные еще можно собрать чтобы построить на них гипотезы» - met: a list, a hypothesis each, nothing recorded. «собирать можно в софии» was said on 23.12 about slow builds (`В-374`), not about data.
Speed first: 11 small requests and two looks at the machines; no key printed, nothing kept.

## 1. Five claims (my own requests)
| claim | seen | word |
|---|---|---|
| Alpha serves 1 October, ms stamps | MYX 25 trades in the hour (2 629 bytes, as the note), AKE 128; AKE 14 November too | holds. An answer stops at 1 000 trades: in that November hour it covered 582 s, so busy hours need paging |
| Tardis, index parts of 1 October, no key | AKE, five parts with weights and prices; 2 October without a key: refused, 401 | holds |
| the vendor's key covers Bybit's liquidations of October | AKE 1.10 12 h 2 rows, BTWUSDT 26.10 19 h 6 rows; trade, event and receive times | holds |
| marks, index rows, spot tapes only in `/dev/shm` | 1.5 + 0.4 + 1.6 GB there; no such file under `/data/tk1125` two levels down | holds |
| free space | srv 11 GB (98 %), Sofia 9.9 GB, under the 12 GB guard | holds |

New from the same probes: open interest of Tardis (not probed by the note) answers for 1 October, a row every 6 s, each **4 - 9 s old when it arrives** (10 rows). The index-part row was **35 s old** when it arrived (one row).

## 2. Prices and dates, pages read today
- Hold: first day of each month free, without a key; monthly plans reach 4 months back, so 1 October falls out about 1.02.2027; Solo $700 (perpetuals), $1 200 (all exchanges); open interest every 6 s from 12.05.2020; index parts from 23.04.2026; insurance fund from 17.03.2026; `!contractInfo` from 24.07.2023, with bracket changes; the vendor's liquidations, Bybit June 2025, Bitget February 2026.
- **False: «the same plan» for the index's parts.** Solo gives CSV files only; the raw replay needs Professional, $1 000 a month. Index parts, `!contractInfo` and the insurance fund are marked «Raw only». Open interest is in the CSV files.
- **Missed: a free trial.** Days 1 - 10 of the calendar month before, all exchanges, raw replay included, no payment details, once per account. Begun in December: 1 - 10 November; in January: 1 - 10 December. It needs an account, so his word.
- MEXC and KuCoin spot are in the Spot plan too, $900 against $1 200.
- Not read: Binance's Alpha page (it answered me with an empty 202; not gone round).

## 3. The hypotheses
- **A** known at t. The bank has it as H-558 (in work); the note names only H-535 and H-555.
- **B** «the coin's own 99th second» must come from days before t, or it looks ahead. **`В-373` is not named anywhere in the note**: orders between exchanges only with OKX. Here the order is on Binance and Bybit is only a sign, but the feeds' lateness is not known, so it explains and does not trade.
- **C** known at t by the receive time, as written. But with rows 4 - 9 s old, every 6 s, what closed inside the stick is seen some 4 - 15 s after it.
- **D** the weight is usable; «no part is held» is not known at t from a row a minute, 35 s old.
- **E, bounds, I** in order. None of the six is answered in the bank: H-309 / H-310 are Binance's own liquidations on breakouts, and `open-interest.md` read 5-minute rows.

## 4. Form
`kb.py check` 0 errors. English, one idea a line, labels M / D / G used. CI was running on the head; no code.

## Texts
**Stop the landing**
1. Row D, price: «raw replay only: Professional, $1 000 a month; free on the 1st of a month; about 0.6 KB a coin-minute (M)». Row F: «the same Professional plan». Row H: the same.
2. «Result first», third point, and § 5 point 3: «Tardis fine open interest (Solo, $700) and index parts (Professional, $1 000): first the three free days, then the free trial (days 1 - 10 of the month before, once, needs an account: the owner's word), and only then a paid month». Card, point 3: the same sums.
3. Head and § 3: strike «собирать можно в софии»; column «Sofia» becomes «where»: «srv or a new machine; not Sofia (`В-153`, `В-374`: no collectors and no exchange probes there)». The last sentence of § 3 on Sofia's room goes.
4. Row B of § 4, last cell, and § 6: «`В-373`: between exchanges only OKX, orders 60 ms late. Bybit's liquidations may explain a stick, they are no signal to trade on.» And «above the coin's own 99th second of the days before».

**Do not stop it**
5. Row A, bank: «H-558 (in work); H-535 read the index as a whole; H-555 lacked spot tapes». § 6: «an answer holds 1 000 trades at most: busy hours are read in pages».
6. Row C: «a row is 4 - 9 s old when it arrives (10 rows, 1.10): it tells what was closed before the stick, not inside it». Take open interest out of «not probed».
7. Row D: «no part is held» → a label read afterwards.
8. `mark-study.md` F4 still says «Only a record from now on tells»: «Alpha's trades are served for the past (TK-1127)».
9. Row I: «Spot plan $900 or all exchanges $1 200».

## Not checked
Gate, Bitget, MEXC and announcement probes; the venues' weights; limits marked G; that Alpha reaches all 79 days; whether the index takes Alpha's last trade.

RETURN t3/tk1127-data-sources 3c0e46d8a0ef602d5fa82ce6e5de7bbaccf052e6
