# Gate 2: the replay's held sends against the engine's (`bm=0.244`), fine step, four grids added

Held by the replay (at a print only): 1720. Sends the replay does not hold: 1771, of them sent by the engine at another ms: 44.

| outcome | cause | sends | of 100 held |
|---|---|---|---|
| another price | live itself was refused before the stored send: the engine holds from an earlier one | 96 | 5.6 |
| the replay sends, the engine does not | the engine's order was gone by then (the wave's close; the replay gives 60 s) | 23 | 1.3 |
| the same ms and price | - | 1561 | 90.8 |
| the same price, another ms | live itself was refused before the stored send: the engine holds from an earlier one | 36 | 2.1 |
| the same price, another ms | none of these | 4 | 0.2 |

Same price, another ms: engine less replay, ms: least -98, median -4, most 127.
