# TK-1129 verifier, 2 January 2027: LAND t3/tk1129-build-8eed 838f5da9d3bfa82c104f65ad0f23063ba08317a0

**Second reading, 838f5da9d: LAND.** GC 53262499853 and Quality 53262499898 are green on this head. Read by the diff, the binary was not run.
- Repair 1 is in: `dummies_day` returns the missing file's error when `--orders` is given and stays quiet without orders; the false comment is gone.
- Repair 2 is in: both counts of the card's Next 0 say "Being measured", the pair rule reads as a rule.

## First reading, d75f4ba656aaeb8657c06d8b5b2f58c80ec95cc3: RETURN

Gate: GC 53261190903 and Quality 53261191055 are green on this head.

1. **Build line: right.** My field-by-field diff of `out/271e21b79…` and `out/8eed42b23…`: 28.12 has 26 sends with `ref:`/`ext:` added and 8 market exits with a reason (5 colour, 3 stop); 14.04 has 47 sends and 17 exits (12, 5). Nothing else differs, in any column. With the new `bare()` all 7 builds are EQUAL on both days. It touches column 13 of `exit` rows only; `market silence`, `market restart` and `… stoodin` still give DIFFERS. `builds.log` on srv still holds the old DIFFERS.
2. **`dummies` reader: REPAIR 1.** `bot/replay/src/main.rs:675-676` hides a missing file when real orders are given (`--orders`, the use in `dummies.md`). Same orders of 1.01 on srv: with `sends-` the real entry reads `>500` prints, wait 8.00 ms; without it `0-10` prints, 0.00 ms, and no word. Before, this was an error. The comment is false: Tokyo's `run/live` has `sends-2027-01-01.tsv` and `sends-2027-01-02.tsv`; only the page's copy lacks them (`looks/botpage/src/main.rs:44` leaves them out), and files over two days old are `.gz`. Fix: `sends-` may be absent only when no orders are given, else the error; correct the comment.
   Readers of `exit` rows take both words: `beside.rs:91-94`, `rows.rs:568` (by word), `chart.rs:175-178`, `report.rs:385-387`; `day.sh` does not read them itself.
3. **Drill texts: right** against the raw logs: guard 1798868231841 → 1798868234092 = 2.251 s; stop-unfilled long +0 / +102 / +102 / +103, short not touched; spare-stop short +14 / +15, long not sold in 60 s. Live on Tokyo: 8eed42b23 since 05:45:02 UTC, `order_usd 20`, `lines split 2+ours`, `own_stop limit`, the three dummies 200 each.
   **REPAIR 2**, `kb/task/TK-1129.md` Next 0: "Measured: … quicker than line 4 in 8 of the first 10 storms by 10 ms" reads as a result. It is the pass rule of `lines.md` § 5, and the split had been live for one hour. Write "Being measured: … ; pays if …", and the same word for the crowd dummies' line.
4. Not checked: client id `g…-1`, the lowest public print 0.7166, the ≈ 10 ms model of the guard's blind time.

Today's comparison need not wait for the landing: `day.sh` takes `BUILDS=<this branch's builds.tsv>`.
Scope vs owner words: minimal; the build line serves «совместить на одном графике бековую сделку и реальнуб», the texts are short.
Speed first: existing outputs and the green CI were read; nothing was rebuilt or replayed, two `dummies` readings of seconds on srv.
