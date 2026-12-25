# Verifier: H-576, the hour in which Binance changes margin tiers (TK-1127)

Branch `t3/tk1127-margin-tiers` @ b9e4e888cac36978bdd43f270d835eb035b1baeb, 25.12.2026. **RETURN.** The label «under the bar, no
page» stands. Two faults of the reader lose 37 contracts without a word, a third mixes the sides of 18 tables, and the head
conflicts with master.

Scope vs owner words: «а ты пробовал ивент дривен приколы?» - an event known by the clock, first look, done as asked; no order,
no money, no stop is counted here and the note claims none.
Speed first: the count took 6 min on srv; the pass after the fixes is 27 contracts more, no lever needed.

## What must change
1. **Merge with master b2ee1f050**: conflicts in `looks/src/main.rs` (the list of commands) and `looks/src/upbitpast/mod.rs`
   (`mod stat` / `pub(crate) mod stat`). The same two with `t3/tk1125-whole-stick`.
2. **27 open contracts lost, not in `drops.tsv`.** `read.rs:299` takes a heading only under 160 bytes; two long headings are
   longer, so their table is glued to the contract before. 237886 (6.06.2025 06:30): USTC, NTRN, TOKEN, STEEM, RIF, POWR, ONG,
   TWT, MOVR, LSK, ILV, BSV, METIS. 257626 (28.11.2025 06:30): STBL, 4, FLOCK, ORDER, CARV, VVV, TRUTH, RIVER, XAN, 币安人生,
   POPCAT, DRIFT, SAFE, ZETA. Open rows are 202, not 175.
3. **Bodies are cut at 20 000 characters** (`tools/p42/tk1127/notices_fetch.py:68`). Four posts of `tiers/past.jsonl` are cut;
   fetched whole, three lose 10 closed contracts: 237311 THETA, ICP, LDO, FET, JUP; 238399 XCN; 238834 AVAAI, ARC, COTI, BAT. The
   new tables of DYDXUSDT (237311) and PROMPTUSDT (238399) are half a table, so their class is not known. 234721 loses only its footer.
4. **Sides mixed where the old cell is blank or «NIL»** (a cell over several rows): new tiers are read as old ones. Open:
   ARPAUSDT and COSUSDT (235453) are looser, not mixed; AIOTUSDT (257626) is tighter, not same (fault 2). Closed: 15 rows of 234721.
   A sign for the code: leverage out of order inside one side.
5. A loud check: every contract a post names is a row or a drop, else the stage stops; a body at the cut stops too. A test for each
   of 2 - 4.
6. **Keep the halves.** They go by the rank of a day. The 37 lost contracts stand on days already listed (6.06, 28.11 open; 30.05,
   13.06, 20.06 closed), so nothing moves; assert that the 74 days keep their halves.
7. Tables, note and ratio again. By my reader they should be the right column below.

## 1. The 398 rows: the exchange's habit, not the reader
All 47 posts read, not ten. 46 say «Binance Futures **has updated** the leverage and margin tiers ... at T (UTC)» and came out 0 - 61
minutes after T, mostly 30; 187592 lists one time nine days past and one an hour past, both before its release. No zone error, no
second release, no other hour in the text. January 2024 - 5 February 2025; from February 2025 on the posts say «will update». All 398 rows
leave open positions alone: 45 posts say so for the whole post, 204718 and 205025 for the part already changed. No row comes back, the ratio does not move by this.

What a trader could see: no public notice before T; at T only the exchange's own bracket data changed. And since open positions were
left alone, nobody was closed by force there: the thesis has no push in these rows.

## 2. T, contract, class
T of every kept post read beside its sentence: right, the amended 202889 (06:50 instead of 06:00) too. Ten rows against the bodies
(NOT, REEF 25.07.2024, ALPACA 25.04, ARPA, LDO, BTC 17.06, CTK, COAI twice, UXLINK, PTB): T and contract right, class right but
for ARPA. No misread row has a stick in the hour and the headline does not use the class.

## 3. The counts by my own code
`verifier/tv.rs` (own reader of the public candles and prints): **all 739 looks equal**, every flag, widest minute and way.

| open half | published, 175 rows | with the 27 lost, 202 rows |
|---|---|---|
| hour, day of T / other days | 8 of 175 (4.6 %) / 11 of 375 (2.9 %), 1.56 times | 8 of 202 (4.0 %) / 12 of 443 (2.7 %), 1.46 times |
| T-60 to T+180 | 16 (9.1 %) / 28 (7.5 %), 1.22 | 16 (7.9 %) / 39 (8.8 %), 0.90 |
| 5 % within 1 s, hour | 2 / 5 | 2 / 5 |
| 5 % within 1 s, T-60 to T+180 | 5 / 13 | 5 / 17 |
| hour: difference, 95 % by posts | -1.6 to +5.6 points | -1.5 to +5.0 |
| hour: ratio, 95 % by posts | 0.6 to 4.9 | 0.6 to 4.0 |

Is the comparison fair with day -7 missing for 80 and day +1 for 38? Nearly, and the lean is not to the thesis's harm:
- each row against the mean of its own other days: 7 cases against 4.3 expected (chance of as many by a random day: 27 %); with the
  lost rows 7 against 4.7 (33 %);
