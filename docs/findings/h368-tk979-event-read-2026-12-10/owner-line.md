# TK-979 event read — owner line (F5, critic review 12c PASS with 2 edits; read-ev.md @ bb109b3f8)

Read period 01.07–25.11.2026, 4 ms, 2 500 $ a trade, T0; per-month stop / small-minus lines: `months-T0.md`. Pool «МПП»: `mpp-pool.md` (tools/p42/tk979/mpp_pool.py).

1. E3 / E4 (IOC at P* after the half trigger — nearest to working): E3 −13 994 $ print / −15 887 $ book, 3 547 trades; wins 992 · +22 319, stops 2 288 · −34 112, small minuses 267 · −2 201; of 100: 28 / 65 / 8 (E4 26 / 34 / 40, −11 446 / −13 964 $); race +7,5 [+4,8; +10,0] above the pool but fill-selected (K1); 36 956 of 41 529 IOC unfilled; «МПП» +65 bps, 27 of 100 saw ≥ +0,5 N (a pool base for the IOC entry is not like-for-like: «база МПП не измерена»).
2. E1 (taker after the eaten burst): −79 859 $ print / −46 649 $ book, 11 706 trades; wins 1 682 · +52 672, stops 10 024 · −132 532; of 100: 14 to the take, 86 stop (pool base 14 / 86); race vs pool −1,7 [−3,3; −0,2], largest of 9 cells −0,4 [−2,0; +1,1], 0 of 9 above zero; E2 −73 970 / −41 332 $.
3. «МПП» E1 beside the no-burst pool (every burst / moment a sample): mean +51,9 vs +26,5 bps, ≥ +0,5 N in 18 vs 12 of 100, adverse before it −19,7 vs −4,6 bps — a bigger excursion, paid for by a bigger adverse move; the money is below zero on both fill models.
4. Wording: (1) «thresholds with a story» — no forced payer observed, the wall is never seen; (2) «event in design, not evaluable on the tape».
5. H-368 = «не решено»: «after the wall» closed on the tape, «into / before the wall» open (book-truth fills, book run); not «идея мертва».
