#!/usr/bin/env python3
"""TK-1125 (srv): the wick layers in the format of the main page «Сделки» (:8090, the trades-app of TK-741 / TK-776). One fill = one trade of the tab:
`data/runs/wk-<layer>/trades/index.json` + `<i>.json` per fill (minute bars, the entry order e1 and the exit order, NATR30), the same files as `tk741_pagedata.py` writes for a run of the «Конструктор»,
and one tick file per fill `data/book/<COIN>-<entry ms>.json` (format v2 of tk753_book.py: the 1 s / 10 s / tick timeframes of the tab). No page of its own, no UI of its own: the tab opens `#trades/wk-<layer>/0`.

Layers (24): base = kb/task/TK-1125/data/levers/casebook-fills.csv; v1, v2a, v2c2, v3rung, v3exit, v3trig, h2, h3, h1, h2b, h1b, h4, h5, h6, h6c, h7, h8, h9, k1, k23, k8, a9, n1 = the headline setting of a wick-only run (wick_page_layers.json, wick_page_runs.run_fills).
Period for all: entries 14.09.2026 00:00 UTC .. 13.11.2026 23:59 UTC (the period of the runs' per-coin-last-2-months.csv; the base takes the same entry window, its column is `usd_base` of the v1 csv).
BEFORE the tape is read the per-coin $ of every layer is reconciled to its csv column to the cent; one coin off by 0.005 $ = exit 3, nothing is written (neither a layer nor a tick file). After the files are built the index rows are summed per coin again.
The $ of a fill is the stored one (`usd`, 500 $ position, engine nominal 500 $ -> index lev 1: the page shows the $ as they are). The page sums a fill from its `ord` rows and the fees carried in `be_px`
(fees = gross - usd; be_px = entry (1 - fees / 500)); `be` is the true breakeven (long: above the entry). The exporter repeats the page's sum for every fill and counts the fills that do not return the stored $ to the cent.
Side: column `lg` (1 = long, 0 = short; the page of the short base has none and reads every row as a short).
TK-1125 (owner «а че калмана нет на гарфиках»): every trade file also carries `ctr` = the live Kalman centre per second over the tick window of the fill (5 min before the entry .. 2 min after the exit), computed by coin_fit.grid_filter from the
SAME grid start the run used (w0 = the window start D of the fill - WARM, floored to a second; the prints of [D - WARM, ..] from the tick store), one filter per (coin, D). `ctr` = dict(t0 ms of the first second, u price step, c = first value in steps, then differences);
the chart draws the level decided at second s from u_s to u_s+1 s. Check: the centre of the grid at the fill's decision second (t_in - 4 ms) against the stored `centre` of the fill, and against any second of the 60 s before it (a virtual entry stores the centre of the touch second); both counted per layer in check.json, not gated (the base layer stores the window-start centre c0: not comparable).
TK-1125 (owner «диапазонов не вижу. в предыдущей версии были еще какие то линии»): every trade file also carries `bd` = the RUNG LEVELS the layer placed in the window of the fill, per second, from the same grid as `ctr`:
  kind sg (ladder A 40 / 55 / 80 sigma, base: the 5 rungs of the window): centre -/+ m x sigma; kind V (h6 family, V10): the lowest / highest print of the last 10 s -/+ j x V10 (the fastest 1-s range of the 10 s);
  kind E (v3rung): centre -/+ m x (the excursion of the 60-s extreme from the centre). A rung exists only on the seconds the layer was armed (the selector's intervals x the gate of the setting), with a positive finite unit,
  and not closer to the centre than the floor (`fl` sigma: the coin's own p15 of its earlier-wick depth for h6 / h6c / h8 / h9 / k1 / k8 (k23: x 1, its scale changes per window), 15 for v3rung, none for the ladder layers).
  Check (counted per layer in check.json, `band`): a RESTING fill (vid < 2): the rung of its side and multiple at its decision second (t_in - 4 ms), from the exact floats and from the stored integers the chart reads, equals the stored `level`;
  a REACTION fill (vid >= 2, the entry is a taker print after the touch): its `level` is the rung of its side and multiple on some second of the 700 s before the fill.
  Exit kinds: layers whose builder set `how` from the fee fit (h3 h4 h5 h6 h6c h7 h9 k1 k23: 0 = maker exit, else 3) showed every reaction fill (taker entry 3.5 bps + maker exit at the live centre 1.4 bps) as «конец ленты»; here the kind is read from the stored $ (fee 4.9 bps = maker exit, 7.0 = taker exit).
One pass over the tape for all layers of a coin (a coin-day is decoded once). Usage (srv, nice):
  PYTHONPATH=/data/tk1125/code-wick python wick_trades_export.py --page /data/pages/ml [--layers base,v1,...] [--procs 8] [--limit N] [--run-root /data/tk1125/wick-layers/src]
`--limit N` = a smoke on the first N fills of each layer (written to <page>/data/runs/wk-<layer>-smoke, the book into <stage>, never to the page's data/book)."""
import argparse
import datetime as dt
import gzip
import hashlib
import json
import multiprocessing as mp
import os
import pickle
import shutil
import struct
import sys
import time
from math import gcd

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

POS = 500.0                      # $ a position (coin_fit.POS; main() asserts it)
MK, TK = 1.4, 3.5                # bps a leg (coin_fit.MK, TK)
DAY_MS = 86_400_000
MIN_MS = 60_000
PRE_MIN, POST_MIN, WARM_MIN = 1440, 60, 45      # the file holds a day of minute bars before the entry minute and an hour after the exit minute; 45 more minutes before it warm up NATR30 (cut off)
BK_PRE_MS, BK_POST_MS = 5 * MIN_MS, 2 * MIN_MS   # the tick file of a fill: 5 min before the entry .. 2 min after the exit (the wick comes seconds before the fill; the smoke's 15 + 5 min gave 1.9 MB a file)
STAKE_E6 = int(POS * 1e6)
END = os.environ.get("WICK_END", "2026-12-18")  # the last day of the retune books («Мелкий шаг», «4 мс»): their period lines
END_RU = ".".join(END.split("-")[::-1])
START = os.environ.get("WICK_START", "2026-10-01")   # their first day; another stretch of days goes beside them as `<book><WICK_SUFFIX>`
START_RU = ".".join(START.split("-")[:0:-1])
SUFFIX = os.environ.get("WICK_SUFFIX", "")
TICK_GZ = ".gz" if os.environ.get("WICK_GZ") == "1" else ""   # tick files written as `<name>.json.gz` (gzip -6), the page reads either: the disk is small
LAST_DAY = 20_818                  # 2026-12-31 as an epoch day: the tick store of month C (14.11 - 18.12.2026) is read past coin_fit.DAY1 (13.11.2026); a day with no file stays missing
CTR_WARM_MS = 7_200_000          # coin_fit.WARM: the kernel starts each window's filter this long before the window start D
CTR_STEP_MS = 1000               # coin_fit.STEP
CTR_LAT_MS = 4                   # coin_fit.LAT: the level decided at second u rests from u + 4 ms; a fill at t_in uses the second of t_in - 4 ms
CTR_Q = 32                       # the centre is stored in 1/32 of the minute-bar price step (quantisation <= tick / 64)
BAND_Q = 1024                    # the band arrays are integers in units of tick / 1024 (the unit of a rung times a multiple up to 80 stays inside 0.1 tick)
BAND_BACK = 700                  # a reaction fill's rung level is looked for on the seconds [fill - 700 s, fill] (the touch is up to 600 s earlier)
HOW_DERIVED = {"h3", "h4", "h5", "h6", "h6c", "h7", "h9", "k1", "k23", "a9"}   # layer builders that wrote `how` = 0 (maker exit) / 3 (any other) from the fee fit, not the kernel's code
# TK-1125 (В-341, «Центр, как сейчас»): pa / pb = the `onepos` cell of the engine, one row = one POSITION (`pos.f64`), no host cell beside it (beside="");
# TK-1125 (В-340): the layers read from the stored rows of the Rust walker (`alpha-wick equity` writes fills-<cell>.tsv and equity.json per run group): layer -> month, shown cell, the cell drawn beside it, the run group
WALK = {"pa": dict(month="A", cell="ctrl-live-onepos", run="A-onepos", beside=""), "pb": dict(month="B", cell="ctrl-live-onepos", run="B-onepos", beside=""),
        "pc": dict(month="C", cell="ctrl-live-onepos", run="C-onepos", beside=""),   # month C (14.11 - 18.12.2026, В-347): the same onepos cell on the month-C windows
        "ca": dict(month="A", cell="ctrl-live", run="A-size"), "cb": dict(month="B", cell="ctrl-live", run="B"), "d4": dict(month="A", cell="D4", run="A-coin"), "b1": dict(month="A", cell="B1", run="A-coin"),
        "rwb": dict(month="A", cell="stk-rgk0.25-offw-rwB", run="A-size")}
WALK_HOST = "stk-rgk0.25-offw"
WALK_PART = "r0-ph0"
WALK_MONTH = {"A": dict(lo="2026-10-14", hi="2026-11-13", period="входы 14.10.2026 00:00 UTC – 13.11.2026 23:59 UTC"), "B": dict(lo="2026-09-14", hi="2026-10-13", period="входы 14.09.2026 00:00 UTC – 13.10.2026 23:59 UTC"),
              "C": dict(lo="2026-11-14", hi="2026-12-18", period="входы 14.11.2026 00:00 UTC – 18.12.2026 23:59 UTC")}
WALK_KIND = {0: "maker at the target", 1: "taker at arming", 3: "window-end forced taker", 8: "hard stop taker", 9: "hard stop taker", 17: "hard stop taker", 19: "hard stop taker", 20: "hard stop taker"}   # `how` of the walker's rows
# TK-1125 (owner «нужно перевыкладывать» / «нужно помечать сделки которые привели к маржин колу»): the retune books of `alpha-wickentry retune run --marks --dump-fills` (one cell, one phase, the calendar blocks of the tune months only).
# One position (all lots of one coin and side until flat) = one row of the tab, its lots = the fills; the margin labels are the engine's (margin-positions: cross A, isolated B2 / B3 / B5 / B10), the open tail = lots closed by the end of the tape (how 3).
# `dir` = the engine's output (fills.tsv, positions-all.tsv, positions.tsv, marks.tsv); `ref` = the stored run-J files the page is checked against (book.tsv, ddm-months.tsv, ddm-j.md).
RETUNE_ROOT = [""]                  # --retune-root (set in main)
RETUNE = {"rh": dict(cell=32, phase=0, book="edge:32", period="закрытия позиций 01.10.2026 00:00 – 18.12.2026 23:59 UTC (месяцы настройки)", months=(("2026-10", "Октябрь"), ("2026-11", "Ноябрь"), ("2026-12", "Декабрь 1–18")))}
RETUNE_KIND = {0: "maker at the target", 1: "taker at arming", 3: "end of tape", 21: "netted by the opposite fill", 4: "hard stop taker", 30: "macd exit taker", 36: "macd exit taker", 37: "macd exit taker"}   # 36 / 37 = the MACD break of the risk exits (in minus / after the profit level); `how` of `alpha-wickentry`: 0 limit at the live centre, 1 target already through (taker), 3 closed by the end of the tape (600 s after the window), 21 netted
# TK-1125 (owner «очень хочу сделки посмотреть на сайт их надо выгрузить» · «также на сайте надо чтоб был график гистограммы»): the MACD combo books of the host H-J (run J `edge:0`), phase 0, as layers of the same tab; one lot = a trade, its trade file carries
# the 0.25-s MACD series the engine dumped (`--dump-bars`: close, macd, signal, hist) from 60 s before the entry to 60 s after the exit. The cell ids are the combos' (`kb/task/TK-1125/macd-exit/combos/combos-cells-H-J.tsv`; the stop cell 1001 = grid 2, id 1).
MACD_BARS_MS = 250                    # the default bar of the series, ms (macd.rs BUCKET_MS); a layer with `mw` names its own in `bar_ms`
MACD_PRE_MS, MACD_POST_MS = 60_000, 60_000   # a lot's slice of the stretch: 60 s before its entry .. 60 s after its exit (barsdump.rs PRE_MS / POST_MS)
MACD_SPEC = dict(macd=True, phase=0, period=f"закрытия позиций {START_RU}.2026 00:00 – {END_RU} 23:59 UTC (месяцы настройки)", months=())
RETUNE.update({
    "mo": dict(MACD_SPEC, cell=0, book="OFF", what="OFF: книга run J (edge:0) без выхода по MACD, выход лимитом на центре"),
    "ms": dict(MACD_SPEC, cell=1001, book="OFF + stop 0,1 % / 10 с", what="OFF + стоп (лучший из стопов по доходности / просадке): стоп на 0,1 % за экстремумом окна позиции, окно без стопа 10 с после каждой лимитки стороны"),
    "mc2": dict(MACD_SPEC, cell=26, book="C2 best", what="C2 best: MACD как трейл (правило T) вместо тейка, периоды 6 / 52 / 21"),
    "mc4": dict(MACD_SPEC, cell=52, book="C4 best", what="C4 best: MACD как трейл (правило T) или тейк, что раньше, периоды 6 / 39 / 21"),
    "mp": dict(MACD_SPEC, cell=3007, bar_ms=250, book="правило P", what="выход по слому тренда гистограммы (правило P, В-354), свечи 0,25 с, периоды 6 / 52 / 21; стоп 0,1 % после 10 с, тейкер +100 мс и 2 тика, fc=100"),
    "mn": dict(MACD_SPEC, cell=4220, bar_ms=250, book="новый импульс", what="выход 6 / 52 / 21 для всех, повторный вход только на новом импульсе (rn=1); стоп 0,1 % после 10 с, тейкер +100 мс и 2 тика, fc=100"),
    "mh": dict(MACD_SPEC, cell=4224, bar_ms=250, book="плюс ведём", what="как mn, но на сломе позиция в минусе закрывается, а в плюсе ведётся до первого слабеющего бара MACD потока заявок 16 / 64 / 21 или раньше, на первом закрытии бара в нуле или ниже (hs=1, hx=1); стоп 0,1 % после 10 с, тейкер +100 мс и 2 тика, fc=100"),
})
# TK-1125 site, the fourth book (owner «выгрузи пока сделки на сайт и эквити»): the line at 4 ms. Its rows are the kept lots of `book flight --lots` (<retune-root>/lots.tsv: size, exit price and $ at the real book),
# the engine's dump of the cell beside it (<retune-root>/dump) gives the order's life; `series` = False: the dump holds no MACD bars and no log of the rejected sends (the stored wait run), the page counts the MACD from the ticks. One lot = one row of the tab. `# Glue:` carries numbers over, decides none.
RETUNE["w4"] = dict(MACD_SPEC, lots=True, series=False, cell=504, bar_ms=250, book="4 мс",
                    what="вынос от 5 % за 1 с, отскок 2 %, конец той же миллисекунды, одна post-only лимитка на экстремуме, на новом краю не снимается, снимается в конце волны (bl=w), задержка 4 / 4 мс, стоп четверть выноса, выход по слому MACD 12 / 104 / 42, реальная цена")
# the fifth book (owner «я вижу что фильтр монет с говенным шагом чето дал да?»): the same entry on every contract, the deposit only over the price steps under 0.01 % (`--lots-step-under`), exit at our own side's price (`--lots-own`)
RETUNE["w5"] = dict(RETUNE["w4"], cell=3404, book="Мелкий шаг", head="Мелкий шаг",
                    what=RETUNE["w4"]["what"].replace("реальная цена", "стоп уходит не раньше вести об исполнении (4 мс), все контракты, шаг цены вчерашнего дня меньше 0,01 % цены, выход по цене нашей стороны"))
# the sixth book (owner «я про новое. что снизит рисковую нагрузку», H-601): three risk levers together - cell 3405 (order life 1 s on the same clock), size by the $ behind the extreme, half taken at +2.5 %.
# Its lots come from `alpha-look risk-set --stage site`; `<root>/take.tsv` gives the take's moment and price and the rest's exit price (the row's exit price is the two, weighted by coins).
RETUNE["w6"] = dict(RETUNE["w5"], cell=3405, book="Меньше риска", head="Меньше риска",
                    what=RETUNE["w5"]["what"].replace("снимается в конце волны (bl=w)", "снимается через 1 с после выноса (bl=1000)") + "; размер меньше, если между экстремумом и стопом мало $ в стакане; половина снимается лимиткой на +2,5 %; цена выхода в строке — средняя двух частей")
# the same without the take (LS), the page's setting «тейк на половину: нет»: the lots of `--stage site --no-take`
RETUNE["w7"] = dict(RETUNE["w6"], book="Меньше риска, без тейка", head="Меньше риска, без тейка",
                    what=RETUNE["w6"]["what"].replace("; половина снимается лимиткой на +2,5 %; цена выхода в строке — средняя двух частей", "; без тейка"))
