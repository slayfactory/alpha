# TK-1125 / H-517: amendment 1 to PS-1529 - the load read inside each side of the lot, its border (before any R)

Written on the blind tables only (`call-off/call-off-blind.md`, branch `t3/tk1125-call-off` @ edec8d0a1); no R of any mark was read.

**What the blind count showed.** Test 1 as registered, `with` less `against` at a load of 1.3 and more, is nearly short less long: of the fine step's 278 loaded lots the shorts are 147 `with` / 13 `against`, the longs 13 / 105. It would answer «do shorts pay more than longs», not «если кто то сильно разгружается или сильно загружается, как на power, то лучше не лезть?».

**Test 1 becomes:** loaded less not loaded, inside each side of the lot.
- Loaded = open interest at 1.3 and more of its lowest value of the 14 days before; the rest = under 1.3. Fine step: longs 118 against 41, shorts 160 against 92.
- One number: the difference inside the longs and the difference inside the shorts, weighted by lots loaded x lots not loaded / lots of that side. 2.8 SE at a spread of 1.7 R: about 0.51 R by lots, more by coin-days; a smaller difference is not seen here.
- Band by coins, placebo and the reading rule as registered. Holm over three tests as before: this takes the place of the old test 1, no test is added.

**The border stays 1.3** (ours, not fitted: at 1.3 the smaller group is 134 lots, at 1.2 118, at 1.5 175, at 2.0 the loaded are 165 of 25 coins). Beside, no word: 1.5 and 2.0; the load's rank inside each side; the old `with` less `against`; each side alone.
**Expected by the thesis:** loaded shorts, whose blow goes with the load, are worse; for longs, whose blow goes against it, the thesis says nothing, so the two sides are printed apart whatever the sum says.
**`behind`** (test 2) leans on the depth within 2 %: rank correlation 0.53 on the fine step, 0.74 on every contract. Beside test 2 the same thirds inside the upper and the lower half of the depth; on every contract the row is read only that way.
**`return`** (test 3) stays a test: on 33 116 blows of the tape the coin's earlier returns order the next one, 0.074 [0.052 .. 0.098], weakly.
Drop basis: none new.
