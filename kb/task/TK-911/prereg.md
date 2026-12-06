## TK-911 prereg — SP7 (spot pair vs futures-only) and SP1 (level present on spot) — definitions before any P&L of the groups

Owner 06.12.2026 (verbatim, В-260): «и генерь на спотах гипотезы» · «моя гипотеза на спотах - если уровень есть на споте - значит и на фьюче нормально пробёьтся».
Written before any P&L split by these groups was computed or looked at.

**Trades.** K0N (cell `cn`) and K5N (cell `c5n`) of the fixed data, exactly the TK-908 set: 2026 = `/data/tk903/run/{hist/<w>,fwd}/<cell>` (m01…n1 + fwd, entry days 01.01–04.12), 2025 = `/data/tk904/run/hist/y01…y12/<cell>`; owned entry days per window; the per-trade МПП / МПУ columns (MFE_tr, MAE_tr, MFE_4h, MAE_save, saved, post) are taken from `/data/tk908/trades.csv` (PS-1181 definitions, minute bars of the futures window cache). Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L; months by entry day (UTC).

**Spot pair.** `/data/spot/list/map.tsv` (TK-907): futures symbol → Binance spot USDT pair (`same` 429, `prefix` 6 = 1000X → X, price × 1000; `alias` 1 = LUNA2 → LUNA; `none` 203). A pair is **listed at signal time** when `/data/spot/list/files.tsv` (the S3 listing of daily spot aggTrades files) has the pair's file for the UTC day of the signal minute.

**SP7.** Group S = the trade's coin has a spot pair listed at signal time; group F = futures-only (no pair, or the pair not listed that day). Descriptive.

**SP1 — «level present on spot».**
- Detector = our engine's level detector (`alpha breakout levels-dump`, `levels::build_levels`, TK-908 CLI) run on **spot 1m klines** with the trade cells' keys: `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 l_days=7 lm=1 lz=1 pp=1 li=1 lr=1 bt=0 pk=0`, side `short` (the same kind of level the trade breaks: a floor). Same window grid (P42_T0, 80 days) as the trade's window.
- Spot minute cache: a separate `.m42` store under `/data/tk911/` built from the TK-907 spot klines zips (open time in µs from 2025 → ms; the bars as on the exchange, nothing else changed), window caches = `bars-ref` references into it. Gate GS: for the 12.2024 days (ms timestamps) the Python-built store decodes equal to the Rust `bars-add` of the same zips; and the futures-side gate of TK-908 (G1, 100 %) already proves the dump = the detector of the trades.
- Flag at the signal minute t (a level alive at t: born ≤ t < end, born after the close of the confirming candle → closed candles only; price = the version at t): **SPOT(X)** = a spot short-side level alive at t with |P_spot × mult / L − 1| ≤ X, L = the trade's level price (`short-setup.csv` role `level`), mult = 1000 for `prefix` pairs else 1. X ∈ {10, 25, 50} bps; **primary X = 25 bps**.
- Groups: **Y(X)** = SPOT(X) true; **N(X)** = spot pair listed and the flag false; trades of group F (SP7) are shown apart as a third group and are not part of the SP1 comparison. A trade whose spot cache has no bar in the 24 h before t is counted as «spot no data» and shown apart.

**Tables (both): per base and year** — months (trades, winrate, Σ $, % of 500 $, Sharpe by day, stops n · Σ $); the year (trades, winrate, Σ $, %, Sharpe by day over all calendar days, dd by daily closes, longest gap); wins / non-stop losses / stops — n · Σ $ · avg; МПП / МПУ (mean MFE_4h in NATR, shares ≥ 5 / 7 / 10 NATR, mean MAE_tr, stop share, stops saved to take 1 by a 3 % stop).

**«Differs» rule (fixed now).** A bucket (S vs F; Y(25) vs N(25)) differs when, in **both** years on K0N and with the same sign on K5N, with ≥ 30 trades in the smaller group per year (else «проверка слепа»):
- (a) Δ mean $ per trade (group − rest) has the same sign in both years and the day-block bootstrap (block ⌈n^{1/3}⌉ days, 2 000 draws) 90 % interval of Δ excludes 0 in both years; or
- (b) stop enrichment: the stop share differs by ≥ 3 pp with the same sign in both years, and the group holding the lower stop share removes stops at ≥ 1,3 × its trade share (п. 46).
X = 10 / 50 bps are descriptive (the plateau check of the primary). Only a «differs» bucket gets ≤ 4 cells drafted as a prereg in the card — not run before the report.

**Trial counter of this task (looks):** SP7 1 split + SP1 3 X → 4 splits × 2 bases × 2 years = 16. Everything is «найдено на этих данных».