# the site's books by setting (owner «на сайт это выкладывай. делай каждый месяц отдельно и все вместе»; `kb/task/TK-1125/site-sets.md`): the lots any counting of `alpha-look assembly --site` took
_SETS = [("w12", "1 · база", "Вход лимиткой на краю выноса на всех монетах с мелким шагом цены, выход по слому цвета (MACD)"),
         ("w11", "2 · + лимитка у края", "1 · база, но заявка стоит на 0,05 % не доходя до края выноса"),
         ("w8", "3 · + лонг на стоячей", "2 и ещё лонг на монетах, стоявших на месте 4 часа"),
         ("w9", "4 · + меньше риска и лимитка на стопе", "3, и заявка живёт 1 с, размер меньше при тонком стакане за краем, на стопе сначала лимитка на 100 мс; часть можно снимать по +2,5 %")]
for _l, _name, _what in _SETS:
    RETUNE[_l] = dict(RETUNE["w5"], book=_name, head=_name, what=_what)
MARGIN_COLS = ["liq_A1", "liq_A2.5", "liq_B2", "liq_B3", "liq_B5", "liq_B10"]
MARGIN_TXT = {"liq_A1": "кросс 1 %", "liq_A2.5": "кросс 2,5 %", "liq_B2": "изол. 2×", "liq_B3": "изол. 3×", "liq_B5": "изол. 5×", "liq_B10": "изол. 10×"}
FLOOR_MODE = {"v3rung": "pool", "h6": "coin", "h6c": "coin", "h8": "coin", "h9": "coin", "k1": "coin", "k23": "coin", "k8": "coin", "a9": "coin", "n1": "coin", "n2": "coin", "e1": "coin", "e2": "coin", "r1": "coin", "r2": "coin"}   # the floor of the rung: pooled 15 sigma, the coin's own p15 of its earlier-wick depth
EVENT_LAYERS = {"r1"}               # layers on event clocks: no 1-s grid, the page gets the centre at every print and the placements of the ladder (wick_r1_page.py)
PER = "C5N"                      # the period code the tab shows in a run (the tab reads `per` of the rows through TR_PER[c5n])
EP_COLS = ["ep", "sym", "lg", "open_ms", "close_ms", "nf", "maxsz", "avg_in", "avg_out", "pnl", "kind", "n_forced", "n_stop", "fills"]   # the episodes of a walker layer (В-341): one row per position from net flat to net flat, read from `episodes-<cell>.tsv` of `alpha-wick equity`
COLS = ["i", "per", "sym", "entry_ms", "exit_ms", "entry_px", "exit_px", "lvl", "kind", "pnl", "cluster", "f", "c_t0", "c_n", "be_px", "be", "mfe", "mae", "live", "lots", "lg"]

# layer id -> (run label of the tab, tab text, one-line description for the header of the tab)
LAYERS = {
    "pa": ("wk-pa", "Фитили · одна позиция · месяц A", "ctrl-live с одной позицией на монету, месяц A (входы 14.10 – 13.11.2026), часть r0-ph0: новая заявка на открытую позицию — добавка в неё, один выход лимитом по живому центру на всю позицию; строка = позиция движка (входы, добавки, выход, итог)"),
    "pb": ("wk-pb", "Фитили · одна позиция · месяц B", "ctrl-live с одной позицией на монету, месяц B (входы 14.09 – 13.10.2026), часть r0-ph0: те же правила, что в месяце A; строка = позиция движка (входы, добавки, выход, итог)"),
    "pc": ("wk-pc", "Фитили · одна позиция · месяц C", "ctrl-live с одной позицией на монету, месяц C (входы 14.11 – 18.12.2026), часть r0-ph0: те же правила, что в месяцах A и B; строка = позиция движка (входы, добавки, выход, итог)"),
    "ca": ("wk-ca", "Фитили · ctrl-live · месяц A", "ctrl-live, месяц A (входы 14.10 – 13.11.2026), часть r0-ph0: ступени базы лимитами, выход лимитом по живому центру, без стопа; позиция, что не вышла к концу окна + 660 с, закрывается тейкером («принудительное закрытие»)"),
    "cb": ("wk-cb", "Фитили · ctrl-live · месяц B", "ctrl-live, месяц B (входы 14.09 – 13.10.2026), часть r0-ph0: те же правила, что в месяце A; позиция, что не вышла к концу окна + 660 с, закрывается тейкером («принудительное закрытие»)"),
    "d4": ("wk-d4", "Фитили · D4 · пауза 24 ч после дня −4 R · месяц A", "D4 на хосте S (stk-rgk0.25-offw): когда сумма закрытых стопок монеты за день (UTC) дошла до −4 R (1 R = 1 % капитала монеты), монета не торгует 24 ч; месяц A, часть r0-ph0"),
    "b1": ("wk-b1", "Фитили · B1 · стоп-лист −3 R · месяц A", "B1 на хосте S (stk-rgk0.25-offw): когда сумма закрытых стопок монеты с начала месяца дошла до −3 R, монета до конца месяца не торгует; месяц A, часть r0-ph0"),
    "rwb": ("wk-rwb", "Фитили · stk-rwB · веса ступеней · месяц A", "stk-rwB на хосте S (stk-rgk0.25-offw): размер заявки по ступени w = 1 + a (1 − 2 j / 9), a = −0,5, глубокие ступени тяжелее (0,5 … 1,5 × 500 $, сумма весов лесенки прежняя); месяц A, часть r0-ph0"),
    "v1": ("wk-v1", "Фитили · v1 · выход 600 с", "v1: живая лесенка A (40 / 55 / 80 σ от живого центра), вооружено при диапазоне за 1 с ≥ 1,5 σ, выход тейкером через 600 с"),
    "v2a": ("wk-v2a", "Фитили · v2 · цель a", "v2, правило a: те же входы, выход лимитом по живому центру Калмана, без тайм-аута"),
    "v2c2": ("wk-v2c2", "Фитили · v2 · затухание c2", "v2, правило c2: выход по живому центру, но тейкером, когда всплеск затух"),
    "v3rung": ("wk-v3rung", "Фитили · v3 · ступени всплеска", "v3: ступени входа от размаха всплеска (burst), выход по живому центру"),
    "v3exit": ("wk-v3exit", "Фитили · v3 · выход на возврате", "v3: выход тейкером, когда цена вернулась и реакция на возврат погасла"),
    "v3trig": ("wk-v3trig", "Фитили · v3 · вход по триггеру", "v3: вход только когда сработал триггер (диапазон за 1 с / 10 с против собственной медианы)"),
    "h2": ("wk-h2", "Фитили · H2 · продажи первыми", "H2: продажи как в v2, покупки только пока медленный центр (экспонента 1/600 с) не падает за последние 300 с; выход по живому центру"),
    "h3": ("wk-h3", "Фитили · H3 · профиль монеты", "H3: вход (касание или виртуальный после паузы), цель на доле возврата и ступени выбираются по собственным прошлым сделкам монеты (walk-forward); напечатано через лимит ≥ 500 $"),
    "h1": ("wk-h1", "Фитили · H1 · жизнь всплеска", "H1: нет повторного входа, пока лента всплеска не затухла; цель позиции, у которой всплеск жив дольше собственного времени затухания монеты, переносится на ближайший отскок (лимит, не стоп)"),
    "h2b": ("wk-h2b", "Фитили · H2b · переключатель по монете", "H2b: покупки как в v2, пока ни одна из прежних (виртуальных) покупок монеты в этом режиме не под водой; иначе только пока медленный центр (экспонента 1/600 с) не падает за последние 300 с; продажи и выход как в v2"),
    "h1b": ("wk-h1b", "Фитили · H1b · блок под водой", "H1b: стопка той же стороны не пополняется, пока она под водой и лента всплеска жива; цель позиции, у которой всплеск жив дольше собственного медианного времени удержания монеты, переносится на ближайший отскок"),
    "h4": ("wk-h4", "Фитили · H4 · вход после паузы", "H4: вход тейкером через 4 мс после первой секунды (1 или 3 с) без нового экстремума после касания лесенки; режим входа выбирается по собственным прошлым сделкам монеты (walk-forward); выход как в v2; напечатано через цену входа ≥ 500 $"),
    "h5": ("wk-h5", "Фитили · H5 · быстрый центр", "H5: ступени на быстром центре (3 или 10 с) или виртуальный лимит после рывка последней секунды выше собственного квантиля монеты (0,90 / 0,99); вариант выбирается по собственным прошлым сделкам монеты (walk-forward); выход по живому центру"),
    "h6": ("wk-h6", "Фитили · H6 · глубина от хода всплеска", "H6: ступени лимитов от скорости идущего всплеска (j × самая быстрая секунда за 10 с за крайней ценой), нижняя граница и набор ступеней свои у каждой монеты (walk-forward); выход по живому центру"),
    "h6c": ("wk-h6c", "Фитили · H6c · своя граница, без правила ступеней", "H6c: ступени лимитов от скорости идущего всплеска (как H6), нижняя граница своя у каждой монеты (walk-forward), все ступени включены — без правила отключения ступеней; выход по живому центру"),
    "h7": ("wk-h7", "Фитили · H7 · размер по печати", "H7: те же входы и выходы, что v2, но размер заявки и засчитанная часть — доля напечатанного через уровень (10 %, до 2 000 $), размер монеты из её прошлых печатей"),
    "h8": ("wk-h8", "Фитили · H8 · глубина H6 + блок H1", "H8: ступени лимитов как в H6 (j × самая быстрая секунда за 10 с за крайней ценой, нижняя граница и набор ступеней свои у каждой монеты) и нет повторного входа той же стороны, пока лента всплеска не затухла (блок H1); выход по живому центру"),
    "h9": ("wk-h9", "Фитили · H9 · потолок стопки", "H9: ступени H6c (от скорости идущего всплеска, нижняя граница своя у каждой монеты, все ступени включены, выход по живому центру) и потолок стопки: заявка стороны не берётся, пока у монеты уже открыто 3 позиции этой стороны (решение в момент входа по открытым позициям; заявки внутри 4 мс стоят)"),
    "k1": ("wk-k1", "Фитили · K1 · свой счёт монеты", "K1: ступени H6c (от скорости идущего всплеска, нижняя граница своя у каждой монеты, все ступени включены, выход по живому центру) на всех вооружённых окнах; монета пропускает окно, когда её собственные закрытые до начала окна сделки H6c (не меньше 10) в сумме в минусе (счёт монеты считается и по пропущенным окнам)"),
    "k23": ("wk-k23", "Фитили · K2+K3 · граница и вход по монете", "K2+K3: ступени H6c; на каждой монете в момент окна по её прежним закрытым сделкам выбираются масштаб нижней границы (× 0,5 / × 1 / × 2) и режим входа (лимит в покое или реакция на возврат); пока у монеты меньше 10 прежних сделок H6c, берётся H6c; выход по живому центру"),
    "k8": ("wk-k8", "Фитили · K8 · тейк и стоп по монете", "K8: ступени H6c (от скорости идущего всплеска, нижняя граница своя у каждой монеты, все ступени включены) и выход, который выбирается по монете в момент заявки: по живому центру, лимитный тейк на 1 или 2 скорости ноги (V₁₀) выше входа, стоп тейкером на 2 расстояния от входа до центра, или тейк со стопом; выбор — по сумме результатов прежних сделок этой монеты (20 последних, закрытых при любом из правил к моменту решения), по живому центру, пока таких сделок меньше 10; освободившаяся ступень заново ставится в следующую секунду после тейка или стопа"),
    "a9": ("wk-a9", "Фитили · A9 · шаг перестановки, один ордер на цену", "A9: ступени H6c; лимит переставляется, только когда его цель сдвинулась не меньше чем на 20 % своего расстояния до цены (дальние ступени стоят, ближние следуют), не меньше одного тика; выход по живому центру; ступени, схлопнувшиеся в одну цену, — один ордер и одна сделка (не задвоено)"),
    "n1": ("wk-n1", "Фитили · N1 · без глупостей", "N1: ступени H6c с четырьмя механическими защитами от глупостей: не больше двух позиций одной стороны по монете (ступени не набирают стопку против идущего всплеска); не входить, когда цель уже пройдена, и ставить ступень заново только в следующую секунду; одна позиция на цену (слипшиеся ступени — один ордер); стоп на 2 расстояния от входа до центра, а стоп одной позиции закрывает всю стопку стороны и выключает сторону до конца окна"),
    "n2": ("wk-n2", "Фитили · N2 · одна позиция, без повторного входа", "N2: ступени H6c; не больше одной позиции стороны по монете одновременно; одна позиция на цену (слипшиеся ступени — один ордер); ступень, из которой вышли, до конца окна заново не включается"),
    "e1": ("wk-e1", "Фитили · E1 · база + стоп 4 расстояния", "E1: ступени H6c; одна ступень — один вход в окне (без повторного входа); цель уже пройдена — вход отклонён; одна позиция на цену по всем открытым позициям монеты через окна; выход по живому центру плюс стоп на 4 расстояния от входа до центра (тейкер)"),
    "e2": ("wk-e2", "Фитили · E2 · база + центр заморожен на 30 с", "E2: ступени и вход как в E1 (одна ступень — один вход в окне; цель уже пройдена — вход отклонён; одна позиция на цену по всем открытым позициям монеты); выход — лимит на центре, замороженном за 30 с до решения (не живой), без таймаута; что не вышло — тейкером в конце ленты"),
    "r1": ("wk-r1", "Фитили · R1 · события вместо секундной сетки", "R1: ступени H6c на часах событий (без секундной сетки): центр обновляется на каждой печати с памятью 5 с, ворота (диапазон за 1 с не меньше 1,5 σ) проверяются на каждой печати, лимиты ставятся на печати, открывшей ворота, плюс 4 мс, и держатся 8 с; одна ступень — один вход в окне; цель уже пройдена — вход отклонён; одна позиция на цену по всем открытым позициям монеты; выход — лимит на живом центре того же часа, без таймаута; что не вышло — тейкером в конце ленты"),
    "r2": ("wk-r2", "Фитили · R2 · глубина в %, окно ноги, ворота подхода", "R2: ступени H6c на секундной сетке E1 с тремя изменениями: окно ноги 60 с вместо 10 с (экстремум и единица V ступеней), нижняя граница — 2 % цены вместо p15 монеты (ступень ближе 2 % цены к центру не ставится), ворота подхода — доля хода за 5 с в ходе за 30 с не меньше 0,33 (иначе секунда выключена); одна ступень — один вход в окне; цель уже пройдена — вход отклонён; одна позиция на цену по всем открытым позициям монеты; выход — лимит на живом центре, без таймаута; что не вышло — тейкером в конце ленты"),
    "rh": ("wk-rh", "Фитили · retune · run H best (edge:32) · 01.10 – 18.12.2026", "retune run H best (edge:32), фаза 0, месяцы настройки 01.10 – 18.12.2026"),
    "mo": ("wk-macd-off", "Фитили · MACD · H-J OFF · 01.10 – 18.12.2026", "MACD-комбо, хост H-J: OFF, фаза 0, месяцы настройки 01.10 – 18.12.2026"),
    "ms": ("wk-macd-stop", "Фитили · MACD · H-J OFF + стоп 0,1 % · 01.10 – 18.12.2026", "MACD-комбо, хост H-J: OFF + стоп 0,1 % / 10 с, фаза 0, месяцы настройки 01.10 – 18.12.2026"),
    "mc2": ("wk-macd-c2", "Фитили · MACD · H-J C2 best · 01.10 – 18.12.2026", "MACD-комбо, хост H-J: C2 best (трейл MACD 6/52/21), фаза 0, месяцы настройки 01.10 – 18.12.2026"),
    "mc4": ("wk-macd-c4", "Фитили · MACD · H-J C4 best · 01.10 – 18.12.2026", "MACD-комбо, хост H-J: C4 best (трейл MACD 6/39/21 или тейк), фаза 0, месяцы настройки 01.10 – 18.12.2026"),
    "mp": ("wk-macd-p", "Фитили · MACD · слом тренда · 01.10 – 18.12.2026", "Выход по слому тренда гистограммы (правило P), 0,25 с, 6 / 52 / 21, фаза 0, без LYNUSDT"),
    "mn": ("wk-macd-n", "Фитили · MACD · новый импульс · 01.10 – 18.12.2026", "Выход 6 / 52 / 21 для всех, повторный вход только на новом импульсе, фаза 0, без LYNUSDT"),
    "w4": ("wk-line4", f"Фитили · линия 4 мс · {START_RU} – {END_RU}", "Линия 4 мс: лимитка на экстремуме выноса, выход по слому MACD 12 / 104 / 42, реальная цена, сетка 1 из 4"),
    "w6": ("wk-risk", f"Фитили · меньше риска · {START_RU} – {END_RU}", "Три рычага риска вместе: заявка 1 с, размер по стакану за экстремумом, половина по +2,5 %; сетка 1 из 4"),
    "w7": ("wk-risk-ls", f"Фитили · меньше риска, без тейка · {START_RU} – {END_RU}", "Заявка 1 с и размер по стакану за экстремумом, без тейка; сетка 1 из 4"),
    "w12": ("wk-v1", f"Фитили · 1 · база · {START_RU} – {END_RU}", "Сетка 1 из 4"),
    "w11": ("wk-v2", f"Фитили · 2 · лимитка у края · {START_RU} – {END_RU}", "Сетка 1 из 4"),
    "w8": ("wk-v3", f"Фитили · 3 · лонг на стоячей · {START_RU} – {END_RU}", "Сетка 1 из 4"),
    "w9": ("wk-v4", f"Фитили · 4 · меньше риска, лимитка на стопе · {START_RU} – {END_RU}", "Сетка 1 из 4"),
    "w5": ("wk-step", f"Фитили · мелкий шаг · {START_RU} – {END_RU}", "Тот же вход, что «4 мс», на всех монетах с шагом цены меньше 0,01 % цены, сетка 1 из 4"),
    "mh": ("wk-macd-s", "Фитили · MACD · плюс ведём · 01.10 – 18.12.2026", "Новый импульс; на сломе минус закрывается, плюс ведётся до слома MACD потока заявок 16 / 64 / 21 или до возврата в ноль, фаза 0, без LYNUSDT"),
}
for _k in ("w5", "w6", "w7"):                                                # the books of the site the page asks for by the stretch's suffix
    LAYERS[_k] = (LAYERS[_k][0] + SUFFIX, *LAYERS[_k][1:])
