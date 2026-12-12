# SRC-002 mapping, sheet «Переставляш | Покупаш»: his rules (P-numbers of `perestavlyash-system.md`) onto the П-42 short breakout

Vessels (`docs/research/VESSELS.md`): **FILT** fewer coins by filters · **SZ-DN** size down · **SZ-UP** size up · **WIN** long profit · **STOP** cut the long loss · **SMALL** small minuses. Status: **have** = engine key / tested row exists; **part** = close variant or the old test exists, the new part is named; **new** = hypothesis row. Old labels («не работает» …) are directions, never closures (В-282); they say where to read first. A source is a lead, not a result.

Mirror: he trades longs by what the book and tape of the coin show; we short the break of a 30-min pivot level. Bid ↔ ask, buyer ↔ seller, green ↔ red prints.

## Do we have the book data (checked on srv 12.12, from the cards of TK-927 / 930 / 952 / 1021)

- **Tape: yes.** Tick store of trades 28.06.2025 → 10.12.2026 (83 GB), so «identical lots in a short interval» (P07), «red prints switch off» (P14) and the 70 % / trail exit (P11) can be built from ticks alone.
- **Order book (a size pushed along the price, P01-P06): not stored.** Own collector `collect-binance` is stopped (09.12); `/data/book-keep/` holds only the best bid / ask ±60 s around paper-bot events, 12-05 / 06 / 09 present (07, 08 only `.done` markers), nothing before 05.12. No full L2 on disk (full book 4,1-12,9 TB, TK-1021 inventory).
- **Rebuildable per event:** the vendor CryptoHFTData Binance futures hourly L2 diffs (key file `/root/.chft.env` present), warm replay from t − 90 min (`tools/p42/tk930/extract.py`, `l2.Book`; checkpoints 29 / 29 exact, TK-930). From 28.06.2025; months 2025-08 → 2026-02 usable except broken hours, July 2025 loses ~70 % of messages, hour snapshots from 15.09.2026 (TK-952). Cost: one pass per event window, not a scan of all days.
- **The ≤ 1 % depth bands** of the free archive (`bookDepth`, ±1…5 % every ~30 s, TK-927) are too coarse to see a single size or its steps.
- So P01-P06 need a new per-event L2 extractor for our trades (cards: TK-930, TK-996); P07-P17 do not.

## Mapping

| # | his rule | mirrored short | vessel | do we have it | data it needs |
|---|---|---|---|---|---|
| PF01 | P01, P02: a size starts to push the price; clip tied to the size (≤ 1.5 «плеча» «от сайза», reading uncertain) | an ask size stepping down ahead of our falling price; our clip tied to it | STOP / SMALL / WIN | part: H-034 (a wall stepped toward the price is pressure), H-043 (a placed wall moves the price), H-005 (moved walls), all Bybit-era «не ясно»; the moving size as a ride-along reference was never tested. Row **H-400** | L2 book: vendor replay (not stored) |
| PF02 | P03, P06: stop moved behind the size, behind the last of several | stop above the standing ask size, above the last of several | STOP | new: our stop is the level + `sl` NATR (`sm` clamp, H-224); TK-930 / TK-927 read asks above only as an outcome filter (no difference). Row **H-401** (also from the density sheet) | L2 book |
| PF03 | P04: size eaten slowly → throw one more clip into the green | add a clip when the ask size is eaten slowly and price keeps falling | WIN / SZ-UP | part: add in profit is H-377 (SRC-001); lot 2 (`e2`) is placed before the break. Folded into **H-400**, no new row | L2 book |
| PF04 | P05: leave after the size is eaten or pulled | cover when the ask size we ride is eaten or pulled | SMALL | part: H-081 (refilled vs pulled in the first 10-20 s, «кандидат»), H-036 (iceberg), TK-956 / TK-977 (eat model: ranks eats AUC 0,95-0,97, money «does not»). In **H-400** | L2 book |
| PF05 | P07: identical lots in a short interval = a buyer (покупаш) | identical SELL lots = a seller; identical BUY lots against our short = a buyer | FILT / STOP | part: row **H-386** already holds it (extended in this task); H-243 (taker burst), H-071 (autocorrelation of trade signs = split meta-order), H-037 (recurring participant, dropped) | ticks: have |
| PF06 | P08, P09: enter when it moves the futures price; adds as it continues, up to 3 units, on futures dips | confirm the short when a seller algo moves the price; adds on bounces, at most 3 units | WIN / SZ-UP | part: our lot 2 is placed at or before the break, not as confirmation (H-132 add limit, dropped; H-377). Folded into **H-386** | ticks: have |
| PF07 | P10: on spot 2 parts, sit until it switches off | exit by the end of the seller / buyer algo: hold until the identical lots stop | WIN | part: no hold-until-algo-off exit; `tw` / `tg` trails are price-based, H-109 (base part + trail). In **H-386** | ticks + spot tape: have (spot tick store) |
| PF08 | P11: 70 % on the first impulse, the rest on a trailing stop | 70 % of the position on the first fall, the rest on a trail | WIN | have: take ladder `n_tp` / `q` / `t_low` / `t_high`, far part `fp` / `fz`, trails `tw` / `tg` / `tr` (H-232, H-235, H-374, H-109) | ticks: have |
| PF09 | P12: «сильные прокидки против нас» → out | big prints against us (buys over the offer) → cover | STOP | part: H-112 (exit when the tape shows the opposite move, «не работает»), H-310 (liquidations exit), H-386 (tape actor against us) | ticks: have |
| PF10 | P14, P15: sales switch off, only green prints; poke while it lasts, 0.5 unit at most | red prints switch off (only buys) → cover / stop trigger; for entry: only red prints for N s as a confirm, size at most half | FILT / SZ-DN | part: H-386; the detection (N seconds without a trade of one side, min size) is the new measurement. Needs the same ticks as PF05 | ticks: have |
| PF11 | P16, P17: sit through a strong pullback; breakeven if it fails | hold through a bounce; BE | SMALL | have: `be` / `bm`, `xbe`, H-228 (BE after the first take) | ticks: have |
| PF12 | P13 (note): in the end a strong buyer's run ends with sales off and futures pulled to spot | basis between spot and futures closing = the end of an algo run | WIN | part, reading unclear: H-030 / H-163 (spot-futures decoupling, dropped, Bybit era); no row (the sheet does not say how it is used) | spot + futures ticks: have |

## Counts

- 17 rules (P01-P17) in `perestavlyash-system.md`; 12 mapped features (PF01-PF12).
- by status: **have 2** (PF08, PF11) · **part 9** (PF01, PF03-PF07, PF09, PF10, PF12) · **new 1** (PF02).
- H rows: **new H-400** (ride a pushed size) and **H-401** (stop behind a wall, shared with `otskok-plotnost-mapping.md`); **extended H-386** (the tape-actor row of the same SRC-002, not duplicated).
- PF01-PF04 need the L2 book (not stored, vendor replay); PF05-PF11 run on the tick store we have.
