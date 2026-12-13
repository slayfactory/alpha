# SRC-006 mapping (made in TK-1039): his rules (R-numbers of `system.md`) onto the П-42 short breakout

Vessels (`docs/research/VESSELS.md`): **FILT** fewer coins by filters · **SZ-DN** size down · **SZ-UP** size up · **WIN** long profit · **STOP** cut the long loss · **SMALL** small minuses. Status: **have** = engine key / tested row exists; **part** = close variant or the old test exists, the new part is named; **new** = hypothesis row; **n/a** = a human act, no engine rule. Old labels («не работает» …) are directions, never closures (В-282); they say where to read first. A source is a lead, not a result.

Mirror: a coaching stream where the host reads one student's trades (longs from slanted lines, counter-trend longs, shorts of low breaks) and gives the frame he trades by. We short the break of a 30-min pivot level in a robot, with level + NATR stops. What transfers is the **selection frame** (turnover, volatility, in-play, the phase of the market), the **stop-run reading of a short** and the **exit by cause**. What does not transfer: the emotional causes and cures (the robot has no tilt), the deposit ladder, the manual tape and book reading. The deposit scale is the student's ($600-$10 000), close to ours.

## Same author as SRC-002 / SRC-003 / SRC-004 / SRC-005? Repeats and new

The channel is titled «Разбор сделок Victor "Short"»; the host's Discord name is Viktor «Short», the student calls him «Вить» / «Витя»; the teacher «Саша / Саня» of SRC-003 / SRC-004 is named in the third person. The video says **no patronymic or surname**, so it does not say whether he is the author of SRC-002 («Виктор Витальевич») or the «Витя» of SRC-005; the first-name match is a candidate, not a fact. Same school, same slang, same server. Repeats:

| earlier card | in this stream | verdict |
|---|---|---|
| SRC-002 H-390 / H-393, «НОЖ»: a knife is traded by its tape and book, counter-trading everything kills | R08 (NOT: the third knife bought), R35 (no knife, no trade, alerts) | **repeats** |
| SRC-002 psychology (H-389: after a loss tighten the selection; day drawdown → stop) | R07, R22-R24, R28: a drawdown limit, leave the screen, micro-lots after a hit, ideas on a separate account | **repeats**, size-down lever added to H-389 |
| SRC-002 H-388 (take width and selection by regime) | R03, R15, R35: the phase of the market decides what is traded | **repeats** |
| SRC-004 V16-V17, SRC-002 H-391, SRC-005 R32: a pierce that comes back | R12 («перепробой»), R25 (a pierce of the low, not an update, confirms the turn), R32 («три закола … смотри шорты») | **repeats**, the count of pierces of the highs is new |
| SRC-003 R05-R06, R18-R19, H-386 / H-404: an actor and the end of its cause | R17 (STG: a robot that switches off, «ты должен был заметить») | **repeats** |
| SRC-005 R03: a density against you = out, no re-entry; SRC-004 V07-V08: re-enter at the second crossing | R21-R22: the stop-run must happen at once, else out «по контролу» | **consistent**: the cause of the exit decides the re-entry (H-405) |
| SRC-005 R12, R16: no retests on algo coins; SRC-005 R14: a level pierced many times has lost its crowd | R30 (algo coin: out twice as early), R27 (third bounce of a slanted line only confirms the line, the fourth is safer) | **repeats** / **near**: lines and levels are two objects (H-138, H-408) |
| — | R10 (a range: the picture does not matter), R26 (criteria of a low break), R31 (the safest entry is from the line, breaks go on in-play coins), R33 (fundamentals before the pattern), R34 (short on a weak trend that breaks) | **new**, mapped below |

## Do we have the data (as in the SRC-003 … SRC-005 mappings, srv 12.12)