# the exit kinds of the layers -> (kind code, the label of the «Тип выхода» column, the role / label of the exit order, its type)
KIND = {
    "maker at the target": ("tgt", "лимит на цели", "take1", "limit"),
    "taker at arming": ("arm", "тейкер: цель уже пройдена", "цель пройдена (тейкер)", "market"),
    "time-out taker": ("tmo", "тейкер: тайм-аут", "тайм-аут (тейкер)", "market"),
    "end of tape": ("end", "закрытие тейкером: конец окна", "exit", "market"),
    "taker exit (rule not stored)": ("tkr", "тейкер (правило выхода не сохранено)", "тейкер (правило не сохранено)", "market"),
    "cancel-and-exit taker": ("cx", "отмена и выход тейкером", "отмена и выход (тейкер)", "market"),
    "hard stop taker": ("stop", "жёсткий стоп, тейкер", "stop", "stop"),
    "macd exit taker": ("macd", "выход по MACD, тейкер", "выход MACD (тейкер)", "market"),
    "fade exit taker": ("fade", "тейкер: всплеск затух", "затухание всплеска (тейкер)", "market"),
    "return-reaction cut taker": ("rcut", "тейкер: реакция на возврат", "реакция на возврат (тейкер)", "market"),
    "stall / trail cut taker": ("scut", "тейкер: застой или трейл", "застой или трейл (тейкер)", "market"),
    "window-end forced taker": ("forced", "принудительное закрытие: конец окна + 660 с, тейкер", "принудительное закрытие (тейкер)", "market"),
    "maker at the pulled target": ("pull", "лимит на ближайшем отскоке", "take1", "limit"),
    "netted by the opposite fill": ("net", "сведена встречной заявкой (по цене встречной)", "netted (по встречной)", "market"),
}


def usd_parts(sd, p_in, p_out, kind, pos=POS):
    """gross $ and the two $ the stored value may equal (entry leg maker / taker; the exit leg maker only for the target) -> (gross, usd with a maker entry, usd with a taker entry). pos = the $ of the position (500; H7 sizes a fill)."""
    gross = sd * (p_out - p_in) / p_in * pos
    fo = MK if kind in ("maker at the target", "maker at the pulled target", "netted by the opposite fill") else TK
    return gross, gross - (MK + fo) * pos / 1e4, gross - (TK + fo) * pos / 1e4


# ------------------------------------------------------------------ minute bars
def day_minutes(t, p, notional, day):
    """The prints of one UTC day -> (o, h, l, c int64 e8, qv $ float, pres bool), 1440 minutes."""
    o = np.zeros(1440, np.int64)
    h, l, c = o.copy(), o.copy(), o.copy()
    qv = np.zeros(1440)
    pres = np.zeros(1440, bool)
    if len(t):
        mi = (t - day * DAY_MS) // MIN_MS
        st = np.flatnonzero(np.concatenate([[True], mi[1:] != mi[:-1]]))
        en = np.concatenate([st[1:], [len(mi)]])
        mm = mi[st]
        o[mm], c[mm] = p[st], p[en - 1]
        h[mm], l[mm] = np.maximum.reduceat(p, st), np.minimum.reduceat(p, st)
        qv[mm] = np.add.reduceat(notional, st)
        pres[mm] = True
    return o, h, l, c, qv, pres