- same rows, day by day, T / other: day -1 4 / 5 (144 rows), day -7 5 / 1 (94), day +1 6 / 5 (137): together 15 / 11, 1.4 times.
- The days next to T see the same storm, day -7 does not: the excess comes from day -7 alone.
- **10 - 11 of the 28 wide cases are one market minute**, 21.11.2025 07:34 UTC (day -7 of 257626); 10 more with the lost rows.
- The 8 cases are 6 coins, all tightened, 5 of the 8 in a storm (the day before is unread for the other 3): REEF, LAYER, COMBO, MYX twice, UXLINK, COAI twice in one day. REEF, UXLINK and
  COAI are in the 11 as well.

## 4. The bar
«Not reached: 1.6 times» is right by the rule written before. It is not «no difference». If the true ratio were 2, 175 rows would
show about 10 cases, and a ratio of 2 or more only in 49 % of draws; 1.56 or less in 29 %. If it were 1, more than 1.56 comes in 18 %.
(Looks drawn alone; cases come in clumps, so the count tells still less.) Nothing stronger than «under the bar» is allowed by 8 cases.

## 5. The closed half and the landed results
No look of `looks.tsv` touches a closed day (739 rows, 37 days, T-60 to T+180), and `Cache::readable` stands before every price
read, the day before included. The month's funding file holds closed days, only the last rate before T is used. `fetch.rs` adds `archive` and opens
three names; no line used by H-569 or H-575 changed, and no body of `binance-past/past.jsonl` (99) is cut: both results stay.

## 6. Gates
GC and Quality green on the head; `kb.py check` 0 errors; conflicts: see 1 above.

## Texts to paste
- For «Not checked: the post bodies may have been edited»: «Nine bodies carry a dated amendment; two were changed on the day of T
  (202889, 237886).»
- After «Rows kept»: «T is the start: many posts say the update takes up to 30 minutes or an hour.»
- At the 398: «All these posts say "has updated"; and leave open positions alone.»
- Under the table: «The 8 cases are 6 coins, all tightened, 5 of the 8 in a storm (3 not read). About ten of the wide cases of other days are one market
  minute, 21.11.2025 07:34. With a true ratio of 2 this many rows would show 2 or more only half the time: under the bar, not "no
  difference".»

## Not checked
Open interest, the long / short signs and the storm groups were summed from `looks.tsv`, not read again. No price of the closed half.

Files: `kb/task/TK-1127/margin-tiers/verifier/` - `tv.rs`, `st.rs` (bands, paired count, what the bar can see), `lost.tsv` (37
contracts), `looks-lost.tsv` (the 27 open ones).

# Re-check @ 3812f7c804bdea888ac1580145cd04556db6b792: **LAND**

Scope vs owner words: «а ты пробовал ивент дривен приколы?» - the same first look, now on every contract the posts name; still no
order, no money, no page.
Speed first: the count took 7 min on srv; I ran nothing there, the tables were compared on the PC in seconds.

1. **The 37 contracts are rows**: 27 open, 10 closed, T as in `verifier/lost.tsv`. My own search over the 110 whole bodies: no
   name ending in USDT, USDC or BUSD that is neither a row nor a drop; ZECUSDT (252131) is the one named drop. A test holds a
   heading of 21 names and a name without a table. The slips stand in the posts as said: 238834 `0.65.00%` and `1.25.00%`, 248246
   «800,000 < Position ≤ 100,000», 258400 «2,500,000 < Position ≤ 5,00,000»; read as 0.65, 1.25 and in their place. The upper
   bound of the last stays 500,000 in `tiers.tsv`; the class does not look there.
2. **Bodies whole**: none of 20 000 characters among the 110, and the stage stops at one. Blank cells: ARPA and COS looser, AIOT
   tighter; 18 rows of 234721 changed (3 looser, 15 mixed), five of their tables read beside the body: sides, tiers and class right.
   The last 1x tier of the 2024 - early 2025 posts is on its own side again. No class is «unknown», the way to it is tested.
3. **The open half**: 8 of 202 against 12 of 443, 1.46 times; wide 16 / 39; seconds 2 / 5 and 5 / 17, summed from `looks.tsv`.
   The 739 earlier looks: no flag, no price, no way moved. The 108 looks I made of the lost rows: 95 equal in flags, widest minute
   and way at +60, 13 closed in both. 19 of the 39 at 21.11.2025 07:34: right. The note's other numbers I summed again (ways, sticky minutes, storm
   groups, classes, days left out) fit. Bands are within 0.3 points of mine. The label and the bar have not moved.
   All 74 days (and the 4 set apart) keep their halves; no look touches a closed day.
4. **The merge** cc9b19cb7 keeps both commands and both `pub(crate)` lines; nothing else was resolved by hand. The address change in
   `fetch.rs` leaves an ASCII address as it was, so H-569 and H-575 stay. GC and Quality green on this SHA; `kb.py check` 0 errors;
   master bd0f2846a is inside. A conflict waits with `t3/tk1127-funding-second` (H-577): the later of the two merges.

My own slip above: COAI is not «twice in one day»; its two cases are 11.10.2025 06:30 and 16.10.2025 12:30. The count of 6 coins stands.

Not checked: open interest and the signs of the long / short ratios (from the tables only); no price of the closed half.