- **Tape: yes** (tick store 28.06.2025 → 10.12.2026); **book: not stored**, per-event L2 rebuild from the vendor diffs (from 28.06.2025), TK-930 extractor. Spot book: not checked.
- **The trades are May-July 2024**, before our store; none can be replayed. The slide numbers (48 % / 17 % win, PF 5.95 / 0.12, x3.08 / x6.15 leverage) are one student's days: they show size and variance, they are not a test of any rule.
- Phase and in-play fields (turnover against the coin's norm, NATR, count of coins moving) can be derived from our ticks for 2025-26.

## Mapping

| # | his rule | mirrored short | vessel | do we have it | data it needs |
|---|---|---|---|---|---|
| F01 | R04, R10, R33: pick the coin by turnover, then volatility, then where it comes from; a coin out of play is not traded whatever the picture («в боковике картинка абсолютно никакой роли не играет») | a minimum turnover multiple and NATR before the level counts; skip a coin that is not moving | FILT | part: `natr_min` key, H-198 (turnover ×30-×100 of the norm, «кандидат»), H-280 (NATR compressing instead of ≥ 0,40 %, «не работает»), H-201 | day turnover: have |
| F02 | R02, R04: a written system: numbers per setup, no entry if one criterion fails, a clear stop behind the leading slanted line | our entry is a fixed rule set; the stop by level + NATR | FILT / STOP | have: the engine is its own written system; two setup classes H-381 (SRC-001) | ticks: have |
| F03 | R03, R15, R35, R36: the phase of the market decides if one trades at all (trend / range / dead); in a dead week alerts and nothing else | a gate by the market phase: how many coins move, the 1-h range of the market | FILT | part: **H-057** (minimum hourly range gate, «не ясно»), H-331 (breadth of new lows, postponed), H-213 (overheated skip only when calm), H-251 (BTC / ETH regime, «не работает»), H-266, H-014, H-388 (SRC-002) | ticks: have |
| F04 | R21, R22: a short is a stop-run: impulsive sells at once after the break; if the price rolls back into the level, out by control at once, never hope | exit when no sell acceleration follows the break within seconds and the price returns to the level | STOP | part: **H-405** (extended), H-394 (tape acceleration as the trigger), H-230 (no progress in 10-60 s, «не работает»: his trigger is the price coming back, not only no progress), `rf` / `rs` | ticks: have |
| F05 | R18, R19, R26: lows break hard (a) after an aggressive growth on the local TF, or (b) when growth was slow, a consolidation with traded-in lows, the high was pierced and returned; not when BTC does not fall and nothing happens | score the break by the state before it (fast rise vs slow rise with a high pierce) and by the BTC context | FILT | part: **H-359** (extended: failed high 1-12 h before), H-009 (BTC dropped over 4 h, «кандидат»), H-146, H-381, H-331 | ticks: have |
| F06 | R25, R32: short-trend structure; after a pierce of the high returns three times «смотри шорты»; a high that is not overcome means a reverse move | count the failed highs before the low break | FILT | part: H-359, H-391 (failed pierce above a resistance), H-246 (compression, «не работает») | ticks: have |
| F07 | R27: one push into the lows at a ready consolidation; the third bounce of a slanted line only confirms it, the fourth is safer | the touch number of the level or line before the break; no second push after the first is not filled | FILT / SMALL | part: H-138 (touch number, «не ясно»), **H-408** (extended), `reentry`, `m` | ticks: have |
| F08 | R23, R28: after a hit cut the volume at once and trade micro-lots until the trades are technically right | size ×k after a stop or a stop cluster, restore after K clean trades | SZ-DN | part: **H-389** (extended with the size lever), H-206 (pause after a cluster), `m` (stops in a row), `s_glob` / `w` / `ww`; the cause here is emotional, a robot has none: the only reason is a regime signal in the stop cluster | own trades: have; few stops a month |
| F09 | R30: an algo coin with no organic trades per $: if the break does not go at once, leave twice as early | a shorter time stop on an algo-flagged coin | STOP / FILT | part: H-201 (organic vs algo flow, «не ясно», extended), H-258, H-230 | ticks: have |
| F10 | R31, R12: the safest entry in a trend is from the slanted line, with those who push the price; breaks are good on in-play coins that everyone sees | for us: the retest of the broken level as the entry vs the break itself | FILT | part: H-376 (sell the bounce), H-375 (retests as management), H-198, **H-408** (extended) | ticks: have |
| F11 | R13: activity at the break = number of trades plus the visual tape; compare an active break with an inactive one on recorded videos | trade count / print rate in the seconds around the break as a gate | FILT | part: H-243 (taker-sell burst before the break, «не работает»), H-394 (tape acceleration), H-201 | ticks: have |
| F12 | R14, R16: the 1-min / 5-min transitions (stay if not absorbed down at once); at funding the price is usually bought out and then sold, so do not cut five minutes before it | skip or hold across the candle changes and funding | FILT / STOP | part: H-050 (walls at the TF boundaries, dropped), H-266 (killzones, «не работает»), H-200 (minutes 55-04 and ±30 min around funding, «не работает»), H-045 | ticks: have |
| F13 | R16: close at the planned target, not for the comfort; a trade «на ощущениях» is not a system | the take ladder is set before the entry | WIN / SMALL | have: `n_tp` / `t_low` / `t_high` / `q`, all exit parameters are fixed at the entry | ticks: have |
| F14 | R17: a robot that was buying switches off; the signal is its disappearance: exit at once | cover when the participant whose size carried the move stops | STOP | part: **H-386** (extended), H-404 (fade the pierce when its engine switches off), H-401 | L2 |
| F15 | R34: an ideal short: a weak (algo) trend breaks, the price returns, pierces the high, is sucked at once, the 5-min change, enter into the line with the shortest stop, an open take | short the failed return after a weak trend broke; open take | FILT / WIN | part: H-391, H-404, H-374 (wide take ×M), H-359 | ticks: have |
| F16 | R11, R12: «перепробой»: first the level is pierced and the price rolls back, then the re-break: «работает идеально, надежно»; a failed push followed by absorption | enter on the re-break of the level after a pierce that came back | FILT | part: H-391, H-359, H-376; engine `reentry` / `zn` | ticks: have |
| F17 | R05, R07, R22-R24, R29: records of sessions, the emotional trade, a drawdown limit and a break, ideas on a separate account, «никогда нельзя надеяться» | none: acts of a human | n/a | n/a | none |
| F18 | R01, R06, R20, R29, R36: the deposit ladder 600 → 10 000, 2-3 effective trades a week, spam drains energy, alerts instead of trades | none: the human limits (a robot has no energy) | n/a | n/a | none |
| F19 | R08, R35: the knife is traded only when BTC falls, by tape and book; counter-trading every move is a loss | counter-trend short on a spike top, not our engine | FILT | part: SRC-002 «НОЖ», H-390 (cover at the knife low), H-393 (counter-trend short after a spike) | ticks: have |

## Counts

- 36 rules (R01-R36) in `system.md`; 19 mapped features (F01-F19).
- by status: **have 2** (F02, F13) · **part 15** (F01, F03-F12, F14-F16, F19) · **new 0** · **n/a 2** (F17, F18).
- H rows: **no new row** (every idea sits on an existing one: market phase = H-057 / H-331 / H-213; stop-run exit = H-405 / H-394 / H-230; criteria of low breaks = H-359 / H-009; touches = H-138 / H-408); **extended H-405, H-359, H-408, H-389, H-201, H-386**.
- F14 needs L2 (vendor replay); the rest runs on the ticks we have.
