# TK-948 prereg — candidate rules against small losses (written 07.12.2026 after the descriptive dissection, before any candidate was counted)

What was seen before this section (descriptive only, `tools/p42/tk948/extract.py` → `/data/tk948/out/trades.csv`, base Σ = TK-917 to the cent): every small loss (non-stop, net ≤ 0 $) of K0 / K5N in 2025 and 2026 is a return exit (rt) after the level was touched; 87–88 % have no take filled; lot 2 is filled on 75–78 % of them and lot 2 carries 76–83 % of the small-loss $ (K5N 2025 lot 2 −407,8 of −488,8; 2026 −249,5 of −307,3); fees are 45–51 % of the small-loss $; entry distance ≤ 20 bps above the level: K5N 2025 41 small −155 $ vs 43 wins +578 $ (no skip candidate from distance). No candidate below has been computed.

Bases: K0 (`c0`) and K5N (`c5n`) of `/data/tk928/code/cells.txt` (graph `fx300rk-jw33-0221`), 2025 y01–y12, 2026 m01…n1 + fwd, owned entry days as TK-906 / TK-936. Money 500 $ margin, lev 5, p = 3, simple P&L. Lines: stop = engine stop exit; small loss = non-stop ≤ 0 $; win > 0 $.

## Candidates (fixed here; 8 per base)

Engine cells (one batch, binary `/data/tk903/bin/alpha-tk903.ecd4e417` = TK-928; gate: c0 / c5n byte-equal to `/data/tk928/y25|y26/<w>` in every window, else the batch is void):

| id | key added to the base line | mechanism it targets |
|---|---|---|
| E1 | `rf=0.1` | return exit 0,1 % above the level instead of 0,2 % — lot 1 exits below its entry, lot 2 loses ~10 bps less |
| E2 | `rf=0.3` | return exit 0,3 % — fewer whipsaw exits (83–85 % of small losses later reach the take-1 price within 60 min) |
| E3 | `rs=10` | the return must hold 10 s — fewer one-print exits |
| E4 | `xc=1` | the return is triggered only by prints of the side opposite to the exit order |
| E5 | `e2=0.15` | lot 2 at 0,15 % above the level (plan 2.4, TK-936 rung 0,10–0,20) — a better lot-2 price |
| E6 | `w2=30` | lot 2 = 30 % of the stake instead of 50 % |

Static (dump + ticks, no engine; exact under lot independence — base has `s2`, `rd`, `l2s` off):

| id | rule | how counted |
|---|---|---|
| S1 | no lot 2 (lot 1 alone at its 50 % size) | trade $ = lot 1 net |
| S2 | lot 2 own return exit: after the level touch and before lot 2's first take, a print ≥ lot-2 entry × (1 + y), y = 0 bps (S2a) and 10 bps (S2b), closes lot 2 by market (print + 1 bp slip, taker 3,15 bps per leg) | tick replay of lot 2 only; lot 1 unchanged. Method gate first: the same replay with the base threshold (level + 0,2 %) must reproduce the engine lot-2 rt exits (Σ within 2 % on the replayed set) |

## Read-out (every candidate, base-year K0 / K5N × 2025 / 2026)

Stops n · $, small losses n · $, wins n · $ (base → variant), Σ $, ΔΣ, new P&L highs n, longest days without a new high, max dd $, months Δ$ + / −; month table per year for the picked candidate; the trades that changed class (small → win, small → stop, win → small, win → stop) with $.

## Selection and verdict

Pick on 2025: among the 8 candidates, the best ΔΣ on K5N 2025 among those that cut the small-loss $ on K5N 2025. Check on 2026 on K5N and K0. **Pass** = on the check year, both bases: small-loss $ better than base AND stops $ not worse than base by more than the small-loss $ gain AND ΔΣ > 0 AND dd ≤ 1,2 × base. Reverse direction (pick on 2026 K5N → check 2025) reported. A candidate that cuts both cost lines in both years on both bases is reported as such regardless of the pick. Trial count = 8 × 2 bases × 2 years (+ 1 gate); best-of-8 flagged. В-261: this is stage 1 (rule alone); stages 2–3 only for a pass.
