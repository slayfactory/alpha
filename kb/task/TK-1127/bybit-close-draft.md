parked 25.12, item 2 next

# TK-1127 / H-579: the last minutes of a contract Bybit takes off (seen days only; no price of the past read)

25.12.2026, executor. Parked by the coordinator after item 1 («мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что»). Code: `looks/src/bybit_close/` (`alpha-look bybit-close`), fetch `tools/p42/tk1127/bybit_close_fetch.sh`. Tables: `bybit-close/`. Work dir on srv: `/data/tk1127/bybit-close/`.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «не забывай проверять себя в спеке на хуйню»

## The rule as run
Every 10 s in the last minutes before T: F = (closed index minutes of the last 30 + the rest at the last closed index) / 30. Gap = F against the last print of the side opposite to ours. From the gap threshold on: a 500 $ taker order on our side from the first print at least 1 s later, walking the printed volume (no time cap), held to T, booked at the mean of the 30 index closes. Fee 0.055 % at entry and at settlement.

**Model, not measured:** the settlement price (what Bybit really paid is not checked); the fill from printed volume.

## Seen, 23 contracts (measured on public files; T 4.10 - 17.12.2026, 9 hours T)
- **The trade for the past: gap from 1.5 %, last 3 min, one entry per contract: 7 entries on 7 contracts, 7 of 7 and 4 of 4 hours T above zero, + 65.9 $, worst contract 0.0 $, + 16.5 $ per hour T, without the best hour + 42.3 $; printed on our side in the 30 s after the signal: median 1 001 $, least 426 $.**
- Why this one: at most 3 of the 30 minutes are unknown; the threshold is above the two losing entries at 1 % (gaps 1.00 and 1.05 %); the printed volume holds the order. **Picked after looking at 32 rows** (`rows.tsv`) on the same contracts; 4 more rows without retail-only (RPI) prints (`rows-no-rpi.tsv`) give the same numbers.
- Range of the 16 rows "one per contract": + 37.5 to + 67.0 $, contracts above zero 71 - 100 % of those entered. "One per minute" holds up to 58 orders of 500 $: up to + 355.5 $, a larger position, not a better rule.
- Per contract: `named.tsv` lists gap 1 %, last 5 min (5 of 7 above zero, worst - 1.8 $; 4STOCK stood 15.8 % against before closing above zero, LYN 8.4 %). `-0` in a volume column = nothing printed on our side in 30 s.

## Found on the way, not yet counted (matters for the past)
Some late-2025 posts with several contracts (19.10, 24.10, 18.11, 24.11.2025) say: «Effective immediately upon this announcement, accounts without existing positions or open orders in the Selected Perpetual Contract will not be able to open new positions/orders». Such a contract could not be entered by us. None of the 23 seen posts has that line; Bybit's delisting-mechanism help page says nothing about new positions. The past must be split by this line before any count.

## Not done
- Item 2: the attack (other averages, later or worst fill, settlement at the last index or mark, index run against the gap, open interest and price limit, share of one coin and hour).
- Item 3: the blind count of the past (contracts, hours, HEAD, index rows).
- Item 4: the word, what refutes it, the live-hour list, the past-read command (not written).
