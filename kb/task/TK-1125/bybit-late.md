# H-512 / PS-1522: PARKED before the November look; nothing read, no $ and no R seen

Parked 23.12.2026 by the coordinator. Owner: «почему ты пошел вообще в межбирж если у нас нет ничего для этого? ни колокации ни реальных данных?» The reason that holds: the whole trade lives inside 5 ms and the lateness of OUR feeds in a burst is not known (the vendor's recorder: +0.6 ms at the median, 7.6 at 90 %, up to 39.5 in the heavy ones), so even a plus could not be believed without a recorder of our own.

## What stands
- Code: `src/wickentry/lagtake/` (`sim` the trade, pure; `data` the tick store and the vendor's trade files with `received_time`; `pass`; `report` = `blind` / `look`), wired as `alpha-wickentry lagtake run | blind | look`. Hand replay of trades: `tools/p42/tk1125/lagtake_replay.py`.
- Rules built: `bybit-late-draft.md` with Amendment 1 (branch `t3/tk1125-records-4`). Cells: `measured` (goes on), `flat`, `gap0.1`, `gap1`, `arr3 / 7 / 9 / 12 / 20 / 35`, `bybit3 / 5`, `own_ms`, `rpi`, `lastgap`, `critic` (the critic's probe rules). Delays are named parts in `sim.rs`: Binance feed 0 + our program 4 + order way 1; Bybit feed 1.
- 18 tests passed on srv; clippy clean on Sofia. The calm-median cache (below) was edited after the tests ran: it compiled and passed clippy, the tests were not run again.

## What runs and how to go on
- Inputs: `/data/tk1125/bybit/u2/symbols.tsv`, the tick store, the vendor key in `/root/.chft.env` (source it, never print).
- Binary: none kept. `BIN_NAME=alpha-wickentry BIN_OUT=<path> tools/vps-check.sh . binrel`, then `alpha-wickentry lagtake run --names <symbols.tsv> --out <dir>` in a `systemd-run` unit (`MemoryMax=12G`, `CPUQuota=300%`), then `lagtake blind --out <dir>`.
- Then: compare the six days with the critic (737 triggers / 83 contracts, 240 filled, 154 with 100 $+, 107 with 500 $, 62 of 614 hours missing) -> hand replay of three trades -> commit and push -> only then `lagtake look`. December stays closed (the code refuses days after 30 November).
- The only pass was stopped at 100 of 548 contracts and wrote no table (`/data/tk1125/lagtake/run.log` is all that is left on srv).
- The slow spot, fixed: the calm five-minute median of both vendor files was sorted again at every move print (3 cores busy, no contract finished for minutes). It is now taken as of the whole second. The speed of the fixed pass was not measured.

## Not checked
Blind counts, the sd and the floor, the critic's six days, the hand replay, any money. CI (GC, Quality) was not waited for.

Choices a reader should know before the look (mine, not the page's): a flat arrival other than 5 ms changes the order's way (3 ms: the program 2 ms), not what the trigger knows; an entry in the last 5 minutes of an hour reads the next hour file too; an open trade closes at Bybit's last print of our side; the fine step is read from Bybit's prints of the day's loaded hours.
