# TK-1125 new highs: the event table and the entries (PS-1493, PS-1494, PS-1495)

Code: `src/wickentry/newhighs/` (`alpha-wickentry new-highs events|entries|tables`). Seen days only, 1 Oct - 18 Dec 2026. No verdict here.

## Gates before any outcome

Event pass on srv, 8 threads under the engine lock: wall 268 s (base 147 s). Object: 3 620 events = the engine's 3 620 blows of 5 %; list of 2.5 %: 20 417 events, 504 coins.

- **a. Reproduction** of the filled E0 events (grid 0, 5 %) against cell 401 of `/data/tk1125/line-flight/run/p0/`: the engine filled 424, all 424 reproduced (coin, side, ms of the order). Mine filled 1 530; the 1 106 extra (`macd-exit/new-highs-repro.tsv`): 403 on a coin with no armed window, 647 outside the coin's armed windows (`ctx/one/<month>/windows.tsv`), 56 inside a window (no engine blow within 60 s: 42, no engine order: 14; cause not traced).
- The first comparison matched 137 of 424: cell 401 runs `bx=2` (an order cannot be taken back in flight; rejected and sent again), then not on this branch. E0 and E2 now use it.
- **b. Counts** by class, side, month: `macd-exit/new-highs-counts.tsv`.
- Gate of PS-1494: 329 of 329 site entries are in the object; same class 313 (95.1 %, `macd-exit/new-highs-site-class-differs.tsv`).
- `wave` 0 / 1 / 2 / 3+: 2646 / 413 / 161 / 400 (the critic's count: 2641 / 413 / 161 / 405; 5 events differ, not traced).
- First step of E2 (1 403 orders): srv `/data/tk1125/new-highs/e2-first-step.tsv`, before any money.
