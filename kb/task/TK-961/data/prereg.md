TK-961 critic of TK-960 (e 0,25 «true+») — prereg, written before any number of the new cells.

Cells (engine alpha-tk903.ecd4e417, --ftab @hot, same 23 windows and gate as TK-960 run.sh; tools/p42/tk961/cells.txt): c0, c5n (gate), K0 and K5N with e 0,22 / 0,23 / 0,27 / 0,28 (8 new cells). Existing cells reused, not recomputed: K0 e 0,20 / 0,25 / 0,35 / 0,40 (TK-960 b1), K5N e 0,20 / 0,25 (b3).

Plateau rule (fixed now): e 0,25 is a plateau point on a base if, in BOTH years, every e in {0,22; 0,23; 0,27; 0,28} has Sharpe > base Sharpe AND stops n < base stops n. Max d (перехай) is judged separately: «e 0,25 fixes перехай» holds only if at least 3 of the 4 neighbours also have 2025 max d ≤ base 2025 max d − 50 % of the e 0,25 gain on K0. Otherwise max d of e 0,25 = a peak («пик», false+).
Forward: the bot tree window (fwd), trades with entry 25.11.2026 → last bot data; descriptive only (n small), stops n and small minuses n·$ beside base, no verdict from it.
By-construction check (descriptive, existing TK-960 lists): the «stall 25–30 bps» set = base K0 trades whose level is not traded by e 0,25; the claim «stop-rich in both years» is checked against the set definition.
Night (false−): where the K0N 2026 max-d stretch sits, which removed night trades made the K0 new highs.
Money: engine net × 5, p = 3, simple P&L. Key metrics per year and month as TK-960 (lib.py). Trials: +8 cells.