def pack_bars(o, h, l, c, qv, pres):
    """Minute bars m0..m1 -> the integer columns of the page (tk741_pagedata.pack_bars): prices in steps of the gcd of all prices, open vs the previous close, high vs max(open, close), low vs min(open, close),
    close vs open; q in cents; g = the minutes without a print (their columns are 0, the price is the last close)."""
    vals = np.concatenate([o[pres], h[pres], l[pres], c[pres]])
    tick = max(int(np.gcd.reduce(vals)) if len(vals) else 1, 1)
    o, h, l, c = (np.where(pres, a, 0) // tick for a in (o, h, l, c))
    idx = np.where(pres, np.arange(len(c)), 0)
    np.maximum.accumulate(idx, out=idx)
    ff = np.where(np.cumsum(pres) > 0, np.where(pres, c, 0)[idx], 0)
    prev = np.empty_like(c)
    prev[0], prev[1:] = 0, ff[:-1]
    do = np.where(pres, o - prev, 0)
    dh = np.where(pres, h - np.maximum(o, c), 0)
    dl = np.where(pres, np.minimum(o, c) - l, 0)
    dc = np.where(pres, c - o, 0)
    assert (dh >= 0).all() and (dl >= 0).all(), "a minute with max / min inside the body"
    q = np.where(pres, np.rint(qv * 100.0), 0).astype(np.int64)
    return dict(v=1, n=int(len(c)), tick=tick, o=do.tolist(), h=dh.tolist(), l=dl.tolist(), c=dc.tolist(), q=q.tolist(), g=np.nonzero(~pres)[0].tolist())


def natr30(h, l, c, pres):
    """NATR30 as the engine (tk727_lib.natr), known at minute k = the value of the closed minute k - 1 -> int array in 1e-5 of the price fraction, -1 = none."""
    import tk727_lib as L727
    nv = L727.natr(dict(h=h.astype(np.float64), l=l.astype(np.float64), c=c.astype(np.float64), pres=pres), 30)
    known = np.concatenate([[np.nan], nv[:-1]])
    return np.where(np.isfinite(known), np.rint(known * 1e5), -1).astype(np.int64)


# ------------------------------------------------------------------ ticks
def pack_ticks(t, p, q, s, qd, lo):
    """tk753_book.pack_ticks: t = ms from `lo` (differences), p = steps g of the price differences (first price px0 e8), q = quantity x 10^-qd, s = '0' / '1' of the aggressor."""
    g = 0
    for i in range(1, len(p)):
        g = gcd(g, abs(p[i] - p[i - 1]))
    g = g or 1
    out = dict(n=len(t), px0=p[0] if p else 0, g=g, qd=qd, t=[], p=[], q=q, s="".join(map(str, s)))
    pt = lo
    for x in t:
        out["t"].append(x - pt)
        pt = x
    pp = p[0] if p else 0
    for x in p:
        out["p"].append((x - pp) // g)
        pp = x
    return out


def unpack_ticks(tr, lo):
    """The decoder of lib/book.ts decodeBook, in python (the tests and the checks)."""
    tt, pp, g = lo, tr["px0"], tr["g"]
    t, p = [], []
    for i in range(tr["n"]):
        tt += tr["t"][i]
        pp += tr["p"][i] * g
        t.append(tt)
        p.append(pp)
    return t, p


def read_day_full(path, day):
    """One `.tk` day of the tick store -> (t ms, price e8, quantity int in 10^-qd, bm 0/1, qd) or None. ev_tape.read_day_file with the integer quantity and the aggressor kept."""
    import pyarrow as pa
    import ev_tape as E
    try:
        with open(path, "rb") as f:
            head = f.read(E.HEAD_LEN)
            if len(head) < E.HEAD_LEN or head[:4] != b"TK42":
                return None
            ver, _size, _ms, _mn, n = struct.unpack_from("<IQqII", head, 4)
            if ver != 2:
                return None
            raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
            qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
            if flags & (E.F_PX_INEXACT | E.F_QTY_BAD | E.F_QTY_F64) or qty_dec > 18:
                return None
            body, qbody = f.read(comp_a), f.read(comp_q)
        if len(body) != comp_a or len(qbody) != comp_q:
            return None
        t, p, bm, ok = E._decode_a(np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8), n, day * DAY_MS)
        if not ok:
            return None
        q, ok = E._decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
        if not ok:
            return None
    except (OSError, pa.ArrowInvalid):
        return None
    return t, p, q.astype(np.int64), bm, int(qty_dec)


class CoinDays:
    """The days of one coin from the tick store, decoded once (the last 4 kept): the raw prints and the minute bars of a day."""

    def __init__(self, sym):
        import coin_fit as cf
        self.cf, self.sym, self.raw, self.mn = cf, sym, {}, {}

    def day(self, d):
        if d not in self.raw:
            r = None
            if self.cf.DAY0 <= d <= LAST_DAY:
                date = (self.cf.EPOCH + dt.timedelta(days=d)).isoformat()
                path = f"{self.cf.ROOT}/{self.sym}/{self.sym}-{date}.tk"
                r = read_day_full(path, d) if os.path.exists(path) else None
            self.raw[d] = r
            for old in [x for x in self.raw if x < d - 3]:
                self.raw.pop(old, None)
                self.mn.pop(old, None)
        return self.raw[d]

    def minutes(self, d):
        if d not in self.mn:
            r = self.day(d)
            if r is None:
                self.mn[d] = (np.zeros(1440, np.int64),) * 4 + (np.zeros(1440), np.zeros(1440, bool))
            else:
                t, p, q, _bm, qd = r
                self.mn[d] = day_minutes(t, p, p.astype(np.float64) / 1e8 * q.astype(np.float64) / 10.0 ** qd, d)
        return self.mn[d]

    def bars(self, a_min, b_min):
        """Minutes [a_min, b_min) (minute numbers since the epoch) -> (o, h, l, c, qv, pres) over the days they touch."""
        parts = [self.minutes(d) for d in range(a_min * MIN_MS // DAY_MS, (b_min * MIN_MS - 1) // DAY_MS + 1)]
        cat = [np.concatenate([x[k] for x in parts]) for k in range(6)]
        s = a_min - (a_min * MIN_MS // DAY_MS) * 1440
        return [x[s:s + (b_min - a_min)] for x in cat]

    def prints(self, lo, hi):
        """The prints of [lo, hi] ms -> (t, p, q, bm, qd, missing days)."""
        ts, ps, qs, bs, qds, miss = [], [], [], [], [], []
        for d in range(lo // DAY_MS, hi // DAY_MS + 1):
            r = self.day(d)
            if r is None:
                miss.append((self.cf.EPOCH + dt.timedelta(days=d)).isoformat())
                continue
            t, p, q, bm, qd = r
            i, j = np.searchsorted(t, [lo, hi], side="left")[0], np.searchsorted(t, hi, side="right")
            ts.append(t[i:j]), ps.append(p[i:j]), qs.append(q[i:j]), bs.append(bm[i:j]), qds.append(qd)
        if not ts:
            return np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0, np.uint8), 0, miss
        qd = max(qds)
        qs = [q * 10 ** (qd - k) for q, k in zip(qs, qds)]
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(qs), np.concatenate(bs), qd, miss


# ------------------------------------------------------------------ the page's own arithmetic, repeated
def fill_sum(ords, fees, lg):
    """lib/orders.ts fillRows (with the side): per exit fill  size * dir * (e - px) / e - fees * size / sum(size of the exits), dir = +1 short, -1 long. ords = the `ord` rows of the trade file."""
    d = -1.0 if lg else 1.0
    f = [o for o in ords if o[4] == "f" and o[11] > 0]
    entry = {o[1]: o[6] / 1e8 for o in f if o[0] in ("e1", "e2")}
    ex = [o for o in f if o[0] not in ("e1", "e2")]
    tot = sum(o[11] / 1e6 for o in ex)
    s = 0.0
    for o in ex:
        e, sz = entry.get(o[1]), o[11] / 1e6
        s += (sz * d * (e - o[6] / 1e8) / e if e else 0.0) - (fees * sz / tot if tot > 0 else 0.0)
    return s


def ords_of(f, off, entry_market):
    """The orders of one fill: the entry e1 (a resting limit at the rung, or a market order of a virtual rung), the exit in the role of its kind."""
    code, _lab, role, typ = KIND[f["kind"]]
    ti, to = int(f["t_in"]) - off, int(f["t_out"]) - off
    pin, pout = int(round(f["pin"] * 1e8)), int(round(f["pout"] * 1e8))
    stake = int(round(f.get("pos", POS) * 1e6))                  # the size of the position in $ x 1e6 (500 $ unless H7 sized the order)
    e1 = ["e1", 0, "market" if entry_market else "limit", 1000, "f", ti, pin, "", 0, [ti, pin, 0], 1000, stake]
    start = ti if role == "take1" or role == "stop" else to      # the target / the stop rests from the entry; a taker exit exists at its own ms
    ex = [role, 0, typ, 1000, "f", to, pout, "stop" if role == "stop" else "", 0, [start, pout, 0], 1000, stake]
    return [e1, ex]


def centre_grid(cd, cache, D, hi_ms, needs=()):
    """The Kalman grid of one window of one coin: dict(w0, c, sg, y, + the arrays the band kinds need: r1 r10 (1-s / 10-s range before the second), n1 n10, lo10 hi10 v10 (family V), eb es (family E)) or None (no prints).
    Cached per D; hi_ms = the latest ms any fill of the window needs."""
    if D in cache:
        return cache[D]
    import coin_fit as cf
    w0 = ((int(D) - CTR_WARM_MS) // CTR_STEP_MS) * CTR_STEP_MS
    t, p, _q, _bm, _qd, _miss = cd.prints(w0, int(hi_ms))
    res = None
    if len(t) >= 10:
        ns = (int(hi_ms) - w0) // CTR_STEP_MS + 1
        tt, pp = np.ascontiguousarray(t, dtype=np.int64), np.ascontiguousarray(p, dtype=np.float64) / 1e8
        y, c, sg = cf.grid_filter(tt, pp, w0, ns)
        res = dict(w0=w0, c=c, sg=sg, y=y)
        if needs:
            import wick_page_runs as runs
            ns1 = len(c)
            res["r1"], res["r10"] = runs.move_ranges(tt, pp, w0, ns1)
            if "trig" in needs:
                res["n1"], res["n10"] = runs.move_counts(tt, w0, ns1)
            if "V10" in needs:
                res["lo10"], res["hi10"], res["v10"] = runs.burst_v(tt, pp, w0, ns1, y, 10)
            if "E60" in needs:
                res["eb"], res["es"] = runs.burst_excursions(tt, pp, w0, ns1, y, c, 60)
    cache[D] = res
    return res


def centre_of_fill(grid, f, tick_e8):
    """-> (ctr dict or None, ok: 1 when the centre of the grid at the decision second of the fill equals the stored centre to 1e-9 relative, number of seconds, first second, end second)."""
    if grid is None:
        return None, 0, 0, 0, 0
    w0, c = grid["w0"], grid["c"]
    s_lo = max(0, (int(f["t_in"]) - BK_PRE_MS - w0) // CTR_STEP_MS)
    s_hi = min(len(c), (int(f["t_out"]) + BK_POST_MS - w0) // CTR_STEP_MS + 2)
    if s_hi <= s_lo:
        return None, 0, 0, 0, 0
    u = max(tick_e8, 1) / 1e8 / CTR_Q
    q = np.rint(c[s_lo:s_hi] / u).astype(np.int64)
    d = np.concatenate([q[:1], np.diff(q)])
    s_in = (int(f["t_in"]) - CTR_LAT_MS - w0) // CTR_STEP_MS
    tol = 1e-9 * abs(f["centre"])
    ok = int(0 <= s_in < len(c) and abs(float(c[s_in]) - f["centre"]) <= tol)
    a = max(0, s_in - 60)
    if 0 <= s_in < len(c) and bool((np.abs(c[a:s_in + 1] - f["centre"]) <= tol).any()):
        ok |= 2
    return dict(t0=int(w0 + s_lo * CTR_STEP_MS), u=u, c=d.tolist()), ok, int(s_hi - s_lo), int(s_lo), int(s_hi)


# ------------------------------------------------------------------ the rung bands
def band_spec_of(layer, spec):
    """The rung family of a layer: kind sg (centre -/+ m x sigma), V (the 10-s extreme -/+ j x V10), E (centre -/+ m x the excursion of the 60-s extreme), the multiples, the gate of the setting, the floor mode."""
    if layer == "base":
        return dict(kind="sg", mult=None, gate=None, floor="none", dfloor=0.0)
    if layer in WALK or layer in RETUNE:                                 # no rung band: the walker's fills carry the level and the centre, not the per-second rungs of an armed selector
        return dict(kind="none", mult=None, gate=None, floor="none", dfloor=0.0)
    rg = spec["rungs"]
    if layer in EVENT_LAYERS:
        return dict(kind="P", mult=[float(m) for m in rg["mult"]], gate=spec["gate"], floor="coin", dfloor=0.0)
    return dict(kind="sg" if rg["kind"] == "sg" else rg["fam"], mult=[float(m) for m in rg["mult"]], gate=spec["gate"], floor=FLOOR_MODE.get(layer, "none"), dfloor=float(rg.get("dfloor", 0.0)))


def coin_floor(depth_known, q=15.0):
    """wick_burst.coin_floor: the q-quantile of the finite positive depths (sigma) of the coin's earlier known wicks, None when there is none."""
    d = depth_known[np.isfinite(depth_known) & (depth_known > 0)]
    return float(np.percentile(d, q)) if len(d) else None


def act_of(g, ctx, gate, D):
    """Per second of the grid: 1 when the layer is armed (the selector's intervals x the gate of the setting)."""
    import wick_page_runs as runs
    ns1 = len(g["c"])
    sel = runs.selector_mask(ctx["armed"], g["w0"], ns1)
    if gate is None:
        return sel
    st = runs.gate_state(gate, g["r1"], g["r10"], g.get("n1"), g.get("n10"), g["sg"], ctx["tick"], D, ctx["wend"], g["w0"], ns1)
    return (sel * st).astype(np.int8)


def band_note(layer, bs, fl):
    """The text of the «диапазоны» button of the chart: exactly what is drawn for this layer, and what is not."""
    k = bs["kind"]
    if layer == "base":
        t = "Ступени базы по секундам: живой центр ∓ m × σ, m — пять ступеней окна из прошлых всплесков монеты; существуют, пока включён отбор (24 ч после всплеска), без условия на диапазон секунды."
    elif k == "sg":
        ms = " / ".join(f"{m:g}" for m in bs["mult"])
        g = bs["gate"]
        t = f"Ступени по секундам: живой центр ∓ m × σ, m = {ms}; существуют, пока включён отбор монет и " + ("сработал триггер входа (диапазон секунды против собственной истории монеты)." if g.get("kind") == "trig" else f"диапазон за последнюю секунду ≥ {g['k']:g} σ.")
    elif k == "V":
        t = ("Ступени по секундам: за крайней ценой последних 10 с на j × V₁₀ (V₁₀ — самая быстрая секунда за 10 с), j = " + " / ".join(f"{m:g}" for m in bs["mult"]) + f"; нет ступени ближе к центру, чем граница монеты {fl:.1f} σ" +
             (" (у слоя K2+K3 масштаб границы меняется по окнам × 0,5 / × 1 / × 2 — здесь × 1)" if layer == "k23" else "") + "; существуют, пока включён отбор монет и диапазон за секунду ≥ 1,5 σ.")
    else:
        t = ("Ступени по секундам: живой центр ∓ m × (отход крайней цены за 60 с от центра), m = " + " / ".join(f"{m:g}" for m in bs["mult"]) + "; нет ступени ближе 15 σ к центру; существуют, пока включён отбор монет и диапазон за секунду ≥ 1,5 σ.")
    extra = BAND_EXTRA.get(layer)
    return t + (" " + extra if extra else "")


BAND_EXTRA = {
    "h6": "Правило слоя отключает часть ступеней по монете — здесь нарисованы все 10.",
    "h8": "Правило слоя отключает часть ступеней по монете и блок H1 не даёт повторный вход — здесь нарисованы все 10.",
    "h3": "Вход слоя выбирается по профилю монеты (касание или виртуальный после паузы) — линии показывают лестницу v2.",
    "h4": "Вход слоя — тейкером после паузы без нового экстремума — линии показывают лестницу v2.",
    "h5": "Слой ставит ступени на быстром центре (3 или 10 с) — линии показывают лестницу v2 на живом центре.",
    "h7": "Размер заявки слоя — доля напечатанного через уровень; линии — лестница v2.",
    "h2": "Покупки слоя включены не всегда (фильтр медленного центра) — линии показывают лестницу v2.",
    "h2b": "Покупки слоя включены по счёту монеты — линии показывают лестницу v2.",
    "n1": "Защиты слоя (не больше двух позиций одной стороны, цель уже пройдена, одна позиция на цену, стоп стопки) убирают часть входов — здесь нарисованы все 10 ступеней.",
    "n2": "Защиты слоя (одна позиция стороны, одна на цену, без повторного входа в ступень) убирают часть входов — здесь нарисованы все 10 ступеней.",
    "e1": "Слой не отклоняет входы кроме двух правил (цель уже пройдена, одна позиция на цену); ступень, из которой вышли, до конца окна заново не включается; нарисованы все 10 ступеней.",
    "e2": "Слой не отклоняет входы кроме двух правил (цель уже пройдена, одна позиция на цену); выход стоит на замороженном центре, а не на живой линии центра — линия на графике показывает живой; нарисованы все 10 ступеней.",
    "r2": "Полоса на графике нарисована для базовой лесенки (окно 10 с, нижняя граница p15 монеты, без ворот подхода), а не для этой ячейки: ступени этого слоя ставятся от 60-секундного экстремума, не ближе 2 % цены к центру и только в секунды с долей подхода не меньше 0,33.",
    "a9": "Слой переставляет лимит, только когда его цель сдвинулась не меньше чем на 20 % расстояния до цены, — исполненный лимит может стоять на ступени, какой она была при постановке; нарисована текущая.",
}


def build_band(layer, bs, g, ctx, D, s_lo, s_hi, ctr, f):
    """-> the `bd` dict of the trade file: the integers the chart needs for the seconds [s_lo, s_hi) of the grid (units tick / BAND_Q), run-length armed seconds, the multiples."""
    tick = ctx["tick"]
    u = tick / BAND_Q
    ak = ("act", json.dumps(bs["gate"], sort_keys=True))
    if ak not in g:
        g[ak] = act_of(g, ctx, bs["gate"], D)
    n = s_hi - s_lo
    qz = lambda a: np.rint(np.nan_to_num(np.asarray(a[s_lo:s_hi], dtype=np.float64), nan=0.0, posinf=0.0, neginf=0.0) / u).astype(np.int64)
    dl = lambda a: np.concatenate([a[:1], np.diff(a)]).tolist()
    fl = ctx.get("floor") if bs["floor"] == "coin" else (bs["dfloor"] if bs["floor"] == "pool" else 0.0)
    fl = float(fl or 0.0)
    ix = np.flatnonzero(g[ak][s_lo:s_hi])
    runs_ = []
    if len(ix):
        br = np.flatnonzero(np.diff(ix) != 1)
        st_, en_ = np.concatenate([[0], br + 1]), np.concatenate([br, [len(ix) - 1]])
        for a_, b_ in zip(st_, en_):
            runs_ += [int(ix[a_]), int(ix[b_] - ix[a_] + 1)]
    bd = dict(k=bs["kind"], t0=ctr["t0"], n=int(n), u=u, tk=tick, fl=fl, m=[float(x) for x in (bs["mult"] or f["lad"])], fm=float(f["mult"]), fs=1 if f["sd"] > 0 else -1, a=runs_, sg=dl(qz(g["sg"])), lab=band_note(layer, bs, fl))
    if bs["kind"] == "V":
        bd["lo"], bd["hi"], bd["vv"] = dl(qz(g["lo10"])), dl(qz(g["hi10"])), dl(qz(g["v10"]))
    elif bs["kind"] == "E":
        bd["eb"], bd["es"] = dl(qz(g["eb"])), dl(qz(g["es"]))
    return bd, g[ak]


def decode_band(bd, ctr):
    """The arrays the chart works with (lib/bands.ts decodeBand), from the stored integers: dict(act bool, c, sg, [lo hi vv | eb es]) over the n seconds of the band."""
    n, u = bd["n"], bd["u"]
    A = dict(act=np.zeros(n, bool), c=np.cumsum(np.asarray(ctr["c"], dtype=np.int64))[:n] * ctr["u"])
    a = bd["a"]
    for i in range(0, len(a), 2):
        A["act"][a[i]:a[i] + a[i + 1]] = True
    for key in ("sg", "lo", "hi", "vv", "eb", "es"):
        if key in bd:
            A[key] = np.cumsum(np.asarray(bd[key], dtype=np.int64))[:n] * u
    return A


def rung_series(A, kind, tick, fl, sd, m):
    """The rung price of side sd (+1 buy, below; -1 sell, above) and multiple m on every second (NaN: the layer places no rung): wick_burst_kernel.machines4 / wick_kernel.machines3 / the chart (lib/bands.ts rungSeries)."""
    c, sg = A["c"], A["sg"]
    if kind == "V":
        base, un = (A["lo"] if sd > 0 else A["hi"]), A["vv"]
    elif kind == "E":
        base, un = c, (A["eb"] if sd > 0 else A["es"])
    else:
        base, un = c, sg
    with np.errstate(invalid="ignore"):
        ok = A["act"] & (sg > 0) & (un > 0)
        raw = base - sd * m * un
        L = np.floor(raw / tick + 1e-9) * tick if sd > 0 else np.ceil(raw / tick - 1e-9) * tick
        if fl > 0:
            ok = ok & (sd * (c - L) >= fl * sg)
    return np.where(ok, L, np.nan)


def band_checks(bd, ctr, g, act_full, f, s_lo, s_hi):
    """The stored `level` of the fill against the rung of its side and multiple: from the exact floats of the grid and from the stored integers (what the chart draws). -> dict of 0/1 counters."""
    o = dict(rest=0, hit=0, hit_q=0, near_q=0, react=0, seen=0, seen_q=0)
    sd, m, lvl, tick = (1 if f["sd"] > 0 else -1), float(f["mult"]), float(f["level"]), bd["tk"]
    if not (m == m and lvl == lvl):
        return o
    w0 = g["w0"]
    s_in = int((int(f["t_in"]) - CTR_LAT_MS - w0) // CTR_STEP_MS)
    kk = s_in - s_lo
    tol = 1e-6 * tick
    Q = decode_band(bd, ctr)
    if f.get("vid", 0) < 2:                                       # a resting rung is filled at its own decision second
        if 0 <= kk < s_hi - s_lo:
            o["rest"] = 1
            E = dict(act=Q["act"], c=g["c"][s_lo:s_hi], sg=g["sg"][s_lo:s_hi])
            for key, gk in (("lo", "lo10"), ("hi", "hi10"), ("vv", "v10"), ("eb", "eb"), ("es", "es")):
                if key in Q:
                    E[key] = g[gk][s_lo:s_hi]
            Lx = rung_series(E, bd["k"], tick, bd["fl"], sd, m)[kk]
            Lq = rung_series(Q, bd["k"], tick, bd["fl"], sd, m)[kk]
            o["hit"] = int(Lx == Lx and abs(Lx - lvl) <= tol)
            o["hit_q"] = int(Lq == Lq and abs(Lq - lvl) <= tol)
            o["near_q"] = int(Lq == Lq and abs(Lq - lvl) <= tick * (1 + 1e-6))
    else:                                                         # a reaction fill: the level was set at the touch, up to 600 s earlier
        if 0 <= kk < s_hi - s_lo:
            o["react"] = 1
            a, b = max(s_lo, s_in - BAND_BACK), s_in
            Lq = rung_series(Q, bd["k"], tick, bd["fl"], sd, m)[max(0, a - s_lo):kk + 1]
            o["seen_q"] = int(bool((np.abs(Lq - lvl) <= tol).any()))
            Ee = dict(act=act_full[a:b + 1].astype(bool), c=g["c"][a:b + 1], sg=g["sg"][a:b + 1])
            for key, gk in (("lo", "lo10"), ("hi", "hi10"), ("vv", "v10"), ("eb", "eb"), ("es", "es")):
                if key in Q:
                    Ee[key] = g[gk][a:b + 1]
            Lx = rung_series(Ee, bd["k"], tick, bd["fl"], sd, m)
            o["seen"] = int(bool((np.abs(Lx - lvl) <= tol).any()))
    return o


def life_span(t, p, bm, sd, t_in, pin, t_out):
    """-> (first, last) indices of the prints of a position's life, both inclusive: the rule of `life_moves` (src/wickentry/book/stopnews.rs). t / p (1e-8) / bm (1 = a taker sell) = the tape, sorted by time.
    First: the print of the fill's ms strictly beyond the limit `pin` on the side that fills it (long: a taker sell), else the first one strictly beyond, else the first of the ms. Last: the first print of the way out's ms on the exit's side, else the last print of that ms."""
    a, b = int(np.searchsorted(t, t_in, side="left")), int(np.searchsorted(t, t_in, side="right"))
    side = np.asarray(bm).astype(bool) == (sd > 0)
    beyond = sd * (pin - np.asarray(p, dtype=np.float64) / 1e8) > pin * 1e-12
    first = next((k for hit in (beyond & side, beyond) for k in range(a, b) if hit[k]), min(a, len(t) - 1))
    c = max(int(np.searchsorted(t, t_out, side="left")), first)
    d = int(np.searchsorted(t, t_out, side="right"))
    last = next((k for k in range(c, d) if side[k]), max(d - 1, first))
    return first, last


def build_fill(cd, f, with_book, cache=None, dhi=None, wctx=None, bspecs=None, needs=(), evwin=None, ov=None):
    """One fill -> (the trade file dict, the row extras, the tick window or None). f = dict(layer, i, sym, sd, pin, pout, t_in, t_out, usd, kind, centre, D, vid, mult, level, lad)."""
    t_in, t_out = int(f["t_in"]), int(f["t_out"])
    em, xm = t_in // MIN_MS, t_out // MIN_MS
    a, b = em - PRE_MIN - WARM_MIN, xm + POST_MIN + 1
    o, h, l, c, qv, pres = cd.bars(a, b)
    nat = natr30(h, l, c, pres)
    first = int(np.argmax(pres)) if pres.any() else 0
    m0 = max(first, WARM_MIN)
    m1 = len(c) - 1
    pk = pack_bars(o[m0:m1 + 1], h[m0:m1 + 1], l[m0:m1 + 1], c[m0:m1 + 1], qv[m0:m1 + 1], pres[m0:m1 + 1])
    t0 = (a + m0) * MIN_MS
    pk["t0"] = t0
    pk["nat"] = nat[m0:m1 + 1].tolist()
    pk["sg"] = int(em - a - m0)
    pos = f.get("pos", POS)
    gross, ua, ub = usd_parts(f["sd"], f["pin"], f["pout"], f["kind"], pos)
    market = abs(ub - f["usd"]) < abs(ua - f["usd"])
    pk["ord"] = ords_of(f, t0, market)
    pk["lv"] = []
    ctr, ok_ctr, n_ctr = None, 0, 0
    bchk = dict(rest=0, hit=0, hit_q=0, near_q=0, react=0, seen=0, seen_q=0)
    n_band, band_ctx = 0, 1
    evchk = None
    if f["layer"] in EVENT_LAYERS:                                         # event clocks: the centre at every print and the placements of the ladder, never the 1-s grid (wick_r1_page.py)
        if evwin is not None:
            import wick_r1_page as r1p
            ctr, bd, evchk = r1p.fill_overlay(evwin, f, pk["tick"], BK_PRE_MS, BK_POST_MS, CTR_Q)
            if ctr is not None:
                pk["ctr"] = ctr
                n_ctr = len(ctr["c"])
                ok_ctr = evchk["cen_page"] | (evchk["cen_exact"] << 1)       # bit 0: the centre the page draws at the placement print equals the stored one; bit 1: the exact float does
            if bd is not None:
                pk["bd"] = bd
                n_band = bd["n"]
                bchk = dict(rest=evchk["found"], hit=evchk["lvl_exact"], hit_q=evchk["lvl_page"], near_q=evchk["lvl_near"], react=0, seen=0, seen_q=0)
        else:
            band_ctx = 0
    elif cache is not None and f.get("D") == f.get("D"):
        grid = centre_grid(cd, cache, f["D"], dhi[f["D"]], needs)
        ctr, ok_ctr, n_ctr, s_lo, s_hi = centre_of_fill(grid, f, pk["tick"])
        if ctr is not None:
            pk["ctr"] = ctr
            ctx = (wctx or {}).get(int(f["D"]))
            if ctx is not None and bspecs is not None and bspecs[f["layer"]]["kind"] != "none":
                bd, act_full = build_band(f["layer"], bspecs[f["layer"]], grid, ctx, f["D"], s_lo, s_hi, ctr, f)
                pk["bd"] = bd
                n_band = int(sum(bd["a"][1::2]))
                bchk = band_checks(bd, ctr, grid, act_full, f, s_lo, s_hi)
            else:
                band_ctx = 0
    ovc = None
    if ov is not None:                                                     # a retune layer: what the engine held around the fill (Kalman centre, the burst signal, the resting limit orders)
        keys, ovc = overlay_of(ov, f)
        pk.update(keys)
    fees = gross - f["usd"]
    # the page's sum from the stored rows
    ok_sum = int(abs(fill_sum(pk["ord"], fees, f["sd"] > 0) - f["usd"]) <= 0.005)
    # the best / worst P&L of the position between its fill print and the print of its way out (life_span), after the fees of the trade
    t, p, _q, bm, _qd, miss = cd.prints(t_in, t_out)
    if len(p):
        i, j = life_span(t, p, bm, f["sd"], t_in, f["pin"], t_out)
        move = f["sd"] * (p[i:j + 1].astype(np.float64) / 1e8 - f["pin"]) / f["pin"]
        mfe = max(0.0, float(move.max())) * pos - fees                     # the move runs from 0 at the entry price, as `life_moves` of `book stop-news`
        mae = min(0.0, float(move.min())) * pos - fees
        ok_t = int(bool((t == t_in).any())) + 2 * int(bool((t == t_out).any()))
    else:
        mfe = mae = None
        ok_t = 0
    pin = f["pin"]
    lg = 1 if f["sd"] > 0 else 0
    be_px = pin * (1.0 - fees / pos)                  # the fees carrier of the page: (1 - be_px / entry) * stake = fees
    be = pin * (1.0 + fees / pos) if lg else be_px    # the true breakeven line
    ex = dict(c_t0=t0, c_n=len(pk["c"]), be_px=be_px, be=be, mfe=None if mfe is None else round(mfe, 6), mae=None if mae is None else round(mae, 6), lg=lg, ok_sum=ok_sum, ok_t=ok_t,
              ok_usd=int(min(abs(ua - f["usd"]), abs(ub - f["usd"])) < 0.005 + 1e-9), n_ord=len(pk["ord"]), ok_ctr=ok_ctr, n_ctr=n_ctr, n_band=n_band, band_ctx=band_ctx, ev=evchk, ovc=ovc, **{"b_" + k: v for k, v in bchk.items()})
    win = (t_in - BK_PRE_MS, t_out + BK_POST_MS) if with_book else None
    return pk, ex, win


def book_doc(cd, sym, entry_ms, fid, lo, hi, last_ms):
    t, p, q, bm, qd, miss = cd.prints(lo, hi)
    return {"v": 2, "sym": sym, "id": fid, "entry_ms": entry_ms, "signal_ms": entry_ms, "exit_ms": last_ms, "lo": lo, "hi": hi, "src_tr": "Binance USD-M aggTrades — склад тиков движка", "miss_tr": miss, "flags": 0,
            "tr": pack_ticks(t.tolist(), p.tolist(), q.tolist(), bm.tolist(), qd, lo), "bk": None}


# the code's own sum: a cached trade file of another version of this file is not taken
with open(os.path.abspath(__file__), "rb") as _fh:
    CODE_SUM = hashlib.sha256(_fh.read()).digest()


def coin_job(job):
    """All fills of one coin (all layers) -> [(layer, i, extras)], the trade files and the tick files go to the stage."""
    os.nice(19)
    sym, fills, stage, smoke, wctx, bspecs, needs = job[:7]
    ovl = job[8] if len(job) > 8 else {}                                    # retune layers: {(layer, ep): overlays of the position}
    evi = job[7] if len(job) > 7 else None                                  # event clocks: this coin's inputs of the R1 run (wick_r1_page.load_inputs) and the window ends
    t_job = time.time()
    cd = CoinDays(sym)
    out, books = [], {}
    cache, dhi, left = {}, {}, {}
    ecache, tape = {}, None
    for f in fills:                                                         # the latest second any fill of a window needs: one filter per (coin, D)
        dhi[f["D"]] = max(dhi.get(f["D"], 0), int(f["t_out"]) + BK_POST_MS + 2 * CTR_STEP_MS)
        left[f["D"]] = left.get(f["D"], 0) + 1
    # WICK_CACHE / WICK_CACHE_PREV: a fill's trade file kept by the sum of all it is built from; taken from the run before only for a
    # trade that left before WICK_CACHE_BEFORE (ms), whose days the new ones do not touch
    cdir, pdir = os.environ.get("WICK_CACHE"), os.environ.get("WICK_CACHE_PREV")
    before = float(os.environ.get("WICK_CACHE_BEFORE", "0"))
    old, new = {}, {}
    if pdir and os.path.exists(os.path.join(pdir, sym + ".pkl")):
        with open(os.path.join(pdir, sym + ".pkl"), "rb") as fh:
            old = pickle.load(fh)
    for f in sorted(fills, key=lambda x: x["t_in"]):
        evw = None
        if f["layer"] in EVENT_LAYERS and evi is not None:
            import wick_only as wo
            import wick_r1_page as r1p
            Di = int(f["D"])
            if Di not in ecache:
                tape = tape or wo.Tape(sym)
                we = evi["wend"].get(Di)
                ecache[Di] = r1p.window_events(tape, evi["inp"], Di, we) if we is not None else None
            evw = ecache[Di]
        ov = ovl.get((f['layer'], f.get('ep')))
        key = None
        if cdir and evw is None:
            what = (sorted((k, v) for k, v in f.items() if k not in ("i", "ep")), ov, (wctx or {}).get(int(f["D"])) if f["D"] == f["D"] else None, dhi.get(f["D"]) if f["D"] == f["D"] else None)
            key = hashlib.sha256(CODE_SUM + pickle.dumps(what, protocol=4)).hexdigest()
        hit = old.get(key) if key and f["t_out"] < before else None
        if hit is None:
            pk, ex, win = build_fill(cd, f, True, cache, dhi, wctx, bspecs, needs, evw, ov)
            text = json.dumps(pk, separators=(",", ":"))
        else:
            text, ex, win = hit
        if key:
            new[key] = (text, ex, win)
        left[f["D"]] -= 1
        if left[f["D"]] == 0:
            if f["D"] == f["D"]:                                           # a retune layer has no window start (no centre grid): D is NaN
                ecache.pop(int(f["D"]), None)
            cache.pop(f["D"], None)                                        # the grid of a window with no fill left is not needed again
        d = os.path.join(stage, LAYERS[f["layer"]][0], "trades")
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, f"{f['i']}.json"), "w") as fh:
            fh.write(text)
        out.append((f["layer"], f["i"], ex))
        k = (sym, int(f["t_in"]))
        lo, hi = win
        cur = books.get(k)
        books[k] = (min(lo, cur[0]), max(hi, cur[1]), max(int(f["t_out"]), cur[2]), cur[3]) if cur else (lo, hi, int(f["t_out"]), f["i"])
    if cdir:
        os.makedirs(cdir, exist_ok=True)
        with open(os.path.join(cdir, sym + ".pkl"), "wb") as fh:
            pickle.dump(new, fh, protocol=4)
    nb = 0
    os.makedirs(os.path.join(stage, "book"), exist_ok=True)
    kept = 0
    have = job[9] if len(job) > 9 else None                                  # the page's data/book (None in a smoke)
    for (s, em), (lo, hi, last, fid) in books.items():
        old = os.path.join(have or "", f"{s}-{em}.json{TICK_GZ}")
        w = head_win(old) if have and os.path.exists(old) else None
        if w and w[0] <= lo and w[1] >= hi:
            kept += 1
            continue
        doc = book_doc(cd, s, em, fid, lo, hi, last)
        body = json.dumps(doc, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
        with open(os.path.join(stage, "book", f"{s}-{em}.json{TICK_GZ}"), "wb") as fh:
            fh.write(gzip.compress(body, 6, mtime=0) if TICK_GZ else body)
        nb += doc["tr"]["n"]
    return sym, out, len(books) - kept, nb, time.time() - t_job


# ------------------------------------------------------------------ the layers
def load_layer(layer, run_root, base_fills):
    """-> (DataFrame of fills of the layer in the vocabulary coin, sd, rung, price_in, price_out, t_in_ms, t_out_ms, usd, exit_kind, centre; the spec of its per-coin reconcile)."""
    import pandas as pd
    if layer in WALK:
        return load_walk(layer, base_fills)
    if layer in RETUNE:
        return load_retune(layer, RETUNE_ROOT[0])
    import wick_page_runs as runs
    specs = runs.load_specs()
    if layer == "base":
        F = pd.read_csv(base_fills, float_precision="round_trip")
        F = F[(F["t_in_ms"] >= runs.ENTRY_FROM_MS) & (F["t_in_ms"] < runs.ENTRY_TO_MS)].copy()
        F["centre"] = F["c0"]
        F["vid"] = 0                                                                  # the base places limits only; its rung k is the window's k-th multiple r0..r4, its level the price of the fill
        F["mult"] = F[["r0", "r1", "r2", "r3", "r4"]].to_numpy()[np.arange(len(F)), F["rung"].astype(int).to_numpy() - 1]
        F["level"] = F["price_in"]
        spec = dict(dir=specs["v1"]["dir"], recon=dict(file="per-coin-last-2-months.csv", col="usd_base"))
    else:
        spec = specs[layer]
        F = runs.run_fills(spec, run_root)
    return F.reset_index(drop=True), spec


def load_walk(layer, eq_dir):
    """The fills of a walker layer: `<eq_dir>/<run group>/fills-<cell>.tsv` (written by `alpha-wick equity --fills-part r0-ph0`) -> the same vocabulary as a run's fills; the spec carries the equity file the per-coin $ are reconciled with."""
    import pandas as pd
    w = WALK[layer]
    d = os.path.join(eq_dir, w["run"])
    T = pd.read_csv(os.path.join(d, f"fills-{w['cell']}.tsv"), sep="\t", float_precision="round_trip")
    bad = sorted({int(h) for h in T["how"]} - set(WALK_KIND))
    if bad:
        raise SystemExit(f"{layer}: exit codes without a kind: {bad}")
    F = pd.DataFrame(dict(coin=T["sym"], sd=T["sd"], rung=T["rung"], price_in=T["p_in"], price_out=T["p_out"], t_in_ms=T["t_in"].astype(float), t_out_ms=T["t_out"].astype(float), usd=T["usd"],
                          exit_kind=[WALK_KIND[int(h)] for h in T["how"]], centre=T["centre"], vid=0, mult=T["rungm"], level=T["level"], window_ms=T["D"], pos=POS * T["mult"], how=T["how"].astype(int), ep=T["ep"].astype(int)))
    return F.reset_index(drop=True), dict(dir=d, recon=dict(file="equity.json", col=f"{w['cell']} / {WALK_PART}"), walk=layer)


def retune_files(layer, root):
    d = os.path.join(root, "dump")
    return d, os.path.join(root, "ref")


def load_retune(layer, root):
    """The lots of a retune book (`w4`: see `load_line`): `<root>/dump/fills.tsv` of `alpha-wickentry retune run --marks --dump-fills` -> the vocabulary of a run's fills; only the positions that CLOSE inside the calendar blocks (the book's own rule: `positions.tsv`) are shown.
    The spec carries the dump dir and the stored files the per-coin $ and the block totals are reconciled with."""
    import pandas as pd
    r = RETUNE[layer]
    if r.get("lots"):
        return load_line(layer, root)
    d, ref = retune_files(layer, root)
    T = pd.read_csv(os.path.join(d, "fills.tsv"), sep="\t", float_precision="round_trip")
    P = pd.read_csv(os.path.join(d, "positions-all.tsv"), sep="\t", float_precision="round_trip", dtype={"block_close": str, "job": str}, keep_default_na=False, na_values=[""])
    T, P = T[(T["cell"] == r["cell"]) & (T["phase"] == r["phase"])], P[(P["cell"] == r["cell"]) & (P["phase"] == r["phase"])]
    bad = sorted({int(h) for h in T["how"]} - set(RETUNE_KIND))
    if bad:
        raise SystemExit(f"{layer}: exit codes without a kind: {bad}")
    inside = set(P.loc[P["block_close"].fillna("") != "", "ep"].astype(int))
    T = T[T["ep"].isin(inside)]
    F = pd.DataFrame(dict(coin=T["coin"], sd=T["sd"], rung=T["rung"], price_in=T["p_in"], price_out=T["p_out"], t_in_ms=T["t_in_ms"].astype(float), t_out_ms=T["t_out_ms"].astype(float), usd=T["net_usd"],
                          exit_kind=[RETUNE_KIND[int(h)] for h in T["how"]], centre=T["centre"], vid=0, mult=1.0, level=T["level"], window_ms=np.nan, pos=POS, how=T["how"].astype(int), ep=T["ep"].astype(int)))
    return F.reset_index(drop=True), dict(dir=d, ref=ref, recon=dict(file="positions.tsv + book.tsv", col=f"cell {r['cell']} / phase {r['phase']}"), retune=layer, positions=P, shown_eps=inside)


def load_line(layer, root):
    """The kept lots of the reader (`<root>/lots.tsv`, grid 0) as the fills of the tab; every one must be a lot of the engine's dump (same moment, price in and model price out), whose filled order in `blow-orders.tsv`
    and `macd-shape.tsv` give what the chart draws of it: sent, arrived, price, extreme, the dropped sends, the stop, the break."""
    import pandas as pd
    r = RETUNE[layer]
    d = os.path.join(root, "dump")
    rd = lambda n: pd.read_csv(os.path.join(d, n), sep="\t", float_precision="round_trip", dtype={"job": str, "dropped": str})
    L = pd.read_csv(os.path.join(root, "lots.tsv"), sep="\t", float_precision="round_trip", dtype={"job": str}, na_values=["-"])
    L = L[L["phase"] == 0]
    T, O = rd("fills.tsv"), rd("blow-orders.tsv")
    T, O = (x[(x["cell"] == r["cell"]) & (x["phase"] == 0)] for x in (T, O))
    if "dropped" not in O:
        O = O.assign(dropped="0")
    if os.path.exists(os.path.join(d, "macd-shape.tsv")):
        S = rd("macd-shape.tsv")
        S = S[(S["cell"] == r["cell"]) & (S["phase"] == 0)]
    else:
        S = L[["job", "coin", "pos", "lot"]].assign(mx_t_sig_ms=np.nan)
    key = ["job", "coin", "pos", "lot"]
    M = L.merge(T[key + ["ep", "sd", "rung", "t_in_ms", "p_in", "p_out", "how", "centre", "level"]], on=key, how="left", suffixes=("", "_d"), validate="1:1")
    same = M["ep"].notna() & (M["sd"] == M["sd_d"]) & (M["t_in_ms"] == M["t_in_ms_d"]) & (M["p_in"] == M["p_in_d"]) & (M["p_out_model"] == M["p_out_d"]) & (M["how"] == M["how_d"])
    if not bool(same.all()):
        raise SystemExit(f"{layer}: {int((~same).sum())} kept lots are not lots of the dump")
    O = O[O["gone"] == "filled"]
    M = M.merge(O[["job", "coin", "sd", "t_gone_ms", "t_blow_ms", "t_bounce_ms", "t_order_ms", "price", "ref_price", "extreme", "blow_pct", "dropped"]].rename(columns={"t_gone_ms": "t_in_ms"}), on=["job", "coin", "sd", "t_in_ms"], how="left", validate="m:1")
    M = M.merge(S[key + ["mx_t_sig_ms"]], on=key, how="left", validate="1:1")
    bad = int((M["t_order_ms"] != M["t_arrive_ms"]).sum())
    if bad:
        raise SystemExit(f"{layer}: {bad} lots without their order")
    info = {}
    for x in M.itertuples():
        parts = str(x.dropped).split(";")
        drops = [[p[0], int(p[1]), int(p[2]), int(p[3]), float(p[4]), float(p[5])] for p in (s.split(",") for s in parts[1:])]
        info.setdefault(int(x.ep), {})[int(x.t_in_ms)] = dict(blow_ms=int(x.t_blow_ms), ref=float(x.ref_price), blow=float(x.blow_pct), ext=float(x.extreme), sent=int(x.t_bounce_ms), arrive=int(x.t_order_ms), px=float(x.price),
                                                           stop=None if pd.isna(x.stop_px) else float(x.stop_px), brk=int(x.mx_t_sig_ms) if int(x.how) != 4 and not pd.isna(x.mx_t_sig_ms) else None,
                                                           n_drops=int(parts[0]), drops=drops, rejected=int(x.rejected), model_px=float(x.p_out_model), model_usd=float(x.usd_model), known=int(x.exit_known))
    if os.path.exists(os.path.join(root, "take.tsv")):                                       # a lot closed in two parts: the line carries the take [ms, price, $] and the rest's own exit price
        ep_of = {(x.coin, int(x.sd), int(x.t_in_ms)): int(x.ep) for x in M.itertuples()}
        for k in pd.read_csv(os.path.join(root, "take.tsv"), sep="\t", float_precision="round_trip").itertuples():
            at = (k.coin, int(k.sd), int(k.t_in_ms))
            if at in ep_of:
                info[ep_of[at]][at[2]]["tk"] = [int(k.take_ms), float(k.take_px), round(float(k.take_usd), 4), float(k.rest_px)]
    bad = sorted({int(h) for h in M["how"]} - set(RETUNE_KIND))
    if bad:
        raise SystemExit(f"{layer}: exit codes without a kind: {bad}")
    F = pd.DataFrame(dict(coin=M["coin"], sd=M["sd"], rung=M["rung"], price_in=M["p_in"], price_out=M["p_out"], t_in_ms=M["t_in_ms"].astype(float), t_out_ms=M["t_out_ms"].astype(float), usd=M["usd_real"],
                          exit_kind=[RETUNE_KIND[int(h)] for h in M["how"]], centre=M["centre"], vid=0, mult=1.0, level=M["level"], window_ms=np.nan, pos=M["size_usd"], how=M["how"].astype(int), ep=M["ep"].astype(int)))
    return F, dict(dir=d, recon=dict(file="lots.tsv", col=f"cell {r['cell']} / phase 0"), retune=layer, lines=info, shown_eps=set(F["ep"]), usd_by_coin=M.groupby("coin")["usd_real"].sum().to_dict())


def line_episodes(F):
    """One row of the tab per lot."""
    rows, kinds = [], {}
    for x in F.itertuples():
        code, label = KIND[x.exit_kind][:2]
        kinds[code] = label
        rows.append([int(x.i), x.coin, 1 if x.sd > 0 else 0, int(x.t_in_ms), int(x.t_out_ms), 1, round(float(x.pos), 2), float(x.price_in), float(x.price_out), float(x.usd), code, 0, int(x.how == 4), [int(x.i)]])
    return rows, kinds, dict(positions=len(rows))


def reconcile_retune(spec, F):
    """The per-coin $ of the rows against the engine's own `positions.tsv` (the positions of the blocks by the block of their close, written by the same run) -> (ok, rows [(coin, page $, stored $)], worst abs diff)."""
    import pandas as pd
    r = RETUNE[spec["retune"]]
    if r.get("lots"):
        stored = spec["usd_by_coin"]
    else:
        Q = pd.read_csv(os.path.join(spec["dir"], "positions.tsv"), sep="\t", float_precision="round_trip")
        Q = Q[(Q["cell"] == r["cell"]) & (Q["phase"] == r["phase"])]
        stored = Q.groupby("coin")["usd"].sum().to_dict()
    page = F.groupby("coin")["usd"].sum().to_dict()
    rows = [(c, page.get(c, 0.0), stored.get(c, 0.0)) for c in sorted(set(page) | set(stored))]
    worst = max([abs(a - b) for _c, a, b in rows] or [0.0])
    return worst < 0.005, rows, worst


def load_overlay(layer, spec):
    """The engine's own overlays of a retune layer: `<dump>/overlay-kalman.tsv`, `overlay-signals.tsv`, `overlay-limits.tsv` of `--dump-fills` (the Kalman centre per second, the arm / disarm of the burst signal, every resting limit order) -> {ep: dict(kt, kp, s, l)}.
    Nothing is computed here: the rows are the engine's, times UTC ms, prices as the engine printed them."""
    import pandas as pd
    r = RETUNE[layer]
    out = {}

    def part(name):
        path = os.path.join(spec["dir"], name)
        if not os.path.exists(path):
            raise SystemExit(f"{layer}: {name} is missing in the dump: run `wick_trades_rh.sh dump` with an alpha-wickentry that writes the overlays")
        T = pd.read_csv(path, sep="\t", float_precision="round_trip")
        return T[(T["cell"] == r["cell"]) & (T["phase"] == r["phase"])]

    side = lambda x: "buy" if int(x) > 0 else "sell"
    for ep, g in part("overlay-kalman.tsv").groupby("ep"):
        o = out.setdefault(int(ep), dict(kt=np.zeros(0, np.int64), kp=np.zeros(0), s=[], l=[]))
        o["kt"], o["kp"] = g["t_ms"].to_numpy(np.int64), g["price"].to_numpy(np.float64)
    for ep, g in part("overlay-signals.tsv").groupby("ep"):
        o = out.setdefault(int(ep), dict(kt=np.zeros(0, np.int64), kp=np.zeros(0), s=[], l=[]))
        o["s"] = sorted((int(t), side(sd), str(k)) for t, sd, k in zip(g["t_ms"], g["side"], g["kind"]))
    for ep, g in part("overlay-limits.tsv").groupby("ep"):
        o = out.setdefault(int(ep), dict(kt=np.zeros(0, np.int64), kp=np.zeros(0), s=[], l=[]))
        o["l"] = sorted((int(a), int(b), float(p), side(sd), int(rg), None if pd.isna(fl) else int(fl)) for a, b, p, sd, rg, fl in zip(g["t_from_ms"], g["t_to_ms"], g["price"], g["side"], g["rung"], g["filled_t_ms"]))
    return out


def load_bars(layer, spec):
    """`<dump>/bars.tsv` of `--dump-bars` -> {ep: dict(parts=[stretch], lots=[entry ms of the lots of the position])} for the shown positions of the layer's cell and phase. A stretch = one position inside one window run: `bar0` (ms, the start of the first bar),
    `n`, the periods, the bucket offset, the stop's grace window `grace` (ms, 0 = none) and the four series `c`, `m`, `s`, `h` (close, macd, signal, hist) as the engine printed them. Nothing is computed here."""
    r = RETUNE[layer]
    path = os.path.join(spec["dir"], "bars.tsv")
    if not os.path.exists(path):
        raise SystemExit(f"{layer}: bars.tsv is missing in the dump: run `wick_trades_macd.sh dump` with an alpha-wickentry that writes `--dump-bars`")
    out = {}
    with open(path, encoding="utf-8") as fh:
        head = fh.readline().rstrip("\n").split("\t")
        ix = {k: i for i, k in enumerate(head)}
        for ln in fh:
            c = ln.rstrip("\n").split("\t")
            if int(c[ix["cell"]]) != r["cell"] or int(c[ix["phase"]]) != r["phase"]:
                continue
            ep = int(c[ix["ep"]])
            if ep not in spec["shown_eps"]:
                continue
            n = int(c[ix["n"]])
            part = dict(bar=r.get("bar_ms", MACD_BARS_MS), win=int(c[ix["win_d_ms"]]), bar0=int(c[ix["bar0_ms"]]), n=n, per=(int(c[ix["fast"]]), int(c[ix["slow"]]), int(c[ix["sig"]])), off=int(c[ix["off_ms"]]), grace=int(c[ix["grace_ms"]]),
                        **{k: np.array(c[ix[col]].split(","), dtype=np.float64) for k, col in (("c", "close"), ("m", "macd"), ("s", "signal"), ("h", "hist"))})
            if any(len(part[k]) != n for k in "cmsh"):
                raise SystemExit(f"{layer}: ep {ep}: a series of bars.tsv does not have n = {n} numbers")
            out.setdefault(ep, dict(parts=[], lots=[]))["parts"].append(part)
    return out


def macd_quant(a, sc):
    """The page's integers: a / sc rounded, the SIGN kept (a bar of the histogram that is not 0 never becomes 0: the rules read the colour)."""
    q = np.rint(np.abs(a) / sc)
    q = np.where(a != 0, np.maximum(q, 1), 0)
    return (np.sign(a) * q).astype(np.int64).tolist()


def macd_of(ov, f):
    """The lot's slice of the MACD stretch of its position -> (the `macd` key of the trade file, the checks of this lot). The slice runs from `MACD_PRE_MS` before the entry to `MACD_POST_MS` after the exit (cut at the stretch's ends); the page gets `h`, `m`, `s` as integers
    in units of `sc` (the largest |value| of the slice / 32767), the sign of every bar kept; `gr` = the ends of the stop's grace windows inside the lot's life (the window of every fill of the position that happens while the lot is open: its entry + the grace); `t0` = the start of the first bar."""
    t_in, t_out = int(f["t_in"]), int(f["t_out"])
    lo, hi = t_in - MACD_PRE_MS, t_out + MACD_POST_MS
    got = [p for p in ov["parts"] if p["bar0"] <= t_in < p["bar0"] + p["n"] * p["bar"]]
    if len(got) != 1:
        return {}, dict(found=0, n=0, from_pre=0, to_post=0)
    p = got[0]
    bar = p["bar"]
    i0, i1 = max(0, (lo - p["bar0"]) // bar), min(p["n"], (hi - p["bar0"]) // bar + 1)
    h, m, s = p["h"][i0:i1], p["m"][i0:i1], p["s"][i0:i1]
    big = float(max(np.abs(h).max(), np.abs(m).max(), np.abs(s).max())) if len(h) else 0.0
    sc = big / 32767.0 if big > 0 else 1.0
    t0 = p["bar0"] + i0 * bar
    gr = sorted(tj + p["grace"] for tj in ov["lots"] if p["grace"] > 0 and t_in <= tj <= t_out and tj + p["grace"] <= hi)
    key = dict(macd=dict(t0=t0, bar=bar, n=int(i1 - i0), sc=sc, per=list(p["per"]), off=p["off"], grace=p["grace"], gr=gr, h=macd_quant(h, sc), m=macd_quant(m, sc), s=macd_quant(s, sc)))
    return key, dict(found=1, n=int(i1 - i0), from_pre=int(t0 <= lo + bar), to_post=int(t0 + (i1 - i0) * bar >= hi - bar))


def overlay_of(ov, f):
    """The overlays of the lot's position clipped to the lot's chart window (the tick window: BK_PRE_MS before the entry .. BK_POST_MS after the exit) -> (the three keys of the trade file, the checks of this lot).
    kalman [[t_ms, price]] one point per second at the second the level is decided (the order is live 4 ms later); signals [{t_ms, side, kind}] the changes of the armed mask, per side, and the rise that still holds at the window's start (its true time, before the window);
    limits [{t_from_ms, t_to_ms, price, side, rung, filled_t_ms}] every resting order that overlaps the window (true times; filled_t_ms = the fill print, null = it never filled)."""
    if set(ov) == {"line"}:
        return dict(line=ov["line"][int(f["t_in"])]), dict(line=1)
    if "parts" in ov:                                                                  # a MACD layer: the series of the engine's `--dump-bars`
        key, chk = macd_of(ov, f)
        if "line" in ov:                                                              # the fourth book: the life of this lot's order
            key["line"] = ov["line"][int(f["t_in"])]
        if "kt" in ov:                                                                 # the dump carries the engine's overlays too: the centre, the armed mask and the resting limits beside the series
            k2, c2 = overlay_of({x: ov[x] for x in ("kt", "kp", "s", "l")}, f)
            key.update(k2)
            chk.update(c2)
        return key, chk
    t_in, t_out = int(f["t_in"]), int(f["t_out"])
    lo, hi = t_in - BK_PRE_MS, t_out + BK_POST_MS
    kt, kp = ov["kt"], ov["kp"]
    m = (kt >= lo) & (kt <= hi)
    kal = [[int(a), float(b)] for a, b in zip(kt[m], kp[m])]
    sig = [dict(t_ms=t, side=sd, kind=k) for t, sd, k in ov["s"] if lo <= t <= hi]
    for sd in ("buy", "sell"):                                                        # the armed state at the window's start: the latest change before it, when it is a rise
        before = [(t, k) for t, s_, k in ov["s"] if s_ == sd and t < lo]
        if before and before[-1][1] == "arm":
            sig.append(dict(t_ms=before[-1][0], side=sd, kind="arm"))
    sig.sort(key=lambda x: (x["t_ms"], x["side"]))
    lim = [dict(t_from_ms=a, t_to_ms=b, price=p, side=sd, rung=rg, filled_t_ms=fl) for a, b, p, sd, rg, fl in ov["l"] if b >= lo and a <= hi]
    side = "buy" if f["sd"] > 0 else "sell"
    chk = dict(n_kalman=len(kal), n_signals=len(sig), n_limits=len(lim))
    chk["fill_limit"] = int(sum(1 for x in lim if x["filled_t_ms"] == t_in and x["price"] == f["pin"] and x["side"] == side and x["rung"] == f["rung"]) == 1)
    j = int(np.searchsorted(kt, t_in - 4, side="right")) - 1                         # the decision second of the fill: the last point at or before the entry print less the latency
    chk["centre_equals"] = int(j >= 0 and t_in - 4 - int(kt[j]) < 1000 and float(kp[j]) == f["centre"])
    st = [k for t, s_, k in ov["s"] if s_ == side and j >= 0 and t <= int(kt[j])]
    chk["armed_at_fill"] = int(bool(st) and st[-1] == "arm")
    return dict(kalman=kal, signals=sig, limits=lim), chk


def macd_series(layer, spec, F):
    """{ep: dict(parts, lots)} for a MACD layer: the engine's stretches of every shown position + the entry ms of its lots (the stop's grace windows start at every fill)."""
    if not RETUNE[layer].get("series", True):                                         # no bars in the dump: the lot's order alone
        return {ep: dict(line=o) for ep, o in spec["lines"].items()}
    ov = load_bars(layer, spec)
    for ep, g in F.groupby("ep"):
        if int(ep) in ov:
            ov[int(ep)]["lots"] = sorted(int(x) for x in g["t_in_ms"])
    lines = load_overlay(layer, spec)                                                  # empty in a dump made with `--no-overlays`
    for ep, o in lines.items():
        if ep in ov:
            ov[ep].update(o)
    for ep, o in spec.get("lines", {}).items():
        if ep in ov:
            ov[ep]["line"] = o
    return ov


def macd_checks(layer, oc, limit):
    """What the page may claim about the series: every lot has its slice, from 60 s before the entry to 60 s after the exit (cut only where the stretch ends)."""
    c = [x for x in oc if x is not None]
    out = dict(lots=len(oc), with_series=sum(x["found"] for x in c), starts_60s_before_entry=sum(x["from_pre"] for x in c), ends_60s_after_exit=sum(x["to_post"] for x in c), bars_total=sum(x["n"] for x in c), bars_max=max([x["n"] for x in c] or [0]))
    if any("n_limits" in x for x in c):                                                # the dump has overlays: every lot must show its own limit and the engine's centre at the fill
        for k, name in (("fill_limit", "fill_has_its_limit"), ("centre_equals", "centre_at_fill_equals_engine")):
            out[name] = sum(x.get(k, 0) for x in c)
            if not limit and out[name] != out["lots"]:
                print(f"FAIL {layer}: {name} {out[name]} of {out['lots']} lots: nothing written", flush=True)
                sys.exit(3)
    if not limit and out["with_series"] != out["lots"]:
        print(f"FAIL {layer}: {out['lots'] - out['with_series']} lots have no MACD series in bars.tsv: nothing written", flush=True)
        sys.exit(3)
    return out


def macd_note(layer):
    """The header line of a MACD layer (`sub`): what the book is, what a row is, what the histogram is."""
    r = RETUNE[layer]
    if r.get("lots"):
        return f"{r.get('head', 'Линия 4 мс')}, ячейка {r['cell']}, сетка 1 из 4, {r['what']}; один депозит 500 $, без LYNUSDT; входы {START_RU} – {END_RU}"
    return (f"MACD-комбо (kb/task/TK-1125/macd-exit.md § 8), хост H-J = книга run J (edge:0), ячейка {r['cell']}, фаза 0, {r['period']}; {r['what']}; без LYNUSDT (весь период){'' if 'fc=' in r['what'] else ', лимит на объём исполнения не применён'}; строка = позиция движка (все лоты монеты и стороны до нуля), раскрывается в лоты · "
            f"под ценой лота — гистограмма MACD на свечах {str(r.get('bar_ms', MACD_BARS_MS) / 1000).replace('.', ',')} с (закрытие свечи = последняя сделка, пустая свеча повторяет закрытие; зелёная > 0, красная < 0) от 60 с до входа до 60 с после выхода; числа — движка (`--dump-bars`), страница ничего не считает · "
            "метки: вход, выход, конец окна без стопа (только у ячейки со стопом) · метки маржи и «принудительно» — как в wk-rh · "
            "центр Калмана и лесенка лимиток на этих слоях не нарисованы")


def retune_book_check(spec, F):
    """The page against the stored book (`ref/book.tsv`, run J, the cell and the phase): the net of the lots by the block of their exit, and the number of positions / lots per block -> dict per block + the total."""
    import pandas as pd
    r = RETUNE[spec["retune"]]
    if r.get("lots"):
        return {}
    B = pd.read_csv(os.path.join(spec["ref"], "book.tsv"), sep="\t", comment="#", float_precision="round_trip")
    B = B[(B["cell"] == r["cell"]) & (B["part"] == r["phase"])]
    blocks = {k: ms for k, ms in retune_block_ms(spec)}
    out = {}
    for k, (lo, hi) in blocks.items():
        m = (F["t_out_ms"] >= lo) & (F["t_out_ms"] < hi)
        b = B[B["block"] == k]
        out[k] = dict(page_usd=float(F.loc[m, "usd"].sum()), book_net=float(b["net"].iloc[0]) if len(b) else None, page_lots=int(m.sum()), book_n_fills=int(b["n_fills"].iloc[0]) if len(b) else None)
    return out


def retune_block_ms(spec):
    """(block key, (lo ms, hi ms)) of the three tune blocks, GMT+4 days as the engine's `--blocks` (2026-10-01 .. 2026-12-18)."""
    out = []
    for k, a, b in (("2026-10", "2026-10-01", "2026-10-31"), ("2026-11", "2026-11-01", "2026-11-30"), ("2026-12", "2026-12-01", END)):
        lo = int(dt.datetime.strptime(a, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        hi = int(dt.datetime.strptime(b, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000) + DAY_MS
        out.append((k, (lo, hi)))
    return out


MARGIN_LEVELS = [("liq_B2", "m2", "с 2×"), ("liq_B3", "m3", "с 3×"), ("liq_B5", "m5", "с 5×"), ("liq_B10", "m10", "только при 10×")]   # the isolated lines nest: 2× = 49 %, 3× = 32.3 %, 5× = 19 %, 10× = 9 % of the open notional (mmr 1 %); a position is named by the smallest leverage that liquidates it


def margin_level(row):
    """-> (code, text) of a position's margin label from the engine's liq_* columns: the cross label first (none in run J), else the smallest isolated leverage that liquidates it, None when it carries none; + whether the isolated labels nest."""
    import pandas as pd
    has = {c: not pd.isna(row[c]) for c in MARGIN_COLS}
    iso = [has[c] for c, _k, _t in MARGIN_LEVELS]
    nested = all(iso[i] <= iso[i + 1] for i in range(len(iso) - 1))          # a hit at a lower leverage is a hit at every higher one
    if has["liq_A1"] or has["liq_A2.5"]:
        return "mx", "кросс-маржа " + ("1 % и 2,5 %" if has["liq_A1"] and has["liq_A2.5"] else "1 %" if has["liq_A1"] else "2,5 %"), nested
    for c, k, t in MARGIN_LEVELS:
        if has[c]:
            return k, t, nested
    return None, "", nested


def retune_episodes(layer, spec, F):
    """The engine's positions of a retune layer as the rows of the tab's position table (`episodes`: EP_COLS) + the exit-kind labels they use (the margin label is part of the «Как вышли» text) + the counts of the labels. The $ of every position is checked against its lots."""
    import pandas as pd
    P = spec["positions"]
    P = P[P["ep"].isin(spec["shown_eps"])].sort_values(["t_open_ms", "coin", "ep"], kind="stable")
    by_ep = {}
    for r in F.itertuples():
        by_ep.setdefault(int(r.ep), []).append(int(r.i))
    if set(by_ep) != set(int(e) for e in P["ep"]) or sum(len(v) for v in by_ep.values()) != int(P["lots"].sum()):
        raise SystemExit(f"{layer}: the positions file and the fills file disagree")
    usd_ep = F.groupby("ep")["usd"].sum().to_dict()
    kinds, rows, cnt = {}, [], dict(positions=int(len(P)), m2=0, m3=0, m5=0, m10=0, mx=0, labelled=0, not_nested=0, open_tail=0, by_label={c: 0 for c in MARGIN_COLS})
    for _i, row in P.iterrows():
        ep = int(row["ep"])
        if abs(float(row["net_usd"]) - float(usd_ep[ep])) > 1e-6:
            raise SystemExit(f"{layer}: position {ep}: the engine's $ {row['net_usd']} differ from its lots' {usd_ep[ep]}")
        code, text, nested = margin_level(row)
        cnt["not_nested"] += int(not nested)
        for c in MARGIN_COLS:
            cnt["by_label"][c] += int(not pd.isna(row[c]))
        base = KIND[RETUNE_KIND[int(row["last_how"])]]
        kind = base[0] if code is None else f"{base[0]}|{code}"
        kinds[kind] = base[1] if code is None else f"{base[1]} · маржин-кол {text}"
        cnt["labelled"] += int(code is not None)
        if code is not None:
            cnt[code] += 1
        cnt["open_tail"] += int(row["n_end_of_tape"] > 0)
        rows.append([ep, row["coin"], 1 if row["side"] == "long" else 0, int(row["t_open_ms"]), int(row["t_close_ms"]), int(row["lots"]), round(float(row["max_lots"]) * POS, 2), float(row["avg_in"]), float(row["avg_out"]),
                     float(row["net_usd"]), kind, int(row["n_end_of_tape"]), 0, by_ep[ep]])
    cnt["cross_1"], cnt["cross_2_5"] = cnt["by_label"]["liq_A1"], cnt["by_label"]["liq_A2.5"]
    return rows, kinds, cnt


def ddm_rows(ref, book):
    """The rows of § 1 of `ddm-j.md` of one book (the README's month table: realised dd median · worst, marked at the worst print median · worst, % of the own peak open, the worst phase), as the file prints them -> {month: [cells]}; nothing is computed here."""
    import re
    out = {}
    for ln in open(os.path.join(ref, "ddm-j.md"), encoding="utf-8"):
        c = [x.strip() for x in ln.strip().strip("|").split("|")]
        if len(c) >= 11 and c[0] == book and re.match(r"^[\d.]+$", c[1]) and c[4] in ("October", "November", "Dec 1-18") and "·" in c[5]:
            out[c[4]] = c
    return out


def retune_note(layer, spec, F):
    """The header line of the layer (`sub`): what a row is, the margin label, the open tail, the drawdown of every calendar month from 0 (the README's numbers of run J, and the shown phase 0 from `ddm-months.tsv`)."""
    import pandas as pd
    r = RETUNE[layer]
    rows = ddm_rows(spec["ref"], r["book"])
    D = pd.read_csv(os.path.join(spec["ref"], "ddm-months.tsv"), sep="\t", float_precision="round_trip")
    D = D[(D["book"] == r["book"]) & (D["phase"] == r["phase"])].set_index("block")
    ru = lambda x: str(x).replace(".", ",")
    parts = []
    for (key, name), mon in zip(r["months"], ("October", "November", "Dec 1-18")):
        c = rows[mon]
        parts.append(f"{name}: реальная {ru(c[5])}, по рынку {ru(c[7])} (худшая фаза {c[10].replace('phase ', '')} мс; фаза 0: {ru('%.2f' % D.loc[key, 'dd_real_pct_D0'])} / {ru('%.2f' % D.loc[key, 'dd_mtm_worst_pct_D0'])})")
    return (f"retune run H best (ячейка {r['book']}: E6 0,5, E1 120 с, K2 0,125, K3 2), фаза 0, {r['period']}; строка = позиция движка (все лоты монеты и стороны до нуля), раскрывается в лоты · "
            "метки маржи (только метки, ни одна позиция не убрана): «маржин-кол с L×» = позиция была бы ликвидирована при изолированной марже с плечом L× и выше (линия 1/L − 1 % хода от входного номинала); кросс-маржа 1 % и 2,5 %: 0 вызовов · "
            "«принудительно» = открытый хвост: лот закрыт концом ленты (600 с после окна) · "
            "просадка с обнулением каждый месяц, % от 10 000 $ (медианная фаза · худшая из четырёх; по рынку = по худшей цене секунды): " + "; ".join(parts) + " · "
            "линия центра и лесенка на графиках не нарисованы: центр движка (kg 0,035, taux 228,6 с) страницей не пересчитывается")


def reconcile_walk(spec, F, eq_dir):
    """The per-coin $ of the rows against the final equity $ of `alpha-wick equity` (the same run, the same part) -> (ok, rows [(coin, page $, stored $)], worst abs diff)."""
    w = WALK[spec["walk"]]
    doc = json.load(open(os.path.join(spec["dir"], "equity.json"), encoding="utf-8"))
    part = next(p for p in doc["parts"] if p["label"] == WALK_PART)
    stored = {c["sym"]: float(c.get("usd", 0.0)) for c in part["cells"][w["cell"]]["coins"] if c.get("n", 0) > 0}
    page = F.groupby("coin")["usd"].sum().to_dict()
    rows = [(c, page.get(c, 0.0), stored.get(c, 0.0)) for c in sorted(set(page) | set(stored))]
    worst = max([abs(a - b) for _c, a, b in rows] or [0.0])
    return worst < 0.005, rows, worst


def reconcile_layer(layer, spec, run_root, F):
    if layer in WALK:
        return reconcile_walk(spec, F, run_root)
    if layer in RETUNE:
        return reconcile_retune(spec, F)
    import wick_page_runs as runs
    return runs.reconcile(spec, run_root, F)


def walk_episodes(layer, eq_dir, F):
    """В-341: the episodes of a layer as `alpha-wick equity` wrote them (`episodes-<cell>.tsv`: the grouping is Rust, nothing is grouped here) + the page's fill numbers of each episode; the $ of the episodes are checked against the fills."""
    import pandas as pd
    w = WALK[layer]
    E = pd.read_csv(os.path.join(eq_dir, w["run"], f"episodes-{w['cell']}.tsv"), sep="\t", float_precision="round_trip")
    by_ep = {}
    for r in F.itertuples():
        by_ep.setdefault(int(r.ep), []).append(int(r.i))
    if set(by_ep) != set(int(e) for e in E["ep"]) or sum(len(v) for v in by_ep.values()) != int(E["n_fills"].sum()):
        raise SystemExit(f"{layer}: the episodes file and the fills file disagree")
    if abs(float(E["usd"].sum()) - float(F["usd"].sum())) > 0.005:
        raise SystemExit(f"{layer}: the episodes' $ differ from the fills' $")
    rows = []
    for e in E.itertuples():
        kind = KIND[WALK_KIND[int(e.how)]][0]
        rows.append([int(e.ep), e.sym, 1 if e.sd > 0 else 0, int(e.t_open), int(e.t_close), int(e.n_fills), round(float(e.max_size), 2), float(e.avg_in), float(e.avg_out), float(e.usd), kind, int(e.n_forced), int(e.n_stop), by_ep[int(e.ep)]])
    return rows


def walk_equity_doc(layer, eq_dir):
    """The equity.json of a layer's trades directory: the shown cell and the host (S), every part of the group, copied from `alpha-wick equity` (nothing is computed here)."""
    w = WALK[layer]
    doc = json.load(open(os.path.join(eq_dir, w["run"], "equity.json"), encoding="utf-8"))
    beside = w.get("beside", WALK_HOST)
    keep = [w["cell"]] + ([beside] if beside and w["cell"] != beside else [])
    parts = [dict(label=p["label"], base=p["base"], cells={c: p["cells"][c] for c in keep}) for p in doc["parts"]]
    return dict(v=doc["v"], month=w["month"], cell=w["cell"], beside=beside, pos_usd=doc["pos_usd"], ms0=doc["ms0"], ms1=doc["ms1"], defs=doc["defs"], shown=WALK_PART, parts=parts)


def fix_kinds(layer, F):
    """The layers whose builder wrote `how` from the fee fit (0 = maker exit, 3 = anything else) call every reaction fill «end of tape». The stored $ tells the exit: a taker entry (3.5 bps, vid >= 2) + a maker exit at the live centre
    (1.4) costs 4.9 bps = `maker at the target`; 7.0 bps = a taker exit of a rule the layer did not store. -> (F, rows read as maker exit, rows kept as taker exit)."""
    if layer not in HOW_DERIVED or layer in WALK:
        return F, 0, 0
    m = F["exit_kind"] == "end of tape"
    if not m.any():
        return F, 0, 0
    pos = F["pos"].to_numpy(float) if "pos" in F.columns else np.full(len(F), POS)
    gross = F["sd"].to_numpy(float) * (F["price_out"].to_numpy(float) - F["price_in"].to_numpy(float)) / F["price_in"].to_numpy(float) * pos
    fee_bps = (gross - F["usd"].to_numpy(float)) / pos * 1e4
    mk = m.to_numpy() & (np.abs(fee_bps - (TK + MK)) < 0.02) & (F["vid"].to_numpy() >= 2)
    tk = m.to_numpy() & ~mk
    F = F.copy()
    F.loc[mk, "exit_kind"] = "maker at the target"
    F.loc[tk, "exit_kind"] = "taker exit (rule not stored)"
    return F, int(mk.sum()), int(tk.sum())


def load_ctx(a, keys):
    """keys = {(coin symbol, window start D ms)} -> {(symbol, D): dict(tick, wend, armed [(t0 ms, t1 ms)], floor)}: the tick, the end and the selector's armed intervals of the window from the shards of the levers run (as wick_page_export), the coin's
    own floor (sigma) from the attrs (the p15 of the depth of its wicks known at D, as the kernels)."""
    if not keys:                                                               # no layer with a rung band (the site's four books): nothing is read
        return {}
    import coin_fit as cf
    import wick_page_export as wpe
    z = np.load(a.attrs, allow_pickle=True)
    M, syms = z["M"], [str(x) for x in z["syms"]]
    cid = {s_: i for i, s_ in enumerate(syms)}
    W, I = wpe.load_windows(a.shards)
    Wm = W[(W["fam"] == 1) & (W["status"] == 0)]
    byD = {(int(r.coin), int(round(r.D))): r.Index for r in Wm.itertuples()}
    Im = I[I["sel"] == wpe.MAIN_SEL]
    arm = {int(w): [(float(x), float(y)) for x, y in zip(g["t0"], g["t1"])] for w, g in Im.groupby("w")}
    am = {}
    out = {}
    for sym, D in sorted(keys):
        c = cid.get(sym)
        w = byD.get((c, int(D))) if c is not None else None
        if w is None:
            continue
        if c not in am:
            A = M[M[:, cf.AI["coin"]] == c]
            am[c] = (A[:, cf.AI["t_last"]], A[:, cf.AI["depth_sig"]])
        t_last, depth = am[c]
        r = W.loc[w]
        out[(sym, int(D))] = dict(tick=float(r["tick"]), wend=float(r["wend"]), armed=arm.get(int(w), []), floor=coin_floor(depth[cf.known_mask(t_last, float(D))]))
    return out


def kind_check(F, layer):
    bad = sorted(set(F["exit_kind"]) - set(KIND))
    if bad:
        raise SystemExit(f"{layer}: exit kinds without a label: {bad}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--page", default="/data/pages/ml")
    ap.add_argument("--layers", default=",".join(LAYERS))
    ap.add_argument("--base-fills", default="/data/tk1125/equity/out", help="the directory of `alpha-wick equity` outputs of the walker layers (<run group>/equity.json, fills-<cell>.tsv)")
    ap.add_argument("--run-root", default="/data/tk1125/wick-layers/src")
    ap.add_argument("--stage", default="/data/tk1125/wick-trades/stage")
    ap.add_argument("--attrs", default="/data/tk1125/coin-fit/s1/attrs.npz", help="the wick attributes (the coin's own floor)")
    ap.add_argument("--shards", default="/data/tk1125/levers/s2", help="the shards of the levers run (the selector's armed intervals of every window)")
    ap.add_argument("--events", default="/data/tk1125/setups/tape/events.npz", help="the wick events (event-clock layers: the selector of the R1 run)")
    ap.add_argument("--watch", default="/data/tk1125/levers/watch/watch.npz", help="the hourly rank of the coins (event-clock layers)")
    ap.add_argument("--srcd", default="/data/tk1125/wick-k1", help="frozen.npz / skipped.npz: the windows of the R1 run (event-clock layers)")
    ap.add_argument("--retune-root", default="/data/tk1125/retune-site-rh", help="the retune layers: <root>/dump (engine output of `alpha-wickentry retune run --marks --dump-fills`) and <root>/ref (the stored run-J files: book.tsv, ddm-j.md)")
    ap.add_argument("--procs", type=int, default=8)
    ap.add_argument("--limit", type=int, default=0, help="a smoke: the first N fills of each layer; the result goes to wk-<layer>-smoke, nothing to the page's data/book")
    a = ap.parse_args()
    RETUNE_ROOT[0] = a.retune_root
    t_all = time.time()
    import pandas as pd
    import coin_fit as cf
    import wick_page_runs as runs
    assert (cf.POS, cf.MK, cf.TK) == (POS, MK, TK), "the constants of the exporter differ from coin_fit"
    layers = a.layers.split(",")
    # 1. the fills of every layer and the per-coin reconcile BEFORE any tape is read
    fills, spec_of, relab = {}, {}, {}
    for L in layers:
        F, spec = load_layer(L, a.run_root, a.base_fills)
        F, n_mk, n_tk = fix_kinds(L, F)
        kind_check(F, L)
        if n_mk or n_tk:
            print(f"  {L}: {n_mk + n_tk} fills read as «end of tape» by the layer builder: {n_mk} maker exit after a taker entry, {n_tk} taker exit of a rule not stored", flush=True)
        relab[L] = (n_mk, n_tk)
        ok, rows, worst = reconcile_layer(L, spec, a.base_fills if L in WALK else a.run_root, F)
        if L in RETUNE:
            bk = retune_book_check(spec, F)
            print(f"  {L}: book.tsv per block: " + "; ".join(f"{k} page {v['page_usd']:.6f} book {v['book_net']:.6f}" for k, v in bk.items()), flush=True)
            if any(v["book_net"] is None or abs(v["page_usd"] - v["book_net"]) >= 0.005 for v in bk.values()) and not a.limit:
                print("FAIL: the block totals of the page differ from the stored book: nothing written", flush=True)
                sys.exit(3)
        print(f"{L}: {len(F)} fills, Σ ${F['usd'].sum():.2f}, {len(rows)} coins, reconcile {spec['recon']['col']}: max |page $ - csv $| = {worst:.9f}", flush=True)
        if not ok and not a.limit:
            for c_, pg_, cs_ in rows:
                if abs(pg_ - cs_) >= 0.005:
                    print(f"  {c_}: page {pg_:.4f} csv {cs_:.4f}", flush=True)
            print("FAIL: the per-coin $ do not reconcile with the run's csv: nothing written", flush=True)
            sys.exit(3)
        F = F.sort_values(["t_in_ms", "coin"], kind="stable").reset_index(drop=True)
        if a.limit:
            F = F.iloc[:a.limit]
        F["i"] = np.arange(1, len(F) + 1)
        fills[L], spec_of[L] = F, spec
    ovl_all = {L: (macd_series(L, spec_of[L], fills[L]) if RETUNE[L].get("macd") else load_overlay(L, spec_of[L])) for L in layers if L in RETUNE}   # the engine's Kalman centre, burst signal and resting limits of every position (retune layers); the MACD layers: the 0.25-s series
    # 2. the tape, one pass per coin for all layers
    specs = runs.load_specs()
    bspecs = {L: band_spec_of(L, specs.get(L)) for L in layers}
    needs = {"G"} | {"V10" for b in bspecs.values() if b["kind"] == "V"} | {"E60" for b in bspecs.values() if b["kind"] == "E"} | {"trig" for b in bspecs.values() if b["gate"] and b["gate"].get("kind") == "trig"}
    ctx_all = load_ctx(a, {(r.coin, int(r.window_ms)) for L_, F in fills.items() if L_ not in WALK and L_ not in RETUNE for r in F.itertuples()})
    print(f"band context: {len(ctx_all)} windows (tick, end, selector intervals, floor)", flush=True)
    by_coin, wctx = {}, {}
    for L, F in fills.items():
        for r in F.itertuples():
            by_coin.setdefault(r.coin, []).append(dict(layer=L, i=int(r.i), sym=r.coin, sd=float(r.sd), pin=float(r.price_in), pout=float(r.price_out), t_in=float(r.t_in_ms), t_out=float(r.t_out_ms),
                                                       usd=float(r.usd), kind=r.exit_kind, centre=float(r.centre), pos=float(getattr(r, "pos", POS)), D=float(r.window_ms), ep=int(getattr(r, "ep", -1)), rung=int(getattr(r, "rung", -1)),
                                                       vid=int(r.vid), mult=float(r.mult), level=float(r.level), lad=[float(getattr(r, f"r{q}")) for q in range(5)] if L == "base" else None))
            cx = ctx_all.get((r.coin, int(r.window_ms))) if L not in WALK and L not in RETUNE else None
            if cx is not None:
                wctx.setdefault(r.coin, {})[int(r.window_ms)] = cx
    run_id = time.strftime("%Y%m%d-%H%M%S")
    stage = os.path.join(a.stage, run_id)
    os.makedirs(stage, exist_ok=True)
    evi = {}
    if EVENT_LAYERS & set(layers):
        import wick_r1_page as r1p
        syms_ev = {r.coin for L in layers if L in EVENT_LAYERS for r in fills[L].itertuples()}
        inp, wend_all, cid = r1p.load_inputs(a.attrs, a.events, a.watch, a.srcd, syms_ev)
        for s_ in syms_ev:
            if s_ in inp:
                evi[s_] = dict(inp=inp[s_], wend={D_: w_ for (c_, D_), w_ in wend_all.items() if c_ == cid[s_]})
        r1p.warm_up()
        print(f"event-clock context: {len(evi)} coins of {len(syms_ev)}", flush=True)
    ovl_job = {s: {(f["layer"], f["ep"]): ovl_all[f["layer"]][f["ep"]] for f in fl if f["layer"] in ovl_all and f["ep"] in ovl_all[f["layer"]]} for s, fl in by_coin.items()}
    jobs = sorted(((s, fl, stage, bool(a.limit), wctx.get(s, {}), bspecs, needs, evi.get(s), ovl_job[s], None if a.limit else os.path.join(a.page, "data", "book")) for s, fl in by_coin.items()), key=lambda j: -len(j[1]))
    extras = {L: {} for L in layers}
    nbook = nticks = 0
    with mp.Pool(a.procs) as pool:
        for sym, out, nb, nt, sec in pool.imap_unordered(coin_job, jobs):
            for L, i, ex in out:
                extras[L][i] = ex
            nbook += nb
            nticks += nt
            print(f"  {sym}: {len(out)} fills, {nb} tick files, {sec:.0f} s", flush=True)
    # 3. the indexes; the per-coin $ of the rows against the csv once more
    ver = int(time.time())
    summary = {}
    for L in layers:
        label, tab, note = LAYERS[L]
        F = fills[L]
        if L in RETUNE:
            note = macd_note(L) if RETUNE[L].get("macd") else retune_note(L, spec_of[L], F)
        rows, kinds_used = [], {}
        for r in F.itertuples():
            ex = extras[L][int(r.i)]
            code, lab, _role, _t = KIND[r.exit_kind]
            kinds_used[code] = lab
            rows.append([int(r.i), PER, r.coin, int(r.t_in_ms), int(r.t_out_ms), float(r.price_in), float(r.price_out), float(r.centre), code, float(r.usd), 0, [], ex["c_t0"], ex["c_n"], ex["be_px"], ex["be"],
                         ex["mfe"], ex["mae"], 0, 1, ex["lg"]] + ([int(r.i) if RETUNE.get(L, {}).get("lots") else int(r.ep)] if L in WALK or L in RETUNE else []))
        page_by_coin = {}
        for x in rows:
            page_by_coin[x[2]] = page_by_coin.get(x[2], 0.0) + x[9]
        ok2, _rr, worst2 = reconcile_layer(L, spec_of[L], a.base_fills if L in WALK else a.run_root, pd.DataFrame(dict(coin=list(page_by_coin), usd=list(page_by_coin.values())))) if not a.limit else (True, [], 0.0)
        if not ok2:
            print(f"FAIL {L}: the rows of the index do not reconcile with the csv (max {worst2:.9f}): nothing moved to the page", flush=True)
            sys.exit(3)
        ck = [extras[L][int(i)] for i in F["i"]]
        n_long = sum(e["lg"] for e in ck)
        checks = dict(fills=len(rows), long=n_long, short=len(rows) - n_long, usd_sum=round(sum(x[9] for x in rows), 6), reconcile=dict(file=spec_of[L]["recon"]["file"], col=spec_of[L]["recon"]["col"], max_abs_usd=round(worst2, 9)),
                      usd_to_the_cent=int(sum(e["ok_usd"] for e in ck)), page_sum_equals_usd=int(sum(e["ok_sum"] for e in ck)), tape_print_at_entry_ms=int(sum(e["ok_t"] & 1 for e in ck)),
                      tape_print_at_exit_ms=int(sum((e["ok_t"] >> 1) & 1 for e in ck)), centre_series=int(sum(e["n_ctr"] > 0 for e in ck)), centre_at_fill_equals_stored=int(sum(e["ok_ctr"] & 1 for e in ck)), centre_in_60s_before_fill_equals_stored=int(sum((e["ok_ctr"] >> 1) & 1 for e in ck)),
                      band=dict(kind=bspecs[L]["kind"], floor=bspecs[L]["floor"], fills_with_band=int(sum(e["n_band"] > 0 for e in ck)), no_window_context=int(sum(1 - e["band_ctx"] for e in ck if e["n_ctr"] > 0)),
                                resting_fills=int(sum(e["b_rest"] for e in ck)), resting_level_equals_rung_exact=int(sum(e["b_hit"] for e in ck)), resting_level_equals_rung_drawn=int(sum(e["b_hit_q"] for e in ck)),
                                resting_level_within_1_tick_drawn=int(sum(e["b_near_q"] for e in ck)), reaction_fills=int(sum(e["b_react"] for e in ck)), reaction_level_is_a_rung_in_700s_exact=int(sum(e["b_seen"] for e in ck)),
                                reaction_level_is_a_rung_in_700s_drawn=int(sum(e["b_seen_q"] for e in ck))),
                      exit_kinds=dict(end_read_as_maker_exit_after_taker_entry=relab[L][0], end_taker_exit_rule_not_stored=relab[L][1], end_of_tape_rows=int(sum(1 for x in rows if x[8] == "end"))))
        if L in EVENT_LAYERS:                                                  # no 1-s grid here: the claims are about the centre at the placement print and the level of the fill's rung
            checks.pop("centre_in_60s_before_fill_equals_stored")
            evs = [e["ev"] for e in ck if e.get("ev") is not None]
            checks["event"] = dict(clock="event", tau_s=5, hold_s=8, fills=len(ck), window_found=len(evs), placement_found=sum(x["found"] for x in evs), centre_at_placement_equals_stored_exact=sum(x["cen_exact"] for x in evs),
                                   centre_at_placement_equals_stored_page=sum(x["cen_page"] for x in evs), level_equals_stored_exact=sum(x["lvl_exact"] for x in evs), level_equals_stored_page=sum(x["lvl_page"] for x in evs),
                                   level_within_1_tick_page=sum(x["lvl_near"] for x in evs), entry_print_in_tape=sum(x["ent_print"] for x in evs), knots_total=sum(x["n_knots"] for x in evs), knots_max=max([x["n_knots"] for x in evs] or [0]),
                                   placements_total=sum(x["n_pl"] for x in evs))
        mo = WALK_MONTH[WALK[L]["month"]] if L in WALK else dict(lo=START, hi=END, period=RETUNE[L]["period"]) if L in RETUNE else dict(lo="2026-09-14", hi="2026-11-13", period="входы 14.09.2026 00:00 UTC – 13.11.2026 23:59 UTC")
        idx = dict(v=ver, feats=[], kinds=kinds_used, periods={PER: tab}, k=0, silhouette=None, clusters=[], lo=mo["lo"], hi=mo["hi"], live_hi=None, live_ms=None, note=note,
                   sub=f"фитили · {note} · лонг и шорт · время GMT+4", cols=COLS + (["ep"] if L in WALK or L in RETUNE else []), trades=rows, margin=500, lev=1,
                   layer=dict(id=L, title=tab, source=os.path.basename(spec_of[L]["dir"]) if L != "base" else os.path.basename(a.base_fills), period=mo["period"]), checks=checks)
        if L in RETUNE:                                                        # one row per engine position, its lots = the fills; the margin labels in the exit-kind column
            ep_rows, ep_kinds, lab_counts = line_episodes(F) if RETUNE[L].get("lots") else retune_episodes(L, spec_of[L], F)
            idx["episodes"] = dict(cols=EP_COLS, rows=ep_rows)
            idx["kinds"].update(ep_kinds)
            checks["margin_labels"] = lab_counts
            checks["book_blocks"] = retune_book_check(spec_of[L], F)
            checks["zero_money_pairs"] = int(((F["how"] == 21) & (F["usd"] == 0.0)).sum())
            oc = [e["ovc"] for e in ck]
            if not RETUNE[L].get("series", True):
                checks["orders"] = dict(lots=len(oc), with_line=sum(c["line"] for c in oc if c))
                if checks["orders"]["with_line"] != len(oc):
                    print(f"FAIL {L}: a lot without its order: nothing written", flush=True)
                    sys.exit(3)
            elif RETUNE[L].get("macd"):                                          # the MACD layers: every lot carries its slice of the engine's 0.25-s series
                checks["macd"] = macd_checks(L, oc, a.limit)
                print(f"  {L}: macd {json.dumps(checks['macd'])}", flush=True)
            else:
                n_ov = sum(c is not None for c in oc)
                checks["overlay"] = dict(lots=len(oc), with_overlay=n_ov, fill_has_its_limit=sum(c["fill_limit"] for c in oc if c), centre_at_fill_equals_engine=sum(c["centre_equals"] for c in oc if c), armed_at_fill=sum(c["armed_at_fill"] for c in oc if c),
                                         lots_with_kalman=sum(c["n_kalman"] > 0 for c in oc if c), lots_with_signals=sum(c["n_signals"] > 0 for c in oc if c), lots_with_limits=sum(c["n_limits"] > 0 for c in oc if c),
                                         kalman_points=sum(c["n_kalman"] for c in oc if c), signals=sum(c["n_signals"] for c in oc if c), limits=sum(c["n_limits"] for c in oc if c),
                                         max_kalman=max([c["n_kalman"] for c in oc if c] or [0]), max_limits=max([c["n_limits"] for c in oc if c] or [0]))
                o_ = checks["overlay"]
                print(f"  {L}: overlay {json.dumps(o_)}", flush=True)
                if not a.limit and not (n_ov == len(oc) == o_["fill_has_its_limit"] == o_["centre_at_fill_equals_engine"] == o_["lots_with_kalman"] == o_["lots_with_limits"]):
                    print("FAIL: a lot has no overlay, no limit with its fill, or a centre that differs from the engine's: nothing written", flush=True)
                    sys.exit(3)
        if L in WALK:                                                          # per-coin equity and table: `equity.json` beside index.json (the app asks for it only when `eq` is set)
            idx["episodes"] = dict(cols=EP_COLS, rows=walk_episodes(L, a.base_fills, F))
            eq = walk_equity_doc(L, a.base_fills)
            idx["eq"] = dict(file="equity.json", cell=eq["cell"], beside=eq["beside"], part=eq["shown"], month=eq["month"])
            with open(os.path.join(stage, label, "trades", "equity.json"), "w", encoding="utf-8") as fh:
                json.dump(eq, fh, ensure_ascii=False, separators=(",", ":"))
        d = os.path.join(stage, label, "trades")
        with open(os.path.join(d, "index.json"), "w", encoding="utf-8") as fh:
            json.dump(idx, fh, ensure_ascii=False, separators=(",", ":"))
        with open(os.path.join(d, "check.json"), "w", encoding="utf-8") as fh:
            json.dump(checks, fh, ensure_ascii=False, separators=(",", ":"))
        summary[L] = checks
        print(f"{L}: {json.dumps(checks, ensure_ascii=False)}", flush=True)
    # 4. into the page: the layer directories (swap), the tick files (keep a wider existing window)
    suffix = "-smoke" if a.limit else ""
    for L in layers:
        label = LAYERS[L][0] + suffix
        dst = os.path.join(a.page, "data", "runs", label, "trades")
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        shutil.rmtree(dst + ".old", ignore_errors=True)
        if os.path.isdir(dst):
            os.rename(dst, dst + ".old")
        shutil.move(os.path.join(stage, LAYERS[L][0], "trades"), dst)
        shutil.rmtree(dst + ".old", ignore_errors=True)
    nmoved = nkept = 0
    if not a.limit:
        bdir = os.path.join(a.page, "data", "book")
        os.makedirs(bdir, exist_ok=True)
        for fn in os.listdir(os.path.join(stage, "book")):
            dst = os.path.join(bdir, fn)
            if os.path.exists(dst):
                w = head_win(dst)
                n = head_win(os.path.join(stage, "book", fn))
                if w and n and w[0] <= n[0] and w[1] >= n[1]:
                    nkept += 1
                    continue
            os.replace(os.path.join(stage, "book", fn), dst)
            nmoved += 1
    if not a.limit:
        shutil.rmtree(stage, ignore_errors=True)
    print(f"book: {nbook} tick files built ({nticks} prints), {nmoved} moved to data/book, {nkept} kept (an existing file covers the window)", flush=True)
    print(f"WALL {time.time() - t_all:.0f} s, stage {stage}", flush=True)


def head_win(path):
    """(lo, hi) of a tick file from its first bytes (tk753_book.file_win)."""
    import re
    with (gzip.open if path.endswith(".gz") else open)(path, "rb") as fh:
        head = fh.read(400).decode("utf-8", "replace")
    m_lo, m_hi = re.search(r'"lo":(\d+)', head), re.search(r'"hi":(\d+)', head)
    return (int(m_lo.group(1)), int(m_hi.group(1))) if m_lo and m_hi else None


if __name__ == "__main__":
    main()
