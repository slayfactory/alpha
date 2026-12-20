#!/usr/bin/env python3
"""chron — летопись выводов и протоколов (TK-646): одна SQLite на srv (`/data/chron/chron.sqlite`) — источник правды.

Записи (вердикты, предрегистрации, поправки, замеры), разделы протоколов и типизированные ссылки между ними,
задачами, решениями, коммитами, файлами и карточками kb. Записи неизменяемы (триггеры БД), раздел протокола
«до счёта» неизменяем; исправление — новая строка со ссылкой на старую.

Работает отовсюду: на srv — прямо с БД; с ПК и из worktree — тот же файл исполняется на srv по ssh
(ключ `-i`, `UserKnownHostsFile` — кириллица в HOME), локально делается только чтение файлов и проверка git.
Ядро — один файл (исполняется на srv по ssh), только стандартная библиотека Python 3.8+; сайта нет (TK-1019). Описание — `docs/research/CHRONICLE.md`.
"""
import argparse
import base64
import datetime
import hashlib
import json
import os
import re
import sqlite3
import subprocess
import sys
import time
import unicodedata
from pathlib import Path
from urllib.parse import quote

SRV_DB = "/data/chron/chron.sqlite"
SRV_HOST = "root@5.231.25.224"
TZ = datetime.timezone(datetime.timedelta(hours=4))
VERDICTS = ("работает", "не работает", "не ясно", "описательно")
# the English forms of the verdict labels (glossary: works / does not work / unclear / descriptive) are accepted at input; the DB keeps the Russian enum
VERDICT_EN = {"works": "работает", "does not work": "не работает", "unclear": "не ясно", "descriptive": "описательно"}


def verdict_norm(v):
    if not isinstance(v, str):
        return v
    return VERDICT_EN.get(re.sub(r"[\s_-]+", " ", v.strip().lower()), v)


def vessel_norm(v):
    """TK-1066: «stops, size» / «size stops» → the stored form «stops,size» (VESSELS order, no repeats); empty → None; «none» stands alone; unknown value → ChronError."""
    if v is None:
        return None
    toks = [t.replace("_", "-") for t in re.split(r"[\s,;+]+", str(v).strip().lower()) if t]
    if not toks:
        return None
    bad = [t for t in toks if t not in VESSELS]
    if bad:
        raise ChronError("vessel «%s» — only %s (docs/research/VESSELS.md §1; several: comma separated)" % (", ".join(bad), " · ".join(VESSELS)))
    if "none" in toks and set(toks) != {"none"}:
        raise ChronError("vessel: «none» (a row outside П-42) stands alone")
    return ",".join(t for t in VESSELS if t in toks)


def vessel_has(stored, v):
    return v in (stored or "").split(",")
METRIC_COLS = ("side", "cell", "uni", "win", "trades", "usd", "mean_usd", "sharpe", "verdict", "same_data", "from_text", "src", "src_commit",
               "src_ptr", "extra")
KINDS = ("verdict", "prereg", "amend", "freeze", "result", "step", "measure", "experiment", "correction", "note")
SCHEMA_VERSION = 17
# why an entry has no numbers (TK-661): the metric_gap row — an explanation of the gap in the DB, not in the card
GAP_REASONS = ("предрегистрация", "заморозка", "не запускалось", "числа не вписаны", "чисел сделок нет")
HERE = Path(__file__).resolve().parent if "__file__" in globals() else Path.cwd()

SCHEMA = """
CREATE TABLE entry(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  ts TEXT,                       -- когда сделано: ГГГГ-ММ-ДД[THH:MM]+04:00 (GMT+4); NULL — в источнике нет даты
  task TEXT, project TEXT,       -- TK-NNN; П-NN / G-NNN
  kind TEXT NOT NULL,
  hypothesis TEXT,
  verdict TEXT CHECK (verdict IS NULL OR verdict IN ('работает','не работает','не ясно','описательно')),
  usd REAL, trades INTEGER, sharpe REAL,            -- ключевые числа: $ на ставку 500 $, сделок, Шарп
  same_data INTEGER CHECK (same_data IS NULL OR same_data IN (0,1)),   -- «найдено на этих данных»
  title TEXT NOT NULL, body TEXT NOT NULL,
  fields TEXT,                   -- JSON: ячейки таблицы источника и прочее разобранное
  parsed TEXT,                   -- JSON (перенос): откуда взято каждое поле и почему поле пусто
  corrects INTEGER REFERENCES entry(id),
  src TEXT, h TEXT NOT NULL,     -- источник переноса (путь:строка); sha256 тела
  author TEXT, created TEXT NOT NULL);
CREATE INDEX entry_task ON entry(task);
CREATE INDEX entry_project ON entry(project);
CREATE INDEX entry_ts ON entry(ts);
CREATE TRIGGER entry_immutable BEFORE UPDATE ON entry BEGIN SELECT RAISE(ABORT, 'chron: запись неизменяема — добавь исправление (--corrects)'); END;
CREATE TRIGGER entry_nodelete BEFORE DELETE ON entry BEGIN SELECT RAISE(ABORT, 'chron: запись неизменяема — удалять нельзя'); END;

CREATE TABLE protocol(id TEXT PRIMARY KEY, short TEXT NOT NULL, title TEXT NOT NULL, path TEXT, created TEXT NOT NULL);
CREATE TABLE psec(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  protocol TEXT NOT NULL REFERENCES protocol(id),
  ord REAL NOT NULL, level INTEGER NOT NULL, num TEXT, heading TEXT NOT NULL,
  body TEXT NOT NULL,            -- текст раздела дословно, со строкой заголовка
  kind TEXT,                     -- rules | gates | alpha | verdict_rule | data | hypothesis | amendment | other (по словам заголовка)
  alpha TEXT,                    -- первое «α = …» в разделе
  prereg INTEGER NOT NULL DEFAULT 0, prereg_at TEXT,   -- помечен «до счёта» и когда записан
  locked INTEGER NOT NULL DEFAULT 0,
  amends INTEGER REFERENCES psec(id),
  src TEXT, h TEXT NOT NULL, author TEXT, created TEXT NOT NULL);
CREATE INDEX psec_proto ON psec(protocol, ord);
CREATE TRIGGER psec_locked BEFORE UPDATE ON psec WHEN OLD.locked = 1 BEGIN SELECT RAISE(ABORT, 'chron: раздел записан до счёта и неизменяем — добавь поправку (--amends)'); END;
CREATE TRIGGER psec_nodelete BEFORE DELETE ON psec BEGIN SELECT RAISE(ABORT, 'chron: раздел протокола удалять нельзя'); END;

CREATE TABLE link(src TEXT NOT NULL, dst TEXT NOT NULL, rel TEXT NOT NULL, origin TEXT, created TEXT NOT NULL, PRIMARY KEY (src, dst, rel));
CREATE INDEX link_dst ON link(dst);
CREATE TRIGGER link_nodelete BEFORE DELETE ON link BEGIN SELECT RAISE(ABORT, 'chron: ссылки только добавляются'); END;
CREATE TRIGGER link_noupdate BEFORE UPDATE ON link BEGIN SELECT RAISE(ABORT, 'chron: ссылки только добавляются'); END;

-- снимки перенесённых md: файл восстанавливается байт в байт из chunk (тело записи/раздела + хвост, или текст рамки)
CREATE TABLE doc(ver INTEGER PRIMARY KEY AUTOINCREMENT, path TEXT NOT NULL, sha256 TEXT NOT NULL, bytes INTEGER NOT NULL, imported TEXT NOT NULL);
CREATE TABLE chunk(ver INTEGER NOT NULL REFERENCES doc(ver), ord INTEGER NOT NULL, node TEXT, text TEXT, suffix TEXT NOT NULL DEFAULT '', PRIMARY KEY (ver, ord));

-- узлы kb (карточки md в git) — связанный индекс, заменяется целиком командой sync-kb
CREATE TABLE kb_node(id TEXT PRIMARY KEY, type TEXT, status TEXT, title TEXT, date TEXT, path TEXT);
CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);
"""
PSEC_CUR_V3 = """CREATE VIEW psec_cur AS SELECT p.id, p.protocol, p.ord, p.level, p.num, p.heading, p.body, p.kind, p.alpha,
  CASE WHEN f.id IS NULL THEN p.prereg ELSE f.prereg END AS prereg, CASE WHEN f.id IS NULL THEN p.prereg_at ELSE f.prereg_at END AS prereg_at,
  p.locked, p.amends, p.src, p.h, p.author, p.created, f.id AS flag_id, f.reason AS flag_reason
  FROM psec p LEFT JOIN psec_flag f ON f.id = (SELECT max(id) FROM psec_flag WHERE psec = p.id);
"""
# user_version → statements; a new DB = SCHEMA + all steps in order
MIGRATE = {3: """
-- исправление флага «до счёта» перенесённого раздела (строка psec неизменяема): действует последняя строка (TK-646 v3)
CREATE TABLE psec_flag(
  id INTEGER PRIMARY KEY AUTOINCREMENT, psec INTEGER NOT NULL REFERENCES psec(id),
  prereg INTEGER NOT NULL CHECK (prereg IN (0,1)), prereg_at TEXT, reason TEXT NOT NULL, author TEXT, created TEXT NOT NULL);
CREATE INDEX psec_flag_psec ON psec_flag(psec, id);
CREATE TRIGGER psec_flag_noupdate BEFORE UPDATE ON psec_flag BEGIN SELECT RAISE(ABORT, 'chron: исправления флага только добавляются'); END;
CREATE TRIGGER psec_flag_nodelete BEFORE DELETE ON psec_flag BEGIN SELECT RAISE(ABORT, 'chron: исправления флага только добавляются'); END;
""" + PSEC_CUR_V3,
           4: """
-- числа записи: запись × сторона × клетка × вселенная × окно (TK-647); строки только добавляются
CREATE TABLE metric(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  entry INTEGER NOT NULL REFERENCES entry(id),
  side TEXT CHECK (side IS NULL OR side IN ('long','short','both')),
  cell TEXT, uni TEXT, win TEXT,                     -- клетка / вариант; вселенная; окно
  trades INTEGER, usd REAL, mean_usd REAL, sharpe REAL,   -- сделок; Σ $ на ставку 500 $; $ / сделку; Шарп годовой по дневному
  verdict TEXT CHECK (verdict IS NULL OR verdict IN ('работает','не работает','не ясно','описательно')),
  same_data INTEGER CHECK (same_data IS NULL OR same_data IN (0,1)),   -- «найдено на этих данных»
  from_text INTEGER NOT NULL DEFAULT 0 CHECK (from_text IN (0,1)),     -- 1 = «из текста» (таблица отчёта md / запись), не файл результатов
  src TEXT NOT NULL, src_commit TEXT, src_ptr TEXT,  -- файл в git; коммит, где он таким записан; место (путь JSON / строка)
  extra TEXT,                                        -- JSON: прочие числа строки (p, lo90 / hi90, ворота, сырой $ при иной ставке)
  h TEXT NOT NULL UNIQUE, author TEXT, created TEXT NOT NULL);
CREATE INDEX metric_entry ON metric(entry);
CREATE TRIGGER metric_noupdate BEFORE UPDATE ON metric BEGIN SELECT RAISE(ABORT, 'chron: числа только добавляются — исправление новой записью (--corrects)'); END;
CREATE TRIGGER metric_nodelete BEFORE DELETE ON metric BEGIN SELECT RAISE(ABORT, 'chron: числа только добавляются'); END;

-- поправка номера раздела (строка psec неизменяема): действует последняя (TK-647)
CREATE TABLE psec_num(
  id INTEGER PRIMARY KEY AUTOINCREMENT, psec INTEGER NOT NULL REFERENCES psec(id), num TEXT NOT NULL, reason TEXT NOT NULL,
  author TEXT, created TEXT NOT NULL);
CREATE INDEX psec_num_psec ON psec_num(psec, id);
CREATE TRIGGER psec_num_noupdate BEFORE UPDATE ON psec_num BEGIN SELECT RAISE(ABORT, 'chron: поправки номера только добавляются'); END;
CREATE TRIGGER psec_num_nodelete BEFORE DELETE ON psec_num BEGIN SELECT RAISE(ABORT, 'chron: поправки номера только добавляются'); END;
DROP VIEW psec_cur;
CREATE VIEW psec_cur AS SELECT p.id, p.protocol, p.ord, p.level, coalesce(n.num, p.num) AS num, p.heading, p.body, p.kind, p.alpha,
  CASE WHEN f.id IS NULL THEN p.prereg ELSE f.prereg END AS prereg, CASE WHEN f.id IS NULL THEN p.prereg_at ELSE f.prereg_at END AS prereg_at,
  p.locked, p.amends, p.src, p.h, p.author, p.created, f.id AS flag_id, f.reason AS flag_reason, n.id AS num_id
  FROM psec p LEFT JOIN psec_flag f ON f.id = (SELECT max(id) FROM psec_flag WHERE psec = p.id)
  LEFT JOIN psec_num n ON n.id = (SELECT max(id) FROM psec_num WHERE psec = p.id);
""",
           5: """
-- почему у записи нет чисел (TK-661): предрегистрация / заморозка / не запускалось / числа не вписаны / чисел сделок нет; только добавляются
CREATE TABLE metric_gap(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  entry INTEGER NOT NULL REFERENCES entry(id),
  reason TEXT NOT NULL CHECK (reason IN ('предрегистрация','заморозка','не запускалось','числа не вписаны','чисел сделок нет')),
  note TEXT, src TEXT, src_ptr TEXT,                 -- пояснение; где это видно (файл в git + строка)
  author TEXT, created TEXT NOT NULL, UNIQUE(entry, reason));
CREATE INDEX metric_gap_entry ON metric_gap(entry);
CREATE TRIGGER metric_gap_noupdate BEFORE UPDATE ON metric_gap BEGIN SELECT RAISE(ABORT, 'chron: пометки «нет чисел» только добавляются'); END;
CREATE TRIGGER metric_gap_nodelete BEFORE DELETE ON metric_gap BEGIN SELECT RAISE(ABORT, 'chron: пометки «нет чисел» только добавляются'); END;
""",
           6: """
-- замена строки чисел (TK-661): прежняя строка остаётся, но не действует (неверное место в источнике и т. п.); только добавляются
CREATE TABLE metric_fix(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  metric INTEGER NOT NULL UNIQUE REFERENCES metric(id), replaced_by INTEGER NOT NULL REFERENCES metric(id),
  reason TEXT NOT NULL, author TEXT, created TEXT NOT NULL, CHECK (metric <> replaced_by));
CREATE TRIGGER metric_fix_noupdate BEFORE UPDATE ON metric_fix BEGIN SELECT RAISE(ABORT, 'chron: замены чисел только добавляются'); END;
CREATE TRIGGER metric_fix_nodelete BEFORE DELETE ON metric_fix BEGIN SELECT RAISE(ABORT, 'chron: замены чисел только добавляются'); END;
CREATE VIEW metric_cur AS SELECT * FROM metric WHERE id NOT IN (SELECT metric FROM metric_fix);
""",
           7: """
-- хранилище клеток бэктеста (TK-674): та же таблица metric; ckey = канонический ключ клетки движка, bin = md5 бинарника движка.
-- У прежних строк оба NULL; METRIC_COLS и h прежних строк не меняются. Вид metric_cur (SELECT *) подхватывает столбцы сам.
ALTER TABLE metric ADD COLUMN ckey TEXT;
ALTER TABLE metric ADD COLUMN bin TEXT;
CREATE INDEX metric_cell ON metric(side, uni, win, ckey);
"""}
# indexes for the real queries to metric (TK-704): without them `check` read the whole table (4.4 GB) four times. Not a schema version: only indexes — rows and triggers are not
# affected; `optimize` and creation of a new DB put them with `IF NOT EXISTS`. metric_cell2 replaces metric_cell (the same prefix + ckey, bin → check_db covering).
MAINT_INDEXES = (
    ("metric_human", "CREATE INDEX IF NOT EXISTS metric_human ON metric(src, src_commit, from_text) WHERE ckey IS NULL"),   # metrics_sources, n_m in check_db
    ("metric_cellname", "CREATE INDEX IF NOT EXISTS metric_cellname ON metric(cell, side, uni, win)"),                      # lookup of a cell by name (tk684 / tk698)
    ("metric_cell2", "CREATE INDEX IF NOT EXISTS metric_cell2 ON metric(side, uni, win, ckey, bin)"),                      # cells_lookup / cells_count / n_c in check_db
)
MAINT_DROP = (("metric_cell", "metric_cell2"),)   # (the redundant index, the index that replaces it): dropped only when the replacing one exists
# influence of axes on profit and drawdown (TK-693, В-179): results of the TK-689 analysis by runs; tables are append-only
INFL_MET = ("n", "usd", "mean", "sh", "dd", "ddp", "gap", "rr")      # cell metrics: trades, Σ $, $/trade, Sharpe, drawdown $ / % of margin, re-high, R:R
INFL_DDL = """
CREATE TABLE infl_run(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  run_key TEXT NOT NULL UNIQUE,            -- sha1(инструмент + вселенная + окно + уровни + отпечатки клеток уровней): тот же ключ — тот же прогон, повтор не пишется
  created TEXT NOT NULL,                   -- GMT+4
  uni TEXT NOT NULL, win TEXT NOT NULL, stake REAL NOT NULL, anchor_entry INTEGER NOT NULL,
  levels TEXT NOT NULL,                    -- JSON: уровни, посчитанные этим прогоном
  tool TEXT NOT NULL,                      -- JSON {файл: sha1[:10]}: код инструмента на момент счёта
  git_sha TEXT, source TEXT NOT NULL,      -- коммит инструмента; compute | import-json:<каталог>
  feat_ver TEXT,                           -- sha1[:10] ml_features.json (вкладка «Признаки»): ключ infl_feat
  note TEXT, bins TEXT, entries TEXT, thresholds TEXT, anchors TEXT, levels_in_db TEXT, excluded TEXT,
  dup_keys INTEGER, dup_diff INTEGER, m_long INTEGER, m_short INTEGER);
CREATE TABLE infl_feat(
  ver TEXT NOT NULL, n INTEGER NOT NULL, name TEXT NOT NULL, cat TEXT NOT NULL, cat_short TEXT, cat_title TEXT, grp TEXT,
  PRIMARY KEY(ver, n)) WITHOUT ROWID;
CREATE TABLE infl_level(
  run INTEGER NOT NULL REFERENCES infl_run(id), side TEXT NOT NULL CHECK (side IN ('long','short')), k INTEGER NOT NULL,
  n_cells INTEGER, cells_full INTEGER, cells_sel INTEGER,
  sigma_sh REAL, noise_sh REAL, sigma_usd REAL, noise_usd REAL, m INTEGER, missing TEXT,
  fp TEXT,                                 -- sha1 id клеток уровней k и k−1 (опоры): без изменений — уровень не пересчитывается
  PRIMARY KEY(run, side, k)) WITHOUT ROWID;
CREATE TABLE infl_axis(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  run INTEGER NOT NULL REFERENCES infl_run(id), side TEXT NOT NULL CHECK (side IN ('long','short')), k INTEGER NOT NULL,
  grid TEXT NOT NULL CHECK (grid IN ('полная','отбор')), axis TEXT NOT NULL,
  feat_no INTEGER, cat TEXT, cat_short TEXT, lead TEXT,   -- № и вкладка «Признаки»; lead — ведущий ключ, если № взят у него (составная ось)
  n INTEGER, n_raw INTEGER, dead INTEGER,
%(dcols)s
  r_p REAL, r_d REAL, r REAL, grp TEXT, grp_p TEXT, grp_d TEXT,
  share_pos REAL, sign_stable INTEGER, months_same_sign INTEGER, months_stable INTEGER, d_months TEXT,
  max_abs_dsh REAL, above_noise_sh INTEGER, max_abs_dusd REAL, above_noise_usd INTEGER, share_removing REAL, missing INTEGER, dirs TEXT,
  null_cells INTEGER, null_applicable INTEGER, r_null REAL, r_null_p95 REAL, r_null_p REAL, r_null_d REAL, not_random INTEGER,
  cl TEXT CHECK (cl IS NULL OR cl IN ('name','small')), fam INTEGER, fam_ord INTEGER,   -- кластеры: участие, № семьи, порядок в семье
  UNIQUE(run, side, k, grid, axis));
CREATE INDEX infl_axis_q ON infl_axis(side, k, grid, run);
CREATE INDEX infl_axis_cat ON infl_axis(cat, side, k);
CREATE INDEX infl_axis_axis ON infl_axis(axis, run);
CREATE TABLE infl_cluster(
  run INTEGER NOT NULL REFERENCES infl_run(id), side TEXT NOT NULL, k INTEGER NOT NULL, grid TEXT NOT NULL,
  n_names INTEGER, n_small INTEGER, pairs INTEGER, n_fam INTEGER, PRIMARY KEY(run, side, k, grid)) WITHOUT ROWID;
CREATE TABLE infl_family(
  run INTEGER NOT NULL REFERENCES infl_run(id), side TEXT NOT NULL, k INTEGER NOT NULL, grid TEXT NOT NULL, fam INTEGER NOT NULL,
  size INTEGER, rep_axis TEXT, PRIMARY KEY(run, side, k, grid, fam)) WITHOUT ROWID;
CREATE TABLE infl_obs(                     -- значения оси: клетка × ось (кривые графиков); c_ — метрики клетки, d_ — Δ против опоры
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  axis_id INTEGER NOT NULL REFERENCES infl_axis(id), label TEXT, cell INTEGER REFERENCES metric(id), ref INTEGER REFERENCES metric(id),
  dir TEXT, dup INTEGER, partners TEXT, others TEXT,
%(ocols)s);
CREATE INDEX infl_obs_axis ON infl_obs(axis_id, label);
CREATE TABLE infl_inter(                   -- чистая интерактивность порядка k клетки (уровни ≥ 2)
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  run INTEGER NOT NULL REFERENCES infl_run(id), side TEXT NOT NULL, k INTEGER NOT NULL, grid TEXT NOT NULL,
  cell INTEGER REFERENCES metric(id), axes TEXT NOT NULL, tsig TEXT, n INTEGER, usd_cell REAL, usd REAL, daily_sum REAL, lo REAL, hi REAL, p_le0 REAL);
CREATE INDEX infl_inter_q ON infl_inter(run, side, k, grid);
CREATE VIEW infl_cur AS SELECT side, k, max(run) AS run FROM infl_level GROUP BY side, k;   -- последний прогон уровня
CREATE VIEW infl_value AS SELECT a.run, a.side, a.k, a.grid, a.axis, o.label, count(*) AS n_obs, sum(1 - o.dup) AS n_uniq,
%(vcols)s
  FROM infl_obs o JOIN infl_axis a ON a.id = o.axis_id GROUP BY o.axis_id, o.label;      -- точки кривых: среднее по клеткам значения оси
""" % dict(
    dcols="\n".join("  d_%s_mean REAL, d_%s_min REAL, d_%s_max REAL," % (m, m, m) for m in INFL_MET),
    ocols=",\n".join("  c_%s REAL, d_%s REAL" % (m, m) for m in INFL_MET),
    vcols=",\n".join("  avg(o.c_%s) AS c_%s, avg(CASE WHEN o.dup = 0 THEN o.d_%s END) AS d_%s, min(CASE WHEN o.dup = 0 THEN o.d_%s END) AS d_%s_min,"
                      " max(CASE WHEN o.dup = 0 THEN o.d_%s END) AS d_%s_max" % ((m,) * 8) for m in INFL_MET))
INFL_TABLES = ("infl_run", "infl_feat", "infl_level", "infl_axis", "infl_cluster", "infl_family", "infl_obs", "infl_inter")
INFL_TRIGGERS = "".join(
    "CREATE TRIGGER %s_noupdate BEFORE UPDATE ON %s BEGIN SELECT RAISE(ABORT, 'chron: результаты влияния осей только добавляются (прогон — новой строкой)'); END;\n"
    "CREATE TRIGGER %s_nodelete BEFORE DELETE ON %s BEGIN SELECT RAISE(ABORT, 'chron: результаты влияния осей только добавляются'); END;\n" % (t, t, t, t)
    for t in INFL_TABLES)
MIGRATE[8] = INFL_DDL + INFL_TRIGGERS
MIGRATE[9] = """
-- перенос файла в git (TK-704): строки link / metric неизменяемы и хранят прежний путь; перенос — новая строка «старый путь → новый» (файл или каталог с «/» на конце)
CREATE TABLE file_move(
  id INTEGER PRIMARY KEY AUTOINCREMENT, old TEXT NOT NULL UNIQUE, new TEXT NOT NULL, reason TEXT, author TEXT, created TEXT NOT NULL, CHECK (old <> new));
CREATE TRIGGER file_move_noupdate BEFORE UPDATE ON file_move BEGIN SELECT RAISE(ABORT, 'chron: переносы файлов только добавляются'); END;
CREATE TRIGGER file_move_nodelete BEFORE DELETE ON file_move BEGIN SELECT RAISE(ABORT, 'chron: переносы файлов только добавляются'); END;
"""
# verdicts by feature (TK-693): the unit = a feature of «Features» or a tab; the rule and constants — kb/task/TK-693.md; tables are append-only
INFLV_DDL = """
CREATE TABLE infl_vrun(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  run_key TEXT NOT NULL UNIQUE,            -- sha1(код + константы + прогоны infl + прогоны J): тот же ключ — тот же вердикт, повтор не пишется
  created TEXT NOT NULL,                   -- GMT+4
  rule TEXT NOT NULL,                      -- sha1[:10] текста правила (карточка kb/task/TK-693.md, раздел «Вердикт по признакам»)
  params TEXT NOT NULL,                    -- JSON: константы (назначено), сид и число повторов знак-флипа
  infl_runs TEXT NOT NULL,                 -- JSON {"сторона:k": прогон infl_run}
  mass TEXT, git_sha TEXT, note TEXT,
  summary TEXT);                           -- JSON: числа вердиктов и случайный фон (знак-флип) по сторонам
CREATE TABLE infl_vunit(
  vrun INTEGER NOT NULL REFERENCES infl_vrun(id), side TEXT NOT NULL CHECK (side IN ('long','short')), kind TEXT NOT NULL CHECK (kind IN ('feat','tab')),
  unit TEXT NOT NULL, name TEXT, verdict TEXT NOT NULL, reason TEXT,
  n_axes INTEGER, n INTEGER, n_j INTEGER, levels_vote TEXT,
  d_usd REAL, d_dd REAL, dj_usd REAL, dj_dd REAL, jsub_usd REAL, all_j_usd REAL, sign_a INTEGER, sign_b INTEGER, sign_j INTEGER,
  sel_n INTEGER, sel_usd REAL, sel_dd REAL,
  PRIMARY KEY(vrun, side, kind, unit)) WITHOUT ROWID;
CREATE TABLE infl_vlevel(
  vrun INTEGER NOT NULL REFERENCES infl_vrun(id), side TEXT NOT NULL, kind TEXT NOT NULL, unit TEXT NOT NULL, k INTEGER NOT NULL, grid TEXT NOT NULL,
  n INTEGER, n_axes INTEGER, d_usd REAL, d_a REAL, d_b REAL, d_dd REAL, share_pos REAL, share_neg REAL, excess REAL, vote TEXT,
  n_j INTEGER, dj_usd REAL, dj_dd REAL, share_j_pos REAL, share_j_neg REAL, jsub_usd REAL,
  PRIMARY KEY(vrun, side, kind, unit, k, grid)) WITHOUT ROWID;
"""
INFLV_TABLES = ("infl_vrun", "infl_vunit", "infl_vlevel")


def inflv_triggers(tables):
    return "".join(
        "CREATE TRIGGER %s_noupdate BEFORE UPDATE ON %s BEGIN SELECT RAISE(ABORT, 'chron: вердикты по признакам только добавляются (прогон — новой строкой)'); END;\n"
        "CREATE TRIGGER %s_nodelete BEFORE DELETE ON %s BEGIN SELECT RAISE(ABORT, 'chron: вердикты по признакам только добавляются'); END;\n" % (x, x, x, x) for x in tables)


INFLV_TRIGGERS = inflv_triggers(INFLV_TABLES)
MIGRATE[10] = INFLV_DDL + INFLV_TRIGGERS
# v11 (TK-693, amendment 2): the unit «key» (engine key), the source (engine / filter / mix) and the base candidate on the unit, the size on halves A / B and on J on the level.
# The unit and level tables are recreated; the migration stops if they already hold rows (at the time of writing there are no verdicts in the DB)
INFLV_DDL11 = """
CREATE TABLE infl_vunit(
  vrun INTEGER NOT NULL REFERENCES infl_vrun(id), side TEXT NOT NULL CHECK (side IN ('long','short')), kind TEXT NOT NULL CHECK (kind IN ('feat','tab','key')),
  unit TEXT NOT NULL, name TEXT, verdict TEXT NOT NULL, reason TEXT,
  n_axes INTEGER, n INTEGER, n_j INTEGER, levels_vote TEXT,
  d_usd REAL, d_dd REAL, dj_usd REAL, dj_dd REAL, jsub_usd REAL, all_j_usd REAL, sign_a INTEGER, sign_b INTEGER, sign_j INTEGER,
  sel_n INTEGER, sel_usd REAL, sel_dd REAL,
  src TEXT, cand TEXT,                     -- источник единицы (движок / фильтр / смесь); кандидат в базу у ключей: пусто / «кандидат (J подтверждает)» / «кандидат (без J)»
  PRIMARY KEY(vrun, side, kind, unit)) WITHOUT ROWID;
CREATE TABLE infl_vlevel(
  vrun INTEGER NOT NULL REFERENCES infl_vrun(id), side TEXT NOT NULL, kind TEXT NOT NULL, unit TEXT NOT NULL, k INTEGER NOT NULL, grid TEXT NOT NULL,
  n INTEGER, n_axes INTEGER, d_usd REAL, d_a REAL, d_b REAL, d_dd REAL, share_pos REAL, share_neg REAL, excess REAL, vote TEXT,
  n_j INTEGER, dj_usd REAL, dj_dd REAL, share_j_pos REAL, share_j_neg REAL, jsub_usd REAL,
  r_a REAL, r_b REAL, r_j REAL,            -- размер Σ|Δ| / Σ|Σ $ опоры| на ногах A, B, J
  PRIMARY KEY(vrun, side, kind, unit, k, grid)) WITHOUT ROWID;
"""
MIGRATE[11] = ("CREATE TABLE inflv_v11_guard(x INTEGER CHECK (x = 0));\nINSERT INTO inflv_v11_guard SELECT count(*) FROM infl_vunit;\nDROP TABLE inflv_v11_guard;\n"
               "DROP TABLE infl_vlevel;\nDROP TABLE infl_vunit;\n" + INFLV_DDL11 + inflv_triggers(("infl_vunit", "infl_vlevel")))
# v12 (TK-818): the «Config» section of an entry (L-N) and of a protocol section (PS-N) — a derived table, the entries themselves do not change. The section — by engine keys
# (src/breakout/keys.tsv, column 4) found in the text of the entry / the linked PS-N / the task card; one entry may have several sections.
# source = auto (recomputed by `sections fill --retag`) | manual (`--section`, `sections set`; takes effect instead of auto and is not recomputed).
MIGRATE[12] = """
CREATE TABLE rec_section(
  node_id TEXT NOT NULL,                   -- L-N | PS-N
  section TEXT NOT NULL,                   -- Уровень | Сигнал и фильтры | Вход | Выход | Портфель | Исполнение и издержки | —
  source TEXT NOT NULL CHECK (source IN ('auto','manual')),
  keys TEXT,                               -- найденные ключи «ключ@откуда» через пробел (откуда: text | ps:PS-N | card | term); у «—» — причина
  author TEXT, created TEXT NOT NULL,
  PRIMARY KEY (node_id, section, source)) WITHOUT ROWID;
CREATE INDEX rec_section_sec ON rec_section(section, node_id);
CREATE VIEW rec_section_cur AS SELECT * FROM rec_section r
  WHERE r.source = 'manual' OR NOT EXISTS (SELECT 1 FROM rec_section m WHERE m.node_id = r.node_id AND m.source = 'manual');
"""
# v13 (TK-838 / В-249): the English text of an entry (L-N) or of a protocol section (PS-N) is stored BESIDE the original: the rows of entry / psec are never
# touched (a section written before the run stays immutable). Only added; the last row of a (node, lang) wins (view tr_cur); orig_sha = the sha of the original
# fields the translation was made from (tr_sha) — a translation of a changed original is flagged by `check`. fts_tr — the full-text index of the translations.
MIGRATE[13] = """
CREATE TABLE tr(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  node TEXT NOT NULL,                      -- L-N | PS-N
  lang TEXT NOT NULL DEFAULT 'en',
  title TEXT, hypothesis TEXT, body TEXT,  -- entry: title, hypothesis, body; section: heading, -, body
  orig_sha TEXT NOT NULL,
  author TEXT, created TEXT NOT NULL);
CREATE INDEX tr_node ON tr(node, lang, id);
CREATE TRIGGER tr_noupdate BEFORE UPDATE ON tr BEGIN SELECT RAISE(ABORT, 'chron: translations are only added'); END;
CREATE TRIGGER tr_nodelete BEFORE DELETE ON tr BEGIN SELECT RAISE(ABORT, 'chron: translations are only added'); END;
CREATE VIEW tr_cur AS SELECT * FROM tr t WHERE t.id = (SELECT max(id) FROM tr WHERE node = t.node AND lang = t.lang);
CREATE VIRTUAL TABLE fts_tr USING fts5(node UNINDEXED, title, body, tokenize='trigram');
"""
# v14 (TK-970, owner 09.12 «сделай адекватный новый банк»): the hypothesis bank — one row per idea (H-NNN), all old ids of the idea in hyp_alias
# (Г-NN, G16-…, g017:H-…, plan1205:H…, lever:…, Fable:A1 …). A row is live (status, next step, Fable re-validation change), every change of a field
# is a hyp_log row (only appended); a row is never deleted — dropped / superseded instead.
HYP_STATUSES = ("new", "postponed", "in work", "работает", "кандидат", "не ясно", "не работает", "dropped", "superseded")
HYP_STATUS_EN = {"works": "работает", "candidate": "кандидат", "unclear": "не ясно", "does not work": "не работает", "in-work": "in work", "в работе": "in work"}
HYP_FIELDS = ("title", "class", "era", "source", "src_date", "found_by", "status", "verdict", "next_step", "notes", "fable_reval", "vessel", "task")
MIGRATE[14] = """
CREATE TABLE hyp(
  id TEXT PRIMARY KEY CHECK (id GLOB 'H-[0-9][0-9][0-9]*'),
  title TEXT NOT NULL,                     -- one line, plain trading words
  class TEXT, era TEXT,                    -- era: pre-P-42 Bybit densities | pre-P-42 G-016 DEX→CEX | pre-P-42 G-017 pumps | P-42
  source TEXT, src_date TEXT, found_by TEXT,
  status TEXT NOT NULL CHECK (status IN ('new','postponed','in work','работает','кандидат','не ясно','не работает','dropped','superseded')),
  verdict TEXT,                            -- the ids the status rests on: TK-NNN, L-N, PS-N (space separated)
  next_step TEXT, notes TEXT,
  fable_reval TEXT,                        -- Fable re-validation of 09.12 (filled by the coordinator)
  author TEXT, created TEXT NOT NULL, updated TEXT NOT NULL);
CREATE INDEX hyp_status ON hyp(status);
CREATE TABLE hyp_alias(alias TEXT PRIMARY KEY, hyp TEXT NOT NULL REFERENCES hyp(id)) WITHOUT ROWID;
CREATE INDEX hyp_alias_hyp ON hyp_alias(hyp);
CREATE TABLE hyp_log(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  hyp TEXT NOT NULL, field TEXT NOT NULL,  -- field: a column of hyp, «alias» or «created»
  old TEXT, new TEXT, author TEXT, created TEXT NOT NULL);
CREATE INDEX hyp_log_hyp ON hyp_log(hyp, id);
CREATE TRIGGER hyp_nodelete BEFORE DELETE ON hyp BEGIN SELECT RAISE(ABORT, 'chron: a hypothesis is never deleted — status dropped / superseded'); END;
CREATE TRIGGER hyp_log_noupdate BEFORE UPDATE ON hyp_log BEGIN SELECT RAISE(ABORT, 'chron: the hypothesis log is only appended'); END;
CREATE TRIGGER hyp_log_nodelete BEFORE DELETE ON hyp_log BEGIN SELECT RAISE(ABORT, 'chron: the hypothesis log is only appended'); END;
"""
# v15 (TK-974, owner 09.12 «нужна оцифровка всех признаков по моим двум осям + вот этой комбинаторике с зависимостями и выводами»): the feature map —
# every tested P-42 bank row (feature / lever / rule with stored trades) × the two axes (claim × truth → cell ИП / ЛП / ИО / ЛО, В-264) × the owner's four lines
# per year (1 stops, 2 small losses, 3 $ on good trades from size, 4 winning trades; Δ variant − base from STORED trades, В-213). A load is a run (fmap_run);
# rows and conclusions are only added — a new load is a new run, the site shows the latest.
FMAP_CLAIMS = ("работает", "кандидат", "не ясно", "не работает")
FMAP_CELLS = ("ИП", "ЛП", "ИО", "ЛО", "не проверено")
FMAP_YEAR_COLS = ("months", "n0", "n1", "st_n", "st_usd", "sm_n", "sm_usd", "sz_usd", "w_n", "w_usd", "usd", "pct0", "pct", "lift", "weak", "dpp", "gap0", "gap1", "wr0", "wr1")
FMAP_COLS15 = ("ord", "hyp", "main", "item", "kind", "claim", "cell", "cell_check", "source", "windows", "paid_gain", "paid_pay", "paid", "sep", "note") + tuple(
    "y%s_%s" % (y, c) for y in ("25", "26") for c in FMAP_YEAR_COLS)
# v16 (TK-974 load 2, Fable critic FIX): base, the source verdict, the cell scope (e.g. «stops line only»), line 3 kind (size / exit-entry), the null kind;
# per year: affected trades, months + / −, Σ without the best month, the random null of the same affected count and the excess over it, price vs random;
# per item × month: the four lines, base → variant $, WR (fmap_month).
FMAP_ROW16 = (("base", "TEXT"), ("src_verdict", "TEXT"), ("cell_scope", "TEXT"), ("l3", "TEXT"), ("null_kind", "TEXT"), ("price_kind", "TEXT"))
FMAP_YEAR16 = (("aff", "INTEGER"), ("mpos", "INTEGER"), ("mneg", "INTEGER"), ("xbest", "REAL"), ("best_mo", "TEXT"), ("null_usd", "REAL"), ("xs_usd", "REAL"),
               ("price", "REAL"), ("price0", "REAL"))
FMAP_COLS = FMAP_COLS15 + tuple(c for c, _ in FMAP_ROW16) + tuple("y%s_%s" % (y, c) for y in ("25", "26") for c, _ in FMAP_YEAR16)
FMAP_MONTH_COLS = ("mo", "aff", "n0", "n1", "b_usd", "v_usd", "st_n", "st_usd", "sm_n", "sm_usd", "sz_usd", "w_n", "w_usd", "usd", "wr0", "wr1")
FMAP_CONCL_KINDS = ("gain→payment", "pays nothing", "same both years", "reopen", "note")
MIGRATE[15] = """
CREATE TABLE fmap_run(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  note TEXT, src TEXT,                     -- what was loaded (task, script, stored rows)
  author TEXT, created TEXT NOT NULL);
CREATE TABLE fmap(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  run INTEGER NOT NULL REFERENCES fmap_run(id),
  ord INTEGER NOT NULL,
  hyp TEXT NOT NULL,                       -- H-NNN of the bank
  main INTEGER NOT NULL DEFAULT 1 CHECK (main IN (0,1)),   -- 1 = the decisive item of the row, 0 = a further pair (other base / variant)
  item TEXT,                               -- the pair / booking in plain words (lever on which base); NULL = no stored trades
  kind TEXT,                               -- engine pair | TK-972 rows (flag booking) | none
  claim TEXT NOT NULL CHECK (claim IN ('работает','кандидат','не ясно','не работает')),
  cell TEXT NOT NULL CHECK (cell IN ('ИП','ЛП','ИО','ЛО','не проверено')),
  cell_check TEXT,                         -- the check that places the cell, or the missing check
  source TEXT, windows TEXT,               -- stored rows read (paths / cells), windows used
  paid_gain TEXT, paid_pay TEXT,           -- owner line numbers 1–4 that gain / pay (both years summed)
  paid TEXT,                               -- «+$ … → −$ …» in words
  sep TEXT,                                -- separates trades the same way in both years: одинаково | нетто одинаково | по-разному | один год
  note TEXT,
""" + ",\n".join("  y%s_%s %s" % (y, c, "INTEGER" if c in ("months", "n0", "n1", "st_n", "sm_n", "w_n", "lift", "weak", "gap0", "gap1") else "REAL")
                 for y in ("25", "26") for c in FMAP_YEAR_COLS) + """);
CREATE INDEX fmap_run_ord ON fmap(run, ord);
CREATE INDEX fmap_hyp ON fmap(hyp);
CREATE TABLE fmap_concl(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  run INTEGER NOT NULL REFERENCES fmap_run(id),
  kind TEXT NOT NULL CHECK (kind IN ('gain→payment','pays nothing','same both years','reopen','note')),
  ord INTEGER NOT NULL, text TEXT NOT NULL, refs TEXT);
CREATE INDEX fmap_concl_run ON fmap_concl(run, kind, ord);
CREATE TRIGGER fmap_run_noupdate BEFORE UPDATE ON fmap_run BEGIN SELECT RAISE(ABORT, 'chron: the feature map is only added — a new load is a new run'); END;
CREATE TRIGGER fmap_run_nodelete BEFORE DELETE ON fmap_run BEGIN SELECT RAISE(ABORT, 'chron: the feature map is only added'); END;
CREATE TRIGGER fmap_noupdate BEFORE UPDATE ON fmap BEGIN SELECT RAISE(ABORT, 'chron: the feature map is only added — a new load is a new run'); END;
CREATE TRIGGER fmap_nodelete BEFORE DELETE ON fmap BEGIN SELECT RAISE(ABORT, 'chron: the feature map is only added'); END;
CREATE TRIGGER fmap_concl_noupdate BEFORE UPDATE ON fmap_concl BEGIN SELECT RAISE(ABORT, 'chron: the feature map is only added'); END;
CREATE TRIGGER fmap_concl_nodelete BEFORE DELETE ON fmap_concl BEGIN SELECT RAISE(ABORT, 'chron: the feature map is only added'); END;
"""
MIGRATE[16] = "".join("ALTER TABLE fmap ADD COLUMN %s %s;\n" % x for x in FMAP_ROW16) + "".join(
    "ALTER TABLE fmap ADD COLUMN y%s_%s %s;\n" % (y, c, t) for y in ("25", "26") for c, t in FMAP_YEAR16) + """
CREATE TABLE fmap_month(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  fmap INTEGER NOT NULL REFERENCES fmap(id),   -- the item (row of fmap)
  mo TEXT NOT NULL,                            -- YYYY-MM
  aff INTEGER, n0 INTEGER, n1 INTEGER,         -- affected trades; trades base → variant
  b_usd REAL, v_usd REAL,                      -- month $ base → variant (÷ 75 = %/month unleveraged)
  st_n INTEGER, st_usd REAL, sm_n INTEGER, sm_usd REAL, sz_usd REAL, w_n INTEGER, w_usd REAL, usd REAL,   -- the four lines Δ, net Δ
  wr0 REAL, wr1 REAL);
CREATE INDEX fmap_month_item ON fmap_month(fmap, mo);
CREATE TRIGGER fmap_month_noupdate BEFORE UPDATE ON fmap_month BEGIN SELECT RAISE(ABORT, 'chron: the feature map is only added'); END;
CREATE TRIGGER fmap_month_nodelete BEFORE DELETE ON fmap_month BEGIN SELECT RAISE(ABORT, 'chron: the feature map is only added'); END;
"""
FTS_SQL = "CREATE VIRTUAL TABLE fts USING fts5(node UNINDEXED, title, body, tokenize='trigram')"


class ChronError(Exception):
    pass


def now():
    return datetime.datetime.now(TZ).strftime("%Y-%m-%dT%H:%M+04:00")


DROP_BASIS_FROM = "2026-12-21"  # В-350: a pre-registered section registered from this day on needs its protocol to hold a «Drop basis» section (`check` errors); older ones are a warning count
DROP_BASIS_HEADING = re.compile(r"^[ \t]*(?:[\d.§]+[ \t]+)?Drop basis\b", re.I)  # the heading text of a stored section / the --heading argument
DROP_BASIS_HEAD = re.compile(r"^[ \t]{0,3}#{1,6}[ \t]+(?:[\d.§]+[ \t]+)?Drop basis\b", re.M | re.I)  # a markdown heading line of a body
CODE_FENCE = re.compile(r"^[ \t]{0,3}(```+|~~~+)")
DROP_BASIS_MSG = ("В-350: a pre-registration needs a «Drop basis» section: a heading `## Drop basis` (table: whose notion · formula · checked as a detector or "
                  "«not checked» · count removed) or `## Drop basis: none`; add it to this text or as the first section of the protocol (kb/decision/В-350.md).")


def strip_code_blocks(text):
    """The text without fenced code blocks (``` / ~~~; an unclosed fence runs to the end): a «Drop basis» heading shown inside code is not a section."""
    out, fence = [], None
    for line in (text or "").splitlines():
        m = CODE_FENCE.match(line)
        if fence:
            if m and m.group(1)[0] == fence[0] and len(m.group(1)) >= len(fence):
                fence = None
            continue
        if m:
            fence = m.group(1)
            continue
        out.append(line)
    return "\n".join(out)


def drop_basis_in(heading, body):
    """The section is itself a «Drop basis» section: its heading (argument or stored text) starts with the words, or a markdown heading line of the body outside code blocks does."""
    return bool(DROP_BASIS_HEADING.search(heading or "") or DROP_BASIS_HEAD.search(strip_code_blocks(body)))


def sha(s):
    return hashlib.sha256(s.encode("utf-8")).hexdigest()


def tr_sha(o):
    """The sha of the original fields a translation is made from (title, hypothesis, body): a translation is valid while the original has this sha."""
    return sha("\x00".join((o.get("title") or "", o.get("hypothesis") or "", o.get("body") or "")))


def fold(s):
    return unicodedata.normalize("NFC", s or "").lower().replace("ё", "е")


# ───────────────────────── nodes and links ─────────────────────────

PSEC_REF_RE = re.compile(r"^[PП]-?([0-9A-Za-zА-Яа-я]+)\s*§\s*([\d.]*\d)$")
SHA_RE = re.compile(r"^[0-9a-f]{7,40}$")


def node_kind(n):
    """Тип канонического узла: entry | psec | commit | file | other (протокол, карточка kb, задача)."""
    if re.match(r"^L-\d+$", n):
        return "entry"
    if re.match(r"^PS-\d+$", n):
        return "psec"
    if n.startswith("commit:"):
        return "commit"
    if n.startswith("file:"):
        return "file"
    return "other"


def canon_ref(r):
    """Ввод пользователя → канонический узел или ('psec-ref', протокол, номер) для разрешения в БД."""
    r = unicodedata.normalize("NFC", r.strip())
    m = PSEC_REF_RE.match(r)
    if m:
        return ("psec-ref", "P-" + m.group(1), m.group(2))
    if re.match(r"^[LЛ]-\d+$", r):
        return "L-" + r[2:]
    if re.match(r"^PS-\d+$", r) or r.startswith(("commit:", "file:")):
        return r
    if SHA_RE.match(r.lower()) and re.search(r"\d", r):
        return "commit:" + r.lower()
    if "/" in r or re.search(r"\.(md|json|py|rs|sh|csv|txt|toml|html|js)(#.*)?$", r):
        return "file:" + r.lstrip("./")
    if r.startswith("П-"):
        r = "P-" + r[2:]
    return r


def rel_for(dst, kb_types=None):
    k = node_kind(dst)
    if k in ("entry", "psec", "commit"):
        return k
    if k == "file":
        p = dst[5:]
        if p.startswith("docs/research/freeze/"):
            return "freeze"
        if p.startswith(("docs/findings/", "docs/archive/findings/")):
            return "report"
        return "file"
    if kb_types and dst in kb_types:
        return {"decision": "decision", "task": "task", "protocol": "protocol"}.get(kb_types[dst], "kb")
    if re.match(r"^(TK-\d+|G-\d{3})$", dst):
        return "task"
    return "protocol" if dst.startswith("P-") else "kb"


# ───────────────────────── «Config» sections (TK-818) ─────────────────────────

KEYS_TSV = "src/breakout/keys.tsv"
SEC_COST = "Исполнение и издержки"
SECTIONS = ("Уровень", "Сигнал и фильтры", "Вход", "Выход", "Портфель", SEC_COST)
NO_SEC = "—"
SEC_RENAME = {"Издержки": SEC_COST}                       # section in keys.tsv → Chronicle section
P42_PROTOCOL = "P-42-level-breakout"
# words about execution and costs — only in the title and hypothesis of an entry (in the body «fee at the tariff» stands in every report)
COST_TERMS = re.compile(r"проскальзыван|\bslip\b|тариф|плат\w+ за фандинг|задержк\w*|\d+\s*мс\b|"
                        r"комисси\w*\s*(?:[×x]\s*\d|[+−-]\s*\d|удво\w*|вдвое)|(?:[×x]\s*\d+|[+−]\s*\d+\s*(?:бп|bps))\s*(?:к\s+)?комисси\w*|"
                        r"очеред\w+ (?:заявк|лимит|в стакан)|правдоподоб\w+|рыночн\w+ механик|исполнени[еяю] (?:заявок|ордер|рыночн)|издержк", re.I)
# costs named in the body of an entry (also «after fee» / «entry+fees» there — not costs): slip shift +N bps, fee ×N — a cost stress shift, only for П-42 entries
COST_BODY = re.compile(r"\bslip\s*[+−-]?\s*\d|комисси\w*\s*[×x]\s*\d|[×x]\s*\d+\s*комисси", re.I)
# «after exit», «before entry», «entries and exits» — time / pair, not the subject of an entry (next to latency / ms — costs)
SEC_DELAY = re.compile(r"задержк\w*|\d+\s*мс\b|\bslip\b|проскальзыван\w*", re.I)
SEC_TIME_CTX = re.compile(r"(?:до|после|перед)\s+(?:вход|выход)\w*|вход\w*\s+и\s+выход\w*", re.I)
# meta-analyses over all axes: keys in the body are incidental (TK-818, the verifier's repeat)
SEC_META = re.compile(r"все\s+оси|влияни\w+\s+осей|условност\w+\s+карты|нулев\w+\s+модел|G-cov|G-count|мета-?разбор", re.I)
# Config words in the title and hypothesis of an entry (where no key is named): stop, take, trail, entry… — only for П-42 entries; the body of an entry is not read (it has «stop» and «entry» everywhere)
SEC_WORDS = (
    ("Выход", re.compile(r"\bстоп\w*|\bтейк\w*|\bтрейл\w*|безубыт\w*|\bвыход(?:а|ы|ов|е|у|ом)?\b(?!\s+(?:TK-|ТК-|задач|прогон))|\bвыходн(?:ой|ая|ые|ых)\b|защит\w+ (?:стоп|от стоп)", re.I)),
    ("Вход", re.compile(r"(?<!до )(?<!после )(?<!перед )(?<!фильтр )(?<!фильтра )(?<!фильтром )\bвход(?:а|ы|ов|е|у|ом)?\b|\bвходн(?:ой|ая|ые|ых) зон\w*|лимитн\w+ (?:заявк|вход)", re.I)),
    ("Сигнал и фильтры", re.compile(r"\bфильтр\w*|килзон\w*|\bоборот\w*|режим\w* BTC|\bложн\w+ пробо\w*|пробиваемост\w*|живост\w*", re.I)),
    ("Уровень", re.compile(r"\bпивот\w*|\bотскок\w*|возраст\w* уровн\w*|свеч\w+ уровн\w*", re.I)),
    ("Портфель", re.compile(r"позици\w+ на сторон\w*|\bпортфел(?!ьн\w*\s+(?:и\s+\w+\s+)?режим)\w*|пауз\w+ (?:по )?монет\w*|занятост\w*|\bреэнтри\b|re-?entry|стопов подряд|одновременн\w+ позиц\w*", re.I)),
)
SEC_TITLE_ONLY = ("correction", "step", "note", "measure")   # caption amendments, steps, notes and measurements: keys in the body are run settings / a list of cells, not the subject of the entry
SEC_WORD = re.compile(r"[A-Za-z][A-Za-z0-9_]*")
SEC_TICK = re.compile(r"`([^`\n]{1,300})`")
SEC_BARE_STOP = frozenset(("best", "color", "track", "busy"))   # ordinary English words: count as a key only with «=» or inside `…`
SEC_PREV_BAD = frozenset("./\\:-<>@#$_%")
SEC_NAMED = re.compile(r"(?:ключ\w*|ось|оси|активн\w+)\s*[(«\"`]?$", re.I)     # «key ek», «axis p»: a short name without `…` and «=», but named as a key
SEC_PAIR_VAL = re.compile(r"\s+([-−+]?\d[\d.,]*)")                # «key value» without «=»
SEC_IN_CALL = re.compile(r"\w\([^)]*$")                          # an unclosed call parenthesis before the key: f(m, D) — a formula variable
SEC_HOLM = re.compile(r"холм\w*|holm|m_р", re.I)               # `m=12` after «Holm» — the number of hypotheses, not an Entry key
SEC_DUMP_GAP, SEC_DUMP_MIN = 60, 3                           # settings list: ≥ 3 different «key value» pairs in a row, gap ≤ 60 characters
SEC_GRID_VAL = re.compile(r"[\d)][/|;][\d(\-]|\d,\d+,\d|\.\.|[{}]")   # enumerated value: 1.2.3 (a comma list) · 0.5/1/2 · 1..3 · {…}; «0.49» is a decimal-comma number, not a list
SEC_GRID_NEAR = re.compile(r"∈|×|\bи без\b")


def read_keymap(root):
    """keys.tsv → {ключ: раздел летописи}; строки «#…» — комментарии, колонка 4 — раздел «Конфига»."""
    p = Path(root) / KEYS_TSV
    if not p.is_file():
        raise ChronError("нет %s (ключи движка)" % KEYS_TSV)
    out = {}
    for ln in p.read_text(encoding="utf-8").splitlines():
        if not ln.strip() or ln.startswith("#"):
            continue
        c = ln.split("\t")
        if len(c) >= 4 and c[0].strip():
            out[c[0].strip()] = SEC_RENAME.get(c[3].strip(), c[3].strip())
    if not out:
        raise ChronError("%s пуст" % KEYS_TSV)
    return out


def p42_tasks(root, only=None):
    """Задачи, у чьей карточки kb/task/TK-N.md в `links:` есть П-42: их записи — П-42, даже без проекта в записи. only — проверить только эти задачи."""
    out = []
    d = Path(root) / "kb" / "task"
    for f in sorted(d.glob("TK-*.md")) if d.is_dir() else []:
        if only is not None and f.stem not in only:
            continue
        m = re.search(r"^links:\s*\[(.*?)\]", f.read_text(encoding="utf-8"), re.M)
        if m and re.search(r"(?<![\w-])(?:P-42|П-42)(?![\w-])", m.group(1)):
            out.append(f.stem)
    return out


def sec_ctx(root, task=None):
    """Контекст разметки для хранилища: ключи → разделы и задачи П-42 (для одной записи — только её задача)."""
    return {"keymap": read_keymap(root), "p42_tasks": p42_tasks(root, None if task is None else {task})}


def key_hits(text, keymap):
    """Все упоминания ключей движка в тексте → [(ключ, форма, начало, конец, значение|None)] (форма: tight — `ключ=значение` без пробелов; tick — внутри `…`;
    named — «ключ ek»; paren — «(tu)»; bare — отдельным словом, только длинные / с «_» или цифрой). Короткие имена (1–2 буквы) — только tight, tick, named или paren: иначе это
    обычные буквы. p — только `p=<целое>` (иначе p-value: «p = 0,03»); m после «Холм» / «Holm» — число гипотез, не ключ (TK-818, проверяющий)."""
    hits = []
    if not text:
        return hits
    tick = [(m.start(1), m.end(1)) for m in SEC_TICK.finditer(text)]
    ti = 0
    for m in SEC_WORD.finditer(text):
        k = m.group(0)
        if k not in keymap:
            continue
        a, b = m.span()
        if a and (text[a - 1] in SEC_PREV_BAD or text[a - 1].isalnum()):
            continue
        nxt = text[b] if b < len(text) else ""
        if nxt in ("-", "/", "\\", "<", "(", "[") or nxt.isalnum() or (nxt == "." and b + 1 < len(text) and text[b + 1].isalnum()):
            continue
        while ti < len(tick) and tick[ti][1] < a:
            ti += 1
        in_tick = ti < len(tick) and tick[ti][0] <= a < tick[ti][1]
        val = None
        if nxt == "=" and b + 1 < len(text) and not text[b + 1].isspace() and text[b + 1] != "=":
            if k == "p" and not re.match(r"\d+(?![.,]\d)", text[b + 1:b + 12]):
                continue
            form = "tight"
            val = re.match(r"[^\s;`]*", text[b + 1:]).group(0)
        elif SEC_NAMED.search(text[max(0, a - 16):a]):
            form = "named"                      # «axis p», «Axis `p`», «key ek» — also inside `…`
        elif in_tick:
            form = "tick"
        elif len(k) >= 2 and a and text[a - 1] == "(" and nxt == ")":
            form = "paren"
        elif (len(k) >= 4 and k.isalpha() and k not in SEC_BARE_STOP) or (len(k) >= 3 and ("_" in k or any(ch.isdigit() for ch in k))):
            form = "bare"
        else:
            continue
        if k == "m" and SEC_HOLM.search(text[max(0, a - 24):a]):
            continue
        if len(k) == 1 and not (form == "named" or (form == "tight" and re.match(r"[-−+]?\d", val or "") and not SEC_IN_CALL.search(text[max(0, a - 40):a]))):
            continue      # placeholder letter (`tl=k`, `n_ok(m, D)`, `c = 2`): a one-letter key — only `ключ=число` (key=number) outside a formula or «axis p»
        if form != "tight" and val is None:      # «key value» without «=» (`tf 30`, `natr_min 2,57`) — also a key-value pair
            pv = SEC_PAIR_VAL.match(text, b)
            val = pv.group(1) if pv else None
        elif form == "tick" and val is not None and not isinstance(val, str):
            val = val.group(1)
        hits.append((k, form, a, b, val))
    # a short name only in `…` / after the word «key» — a letter of the text (`m` = number of hypotheses, `bm` = tape bit): counts if a reliable key is nearby
    # (with «=», in parentheses, a long name, with «_» / a digit); without it — nothing (on a spot check `q`, `m`, `tl`, `lw`, `bm`, `sd` turned out to be letters from the text)
    if all(len(h[0]) <= 2 and h[1] in ("tick", "named") for h in hits):
        return []
    return hits


def key_mentions(text, keymap):
    """Ключи движка в тексте → {ключ: форма первого упоминания} (все упоминания, без отбора по «варьируется»)."""
    found = {}
    for k, form, *_ in key_hits(text, keymap):
        found.setdefault(k, form)
    return found


def varied_keys(text, head, keymap):
    """Ключи, которые запись **меняет** (TK-818, проверяющий): ключ засчитывается, если он назван в заголовке / гипотезе, или у него ≥ 2 разных значения `ключ=значение`,
    или значение с перечислением (`k=1,2,3`, `{…}`, `a/b`, `1..3`), или рядом сетка (`∈`, `×`, «и без»), или он назван вне перечня без значения («ось p», «ключ ek») либо упомянут ≥ 2 раз (предмет записи, не одно
    упоминание база-настройки). Не засчитываются ключи из перечня настроек — ≥ 3 разных пары «ключ=значение» / «ключ число» подряд с разрывом ≤ 60 знаков (база R2 / дамп конфигурации клетки), если они не варьируются.
    → ({ключ: форма}, всего ключей в тексте до отбора)."""
    hits = key_hits(text, keymap)
    allk = {h[0] for h in hits}
    if not hits:
        return {}, 0
    in_head = set(key_mentions(head, keymap))
    spans = []                       # settings lists: pairs «key=value» / «key number» (any keys.tsv words, including short ones) in a row
    pairs = []
    for m in SEC_WORD.finditer(text):
        k = m.group(0)
        a, b = m.span()
        if k in keymap and not (a and (text[a - 1] in SEC_PREV_BAD or text[a - 1].isalnum())) and (
                (b < len(text) and text[b] == "=" and b + 1 < len(text) and not text[b + 1].isspace()) or SEC_PAIR_VAL.match(text, b)):
            pairs.append((k, a, b))
    run = []
    for k, a, b in pairs + [("", 10 ** 9, 10 ** 9)]:      # the last one is a barrier: close the list
        if run and a - run[-1][2] > SEC_DUMP_GAP:
            if len({x[0] for x in run}) >= SEC_DUMP_MIN:
                spans.append((run[0][1], run[-1][2]))
            run = []
        run.append((k, a, b))
    dump = {i for i, h in enumerate(hits) if any(x <= h[2] and h[3] <= y for x, y in spans)}
    vals = {}
    for k, form, a, b, v in hits:
        if v and form == "tight":        # settings values; «key number» without «=» is a measurement (ρ of an axis, a share), not a setting
            vals.setdefault(k, set()).add(v.rstrip(",.;:)"))
    nhit = {}
    for h in hits:
        nhit[h[0]] = nhit.get(h[0], 0) + 1
    out = {}
    for i, (k, form, a, b, v) in enumerate(hits):
        if k in out:
            continue
        grid = bool(v and form == "tight" and (SEC_GRID_VAL.search(v.rstrip(",.;:)")) or len(vals.get(k, ())) >= 2)) or bool(SEC_GRID_NEAR.search(text[max(0, a - 3):b + 11]))
        if k in in_head or grid or (v is None and (form == "named" or (i not in dump and nhit[k] >= 2))):
            out[k] = form
    return out, len(allk)


def sections_of_keys(found, keymap, origin):
    """{ключ: форма} → {раздел: ['ключ@откуда', …]}."""
    out = {}
    for k in sorted(found):
        out.setdefault(keymap[k], []).append("%s@%s" % (k, origin))
    return out


def sec_text(r):
    """Текст записи для поиска ключей: заголовок, гипотеза, тело, ячейки fields."""
    parts = [r["title"] or "", r["hypothesis"] or "", r["body"] or ""]
    if r.get("fields"):
        try:
            parts += [str(v) for v in json.loads(r["fields"]).values()]
        except ValueError:
            parts.append(r["fields"])
    return "\n".join(parts)


# ───────────────────────── file moves (TK-704) ─────────────────────────

PATH_TAIL_RE = re.compile(r"^(.*?)(#.*|:\d+(?:-\d+)?)?$", re.S)


def move_under(base, old):
    """Путь base — это old (файл) или лежит в каталоге old («…/» на конце), либо сам этот каталог."""
    return base == old or (old.endswith("/") and (base + "/" == old or base.startswith(old)))


def move_path(p, moves):
    """Путь после переносов [(old, new)]: точный файл или каталог-префикс; цепочка A → B → C; самое длинное совпадение первым;
    хвост «#якорь» / «:строка» сохраняется. Цикл — ChronError."""
    base, tail = PATH_TAIL_RE.match(p).groups()
    for _ in range(len(moves) + 2):
        hits = [(o, n) for o, n in moves if move_under(base, o)]
        if not hits:
            return base + (tail or "")
        o, n = max(hits, key=lambda x: len(x[0]))
        base = n + base[len(o):] if o.endswith("/") and base.startswith(o) else n.rstrip("/") if o.endswith("/") else n
    raise ChronError("цикл переносов: %s" % p)


def move_chain(p, moves):
    """Пути цепочки переносов p → … (по `move_path`, без «#якоря» / «:строки» у звеньев). Возврат на уже пройденный путь (файл вернули назад
    записью `относительно прежней`: TK-819, p42-honest-universe) цепочку обрывает, а не считается циклом: файл есть там, где лежит в git."""
    base, _ = PATH_TAIL_RE.match(p).groups()
    seen = [base]
    for _ in range(len(moves) + 2):
        hits = [(o, n) for o, n in moves if move_under(base, o)]
        if not hits:
            break
        o, n = max(hits, key=lambda x: len(x[0]))
        nxt = n + base[len(o):] if o.endswith("/") and base.startswith(o) else n.rstrip("/") if o.endswith("/") else n
        if nxt in seen:
            break
        seen.append(nxt)
        base = nxt
    return seen


def file_present(g, p, moves):
    """Файл есть в git по записанному пути или по любому пути цепочки переносов (перенесён, потом возвращён — цикл не ошибка)."""
    if g.file_ok(p):
        return True
    if not moves:
        return False
    tail = PATH_TAIL_RE.match(p).group(2) or ""
    return any(g.file_ok(c + tail) for c in move_chain(p, moves)[1:])


# TK-993 (coordinator's go 11.12): the only two cuts whose deleted files are counted apart from the errors of `check`. A link to a file
# that one of these commits deleted (itself, or after a git rename — the file it had become) is «removed by a recorded cut», not an error.
# Never «the file exists somewhere in history»: a file deleted by any other commit stays an error.
RECORDED_CUTS = (("316acfc17", "TK-980 repo cut"), ("9938e02b5", "TK-981 dead Rust"))


def removed_by_cut(g, p, cuts, hops=6):
    """Метка записанной чистки, которая удалила файл / каталог `p` (сам или после переименований git, до `hops`); иначе None."""
    path = PATH_TAIL_RE.match(p).group(1).rstrip("/")
    seen = {path}
    for _ in range(hops):
        for sha, label in cuts:
            gone = g.cut_deleted(sha)
            if path in gone or any(x.startswith(path + "/") for x in gone):
                return label
        nxt = g.renamed_to(path)
        if not nxt or nxt in seen:
            return None
        seen.add(nxt)
        path = nxt
    return None


def norm_move(old, new):
    """Ввод пользователя → (old, new): без «./», со «/» вместо «\\»; каталог — «/» на конце у обоих."""
    o, n = (re.sub(r"^(\./)+", "", x.strip().replace("\\", "/")) for x in (old, new))
    if not o or not n or o.rstrip("/") == n.rstrip("/"):
        raise ChronError("перенос: пути пусты или совпадают: «%s» → «%s»" % (old, new))
    if o.endswith("/") != n.endswith("/"):
        raise ChronError("перенос: каталог — «/» на конце у обоих путей: «%s» → «%s»" % (old, new))
    return o, n


# v17 (TK-1066, В-312, owner 14.12 «ок делай только без костылей»): results settle by vessel in the hypothesis bank. `vessel` — a value of docs/research/VESSELS.md §1
# (VESSELS; several, comma separated; «none» for a row outside П-42) on hyp rows and on entries; `task` — the TK-NNN of the hyp row. The two meta keys fix the
# boundary: rows older than it are never an error in `check` (no vessel), rows after it must have one (П-42). Re-running the step is a no-op (the step runs once).
VESSELS = ("stops", "small-minuses", "wins", "size", "gauge", "none")
MIGRATE[17] = """
ALTER TABLE entry ADD COLUMN vessel TEXT;
ALTER TABLE hyp ADD COLUMN vessel TEXT;
ALTER TABLE hyp ADD COLUMN task TEXT;
INSERT OR IGNORE INTO meta(key, value) SELECT 'vessel_after_entry', CAST(coalesce(max(id), 0) AS TEXT) FROM entry;
INSERT OR IGNORE INTO meta(key, value) SELECT 'vessel_after_hyp', CAST(coalesce(max(CAST(substr(id, 3) AS INTEGER)), 0) AS TEXT) FROM hyp;
"""

# ───────────────────────── storage (runs where the DB lives) ─────────────────────────

def step_exec(conn, stmt):
    """One migration statement; an `ALTER TABLE t ADD COLUMN c` whose column is already there is skipped (a repeated step is a no-op, TK-1066)."""
    m = re.match(r"(?is)^ALTER\s+TABLE\s+(\w+)\s+ADD\s+COLUMN\s+(\w+)", stmt)
    if m and any(r[1] == m.group(2) for r in conn.execute("PRAGMA table_info(%s)" % m.group(1))):
        return
    conn.execute(stmt)


def connect(path, ro=False):
    if ro and not Path(path).exists():
        connect(path).close()  # first encounter — create the schema
    if ro:
        conn = sqlite3.connect("file:%s?mode=ro" % quote(str(path)), uri=True, timeout=30)
        if conn.execute("PRAGMA user_version").fetchone()[0] < SCHEMA_VERSION:  # old schema — migrate (once)
            conn.close()
            connect(path).close()
            conn = sqlite3.connect("file:%s?mode=ro" % quote(str(path)), uri=True, timeout=30)
    else:
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        conn = sqlite3.connect(str(path), timeout=60, isolation_level=None)
        conn.execute("PRAGMA busy_timeout=60000")
        if conn.execute("PRAGMA user_version").fetchone()[0] == 0:
            conn.execute("PRAGMA journal_mode=WAL")
            conn.execute("BEGIN IMMEDIATE")
            if conn.execute("PRAGMA user_version").fetchone()[0] == 0:
                for stmt in split_sql(SCHEMA) + [x for v in sorted(MIGRATE) for x in split_sql(MIGRATE[v])]:
                    step_exec(conn, stmt)
                conn.execute(FTS_SQL)
                maint_apply(conn)
                conn.execute("PRAGMA user_version=%d" % SCHEMA_VERSION)
            conn.execute("COMMIT")
        v = conn.execute("PRAGMA user_version").fetchone()[0]
        if v < SCHEMA_VERSION:
            conn.execute("BEGIN IMMEDIATE")
            try:
                v = conn.execute("PRAGMA user_version").fetchone()[0]
                for ver in range(v + 1, SCHEMA_VERSION + 1):
                    for stmt in split_sql(MIGRATE[ver]):
                        step_exec(conn, stmt)
                conn.execute("PRAGMA user_version=%d" % SCHEMA_VERSION)
                conn.execute("COMMIT")
            except BaseException:      # a migration step failed (for example the v11 guard): roll back and release the file
                conn.execute("ROLLBACK")
                conn.close()
                raise
        conn.execute("PRAGMA synchronous=FULL")
    conn.row_factory = sqlite3.Row
    conn.execute("PRAGMA foreign_keys=ON")
    return conn


def maint_apply(conn, dry_run=False):
    """Индексы MAINT_INDEXES — каждый отдельной транзакцией (окно блокировки записи = сборка одного индекса; соединение в autocommit), затем лишние из MAINT_DROP.
    Повтор ничего не меняет. → [(имя, действие, секунд)]; действие: есть / создан / удалён, при dry_run — создастся / удалится (секунды 0)."""
    have = {r[0] for r in conn.execute("SELECT name FROM sqlite_master WHERE type='index'")}
    out = []
    for name, ddl in MAINT_INDEXES:
        if name in have:
            out.append((name, "есть", 0.0))
            continue
        t0 = time.monotonic()
        if not dry_run:
            conn.execute(ddl)
        out.append((name, "создастся" if dry_run else "создан", round(time.monotonic() - t0, 1)))
        have.add(name)
    for old, new in MAINT_DROP:
        if old in have and new in have:
            t0 = time.monotonic()
            if not dry_run:
                conn.execute("DROP INDEX %s" % old)
            out.append((old, "удалится" if dry_run else "удалён", round(time.monotonic() - t0, 1)))
    return out


def split_sql(script):
    """Делит схему на операторы (триггеры содержат «;» внутри BEGIN…END)."""
    out, buf = [], []
    for line in script.splitlines():
        line = re.sub(r"(^|\s)-- .*$", "", line)
        if not line.strip():
            continue
        buf.append(line)
        joined = "\n".join(buf).strip()
        if joined.endswith(";") and (not re.match(r"(?is)^CREATE\s+TRIGGER", joined) or re.search(r"(?i)\bEND;$", joined)):
            out.append(joined)
            buf = []
    return out


# entry time for the «newest first» order: a date without a time, written on the same day, takes the creation time (otherwise an entry of 20.11
# without an hour would end up below the entry of 20.11 19:38 made before it)
ENTRY_TS = "(CASE WHEN length(e.ts) = 10 AND substr(e.created, 1, 10) = e.ts THEN e.created ELSE coalesce(e.ts, '') END)"


class Store:
    def __init__(self, conn):
        self.c = conn

    # ── node resolution
    def exists(self, n):
        k = node_kind(n)
        if k == "entry":
            return self.c.execute("SELECT 1 FROM entry WHERE id=?", (int(n[2:]),)).fetchone() is not None
        if k == "psec":
            return self.c.execute("SELECT 1 FROM psec WHERE id=?", (int(n[3:]),)).fetchone() is not None
        if k in ("commit", "file"):
            return None  # checked against git on the client side
        if self.c.execute("SELECT 1 FROM protocol WHERE id=?", (n,)).fetchone():
            return True
        if self.c.execute("SELECT 1 FROM kb_node WHERE id=?", (n,)).fetchone():
            return True
        if re.match(r"^(TK-\d+|G-\d{3})$", n):
            return True  # task / goal number — a node by format (there is no task registry outside bb); the node page collects all mentions
        return False

    def resolve_psec(self, proto, num):
        """«P-42 §13.28» → PS-id: раздел главного файла протокола с этим номером (первая запись, не поправка)."""
        rows = self.c.execute("SELECT p.id FROM psec_cur p JOIN protocol r ON r.id = p.protocol WHERE (r.short=? OR r.id=?) AND p.num=? "
                              "ORDER BY (r.id <> (SELECT value FROM meta WHERE key='main:' || ?)), p.amends IS NOT NULL, p.id LIMIT 1",
                              (proto, proto, num, proto)).fetchone()
        return "PS-%d" % rows[0] if rows else None

    def canon(self, ref):
        c = canon_ref(ref) if isinstance(ref, str) else tuple(ref)
        if isinstance(c, tuple):
            return self.resolve_psec(c[1], c[2])
        return c

    def kb_types(self):
        return {r[0]: r[1] for r in self.c.execute("SELECT id, type FROM kb_node")}

    def _links(self, src, dsts, origin, kbt):
        for d in dsts:
            if d and d != src:
                self.c.execute("INSERT OR IGNORE INTO link VALUES (?,?,?,?,?)", (src, d, rel_for(d, kbt), origin, now()))

    def _fts(self, node, title, body):
        self.c.execute("INSERT INTO fts(node, title, body) VALUES (?,?,?)", (node, fold(title), fold(body)))

    # ── writing
    def add_entry(self, e, links, author=None, metrics=None, secctx=None, section=None):
        """e: поля записи; links: ссылки (строки ввода); metrics: строки чисел (TK-647); secctx / section — раздел «Конфига» (TK-818: по ключам из secctx
        или вручную, `--section`). Битая ссылка — отказ, ничего не пишется."""
        e["verdict"] = verdict_norm(e.get("verdict"))
        if e.get("verdict") and e["verdict"] not in VERDICTS:
            raise ChronError("вердикт «%s» — только %s" % (e["verdict"], " / ".join(VERDICTS)))
        if e.get("kind") not in KINDS:
            raise ChronError("вид «%s» — только %s" % (e.get("kind"), ", ".join(KINDS)))
        if not (e.get("title") or "").strip():
            raise ChronError("нужен заголовок (--title)")
        e["vessel"] = vessel_norm(e.get("vessel"))
        self.c.execute("BEGIN IMMEDIATE")
        try:
            dsts, bad = [], []
            for r in links:
                d = self.canon(r)
                if not d or self.exists(d) is False:
                    bad.append(r)
                else:
                    dsts.append(d)
            if e.get("corrects"):
                d = self.canon(e["corrects"])
                if not d or node_kind(d) != "entry" or not self.exists(d):
                    bad.append(e["corrects"])
                else:
                    e["corrects"] = int(d[2:])
            if bad:
                raise ChronError("ссылки не найдены: %s" % ", ".join(bad))
            body = e.get("body") or ""
            cur = self.c.execute(
                "INSERT INTO entry(ts, task, project, kind, hypothesis, verdict, usd, trades, sharpe, same_data, title, body, fields, corrects, src, h, author, created, vessel)"
                " VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (e.get("ts") or now(), e.get("task"), e.get("project"), e["kind"], e.get("hypothesis"), e.get("verdict"),
                 e.get("usd"), e.get("trades"), e.get("sharpe"), e.get("same_data"), e["title"].strip(), body,
                 json.dumps(e["fields"], ensure_ascii=False) if e.get("fields") else None, e.get("corrects"), e.get("src"),
                 sha(body), author, now(), e["vessel"]))
            nid = "L-%d" % cur.lastrowid
            if e.get("corrects"):
                dsts.append("L-%d" % e["corrects"])
            self._links(nid, dsts, "add", self.kb_types())
            self._fts(nid, e["title"] + " " + (e.get("hypothesis") or ""), body)
            if metrics:
                self._metric_rows(cur.lastrowid, metrics, author)
            self._tag_new(nid, secctx, section, author)
            self.c.execute("COMMIT")
            return nid
        except BaseException:
            self.c.execute("ROLLBACK")
            raise

    def new_protocol(self, pid, title, short=None, path=None):
        self.c.execute("INSERT INTO protocol VALUES (?,?,?,?,?)", (pid, short or protocol_short(pid), title, path, now()))
        return pid

    def add_psec(self, s, links, author=None, secctx=None, section=None):
        self.c.execute("BEGIN IMMEDIATE")
        try:
            pr = self.c.execute("SELECT id FROM protocol WHERE id=? OR short=? ORDER BY id<>? LIMIT 1", (s["protocol"],) * 3).fetchone()
            if not pr:
                if not s.get("create_title"):
                    raise ChronError("протокол %s не найден (новый — `chron.py protocol new`)" % s["protocol"])
                self.new_protocol(s["protocol"], s["create_title"])
                pr = (s["protocol"],)
            amends = None
            if s.get("amends"):
                d = self.canon(s["amends"])
                if not d or node_kind(d) != "psec" or not self.exists(d):
                    raise ChronError("раздел для поправки не найден: %s" % s["amends"])
                amends = int(d[3:])
            if s.get("after"):
                d = self.canon(s["after"])
                if not d or node_kind(d) != "psec":
                    raise ChronError("раздел не найден: %s" % s["after"])
                o = self.c.execute("SELECT ord FROM psec WHERE id=?", (int(d[3:]),)).fetchone()[0]
                nxt = self.c.execute("SELECT min(ord) FROM psec WHERE protocol=? AND ord>?", (pr[0], o)).fetchone()[0]
                ord_ = (o + nxt) / 2 if nxt is not None else o + 1
            elif amends:
                o = self.c.execute("SELECT ord FROM psec WHERE id=?", (amends,)).fetchone()[0]
                nxt = self.c.execute("SELECT min(ord) FROM psec WHERE protocol=? AND ord>?", (pr[0], o)).fetchone()[0]
                last = self.c.execute("SELECT max(ord) FROM psec WHERE amends=?", (amends,)).fetchone()[0]
                base = max(o, last or o)
                ord_ = (base + nxt) / 2 if nxt is not None and nxt > base else base + 1
            else:
                ord_ = (self.c.execute("SELECT max(ord) FROM psec WHERE protocol=?", (pr[0],)).fetchone()[0] or 0) + 1
            dsts, bad = [], []
            for r in links:
                d = self.canon(r)
                (bad if not d or self.exists(d) is False else dsts).append(d or r)
            if bad:
                raise ChronError("ссылки не найдены: %s" % ", ".join(bad))
            body = s["body"]
            head = s.get("heading") or first_line(body).lstrip("#").strip()
            meta = section_meta(head, body)
            cur = self.c.execute(
                "INSERT INTO psec(protocol, ord, level, num, heading, body, kind, alpha, prereg, prereg_at, locked, amends, src, h, author, created)"
                " VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (pr[0], ord_, s.get("level") or meta["level"] or 2, s.get("num") or meta["num"], head, body, meta["kind"], meta["alpha"],
                 1 if s.get("prereg") else 0, now() if s.get("prereg") else None, 1 if s.get("prereg") else 0,
                 amends, None, sha(body), author, now()))
            nid = "PS-%d" % cur.lastrowid
            if amends:
                dsts.append("PS-%d" % amends)
            self._links(nid, dsts, "add", self.kb_types())
            self._fts(nid, head, body)
            self._tag_new(nid, secctx, section, author)
            self.c.execute("COMMIT")
            return nid
        except BaseException:
            self.c.execute("ROLLBACK")
            raise

    def edit_psec(self, node, body):
        d = self.canon(node)
        if not d or node_kind(d) != "psec":
            raise ChronError("не раздел: %s" % node)
        self.c.execute("BEGIN IMMEDIATE")
        try:
            self.c.execute("UPDATE psec SET body=?, h=? WHERE id=?", (body, sha(body), int(d[3:])))
            self.c.execute("DELETE FROM fts WHERE node=?", (d,))
            self._fts(d, self.c.execute("SELECT heading FROM psec WHERE id=?", (int(d[3:]),)).fetchone()[0], body)
            self.c.execute("COMMIT")
        except BaseException:
            self.c.execute("ROLLBACK")
            raise
        return d

    def lock_psec(self, node):
        d = self.canon(node)
        if not d or node_kind(d) != "psec":
            raise ChronError("не раздел: %s" % node)
        self.c.execute("UPDATE psec SET prereg=1, prereg_at=coalesce(prereg_at, ?), locked=1 WHERE id=? AND locked=0", (now(), int(d[3:])))
        return d

    def flag_psec(self, node, prereg, prereg_at, reason, author=None):
        """Исправить флаг «до счёта» раздела: новая строка psec_flag (строка psec не меняется); читается последняя."""
        d = self.canon(node)
        if not d or node_kind(d) != "psec" or not self.exists(d):
            raise ChronError("не раздел: %s" % node)
        if not (reason or "").strip():
            raise ChronError("нужна причина исправления")
        cur = self.c.execute("INSERT INTO psec_flag(psec, prereg, prereg_at, reason, author, created) VALUES (?,?,?,?,?,?)",
                             (int(d[3:]), 1 if prereg else 0, prereg_at or None, reason, author, now()))
        return "%s флаг #%d" % (d, cur.lastrowid)

    def num_psec(self, node, num, reason, author=None):
        """Поправить номер раздела (строка psec неизменяема): новая строка psec_num; читается последняя (вид psec_cur)."""
        d = self.canon(node)
        if not d or node_kind(d) != "psec" or not self.exists(d):
            raise ChronError("не раздел: %s" % node)
        if not (num or "").strip() or not (reason or "").strip():
            raise ChronError("нужны номер и причина")
        cur = self.c.execute("INSERT INTO psec_num(psec, num, reason, author, created) VALUES (?,?,?,?,?)",
                             (int(d[3:]), num.strip(), reason, author, now()))
        return "%s номер «%s» #%d" % (d, num.strip(), cur.lastrowid)

    # ── «Config» sections (TK-818): the derived table rec_section; entries and protocol sections do not change
    def _p42_ps(self):
        return {"PS-%d" % r[0] for r in self.c.execute("SELECT id FROM psec WHERE protocol=?", (P42_PROTOCOL,))}

    def _sec_row(self, node):
        """L-N / PS-N → (текст для поиска, заголовок и гипотеза, project, task) или None."""
        if node_kind(node) == "entry":
            r = self.c.execute("SELECT title, hypothesis, body, fields, project, task FROM entry WHERE id=?", (int(node[2:]),)).fetchone()
            return (sec_text(dict(r)), (r["title"] or "") + "\n" + (r["hypothesis"] or ""), r["project"], r["task"]) if r else None
        r = self.c.execute("SELECT p.heading, p.body, p.protocol FROM psec p WHERE p.id=?", (int(node[3:]),)).fetchone()
        return (r["heading"] + "\n" + r["body"], r["heading"], "П-42" if r["protocol"] == P42_PROTOCOL else None, None) if r else None

    def _in_scope(self, node, project, task, ctx, p42ps):
        """Ключи движка (keys.tsv) — это П-42: запись проекта П-42, ссылающаяся на П-42 / его разделы, задача с карточкой «links: П-42»; раздел протокола П-42."""
        if project == "П-42" or (task and task in ctx.get("p42_tasks", ())):
            return True
        if node_kind(node) == "psec":
            return node in p42ps
        for r in self.c.execute("SELECT dst FROM link WHERE src=? UNION SELECT src FROM link WHERE dst=?", (node, node)):
            if r[0] == "P-42" or r[0] in p42ps:
                return True
        return False

    def auto_sections(self, node, ctx, p42ps=None):
        """→ ([(раздел, 'ключ@откуда …')], причина «—»). Ключи движка — в тексте самой записи / раздела (только П-42); слова об исполнении и издержках — в заголовке
        и гипотезе (в любом проекте); если ключей нет — слова Конфига в заголовке (SEC_WORDS, только П-42). Ключи из связанных PS-N и карточки задачи не берутся: на спот-чеке TK-818 9 из 11 таких разметок — перечень базы, не предмет записи."""
        row = self._sec_row(node)
        if row is None:
            raise ChronError("нет узла %s" % node)
        text, head, project, task = row
        if node_kind(node) == "entry":
            kind, corrects = self.c.execute("SELECT kind, corrects FROM entry WHERE id=?", (int(node[2:]),)).fetchone()
            if corrects and kind == "correction":      # a correction has the same subject as the entry it corrects
                rows, why = self.auto_sections("L-%d" % corrects, ctx, p42ps)
                return [(sec, "из L-%d: %s" % (corrects, ks)) for sec, ks in rows], why
            if kind in SEC_TITLE_ONLY:
                text = head
        keymap = ctx["keymap"]
        p42ps = self._p42_ps() if p42ps is None else p42ps
        secs = {}
        scope = self._in_scope(node, project, task, ctx, p42ps)
        dumped = False
        hsecs = {}                                   # Config words and keys of the title / hypothesis — always counted
        if scope:
            hw = SEC_TIME_CTX.sub(" ", head)         # «after exit» — time, not Exit
            for m in SEC_DELAY.finditer(head):       # «latency 200 ms on entry» — entry next to latency / slip is a cost, not Entry
                hw = hw[:max(0, m.start() - 30)] + " " * (min(len(hw), m.end() + 30) - max(0, m.start() - 30)) + hw[m.end() + 30:]
            for sec, rx in SEC_WORDS:
                ws = sorted({m.group(0).lower() for m in rx.finditer(hw)})
                if ws:
                    hsecs[sec] = ["%s@word" % w.replace(" ", "_") for w in ws]
            for sec, ks in sections_of_keys(varied_keys(head, head, keymap)[0], keymap, "title").items():
                hsecs.setdefault(sec, []).extend(ks)
            varied, total = varied_keys(text, head, keymap)
            bsecs = sections_of_keys(varied, keymap, "text")
            if SEC_META.search(head) or len([x for x in bsecs if x not in hsecs]) >= 3:
                bsecs = {}                           # meta-analysis over all axes: the keys of the body are incidental — «the whole configuration»
                dumped = True
            secs = {sec: list(ks) for sec, ks in hsecs.items()}
            for sec, ks in bsecs.items():
                secs.setdefault(sec, []).extend(x for x in ks if x not in secs[sec])
            dumped = dumped or bool(total and not varied)      # keys are present but all come from a settings list (base R2, a cell): the entry does not change them
        terms = sorted({m.group(0).lower() for m in COST_TERMS.finditer(head)})
        if scope:
            terms += sorted({m.group(0).lower() for m in COST_BODY.finditer(text)} - set(terms))
        if terms:
            secs.setdefault(SEC_COST, []).extend("%s@term" % re.sub(r"\s+", "_", t) for t in terms)
        if secs:
            return [(sec, " ".join(secs[sec])) for sec in SECTIONS if sec in secs], None
        return [], ("вся конфигурация" if dumped else "нет ключей" if scope else "вне П-42")

    def _put_sections(self, node, rows, source, author):
        self.c.execute("DELETE FROM rec_section WHERE node_id=? AND source=?", (node, source))
        for sec, keys in rows:
            self.c.execute("INSERT INTO rec_section(node_id, section, source, keys, author, created) VALUES (?,?,?,?,?,?)", (node, sec, source, keys, author, now()))

    def _tag_new(self, node, secctx, section, author):
        """Разметка только что записанного узла (внутри транзакции записи): вручную (--section) и / или по ключам."""
        if section:
            self._manual(node, section, author)
        if secctx is not None:
            rows, why = self.auto_sections(node, secctx)
            self._put_sections(node, rows or [(NO_SEC, why)], "auto", author)

    def _manual(self, node, sections, author):
        secs = [sections] if isinstance(sections, str) else list(sections)
        bad = [x for x in secs if x not in SECTIONS + (NO_SEC,)]
        if bad or not secs:
            raise ChronError("раздел «%s» — только %s" % (", ".join(bad) or "—", " / ".join(SECTIONS + (NO_SEC,))))
        self._put_sections(node, [(x, "вручную") for x in dict.fromkeys(secs)], "manual", author)

    def sections_set(self, node, sections, author=None):
        """Раздел вручную у существующей записи / раздела протокола (заменяет прежний ручной выбор; auto остаётся в БД, но не действует)."""
        d = self.canon(node)
        if not d or node_kind(d) not in ("entry", "psec") or not self.exists(d):
            raise ChronError("не запись и не раздел: %s" % node)
        self.c.execute("BEGIN IMMEDIATE")
        try:
            self._manual(d, sections, author)
            self.c.execute("COMMIT")
        except BaseException:
            self.c.execute("ROLLBACK")
            raise
        return d

    def sections_fill(self, ctx, retag=False, dry_run=False, author=None):
        """Разметить все записи и разделы протоколов без auto-строки (retag — пересчитать все auto; manual не трогается). Повтор ничего не меняет.
        → {nodes, tagged, by_section: {раздел: узлов}, none_in_scope, out_of_scope}; dry_run — только счёт."""
        self.c.execute("BEGIN IMMEDIATE")
        try:
            p42ps = self._p42_ps()
            have = {r[0] for r in self.c.execute("SELECT DISTINCT node_id FROM rec_section WHERE source='auto'")}
            nodes = ["L-%d" % r[0] for r in self.c.execute("SELECT id FROM entry ORDER BY id")] + ["PS-%d" % r[0] for r in self.c.execute("SELECT id FROM psec ORDER BY id")]
            by, tagged, none_in, out = {}, 0, 0, 0
            for n in nodes:
                if n in have and not retag:
                    continue
                rows, why = self.auto_sections(n, ctx, p42ps)
                tagged += 1
                for sec, _ in rows or [(NO_SEC, why)]:
                    by[sec] = by.get(sec, 0) + 1
                if not rows:
                    none_in += why == "нет ключей"
                    out += why == "вне П-42"
                if not dry_run:
                    self._put_sections(n, rows or [(NO_SEC, why)], "auto", author)
            self.c.execute("ROLLBACK" if dry_run else "COMMIT")
            return {"nodes": len(nodes), "tagged": tagged, "by_section": by, "none_in_scope": none_in, "out_of_scope": out}
        except BaseException:
            self.c.execute("ROLLBACK")
            raise

    def sections_stats(self):
        """Покрытие: по каждому разделу — записей (L) и разделов протоколов (PS); «—» с причинами; узлов без разметки."""
        q = lambda s, *a: self.c.execute(s, a).fetchone()[0]
        out = {"sections": {}}
        for sec in SECTIONS + (NO_SEC,):
            out["sections"][sec] = {"L": q("SELECT count(*) FROM rec_section_cur WHERE section=? AND node_id LIKE 'L-%'", sec),
                                    "PS": q("SELECT count(*) FROM rec_section_cur WHERE section=? AND node_id LIKE 'PS-%'", sec)}
        out["none_reasons"] = {r[0]: r[1] for r in self.c.execute(
            "SELECT keys, count(*) FROM rec_section_cur WHERE section=? AND source='auto' AND node_id LIKE 'L-%' GROUP BY keys", (NO_SEC,))}
        out["untagged"] = {"L": q("SELECT count(*) FROM entry e WHERE NOT EXISTS (SELECT 1 FROM rec_section_cur s WHERE s.node_id='L-'||e.id)"),
                           "PS": q("SELECT count(*) FROM psec p WHERE NOT EXISTS (SELECT 1 FROM rec_section_cur s WHERE s.node_id='PS-'||p.id)")}
        out["nodes"] = {"L": q("SELECT count(*) FROM entry"), "PS": q("SELECT count(*) FROM psec")}
        out["multi"] = {"L": q("SELECT count(*) FROM (SELECT node_id FROM rec_section_cur WHERE node_id LIKE 'L-%' GROUP BY node_id HAVING count(*) > 1)")}
        return out

    def sections_of(self, node):
        return [dict(r) for r in self.c.execute("SELECT section, source, keys FROM rec_section WHERE node_id=? ORDER BY source DESC, section", (node,))]

    # ── numbers of an entry (TK-647): metric rows are append-only; a repeat (the same h) is not written
    def _metric_rows(self, eid, rows, author):
        n = 0
        for r in rows:
            r["verdict"] = verdict_norm(r.get("verdict"))
            if r.get("verdict") and r["verdict"] not in VERDICTS:
                raise ChronError("вердикт «%s» — только %s" % (r["verdict"], " / ".join(VERDICTS)))
            if not r.get("src"):
                raise ChronError("у числа нет источника (src)")
            if r.get("side") not in (None, "long", "short", "both"):
                raise ChronError("сторона «%s» — только long / short / both" % r["side"])
            h = r.get("h") or sha(json.dumps([eid] + [r.get(k) for k in METRIC_COLS], ensure_ascii=False, default=str))
            cur = self.c.execute(
                "INSERT OR IGNORE INTO metric(entry, side, cell, uni, win, trades, usd, mean_usd, sharpe, verdict, same_data, from_text, src,"
                " src_commit, src_ptr, extra, h, author, created) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (eid, r.get("side"), r.get("cell"), r.get("uni"), r.get("win"), r.get("trades"), r.get("usd"), r.get("mean_usd"),
                 r.get("sharpe"), r.get("verdict"), r.get("same_data"), 1 if r.get("from_text") else 0, r["src"], r.get("src_commit"),
                 r.get("src_ptr"), json.dumps(r["extra"], ensure_ascii=False, separators=(",", ":")) if r.get("extra") else None, h, author, now()))      # TK-899: compact JSON
            n += cur.rowcount
        return n

    def add_metrics(self, rows, author=None):
        """rows: [{entry: id, side, cell, uni, win, trades, usd, mean_usd, sharpe, verdict, same_data, from_text, src, src_commit, src_ptr, extra, h}]
        → {new, same}: одной транзакцией; запись должна существовать."""
        self.c.execute("BEGIN IMMEDIATE")
        try:
            ids = {r[0] for r in self.c.execute("SELECT id FROM entry")}
            bad = sorted({r["entry"] for r in rows if r["entry"] not in ids})
            if bad:
                raise ChronError("нет записей: %s" % ", ".join("L-%d" % b for b in bad))
            new = 0
            by = {}
            for r in rows:
                by.setdefault(r["entry"], []).append(r)
            for eid, rs in by.items():
                new += self._metric_rows(eid, rs, author)
            self.c.execute("COMMIT")
            return {"new": new, "same": len(rows) - new}
        except BaseException:
            self.c.execute("ROLLBACK")
            raise

    def add_metric_fixes(self, rows, author=None):
        """rows: [{entry, src, cell, replaces: прежний src_ptr, h: новая строка, reason}] → {new, same}: прежняя строка не действует,
        действует новая; прежняя ищется по записи + источнику + клетке + месту и должна быть одна; повтор не пишется."""
        self.c.execute("BEGIN IMMEDIATE")
        try:
            new = 0
            for r in rows:
                nid = self.c.execute("SELECT id FROM metric WHERE h=?", (r["h"],)).fetchone()
                if not nid:
                    raise ChronError("замена L-%s %s: новой строки нет в БД" % (r["entry"], r.get("cell")))
                old = self.c.execute("SELECT id FROM metric WHERE entry=? AND src=? AND cell IS ? AND src_ptr=? AND id<>?",
                                     (r["entry"], r["src"], r.get("cell"), r["replaces"], nid[0])).fetchall()
                if len(old) != 1:
                    raise ChronError("замена L-%s %s (%s): прежних строк %d, нужна одна" % (r["entry"], r.get("cell"), r["replaces"], len(old)))
                cur = self.c.execute("INSERT OR IGNORE INTO metric_fix(metric, replaced_by, reason, author, created) VALUES (?,?,?,?,?)",
                                     (old[0][0], nid[0], r.get("reason") or "неверное место в источнике", author, now()))
                new += cur.rowcount
            self.c.execute("COMMIT")
            return {"new": new, "same": len(rows) - new}
        except BaseException:
            self.c.execute("ROLLBACK")
            raise

    def add_gaps(self, rows, author=None):
        """rows: [{entry, reason, note, src, src_ptr}] → {new, same}: пометка «нет чисел» (TK-661); повтор (запись + причина) не пишется."""
        self.c.execute("BEGIN IMMEDIATE")
        try:
            ids = {r[0] for r in self.c.execute("SELECT id FROM entry")}
            new = 0
            for r in rows:
                if r["entry"] not in ids:
                    raise ChronError("нет записи L-%s" % r["entry"])
                if r.get("reason") not in GAP_REASONS:
                    raise ChronError("причина «%s» — только %s" % (r.get("reason"), " / ".join(GAP_REASONS)))
                cur = self.c.execute("INSERT OR IGNORE INTO metric_gap(entry, reason, note, src, src_ptr, author, created) VALUES (?,?,?,?,?,?,?)",
                                     (r["entry"], r["reason"], r.get("note"), r.get("src"), r.get("src_ptr"), author, now()))
                new += cur.rowcount
            self.c.execute("COMMIT")
            return {"new": new, "same": len(rows) - new}
        except BaseException:
            self.c.execute("ROLLBACK")
            raise

    def file_moves(self):
        return [list(r) for r in self.c.execute("SELECT old, new FROM file_move ORDER BY id")]

    def relink(self, pairs, reason=None, author=None):
        """pairs: [[old, new]] → {new, same}: перенос файла / каталога в git (TK-704); строки link и metric не меняются, перенос — новой строкой.
        Повтор той же пары не пишется; тот же old → другой new и цикл — отказ, ничего не записано."""
        self.c.execute("BEGIN IMMEDIATE")
        try:
            moves = {o: n for o, n in self.c.execute("SELECT old, new FROM file_move")}
            new = 0
            for old, dst in pairs:
                if old in moves:
                    if moves[old] != dst:
                        raise ChronError("%s уже перенесён → %s" % (old, moves[old]))
                    continue
                moves[old] = dst
                move_path(old, list(moves.items()))
                self.c.execute("INSERT INTO file_move(old, new, reason, author, created) VALUES (?,?,?,?,?)", (old, dst, reason, author, now()))
                new += 1
            self.c.execute("COMMIT")
            return {"new": new, "same": len(pairs) - new}
        except BaseException:
            self.c.execute("ROLLBACK")
            raise

    # ── backtest cell store (TK-674, migration 7): the same metric rows with ckey filled; the rule — «lookup first, then compute»
    CELL_SIDES = ("long", "short", "both")
    BIN_RE = re.compile(r"^[0-9a-f]{8,64}$")

    @staticmethod
    def cell_h(side, uni, win, ckey, bin_):
        return sha("|".join((side, uni, win, ckey, bin_)))

    def cells_lookup(self, side, uni, win, ckeys, bins=None):
        """Клетки, уже посчитанные и лежащие в БД: {ckey: строка metric_cur (extra — разобран из JSON)}; только строки с ckey.
        bins — список md5 бинарников движка: если задан, берутся клетки только этих бинарников (иначе — любого; при нескольких — последняя
        записанная, бинарник в строке: `bin`). Ключи пачками (лимит переменных SQLite)."""
        ckeys = list(dict.fromkeys(ckeys))
        bins = [bins] if isinstance(bins, str) else (list(bins) if bins else [])
        out = {}
        for i in range(0, len(ckeys), 400):
            chunk = ckeys[i:i + 400]
            sql = "SELECT * FROM metric_cur WHERE side=? AND uni=? AND win=? AND ckey IN (%s)" % ",".join("?" * len(chunk))
            args = [side, uni, win] + chunk
            if bins:
                sql += " AND bin IN (%s)" % ",".join("?" * len(bins))
                args += bins
            for r in self.c.execute(sql + " ORDER BY id", args):
                d = dict(r)
                d["extra"] = json.loads(d["extra"]) if d.get("extra") else None
                out[d["ckey"]] = d
        return out

    def cells_put(self, entry_id, rows, author=None):
        """rows: [{side, uni, win, ckey, bin, cell, trades, usd, mean_usd, sharpe, extra, src, src_ptr}] → {new, same, diff}.
        Одна транзакция; запись (L-N или номер) должна существовать; h = sha(side|uni|win|ckey|bin), повтор не пишется (INSERT OR IGNORE).
        diff — из повторов те, у которых сделки / Σ $ отличаются от записанных (детерминизм движка: должно быть 0). Битая партия не пишет ничего."""
        eid = int(str(entry_id).lstrip("LЛ-")) if str(entry_id).lstrip("LЛ-").isdigit() else None
        if eid is None:
            raise ChronError("запись «%s» — нужен L-N или номер" % entry_id)
        now_ = now()
        self.c.execute("BEGIN IMMEDIATE")
        try:
            if self.c.execute("SELECT 1 FROM entry WHERE id=?", (eid,)).fetchone() is None:
                raise ChronError("нет записи L-%d" % eid)
            new = diff = 0
            for r in rows:
                for k in ("uni", "win", "ckey", "src"):
                    if not isinstance(r.get(k), str) or not r[k]:
                        raise ChronError("клетка без поля «%s»: %s" % (k, str(r)[:200]))
                if r.get("side") not in self.CELL_SIDES:
                    raise ChronError("сторона «%s» — только long / short / both" % r.get("side"))
                if not isinstance(r.get("bin"), str) or not self.BIN_RE.match(r["bin"]):
                    raise ChronError("бинарник «%s» — md5 строчными hex, 8+ знаков" % r.get("bin"))
                h = self.cell_h(r["side"], r["uni"], r["win"], r["ckey"], r["bin"])
                ex = r.get("extra")
                cur = self.c.execute(
                    "INSERT OR IGNORE INTO metric(entry, side, cell, uni, win, trades, usd, mean_usd, sharpe, from_text, src, src_ptr, extra, h, author, created, ckey, bin)"
                    " VALUES (?,?,?,?,?,?,?,?,?,0,?,?,?,?,?,?,?,?)",
                    (eid, r["side"], r.get("cell"), r["uni"], r["win"], r.get("trades"), r.get("usd"), r.get("mean_usd"), r.get("sharpe"),
                     r["src"], r.get("src_ptr"), json.dumps(ex, ensure_ascii=False, sort_keys=True, separators=(",", ":")) if ex else None, h, author, now_, r["ckey"], r["bin"]))      # TK-899: compact JSON
                if cur.rowcount:
                    new += 1
                else:
                    old = self.c.execute("SELECT trades, usd FROM metric WHERE h=?", (h,)).fetchone()
                    if old and (old[0] != r.get("trades") or (old[1] is None) != (r.get("usd") is None)
                                or (old[1] is not None and abs(old[1] - r["usd"]) > 1e-6 * max(1.0, abs(old[1])))):
                        diff += 1
            self.c.execute("COMMIT")
            return {"new": new, "same": len(rows) - new, "diff": diff}
        except BaseException:
            self.c.execute("ROLLBACK")
            raise

    def cells_count(self, bins=None):
        """Сколько клеток в БД: [{side, uni, win, bin, n}]; bins — только эти бинарники."""
        bins = [bins] if isinstance(bins, str) else (list(bins) if bins else [])
        sql = "SELECT side, uni, win, bin, count(*) AS n FROM metric_cur WHERE ckey IS NOT NULL"
        if bins:
            sql += " AND bin IN (%s)" % ",".join("?" * len(bins))
        return [dict(r) for r in self.c.execute(sql + " GROUP BY side, uni, win, bin ORDER BY side, uni, win, bin", bins)]

    def sync_kb(self, nodes):
        self.c.execute("BEGIN IMMEDIATE")
        self.c.execute("DELETE FROM kb_node")
        self.c.executemany("INSERT INTO kb_node VALUES (?,?,?,?,?,?)", [tuple(n) for n in nodes])
        self.c.execute("INSERT OR REPLACE INTO meta VALUES ('kb_synced', ?)", (now(),))
        self.c.execute("COMMIT")
        return len(nodes)

    # ── md import (idempotent: rows matching by text are reused, new ones are added, changed sections — as amendments)
    def import_docs(self, docs, kb_nodes=None):
        if kb_nodes is not None:
            self.sync_kb(kb_nodes)
        kbt = self.kb_types()
        stats = {}
        self.c.execute("BEGIN IMMEDIATE")
        try:
            for d in docs:
                st = stats.setdefault(d["path"], {"rows": 0, "new": 0, "reused": 0, "amended": 0, "frames": 0, "links": 0, "unresolved": 0})
                prev = self.c.execute("SELECT sha256 FROM doc WHERE path=? ORDER BY ver DESC LIMIT 1", (d["path"],)).fetchone()
                if prev and prev[0] == d["sha256"]:
                    st["unchanged"] = 1
                    st["rows"] = sum(1 for ch in d["chunks"] if ch["kind"] != "frame")
                    continue
                ver = self.c.execute("INSERT INTO doc(path, sha256, bytes, imported) VALUES (?,?,?,?)",
                                     (d["path"], d["sha256"], d["bytes"], now())).lastrowid
                if d.get("protocol"):
                    p = d["protocol"]
                    if not self.c.execute("SELECT 1 FROM protocol WHERE id=?", (p["id"],)).fetchone():
                        self.c.execute("INSERT INTO protocol VALUES (?,?,?,?,?)", (p["id"], p["short"], p["title"], d["path"], now()))
                    if p.get("main"):
                        self.c.execute("INSERT OR REPLACE INTO meta VALUES (?,?)", ("main:" + p["short"], p["id"]))
                pending = []
                used = set()
                if d.get("protocol"):
                    self._plan_sections(d)
                for i, ch in enumerate(d["chunks"]):
                    if ch["kind"] == "frame":
                        self.c.execute("INSERT INTO chunk VALUES (?,?,?,?,?)", (ver, i, None, ch["text"], ""))
                        st["frames"] += 1
                        continue
                    st["rows"] += 1
                    node = self._import_chunk(d, ch, i, used, st)
                    self.c.execute("INSERT INTO chunk VALUES (?,?,?,?,?)", (ver, i, node, None, ch.get("suffix", "")))
                    pending.append((node, ch.get("links") or []))
                for node, refs in pending:
                    for r in refs:
                        dst = self.canon(r)
                        if dst and dst != node and self.exists(dst) is not False:
                            if self.c.execute("INSERT OR IGNORE INTO link VALUES (?,?,?,?,?)", (node, dst, rel_for(dst, kbt), "import", now())).rowcount:
                                st["links"] += 1
                        else:
                            st["unresolved"] += 1
                            k = r[0] if isinstance(r, list) else re.sub(r"[-:].*$", "", r)
                            st.setdefault("unresolved_by", {})
                            st["unresolved_by"][k] = st["unresolved_by"].get(k, 0) + 1
            self.c.execute("COMMIT")
        except BaseException:
            self.c.execute("ROLLBACK")
            raise
        for d in docs:
            stats[d["path"]]["back_sha256"] = sha(self.reconstruct(d["path"]))
        return stats

    def _plan_sections(self, d):
        """До вставки: какие разделы файла уже есть в БД (тот же текст), место (ord) новых — между соседями по файлу,
        и разделы прошлой версии, которых в файле больше нет (кандидаты в «изменённые»)."""
        pid, used, secs = d["protocol"]["id"], set(), [ch for ch in d["chunks"] if ch["kind"] == "psec"]
        for ch in secs:
            excl = ",".join(str(u) for u in used) or "0"
            row = self.c.execute("SELECT id, ord FROM psec WHERE protocol=? AND h=? AND id NOT IN (%s) ORDER BY id LIMIT 1" % excl,
                                 (pid, sha(ch["body"]))).fetchone()
            ch["_ord"] = row[1] if row else None
            if row:
                used.add(row[0])
        for i, ch in enumerate(secs):
            if ch["_ord"] is not None:
                continue
            j = i
            while j < len(secs) and secs[j]["_ord"] is None:
                j += 1
            p = secs[i - 1]["_ord"] if i else None
            n = secs[j]["_ord"] if j < len(secs) else None
            for k, c in enumerate(secs[i:j], 1):
                c["_ord"] = (float(d["chunks"].index(c)) if p is None and n is None else p + k if n is None
                             else n - (j - i + 1 - k) if p is None else p + (n - p) * k / (j - i + 1))
        excl = ",".join(str(u) for u in used) or "0"
        d["_gone"] = [dict(r) for r in self.c.execute(
            "SELECT id, num, heading FROM psec_cur WHERE protocol=? AND src LIKE ? AND id NOT IN (%s) AND id NOT IN (SELECT amends FROM psec WHERE amends IS NOT NULL)"
            % excl, (pid, d["path"] + ":%"))]

    def _import_chunk(self, d, ch, i, used, st):
        h = sha(ch["body"])
        if ch["kind"] == "entry":
            excl = ",".join(str(u) for u in used) or "0"
            row = self.c.execute("SELECT id FROM entry WHERE h=? AND src LIKE ? AND id NOT IN (%s) ORDER BY id LIMIT 1" % excl,
                                 (h, d["path"] + ":%")).fetchone()
            if row:
                used.add(row[0])
                st["reused"] += 1
                return "L-%d" % row[0]
            e = ch["entry"]
            cur = self.c.execute(
                "INSERT INTO entry(ts, task, project, kind, hypothesis, verdict, usd, trades, sharpe, same_data, title, body, fields, parsed, corrects, src, h, author, created)"
                " VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (e.get("ts"), e.get("task"), e.get("project"), e["kind"], e.get("hypothesis"), e.get("verdict"), e.get("usd"), e.get("trades"),
                 e.get("sharpe"), e.get("same_data"), e["title"], ch["body"], json.dumps(e["fields"], ensure_ascii=False) if e.get("fields") else None,
                 json.dumps(e["parsed"], ensure_ascii=False) if e.get("parsed") else None, None, "%s:%d" % (d["path"], ch["line"]), h, "import", now()))
            used.add(cur.lastrowid)
            st["new"] += 1
            nid = "L-%d" % cur.lastrowid
            self._fts(nid, e["title"], ch["body"])
            return nid
        # protocol section
        pid = d["protocol"]["id"]
        s = ch["sec"]
        excl = ",".join(str(u) for u in used) or "0"
        row = self.c.execute("SELECT id FROM psec WHERE protocol=? AND h=? AND id NOT IN (%s) ORDER BY id LIMIT 1" % excl, (pid, h)).fetchone()
        if row:
            used.add(row[0])
            st["reused"] += 1
            return "PS-%d" % row[0]
        # a changed section = a section of the previous version of the file with the same number that is no longer in the file (the heading is for resolving
        # number duplicates); with no number or no such section — a new one. A match of the heading alone («1. Question…») is not counted as an amendment.
        gone = [g for g in d.get("_gone", []) if s["num"] and g["num"] == s["num"] and g["id"] not in used]
        if len(gone) > 1:
            gone = [g for g in gone if g["heading"] == s["heading"]]
        amends, ord_ = (gone[0]["id"] if len(gone) == 1 else None), ch.get("_ord", float(i))
        if amends:
            used.add(amends)
            st["amended"] += 1
        else:
            st["new"] += 1
        cur = self.c.execute(
            "INSERT INTO psec(protocol, ord, level, num, heading, body, kind, alpha, prereg, prereg_at, locked, amends, src, h, author, created)"
            " VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            (pid, ord_, s["level"], s["num"], s["heading"], ch["body"], s["kind"], s["alpha"], s["prereg"], s["prereg_at"], 1,
             amends, "%s:%d" % (d["path"], ch["line"]), h, "import", now()))
        used.add(cur.lastrowid)
        nid = "PS-%d" % cur.lastrowid
        if amends:
            self.c.execute("INSERT OR IGNORE INTO link VALUES (?,?,?,?,?)", (nid, "PS-%d" % amends, "psec", "import", now()))
        self._fts(nid, s["heading"], ch["body"])
        return nid

    def reconstruct(self, path, ver=None):
        if ver is None:
            r = self.c.execute("SELECT ver, sha256 FROM doc WHERE path=? ORDER BY ver DESC LIMIT 1", (path,)).fetchone()
            if not r:
                raise ChronError("нет снимка %s" % path)
            ver = r[0]
        out = []
        for ch in self.c.execute("SELECT node, text, suffix FROM chunk WHERE ver=? ORDER BY ord", (ver,)):
            if ch["node"] is None:
                out.append(ch["text"])
            else:
                out.append(self.node_body(ch["node"]) + ch["suffix"])
        return "".join(out)

    def node_body(self, n):
        k = node_kind(n)
        if k == "entry":
            return self.c.execute("SELECT body FROM entry WHERE id=?", (int(n[2:]),)).fetchone()[0]
        return self.c.execute("SELECT body FROM psec WHERE id=?", (int(n[3:]),)).fetchone()[0]

    # ── translations (TK-838 / В-249): the English text beside the original; the rows of entry / psec are never touched
    def tr_orig(self, node):
        """The original fields of L-N / PS-N: {title, hypothesis, body, locked} or None."""
        k = node_kind(node)
        if k == "entry":
            r = self.c.execute("SELECT title, hypothesis, body, 0 AS locked FROM entry WHERE id=?", (int(node[2:]),)).fetchone()
        elif k == "psec":
            r = self.c.execute("SELECT heading AS title, NULL AS hypothesis, body, locked FROM psec WHERE id=?", (int(node[3:]),)).fetchone()
        else:
            return None
        return dict(r) if r else None

    def tr_row(self, node, lang="en"):
        r = self.c.execute("SELECT * FROM tr_cur WHERE node=? AND lang=?", (node, lang)).fetchone()
        return dict(r) if r else None

    def tr_fresh(self, node, field="title"):
        """The English `field` of a node when its translation exists and is not stale (the original has not changed since), else None — a stale
        translation is never shown unmarked: the callers fall back to the original."""
        t = self.tr_row(node)
        o = self.tr_orig(node) if t else None
        return t[field] if t and o and tr_sha(o) == t["orig_sha"] else None

    def tr_originals(self, nodes):
        """For `tr export`: {node: {title, hypothesis, body, locked, sha, translated, stale}}; a node that is not L-N / PS-N or does not exist → {node: None}."""
        out = {}
        for n in nodes:
            o = self.tr_orig(n)
            if not o:
                out[n] = None
                continue
            t = self.tr_row(n)
            o["sha"] = tr_sha(o)
            o["translated"] = 1 if t else 0
            o["stale"] = 1 if t and t["orig_sha"] != o["sha"] else 0
            out[n] = o
        return out

    def tr_nodes(self, missing=True):
        """All L-N / PS-N (newest first) — only those without a current translation when `missing`."""
        rows = [("L-%d" % r[0]) for r in self.c.execute("SELECT id FROM entry ORDER BY id DESC")] + \
               [("PS-%d" % r[0]) for r in self.c.execute("SELECT id FROM psec ORDER BY id DESC")]
        if not missing:
            return rows
        done = {r[0]: r[1] for r in self.c.execute("SELECT node, orig_sha FROM tr_cur WHERE lang='en'")}
        return [n for n in rows if n not in done or tr_sha(self.tr_orig(n)) != done[n]]

    def tr_put(self, rows, author=None):
        """rows: [{node, lang, title, hypothesis, body, orig_sha}] → {new, same, refused: [[node, reason]]}. A row is refused when the node does not exist, when the original
        changed since the export (orig_sha ≠ the sha of the current original), or when a field of the original has no translation. The original rows are not touched."""
        res = {"new": 0, "same": 0, "refused": []}
        self.c.execute("BEGIN IMMEDIATE")
        try:
            for r in rows:
                n, lang = r["node"], r.get("lang") or "en"
                o = self.tr_orig(n)
                if not o:
                    res["refused"].append([n, "no such node"])
                    continue
                if tr_sha(o) != r.get("orig_sha"):
                    res["refused"].append([n, "the original changed since the export (sha differs)"])
                    continue
                miss = [f for f in ("title", "hypothesis", "body") if (o[f] or "").strip() and not (r.get(f) or "").strip()]
                if miss:
                    res["refused"].append([n, "no translation of: " + ", ".join(miss)])
                    continue
                cur = self.tr_row(n, lang)
                f3 = lambda x: (x.get("title") or None, x.get("hypothesis") or None, x.get("body") or None)
                if cur and cur["orig_sha"] == r["orig_sha"] and f3(cur) == f3(r):
                    res["same"] += 1
                    continue
                self.c.execute("INSERT INTO tr(node, lang, title, hypothesis, body, orig_sha, author, created) VALUES (?,?,?,?,?,?,?,?)",
                               (n, lang, *f3(r), r["orig_sha"], author, now()))
                self.c.execute("DELETE FROM fts_tr WHERE node=?", (n,))
                self.c.execute("INSERT INTO fts_tr(node, title, body) VALUES (?,?,?)",
                               (n, fold((r.get("title") or "") + " " + (r.get("hypothesis") or "")), fold(r.get("body") or "")))
                res["new"] += 1
            self.c.execute("COMMIT")
        except BaseException:
            self.c.execute("ROLLBACK")
            raise
        return res

    def tr_stats(self):
        """Translated / total (a translation counts when its sha matches the current original), stale, and the same for the locked (before the run) sections."""
        cur = {r[0]: r[1] for r in self.c.execute("SELECT node, orig_sha FROM tr_cur WHERE lang='en'")}
        out = {}
        for kind, q in (("entries", "SELECT 'L-' || id FROM entry"), ("sections", "SELECT 'PS-' || id FROM psec"), ("sections_locked", "SELECT 'PS-' || id FROM psec WHERE locked=1")):
            nodes = [r[0] for r in self.c.execute(q)]
            ok = stale = 0
            for n in nodes:
                if n in cur:
                    if tr_sha(self.tr_orig(n)) == cur[n]:
                        ok += 1
                    else:
                        stale += 1
            out[kind] = {"total": len(nodes), "translated": ok, "stale": stale}
        out["protocols"] = {"total": self.c.execute("SELECT count(*) FROM protocol").fetchone()[0], "translated": 0, "stale": 0}
        out["rows"] = self.c.execute("SELECT count(*) FROM tr").fetchone()[0]
        return out

    def tr_sizes(self):
        """Characters and Cyrillic characters of the texts a translation covers: entries (title, hypothesis, body), sections (heading, body), protocol titles."""
        cyr = re.compile("[Ѐ-ӿ]")
        out = {}
        for name, q in (("entries", "SELECT title, hypothesis, body FROM entry"), ("sections", "SELECT heading, NULL, body FROM psec"),
                        ("protocol_titles", "SELECT title, NULL, NULL FROM protocol")):
            n = ch = cy = 0
            for row in self.c.execute(q):
                n += 1
                for t in row:
                    if t:
                        ch += len(t)
                        cy += len(cyr.findall(t))
            out[name] = {"rows": n, "chars": ch, "cyrillic": cy}
        return out

    # ── reading
    def query(self, f):
        """Записи по фильтрам: q, project, task, verdict ('—' = не размечено), kind, since, until, limit, offset."""
        where, args = [], []
        if f.get("q"):
            ids = self.search(f["q"], kinds=("L",))
            if not ids:
                return {"rows": [], "total": 0}
            where.append("e.id IN (%s)" % ",".join(str(int(i[2:])) for i in ids))
        for k in ("project", "task", "kind"):
            if f.get(k):
                where.append("e.%s = ?" % k)
                args.append(f[k])
        if f.get("section"):
            where.append("EXISTS (SELECT 1 FROM rec_section_cur s WHERE s.node_id = 'L-' || e.id AND s.section = ?)")
            args.append(f["section"])
        if f.get("verdict"):
            f["verdict"] = verdict_norm(f["verdict"])
            if f["verdict"] == "—":
                where.append("e.verdict IS NULL")
            else:
                where.append("e.verdict = ?")
                args.append(f["verdict"])
        if f.get("since"):
            where.append("e.ts >= ?")
            args.append(f["since"])
        if f.get("until"):
            where.append("substr(e.ts, 1, 10) <= ?")
            args.append(f["until"])
        if f.get("nums"):  # has numbers: «file» — from result files, «text» — from the text only, «none»
            where.append({"есть": "EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id)",
                          "файл": "EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id AND m.from_text = 0)",
                          "текст": "EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id) AND NOT EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id AND m.from_text = 0)",
                          "нет": "NOT EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id)",
                          "пометка": "EXISTS (SELECT 1 FROM metric_gap g WHERE g.entry = e.id) AND NOT EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id)",
                          "без объяснения": "NOT EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id) AND NOT EXISTS (SELECT 1 FROM metric_gap g WHERE g.entry = e.id)"
                          }.get(f["nums"], "1"))
        sql = " FROM entry e" + (" WHERE " + " AND ".join(where) if where else "")
        total = self.c.execute("SELECT count(*)" + sql, args).fetchone()[0]
        rows = self.c.execute("SELECT e.id, e.ts, e.task, e.project, e.kind, e.verdict, e.title, e.usd, e.trades, e.sharpe, e.same_data, e.corrects,"
                              " (SELECT max(c.id) FROM entry c WHERE c.corrects = e.id) AS corrected_by,"
                              " (SELECT count(*) FROM metric_cur m WHERE m.entry = e.id) AS n_metrics,"
                              " (SELECT group_concat(g.reason, ', ') FROM metric_gap g WHERE g.entry = e.id) AS gap,"
                              " (SELECT group_concat(s.section, '|') FROM rec_section_cur s WHERE s.node_id = 'L-' || e.id) AS sections,"
                              " (SELECT t.title FROM tr_cur t WHERE t.node = 'L-' || e.id AND t.lang = 'en') AS title_en" + sql +
                              " ORDER BY " + ENTRY_TS + " DESC, e.id DESC LIMIT ? OFFSET ?",
                              args + [int(f.get("limit") or 50), int(f.get("offset") or 0)]).fetchall()
        rows = [dict(r) for r in rows]
        for r in rows:   # a stale English title is not shown (the original is)
            if r.get("title_en") and not self.tr_fresh("L-%d" % r["id"]):
                r["title_en"] = None
        return {"rows": rows, "total": total}

    def search(self, q, kinds=("L", "PS"), limit=500):
        toks = [t for t in fold(q).split() if t]
        if not toks:
            return []
        long_ = [t for t in toks if len(t) >= 3]
        short = [t for t in toks if len(t) < 3]
        if long_:
            match = " AND ".join('"%s"' % t.replace('"', '""') for t in long_)
            rows = self.c.execute("SELECT node, title, body FROM fts WHERE fts MATCH ? ORDER BY bm25(fts, 0, 4.0, 1.0) LIMIT ?",
                                  (match, limit * 4)).fetchall()
        else:
            rows = self.c.execute("SELECT node, title, body FROM fts").fetchall()
        if long_:   # the English translations (TK-838) are searched as well; a node found in both is listed once
            rows += self.c.execute("SELECT node, title, body FROM fts_tr WHERE fts_tr MATCH ? ORDER BY bm25(fts_tr, 0, 4.0, 1.0) LIMIT ?", (match, limit * 4)).fetchall()
        else:
            rows += self.c.execute("SELECT node, title, body FROM fts_tr").fetchall()
        out = []
        for r in rows:
            if not r[0].startswith(tuple(k + "-" for k in kinds)) or r[0] in out:
                continue
            if all(t in r[1] or t in r[2] for t in short):
                out.append(r[0])
            if len(out) >= limit:
                break
        return out

    def links_of(self, n, tr=True):
        out = [dict(r) for r in self.c.execute("SELECT dst AS node, rel, origin FROM link WHERE src=? ORDER BY rel, dst", (n,))]
        inn = [dict(r) for r in self.c.execute("SELECT src AS node, rel, origin FROM link WHERE dst=? ORDER BY src", (n,))]
        for r in out + inn:
            r["label"] = self.label(r["node"], tr)
        return {"out": out, "in": inn}

    def label(self, n, tr=True):
        k = node_kind(n)
        if k == "entry":
            r = self.c.execute("SELECT title FROM entry WHERE id=?", (int(n[2:]),)).fetchone()
            if r and tr:
                r = (self.tr_fresh(n) or r[0],)
        elif k == "psec":
            r = self.c.execute("SELECT r.short || ' §' || coalesce(p.num, '') || ' ', p.heading FROM psec_cur p JOIN protocol r ON r.id=p.protocol WHERE p.id=?", (int(n[3:]),)).fetchone()
            if r:
                r = (r[0] + ((self.tr_fresh(n) if tr else None) or r[1]),)
        elif k in ("commit", "file"):
            return n.split(":", 1)[1]
        else:
            r = self.c.execute("SELECT title FROM protocol WHERE id=? UNION ALL SELECT title FROM kb_node WHERE id=?", (n, n)).fetchone()
        return r[0][:200] if r else ""

    def get(self, ref, metrics_limit=200, tr=True):
        """tr: attach the English translation (res["tr"], with "stale" = the original changed since) and give the links English labels; `show --orig` passes tr=False."""
        n = self.canon(ref)
        if not n:
            raise ChronError("не найдено: %s" % ref)
        k = node_kind(n)
        res = {"node": n, "kind": k}
        if k == "entry":
            r = self.c.execute("SELECT * FROM entry WHERE id=?", (int(n[2:]),)).fetchone()
            if not r:
                raise ChronError("нет записи %s" % n)
            res["entry"] = dict(r)
            res["corrected_by"] = [x[0] for x in self.c.execute("SELECT id FROM entry WHERE corrects=? ORDER BY id", (r["id"],))]
            res["metrics_total"] = self.c.execute("SELECT count(*) FROM metric_cur WHERE entry=?", (r["id"],)).fetchone()[0]
            res["metrics"] = [dict(x) for x in self.c.execute("SELECT * FROM metric_cur WHERE entry=? ORDER BY id LIMIT ?", (r["id"], metrics_limit))]
            # the mark is not deletable: when an entry gets numbers — «removed: numbers added», it is not counted in the coverage
            res["metric_fixes"] = [dict(x) for x in self.c.execute(
                "SELECT f.metric, f.replaced_by, f.reason, m.src_ptr AS old_ptr, n.src_ptr AS new_ptr FROM metric_fix f"
                " JOIN metric m ON m.id = f.metric JOIN metric n ON n.id = f.replaced_by WHERE m.entry=? ORDER BY f.id", (r["id"],))]
            res["gaps"] = [dict(x, lifted=1 if res["metrics_total"] else 0) for x in self.c.execute("SELECT * FROM metric_gap WHERE entry=? ORDER BY id", (r["id"],))]
            res["sections"] = self.sections_of(n)
            res["tr"] = self._tr_for(n, tr)
        elif k == "psec":
            r = self.c.execute("SELECT p.*, r.short FROM psec_cur p JOIN protocol r ON r.id=p.protocol WHERE p.id=?", (int(n[3:]),)).fetchone()
            if not r:
                raise ChronError("нет раздела %s" % n)
            res["psec"] = dict(r)
            res["amended_by"] = [x[0] for x in self.c.execute("SELECT id FROM psec WHERE amends=? ORDER BY id", (r["id"],))]
            res["flags"] = [dict(x) for x in self.c.execute("SELECT * FROM psec_flag WHERE psec=? ORDER BY id", (r["id"],))]
            res["nums"] = [dict(x) for x in self.c.execute("SELECT * FROM psec_num WHERE psec=? ORDER BY id", (r["id"],))]
            res["sections"] = self.sections_of(n)
            res["tr"] = self._tr_for(n, tr)
        else:
            p = self.c.execute("SELECT * FROM protocol WHERE id=?", (n,)).fetchone()
            if p:
                res["protocol"] = dict(p)
                res["sections"] = [dict(x) for x in self.c.execute(
                    "SELECT id, ord, level, num, heading, kind, prereg, prereg_at, locked, amends, length(body) AS bytes FROM psec_cur WHERE protocol=? ORDER BY ord, id", (n,))]
            kbn = self.c.execute("SELECT * FROM kb_node WHERE id=?", (n,)).fetchone()
            if kbn:
                res["kb"] = dict(kbn)
            res["protocols"] = [dict(x) for x in self.c.execute("SELECT id, title FROM protocol WHERE short=? ORDER BY id", (n,))]
            res["entries"] = [dict(x) for x in self.c.execute(
                "SELECT id, ts, task, project, kind, verdict, title FROM entry WHERE task=? OR project=? ORDER BY coalesce(ts,'') DESC, id DESC",
                (n, n.replace("P-", "П-", 1) if n.startswith("P-") else n))]
        res["links"] = self.links_of(n, tr)
        return res

    def _tr_for(self, n, on):
        if not on:
            return None
        t = self.tr_row(n)
        if not t:
            return None
        t["stale"] = 1 if tr_sha(self.tr_orig(n)) != t["orig_sha"] else 0
        return t

    def protocol_has_drop_basis(self, pid):
        """В-350: the protocol has a PRE-REGISTERED section that is a «Drop basis» section (`drop_basis_in`; «Drop basis: none» counts): a draft one is still editable."""
        pr = self.c.execute("SELECT id FROM protocol WHERE id=? OR short=? ORDER BY id<>? LIMIT 1", (pid,) * 3).fetchone()
        return bool(pr) and any(drop_basis_in(h, b) for h, b in self.c.execute("SELECT heading, body FROM psec_cur WHERE protocol=? AND prereg=1", (pr[0],)))

    def psec_lacks_drop_basis(self, node):
        """В-350: the section (`psec lock`, `psec flag --prereg 1`) would become pre-registered in a protocol that has no «Drop basis» section (its own text counts)."""
        d = self.canon(node)
        if not d or node_kind(d) != "psec" or not self.exists(d):
            raise ChronError("не раздел: %s" % node)
        r = self.c.execute("SELECT protocol, heading, body FROM psec_cur WHERE id=?", (int(d[3:]),)).fetchone()
        return not drop_basis_in(r[1], r[2]) and not self.protocol_has_drop_basis(r[0])

    def drop_basis_report(self, cutoff=DROP_BASIS_FROM):
        """В-350: pre-registered sections of protocols with no «Drop basis» section -> (new, old). new = [(PS-N, protocol)] registered from `cutoff` on (an error of `check`);
        old = [PS-N …] registered before (a warning count). Registered = the row's creation when it was written as «before the run» (a later `lock` stamps `prereg_at`), else the first flag that made it so."""
        have = {}
        new, old = [], []
        for r in self.c.execute("SELECT b.id, b.protocol, b.prereg AS b_prereg, b.prereg_at AS b_at, b.created, "
                                "(SELECT min(f.created) FROM psec_flag f WHERE f.psec=b.id AND f.prereg=1) AS flagged "
                                "FROM psec b JOIN psec_cur c ON c.id=b.id WHERE c.prereg=1 ORDER BY b.id").fetchall():
            if r["protocol"] not in have:
                have[r["protocol"]] = self.protocol_has_drop_basis(r["protocol"])
            if have[r["protocol"]]:
                continue
            reg = max(r["created"], r["b_at"] or r["created"]) if r["b_prereg"] else (r["flagged"] or r["created"])
            (new if reg >= cutoff else old).append(("PS-%d" % r["id"], r["protocol"]))
        return new, [n for n, _ in old]

    def protocol_text(self, pid, tr=True):
        p = self.c.execute("SELECT * FROM protocol WHERE id=? OR short=? ORDER BY id<>(SELECT value FROM meta WHERE key='main:'||?) LIMIT 1", (pid, pid, pid)).fetchone()
        if not p:
            raise ChronError("нет протокола %s" % pid)
        pre = ""
        ver = self.c.execute("SELECT ver FROM doc WHERE path=? ORDER BY ver DESC LIMIT 1", (p["path"],)).fetchone() if p["path"] else None
        if ver:
            first = self.c.execute("SELECT node, text FROM chunk WHERE ver=? ORDER BY ord LIMIT 1", (ver[0],)).fetchone()
            if first and first["node"] is None:
                pre = first["text"]
        secs = self.c.execute("SELECT id, heading, body, amends, locked FROM psec WHERE protocol=? ORDER BY ord, id", (p["id"],)).fetchall()
        trs = {r["node"]: r for r in self.c.execute("SELECT node, title, body, orig_sha FROM tr_cur WHERE lang='en' AND node LIKE 'PS-%'")} if tr else {}
        parts, done = [], 0
        for s in secs:
            t = trs.get("PS-%d" % s["id"])
            if t and t["orig_sha"] == tr_sha({"title": s["heading"], "hypothesis": None, "body": s["body"]}):
                b = "<!-- translated from the original: PS-%d%s (`protocol show --orig` gives the Russian text) -->\n" % (s["id"], BINDING_NOTE if s["locked"] else "") + t["body"]
                done += 1
            else:
                b = s["body"]
            parts.append(b if b.endswith("\n") else b + "\n")
        return {"id": p["id"], "title": p["title"], "translated_sections": done, "text": pre + "".join(parts)}

    def protocols(self):
        return [dict(r) for r in self.c.execute(
            "SELECT r.id, r.short, r.title, r.path, count(p.id) AS sections, sum(p.prereg) AS prereg, max(p.created) AS last"
            " FROM protocol r LEFT JOIN psec_cur p ON p.protocol=r.id GROUP BY r.id ORDER BY r.short, r.id")]

    def links_all(self):
        return [list(r) for r in self.c.execute("SELECT src, dst, rel FROM link")]

    def stats(self):
        q = lambda s: self.c.execute(s).fetchone()[0]
        return {"entries": q("SELECT count(*) FROM entry"), "entries_imported": q("SELECT count(*) FROM entry WHERE src IS NOT NULL"),
                "protocols": q("SELECT count(*) FROM protocol"), "sections": q("SELECT count(*) FROM psec"),
                "sections_prereg": q("SELECT count(*) FROM psec_cur WHERE prereg=1"), "flag_fixes": q("SELECT count(*) FROM psec_flag"), "num_fixes": q("SELECT count(*) FROM psec_num"),
                "metrics": q("SELECT count(*) FROM metric_cur WHERE ckey IS NULL"), "cells": q("SELECT count(*) FROM metric_cur WHERE ckey IS NOT NULL"), "entries_with_metrics": q("SELECT count(DISTINCT entry) FROM metric_cur"), "links": q("SELECT count(*) FROM link"),
                "kb_nodes": q("SELECT count(*) FROM kb_node"), "docs": q("SELECT count(DISTINCT path) FROM doc"), "hypotheses": q("SELECT count(*) FROM hyp"),
                "db_bytes": q("SELECT page_count * page_size FROM pragma_page_count(), pragma_page_size()")}

    def fields_report(self):
        """Перенесённые записи: сколько полей заполнено и почему пусто (причина из parsed) — с номерами записей."""
        filled = {f: self.c.execute("SELECT count(*) FROM entry WHERE src IS NOT NULL AND %s IS NOT NULL" % f).fetchone()[0]
                  for f in ("verdict", "usd", "trades", "sharpe", "same_data", "project", "task")}
        why = {}
        for i, p in self.c.execute("SELECT id, parsed FROM entry WHERE parsed IS NOT NULL ORDER BY id"):
            for f, w in json.loads(p).items():
                if w.startswith("—"):
                    r = re.sub(r"\s*\(.*$|\s+\d+$|:\s.*$", "", w[3:].strip())
                    why.setdefault(f, {}).setdefault(r, []).append(i)
        return {"total": self.c.execute("SELECT count(*) FROM entry WHERE src IS NOT NULL").fetchone()[0], "filled": filled, "why": why}

    METRIC_SORT = {"usd": "m.usd", "sharpe": "m.sharpe", "trades": "m.trades", "mean": "m.mean_usd", "date": ENTRY_TS, "entry": "m.entry"}

    def metrics_query(self, f):
        """Числа по фильтрам: entry, project, side, uni, win, cell (подстрока), verdict ('—' = пусто), same_data, text (0/1),
        min_trades, src (подстрока); sort: usd | sharpe | trades | mean | date | entry, «-» в начале — по убыванию; limit, offset."""
        where, args = [], []
        if f.get("entry"):
            where.append("m.entry = ?")
            args.append(int(str(f["entry"]).lstrip("LЛ-")))
        for k, col in (("project", "e.project"), ("side", "m.side"), ("uni", "m.uni"), ("win", "m.win")):
            if f.get(k):
                if f[k] == "—":
                    where.append("%s IS NULL" % col)
                else:
                    where.append("%s = ?" % col)
                    args.append(f[k].replace("P-", "П-", 1) if k == "project" else f[k])
        if f.get("verdict"):
            f["verdict"] = verdict_norm(f["verdict"])
            where.append("m.verdict IS NULL" if f["verdict"] == "—" else "m.verdict = ?")
            args += [] if f["verdict"] == "—" else [f["verdict"]]
        for k, col in (("same_data", "m.same_data"), ("text", "m.from_text")):
            if f.get(k) not in (None, ""):
                where.append("%s = ?" % col if str(f[k]) in ("0", "1") else "%s IS NULL" % col)
                args += [int(f[k])] if str(f[k]) in ("0", "1") else []
        for k, col in (("cell", "m.cell"), ("src", "m.src")):
            if f.get(k):
                where.append("instr(lower(%s), ?) > 0" % col)
                args.append(f[k].lower())
        if f.get("min_trades") not in (None, ""):
            where.append("m.trades >= ?")
            args.append(int(f["min_trades"]))
        if f.get("has_usd"):
            where.append("m.usd IS NOT NULL")
        if f.get("cells") in (1, "1", True):  # store cells (TK-674) — only on request or per entry, not in the general list (there are thousands of them)
            where.append("m.ckey IS NOT NULL")
        elif not f.get("entry"):
            where.append("m.ckey IS NULL")
        sql = " FROM metric_cur m JOIN entry e ON e.id = m.entry" + (" WHERE " + " AND ".join(where) if where else "")
        total = self.c.execute("SELECT count(*)" + sql, args).fetchone()[0]
        srt = f.get("sort") or "-date"
        col = self.METRIC_SORT.get(srt.lstrip("-"))
        if not col:
            raise ChronError("сортировка «%s» — только %s" % (srt, ", ".join(self.METRIC_SORT)))
        order = "%s IS NULL, %s %s, m.id" % (col, col, "DESC" if srt.startswith("-") else "ASC")
        rows = self.c.execute("SELECT m.*, e.project, e.task, e.ts, e.title, e.kind" + sql + " ORDER BY " + order + " LIMIT ? OFFSET ?",
                              args + [int(f.get("limit") or 100), int(f.get("offset") or 0)]).fetchall()
        return {"rows": [dict(r) for r in rows], "total": total}

    def metrics_coverage(self):
        """По проектам: записей, с числами (из файла / только из текста), строк, и сколько строк с каждым полем."""
        out = []
        for r in self.c.execute(
                "SELECT coalesce(e.project, '—') AS project, count(*) AS entries,"
                " sum(EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id)) AS with_metrics,"
                " sum(EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id AND m.from_text = 0)) AS from_files,"
                " sum(EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id) AND NOT EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id AND m.from_text = 0)) AS text_only,"
                " sum(e.kind IN ('verdict', 'result', 'experiment')) AS outcome,"
                " sum(e.kind IN ('verdict', 'result', 'experiment') AND EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id)) AS outcome_with,"
                " sum(e.kind IN ('verdict', 'result', 'experiment') AND NOT EXISTS (SELECT 1 FROM metric_cur m WHERE m.entry = e.id)"
                "     AND EXISTS (SELECT 1 FROM metric_gap g WHERE g.entry = e.id)) AS outcome_gap"
                " FROM entry e GROUP BY 1 ORDER BY entries DESC"):
            d = dict(r)
            d.update(dict(self.c.execute(
                "SELECT count(*) AS rows, count(m.side) AS side, count(m.uni) AS uni, count(m.win) AS win, count(m.usd) AS usd,"
                " count(m.mean_usd) AS mean_usd, count(m.sharpe) AS sharpe, count(m.verdict) AS verdict, count(m.same_data) AS same_data,"
                " sum(m.from_text) AS from_text FROM metric_cur m JOIN entry e ON e.id = m.entry WHERE m.ckey IS NULL AND coalesce(e.project, '—') = ?", (d["project"],)).fetchone()))
            out.append(d)
        return out

    def entries_for_metrics(self):
        """Записи для metrics-import: поля, текст, файлы из ссылок."""
        out = []
        for r in self.c.execute("SELECT id, project, task, kind, title, body, usd, trades, sharpe, same_data, verdict, src, parsed FROM entry ORDER BY id"):
            d = dict(r)
            d["links"] = [x[0][5:] for x in self.c.execute("SELECT dst FROM link WHERE src=? AND dst LIKE 'file:%'", ("L-%d" % r["id"],))]
            out.append(d)
        return out

    def metrics_sources(self):
        return [list(r) for r in self.c.execute("SELECT DISTINCT src, src_commit FROM metric WHERE ckey IS NULL UNION SELECT DISTINCT src, NULL FROM metric_gap WHERE src IS NOT NULL")]

    def optimize(self, dry_run=False):
        """Индексы под запросы check / cells / поиска (MAINT_INDEXES) + удаление заменённого metric_cell. Идемпотентно; запись на время сборки одного индекса ждёт
        (на 4,7 ГБ — 40–70 с на индекс при 25 % CPU), поэтому — в тихое окно. → {шаги: [(имя, действие, с)], МБ до, МБ после}."""
        size = lambda: self.c.execute("PRAGMA page_count").fetchone()[0] * self.c.execute("PRAGMA page_size").fetchone()[0] / 1e6
        before = size()
        steps = maint_apply(self.c, dry_run)
        return {"steps": [list(s) for s in steps], "mb_before": round(before, 1), "mb_after": round(size(), 1)}

    def integrity_issues(self, full=False):
        """Целостность страниц и индексов. По умолчанию — по таблицам без `metric` (1,5 с; таблица клеток — 218 из 220 с `integrity_check` всей БД);
        `full` и SQLite < 3.33 — вся БД. Полная проверка каждую неделю — в полной копии (`backup`)."""
        if full or sqlite3.sqlite_version_info < (3, 33, 0):
            names = [None]
        else:
            names = [r[0] for r in self.c.execute("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name <> 'metric' ORDER BY name")]
        out = []
        for n in names:
            res = self.c.execute("PRAGMA integrity_check" + ("" if n is None else '("%s")' % n.replace('"', '""'))).fetchone()[0]
            if res != "ok":
                out.append("integrity_check%s: %s" % ("" if n is None else " " + n, res))
        return out

    def check_db(self, full=False):
        """Внутренняя целостность: битые ссылки (кроме commit/file — их проверяет клиент по git), триггеры, FTS, снимки md."""
        issues = self.integrity_issues(full)
        trig = {r[0] for r in self.c.execute("SELECT name FROM sqlite_master WHERE type='trigger'")}
        for t in ("entry_immutable", "entry_nodelete", "psec_locked", "psec_nodelete", "link_nodelete", "link_noupdate",
                  "psec_flag_noupdate", "psec_flag_nodelete", "metric_noupdate", "metric_nodelete", "psec_num_noupdate", "psec_num_nodelete",
                  "metric_gap_noupdate", "metric_gap_nodelete", "metric_fix_noupdate", "metric_fix_nodelete",
                  "file_move_noupdate", "file_move_nodelete", "tr_noupdate", "tr_nodelete", "hyp_nodelete", "hyp_log_noupdate", "hyp_log_nodelete", *("%s_%s" % (t, w) for t in ("fmap_run", "fmap", "fmap_concl", "fmap_month") for w in ("noupdate", "nodelete")), *("%s_%s" % (t, w) for t in INFL_TABLES + INFLV_TABLES for w in ("noupdate", "nodelete"))):
            if t not in trig:
                issues.append("нет триггера %s" % t)
        for src, dst, rel in self.c.execute("SELECT src, dst, rel FROM link").fetchall():
            for n in (src, dst):
                if self.exists(n) is False:
                    issues.append("битая ссылка: %s → %s (%s): нет %s" % (src, dst, rel, n))
        n_nodes = self.c.execute("SELECT (SELECT count(*) FROM entry) + (SELECT count(*) FROM psec)").fetchone()[0]
        n_fts = self.c.execute("SELECT count(*) FROM fts").fetchone()[0]
        if n_nodes != n_fts:
            issues.append("FTS: строк %d, узлов %d" % (n_fts, n_nodes))
        n_tr = 0
        for r in self.c.execute("SELECT node, lang, orig_sha FROM tr_cur").fetchall():   # TK-838: a translation points to an existing node; its sha is the sha of the current original
            n_tr += 1
            o = self.tr_orig(r["node"])
            if not o:
                issues.append("translation %s/%s: no such node" % (r["node"], r["lang"]))
            elif tr_sha(o) != r["orig_sha"]:
                issues.append("translation %s/%s: the original changed since the translation was made" % (r["node"], r["lang"]))
        n_ftr = self.c.execute("SELECT count(*) FROM fts_tr").fetchone()[0]
        if n_ftr != n_tr:
            issues.append("FTS of translations: rows %d, translations %d" % (n_ftr, n_tr))
        for r in self.c.execute("SELECT f.metric FROM metric_fix f JOIN metric m ON m.id = f.metric JOIN metric n ON n.id = f.replaced_by"
                                " WHERE m.entry <> n.entry OR f.replaced_by IN (SELECT metric FROM metric_fix)"):
            issues.append("замена числа #%d — другая запись или замена заменённой" % r[0])
        for r in self.c.execute("SELECT id, entry FROM metric WHERE entry NOT IN (SELECT id FROM entry)"):
            issues.append("число #%d — нет записи L-%d" % (r[0], r[1]))
        # TK-1007 moved results from docs/ to kb/task/, so kb/task/ is a source of numbers too
        n_m = self.c.execute("SELECT count(*) FROM metric WHERE ckey IS NULL AND from_text = 0 AND src NOT LIKE 'docs/%' AND src NOT LIKE 'kb/task/%'").fetchone()[0]
        if n_m:
            issues.append("чисел из файла вне docs/: %d" % n_m)
        n_c = self.c.execute("SELECT count(*) FROM metric WHERE (ckey IS NULL) <> (bin IS NULL) OR (ckey IS NOT NULL AND (side IS NULL OR uni IS NULL OR win IS NULL))").fetchone()[0]
        if n_c:
            issues.append("клеток без стороны / вселенной / окна / бинарника: %d" % n_c)
        for r in self.c.execute("SELECT id FROM entry WHERE corrects IS NOT NULL AND corrects NOT IN (SELECT id FROM entry)"):
            issues.append("L-%d исправляет несуществующую запись" % r[0])
        issues += self.hyp_issues()   # TK-970: the hypothesis bank
        issues += self.vessel_issues()   # TK-1066: a new П-42 row without a vessel
        issues += self.fmap_issues()  # TK-974: the feature map
        for r in self.c.execute("SELECT path, max(ver) AS ver, sha256 FROM doc GROUP BY path"):
            got = sha(self.reconstruct(r["path"], r["ver"]))
            if got != self.c.execute("SELECT sha256 FROM doc WHERE ver=?", (r["ver"],)).fetchone()[0]:
                issues.append("снимок %s не восстанавливается байт в байт" % r["path"])
        return issues


    # ── the hypothesis bank (TK-970, schema v14)
    def hyp_resolve(self, ref):
        """H-NNN or an old id (alias: Г-01, G16-A001, g017:H-001, Fable:A1 …) → H-NNN; unknown → ChronError."""
        ref = unicodedata.normalize("NFC", (ref or "").strip())
        if re.match(r"^H-\d+$", ref) and self.c.execute("SELECT 1 FROM hyp WHERE id=?", (ref,)).fetchone():
            return ref
        r = self.c.execute("SELECT hyp FROM hyp_alias WHERE alias=?", (ref,)).fetchone()
        if r:
            return r[0]
        raise ChronError("hyp: no hypothesis %s (neither H-NNN nor an alias)" % ref)

    @staticmethod
    def hyp_norm(f):
        """Field values → stored form: status (English synonyms of the Russian ones accepted), refs of verdict space separated; unknown field → error."""
        out = {}
        for k, v in f.items():
            if k not in HYP_FIELDS:
                raise ChronError("hyp: unknown field %s (fields: %s)" % (k, ", ".join(HYP_FIELDS)))
            v = None if v is None else unicodedata.normalize("NFC", str(v)).strip()
            if k == "status":
                v = HYP_STATUS_EN.get(v, v)
                if v not in HYP_STATUSES:
                    raise ChronError("hyp: status «%s» — only %s" % (v, " · ".join(HYP_STATUSES)))
            if k == "title" and not v:
                raise ChronError("hyp: an empty title")
            if k == "title" and "\n" in v:
                raise ChronError("hyp: the title is one line")
            if k == "verdict" and v:
                v = " ".join(canon_ref(x) for x in re.split(r"[\s,;]+", v) if x)
            if k == "vessel":
                v = vessel_norm(v)
            if k == "task" and v:
                ts = [x.upper() for x in re.split(r"[\s,;]+", v) if x]
                if not all(re.fullmatch(r"TK-\d+", x) for x in ts):
                    raise ChronError("hyp: task «%s» — TK-NNN (several: space separated)" % v)
                v = " ".join(ts)
            out[k] = v if v != "" else None
        return out

    def _hyp_refs_ok(self, verdict):
        bad = [x for x in (verdict or "").split() if node_kind(x) in ("entry", "psec") and not self.exists(x)]
        if bad:
            raise ChronError("hyp: verdict refers to missing %s" % ", ".join(bad))

    def _hyp_log(self, hid, field, old, new, author, ts):
        self.c.execute("INSERT INTO hyp_log(hyp, field, old, new, author, created) VALUES (?,?,?,?,?,?)", (hid, field, old, new, author, ts))

    def _hyp_aliases(self, hid, aliases, author, ts):
        for a in aliases or []:
            a = unicodedata.normalize("NFC", a.strip())
            if not a:
                continue
            if re.match(r"^H-\d+$", a):
                raise ChronError("hyp: alias %s looks like a bank id; prefix old H ids (g017:H-001, plan1205:H1)" % a)
            cur = self.c.execute("SELECT hyp FROM hyp_alias WHERE alias=?", (a,)).fetchone()
            if cur and cur[0] == hid:
                continue
            if cur:
                raise ChronError("hyp: alias %s already belongs to %s (move it: hyp set %s --move-alias %s)" % (a, cur[0], hid, a))
            self.c.execute("INSERT INTO hyp_alias VALUES (?,?)", (a, hid))
            self._hyp_log(hid, "alias", None, a, author, ts)

    def _hyp_next(self):
        r = self.c.execute("SELECT max(CAST(substr(id, 3) AS INTEGER)) FROM hyp").fetchone()[0]
        return "H-%03d" % ((r or 0) + 1)

    def hyp_add(self, f, aliases=None, author=None):
        """New hypothesis → H-NNN. f: fields of HYP_FIELDS (title is required, status — default new). One transaction; a broken alias / ref writes nothing."""
        res = self.hyp_import([dict(f, aliases=aliases or [])], author)
        if not res["new"]:
            raise ChronError("hyp add: an alias is already in the bank — %s (change it: hyp set %s …)" % (res["ids"][0], res["ids"][0]))
        return res["ids"][0]

    def hyp_import(self, rows, author=None, dry_run=False):
        """Rows {fields…, aliases: [...]} → the bank, one transaction. A row whose alias is already in the bank is not written again (same).
        → {new, same, ids}: ids — the H-NNN of each row in order (the existing one for «same»)."""
        ts = now()
        new, same, ids = 0, 0, []
        self.c.execute("BEGIN IMMEDIATE")
        try:
            for r in rows:
                r = dict(r)
                aliases = [unicodedata.normalize("NFC", a.strip()) for a in (r.pop("aliases", None) or []) if a and a.strip()]
                had = {x[0] for a in aliases for x in self.c.execute("SELECT hyp FROM hyp_alias WHERE alias=?", (a,))}
                if len(had) > 1:
                    raise ChronError("hyp: aliases %s belong to different rows %s" % (", ".join(aliases), ", ".join(sorted(had))))
                if had:
                    ids.append(had.pop())
                    same += 1
                    continue
                f = self.hyp_norm({k: v for k, v in r.items() if v is not None})
                f.setdefault("status", "new")
                if not f.get("title"):
                    raise ChronError("hyp: a row without a title (%s)" % ", ".join(aliases))
                self._hyp_refs_ok(f.get("verdict"))
                hid = self._hyp_next()
                cols = list(f)
                self.c.execute("INSERT INTO hyp(id, %s, author, created, updated) VALUES (?, %s, ?, ?, ?)" % (", ".join(cols), ", ".join("?" * len(cols))),
                               [hid] + [f[k] for k in cols] + [author, ts, ts])
                self._hyp_log(hid, "created", None, f["title"], author, ts)
                self._hyp_aliases(hid, aliases, author, ts)
                ids.append(hid)
                new += 1
            self.c.execute("ROLLBACK" if dry_run else "COMMIT")
        except BaseException:
            self.c.execute("ROLLBACK")
            raise
        return {"new": new, "same": same, "ids": ids}

    def hyp_set(self, ref, f=None, add_aliases=None, move_aliases=None, author=None):
        """Change fields of one row (ref: H-NNN or an alias); every changed field is a hyp_log row. → {id, changed: [field…]}."""
        return self.hyp_set_many([{"ref": ref, "fields": f or {}, "add_aliases": add_aliases or [], "move_aliases": move_aliases or []}], author)[0]

    def hyp_set_many(self, items, author=None, dry_run=False):
        """[{ref, fields, add_aliases, move_aliases}] in one transaction (a broken row writes nothing) — e.g. the Fable re-validation column from a TSV."""
        ts = now()
        out = []
        self.c.execute("BEGIN IMMEDIATE")
        try:
            for it in items:
                hid = self.hyp_resolve(it["ref"])
                f = self.hyp_norm(it.get("fields") or {})
                self._hyp_refs_ok(f.get("verdict"))
                cur = dict(self.c.execute("SELECT * FROM hyp WHERE id=?", (hid,)).fetchone())
                changed = [k for k, v in f.items() if cur.get(k) != v]
                if "title" in changed and not f["title"]:
                    raise ChronError("hyp: an empty title")
                for k in changed:
                    self.c.execute("UPDATE hyp SET %s=?, updated=? WHERE id=?" % k, (f[k], ts, hid))
                    self._hyp_log(hid, k, cur.get(k), f[k], author, ts)
                for a in it.get("move_aliases") or []:
                    a = unicodedata.normalize("NFC", a.strip())
                    old = self.c.execute("SELECT hyp FROM hyp_alias WHERE alias=?", (a,)).fetchone()
                    if not old:
                        raise ChronError("hyp: no alias %s to move" % a)
                    if old[0] != hid:
                        self.c.execute("UPDATE hyp_alias SET hyp=? WHERE alias=?", (hid, a))
                        self._hyp_log(old[0], "alias", a, None, author, ts)
                        self._hyp_log(hid, "alias", None, a, author, ts)
                        changed.append("alias " + a)
                n0 = self.c.execute("SELECT count(*) FROM hyp_alias WHERE hyp=?", (hid,)).fetchone()[0]
                self._hyp_aliases(hid, it.get("add_aliases"), author, ts)
                if self.c.execute("SELECT count(*) FROM hyp_alias WHERE hyp=?", (hid,)).fetchone()[0] != n0:
                    changed.append("alias")
                if changed:
                    self.c.execute("UPDATE hyp SET updated=? WHERE id=?", (ts, hid))
                out.append({"id": hid, "changed": changed})
            self.c.execute("ROLLBACK" if dry_run else "COMMIT")
        except BaseException:
            self.c.execute("ROLLBACK")
            raise
        return out

    def _hyp_rows(self, where="", args=()):
        rows = [dict(r) for r in self.c.execute("SELECT h.*, (SELECT group_concat(alias, ' · ') FROM (SELECT alias FROM hyp_alias a WHERE a.hyp = h.id ORDER BY (SELECT max(l.id) FROM hyp_log l WHERE l.hyp = a.hyp AND l.field = 'alias' AND l.new = a.alias), alias)) AS aliases"
                                                " FROM hyp h %s ORDER BY CAST(substr(h.id, 3) AS INTEGER)" % where, args)]
        return rows

    def hyp_list(self, f=None):
        """Rows by filters: status, class, era, found_by (exact; «—» = empty), q (substring of title / notes / next step / aliases, case-insensitive)."""
        f = f or {}
        where, args = [], []
        for k in ("status", "class", "era", "found_by"):
            v = f.get(k)
            if v:
                if k == "status":
                    v = HYP_STATUS_EN.get(v, v)
                if v == "—":
                    where.append("coalesce(h.%s, '') = ''" % k)
                else:
                    where.append("h.%s = ?" % k)
                    args.append(v)
        rows = self._hyp_rows("WHERE " + " AND ".join(where) if where else "", args)
        if f.get("vessel"):
            rows = [r for r in rows if vessel_has(r.get("vessel"), vessel_norm(f["vessel"]))]
        q = fold(f.get("q") or "")
        if q:
            rows = [r for r in rows if q in fold(" ".join(str(r.get(k) or "") for k in ("id", "title", "notes", "next_step", "aliases", "verdict", "fable_reval", "source")))]
        return rows

    def hyp_get(self, ref):
        hid = self.hyp_resolve(ref)
        r = self._hyp_rows("WHERE h.id = ?", (hid,))[0]
        r["log"] = [dict(x) for x in self.c.execute("SELECT field, old, new, author, created FROM hyp_log WHERE hyp=? ORDER BY id", (hid,))]
        return r

    def hyp_facets(self):
        q = lambda col: [x[0] for x in self.c.execute("SELECT %s FROM hyp WHERE coalesce(%s, '') <> '' GROUP BY %s ORDER BY count(*) DESC, %s" % (col, col, col, col))]
        counts = {r[0]: r[1] for r in self.c.execute("SELECT status, count(*) FROM hyp GROUP BY status")}
        return {"status": [s for s in HYP_STATUSES], "class": q("class"), "era": q("era"), "found_by": q("found_by"), "counts": counts,
                "total": sum(counts.values())}

    def vessel_issues(self):
        """TK-1066: a verdict entry of П-42 (written by `add`, not imported from a source file) or a hypothesis row of П-42 (era «P-42» or empty) made after the migration boundary has no vessel → error; older rows are never an error."""
        out = []
        m = dict(self.c.execute("SELECT key, value FROM meta WHERE key IN ('vessel_after_entry', 'vessel_after_hyp')").fetchall())
        ae, ah = int(m.get("vessel_after_entry") or 0), int(m.get("vessel_after_hyp") or 0)
        for r in self.c.execute("SELECT id FROM entry WHERE id > ? AND kind = 'verdict' AND project IN ('П-42', 'P-42') AND src IS NULL AND coalesce(vessel, '') = '' ORDER BY id", (ae,)):
            out.append("L-%d: a П-42 verdict entry without a vessel (add --vessel: %s)" % (r[0], " | ".join(VESSELS)))
        for r in self.c.execute("SELECT id, era, vessel FROM hyp WHERE CAST(substr(id, 3) AS INTEGER) > ? ORDER BY id", (ah,)):
            if not r["vessel"] and (r["era"] or "P-42") == "P-42":
                out.append("%s: a П-42 hypothesis without a vessel (hyp set %s --vessel %s)" % (r["id"], r["id"], " | ".join(VESSELS)))
        for t, q in (("entry", "SELECT 'L-' || id, vessel FROM entry WHERE vessel IS NOT NULL"), ("hyp", "SELECT id, vessel FROM hyp WHERE vessel IS NOT NULL")):
            for nid, v in self.c.execute(q).fetchall():
                try:
                    if vessel_norm(v) != v:
                        out.append("%s: vessel «%s» is not in the stored form" % (nid, v))
                except ChronError as ex:
                    out.append("%s: %s" % (nid, ex))
        return out

    KNOWN_GROUPS = ("работает", "кандидат", "не ясно", "dropped", "не работает")

    def _known_rows(self):
        """TK-1082: every hyp row with two derived dates: made = hyp.src_date (the date in the source; hyp.created is the import day, 09.12 for the old rows),
        last_verdict = the newest ts (date) of the L-N entries named in hyp.verdict (TK-only / PS-only verdicts have no date → None)."""
        ts = {i: t for i, t in self.c.execute("SELECT id, ts FROM entry WHERE ts IS NOT NULL")}
        rows = self._hyp_rows()
        for r in rows:
            d = [ts[int(n)][:10] for n in re.findall(r"\bL-(\d+)\b", r.get("verdict") or "") if int(n) in ts]
            r["made"] = r.get("src_date") or None
            r["last_verdict"] = max(d) if d else None
            v = r.get("verdict") or ""
            # why last_verdict is empty: the three states the printer must tell apart (TK-1082 v2)
            r["last_verdict_note"] = None if d else ("no verdict" if not v.strip() else "verdict without L-N" if not re.search(r"\bL-\d+\b", v) else "L-N without a date")
        return rows

    def known(self, vessel):
        """TK-1066: what the bank holds on one vessel (VESSELS value): rows by status group (all statuses, dropped and «не работает» included), the entries
        tagged with it, and the count of rows without a vessel. → {vessel, groups: {status: [row]}, entries: [...], unassigned, total}.
        TK-1082: a row also carries era, class (the stored fields), made, last_verdict (`_known_rows`)."""
        v = vessel_norm(vessel)
        if not v or "," in v:
            raise ChronError("known: one vessel of %s" % " · ".join(VESSELS))
        rows = self._known_rows()
        groups = {}
        for r in rows:
            if vessel_has(r.get("vessel"), v):
                groups.setdefault(r["status"], []).append(r)
        ents = [dict(x) for x in self.c.execute("SELECT id, ts, task, verdict, title, vessel FROM entry WHERE vessel IS NOT NULL ORDER BY id")]
        ents = [x for x in ents if vessel_has(x["vessel"], v)]
        return {"vessel": v, "groups": groups, "entries": ents, "total": len(rows), "unassigned": sum(1 for r in rows if not r.get("vessel"))}

    def known_unassigned(self):
        """TK-1082: the hypothesis rows with no vessel (any status, by id). → {rows: [row], total}."""
        rows = self._known_rows()
        return {"rows": [r for r in rows if not r.get("vessel")], "total": len(rows)}

    def schema_info(self):
        m = dict(self.c.execute("SELECT key, value FROM meta WHERE key IN ('vessel_after_entry', 'vessel_after_hyp')").fetchall())
        return {"version": self.c.execute("PRAGMA user_version").fetchone()[0],
                "entry": [x[1] for x in self.c.execute("PRAGMA table_info(entry)")], "hyp": [x[1] for x in self.c.execute("PRAGMA table_info(hyp)")], "meta": m}

    def hyp_issues(self):
        """check: verdict refs to entries / sections exist, aliases point to rows, statuses known, triggers present."""
        out = []
        for r in self.c.execute("SELECT id, verdict FROM hyp WHERE coalesce(verdict, '') <> ''").fetchall():
            for x in r["verdict"].split():
                if node_kind(x) in ("entry", "psec") and not self.exists(x):
                    out.append("hypothesis %s: verdict refers to missing %s" % (r["id"], x))
        for r in self.c.execute("SELECT alias, hyp FROM hyp_alias WHERE hyp NOT IN (SELECT id FROM hyp)"):
            out.append("hypothesis alias %s → missing %s" % (r[0], r[1]))
        for r in self.c.execute("SELECT id, status FROM hyp WHERE status NOT IN (%s)" % ",".join("?" * len(HYP_STATUSES)), HYP_STATUSES):
            out.append("hypothesis %s: unknown status %s" % (r[0], r[1]))
        return out

    # ── the feature map (TK-974, schema v15)
    def fmap_import(self, payload, author=None, dry_run=False):
        """payload {note, src, rows: [{hyp, item, claim, cell, …, y25_…, y26_…}], concl: [{kind, text, refs}]} → a new run (one transaction). → {run, rows, concl}"""
        rows, concl = payload.get("rows") or [], payload.get("concl") or []
        if not rows:
            raise ChronError("map import: no rows")
        ts = now()
        self.c.execute("BEGIN IMMEDIATE")
        try:
            run = self.c.execute("INSERT INTO fmap_run(note, src, author, created) VALUES (?,?,?,?)", (payload.get("note"), payload.get("src"), author, ts)).lastrowid
            for i, r in enumerate(rows, 1):
                r = dict(r, ord=r.get("ord") or i)
                bad = [k for k in r if k not in FMAP_COLS and k != "months"]
                if bad:
                    raise ChronError("map import: unknown fields %s" % ", ".join(sorted(bad)))
                if r.get("claim") not in FMAP_CLAIMS:
                    raise ChronError("map import: %s claim «%s» — only %s" % (r.get("hyp"), r.get("claim"), " · ".join(FMAP_CLAIMS)))
                if r.get("cell") not in FMAP_CELLS:
                    raise ChronError("map import: %s cell «%s» — only %s" % (r.get("hyp"), r.get("cell"), " · ".join(FMAP_CELLS)))
                r["hyp"] = self.hyp_resolve(r.get("hyp"))
                months = r.pop("months", None) or []
                bad = [k for k in r if k not in FMAP_COLS]
                if bad:
                    raise ChronError("map import: unknown fields %s" % ", ".join(sorted(bad)))
                cols = [k for k in FMAP_COLS if k in r]
                fid = self.c.execute("INSERT INTO fmap(run, %s) VALUES (?, %s)" % (", ".join(cols), ", ".join("?" * len(cols))), [run] + [r[k] for k in cols]).lastrowid
                for mrow in months:
                    bad = [k for k in mrow if k not in FMAP_MONTH_COLS]
                    if bad or not re.match(r"^\d{4}-\d{2}$", str(mrow.get("mo") or "")):
                        raise ChronError("map import: %s month row: bad fields %s / month «%s»" % (r.get("hyp"), ", ".join(sorted(bad)), mrow.get("mo")))
                    mc = [k for k in FMAP_MONTH_COLS if k in mrow]
                    self.c.execute("INSERT INTO fmap_month(fmap, %s) VALUES (?, %s)" % (", ".join(mc), ", ".join("?" * len(mc))), [fid] + [mrow[k] for k in mc])
            for i, x in enumerate(concl, 1):
                if x.get("kind") not in FMAP_CONCL_KINDS:
                    raise ChronError("map import: conclusion kind «%s» — only %s" % (x.get("kind"), " · ".join(FMAP_CONCL_KINDS)))
                self.c.execute("INSERT INTO fmap_concl(run, kind, ord, text, refs) VALUES (?,?,?,?,?)", (run, x["kind"], x.get("ord") or i, x["text"], x.get("refs")))
            self.c.execute("ROLLBACK" if dry_run else "COMMIT")
        except BaseException:
            self.c.execute("ROLLBACK")
            raise
        return {"run": None if dry_run else run, "rows": len(rows), "concl": len(concl)}

    def fmap_runs(self):
        return [dict(r) for r in self.c.execute("SELECT r.*, (SELECT count(*) FROM fmap WHERE run = r.id) AS n FROM fmap_run r ORDER BY id DESC")]

    def fmap_list(self, f=None):
        """Rows of a run (default — the latest) by filters: claim, cell, hyp (H-NNN or an alias), main (1 = decisive items only), q (substring of item / hyp title / paid / note)."""
        f = f or {}
        run = f.get("run") or (self.c.execute("SELECT max(id) FROM fmap_run").fetchone()[0])
        if not run:
            return {"run": None, "rows": [], "concl": []}
        where, args = ["m.run = ?"], [int(run)]
        for k in ("claim", "cell"):
            if f.get(k):
                where.append("m.%s = ?" % k)
                args.append(f[k])
        if f.get("hyp"):
            where.append("m.hyp = ?")
            args.append(self.hyp_resolve(f["hyp"]))
        if f.get("main"):
            where.append("m.main = 1")
        rows = [dict(r) for r in self.c.execute("SELECT m.*, h.title AS title, h.status AS status FROM fmap m LEFT JOIN hyp h ON h.id = m.hyp WHERE %s ORDER BY m.ord" % " AND ".join(where), args)]
        q = fold(f.get("q") or "")
        if q:
            rows = [r for r in rows if q in fold(" ".join(str(r.get(k) or "") for k in ("hyp", "title", "item", "paid", "note", "cell_check", "source")))]
        concl = [dict(r) for r in self.c.execute("SELECT kind, ord, text, refs FROM fmap_concl WHERE run = ? ORDER BY kind, ord", (int(run),))]
        meta = dict(self.c.execute("SELECT * FROM fmap_run WHERE id = ?", (int(run),)).fetchone())
        return {"run": int(run), "meta": meta, "rows": rows, "concl": concl}

    def fmap_issues(self):
        """check: map rows point to bank rows."""
        return ["feature map run %s: %s is not in the bank" % (r[0], r[1]) for r in self.c.execute("SELECT run, hyp FROM fmap WHERE hyp NOT IN (SELECT id FROM hyp)")]


Chron = Store  # name for srv scripts: chron.Chron(chron.connect(chron.SRV_DB)).cells_put(...)


# ───────────────────────── md parsing (client) ─────────────────────────

ENTRY_START_RE = re.compile(r"^(?:## |\[?\d{2}\.\d{2}(?:\s+\d{1,2}:\d{2})?\s+·)")
TABLE_SEP_RE = re.compile(r"^\|[\s:|-]*-[\s:|-]*\|?\s*$")
HEAD_RE = re.compile(r"^(#{1,6})\s+(.*?)\s*$")
FENCE_RE = re.compile(r"^\s{0,3}(```|~~~)")
PRE_RE = re.compile(r"(?i)\bдо\s+(?:первого\s+|любого\s+)?(?:сч[её]та|чтения)|\bbefore\s+(?:the\s+)?(?:first\s+|any\s+)?(?:run|count|reading)\b")
# the label «after the run» in a subsection heading cancels the inheritance of «before the run» from the section (TK-646 v3)
AFTER_RE = re.compile(r"^(?:§\s*)?\S+\s+результат\b|после\s+сч[её]та|\(после\s+pass\)|\bafter\s+the\s+run\b|\(after\s+pass\)")


def first_line(s):
    return s.split("\n", 1)[0]


def split_cells(line):
    s = line.strip()
    if s.startswith("|"):
        s = s[1:]
    if s.endswith("|"):
        s = s[:-1]
    cells, buf, code = [], [], False
    for ch in s:
        if ch == "`":
            code = not code
        if ch == "|" and not code:
            cells.append("".join(buf).strip())
            buf = []
        else:
            buf.append(ch)
    cells.append("".join(buf).strip())
    return cells


def chunk_lines(text, mode):
    """mode 'journal' | 'registry' → [{kind: entry|frame, text, line, header}]; склейка text по порядку = исходный файл.

    Запись — строка таблицы (кроме шапки) или, в журнале, блок с «## …» / «ДД.ММ[ ЧЧ:ММ] · …» до следующего начала.
    Пустые строки — хвост предыдущего куска; текст после таблицы — рамка."""
    lines = text.splitlines(keepends=True)
    chunks, cur, header = [], None, None

    def start(kind, i, hdr=None):
        nonlocal cur
        cur = {"kind": kind, "lines": [], "line": i + 1, "header": hdr}
        chunks.append(cur)

    for i, ln in enumerate(lines):
        nxt = lines[i + 1] if i + 1 < len(lines) else ""
        is_sep = bool(TABLE_SEP_RE.match(ln.rstrip("\n")))
        is_row = ln.startswith("|") and not is_sep
        if is_row and TABLE_SEP_RE.match(nxt.rstrip("\n")):
            header = split_cells(ln)
            start("frame", i)
        elif is_row:
            start("entry", i, header or [])
        elif mode == "journal" and ENTRY_START_RE.match(ln):
            header = None
            start("entry", i)
        elif cur is None:
            start("frame", i)
        elif ln.strip() == "" or is_sep:
            pass
        elif cur["kind"] == "entry" and cur["header"] is not None:
            header = None
            start("frame", i)
        elif cur["kind"] == "frame":
            header = None
        cur["lines"].append(ln)
    for ch in chunks:
        ch["text"] = "".join(ch.pop("lines"))
    return chunks


def split_suffix(t):
    body = t.rstrip("\n")
    return body, t[len(body):]


def parse_ts(s, default_year=2026):
    """Первая дата в строке → ГГГГ-ММ-ДД[THH:MM]+04:00. «Z»/UTC после времени → +4 ч."""
    m = re.search(r"(\d{4})-(\d{2})-(\d{2})", s)
    if m:
        y, mo, d = map(int, m.groups())
        rest = s[m.end():]
    else:
        m = re.search(r"(?<![\d.])(\d{1,2})(?:[–-]\d{1,2})?\.(\d{2})(?:\.(\d{4}))?(?![\d])", s)
        if not m:
            return None
        d, mo = int(m.group(1)), int(m.group(2))
        y = int(m.group(3)) if m.group(3) else default_year
        rest = s[m.end():]
    try:
        dt = datetime.datetime(y, mo, d)
    except ValueError:
        return None
    t = re.match(r"\s*~?(\d{1,2}):(\d{2})(Z| UTC)?", rest)
    if not t:
        return dt.strftime("%Y-%m-%d")
    dt = dt.replace(hour=int(t.group(1)), minute=int(t.group(2)))
    if t.group(3):
        dt += datetime.timedelta(hours=4)
    return dt.strftime("%Y-%m-%dT%H:%M+04:00")


# English forms (TK-838): tried ONLY for a title without a Cyrillic letter, on word boundaries — a Russian title keeps the kind it had (L-531 «…outcomes…» stays a step)
ENTRY_KINDS_EN = tuple((re.compile(r"\b(?:%s)\b" % p), k) for p, k in (
    (r"PRE-?REGISTRATIONS?", "prereg"), (r"RE-?FREEZE", "freeze"), (r"FREEZE", "freeze"), (r"FROZEN", "freeze"), (r"AMENDMENTS?", "amend"), (r"VERDICTS?", "verdict"),
    (r"RESULTS?", "result"), (r"READ OUT", "result"), (r"OUTCOMES?", "result"), (r"RUN READY", "result"), (r"DESCRIPTIVE", "result")))


def entry_kind(title):
    u = title.upper()
    for kw, k in (("ПРЕДРЕГИСТРАЦ", "prereg"), ("ПЕРЕЗАМОРОЗК", "freeze"), ("ЗАМОРОЗК", "freeze"), ("ЗАМОРОЖЕНО", "freeze"),
                  ("ПОПРАВК", "amend"), ("ПРАВК", "amend"), ("ВЕРДИКТ", "verdict"), ("РЕЗУЛЬТАТ", "result"), ("ПРОЧИТАНО", "result"),
                  ("ЧТЕНИЕ", "result"), ("ИТОГ", "result"), ("СЧЁТ ГОТОВ", "result"), ("ОПИСАТЕЛЬНО", "result")):
        if kw in u:
            return k
    if not HAS_CYR.search(title):
        return en_key(ENTRY_KINDS_EN, u) or "step"
    return "step"


def find_project(s):
    m = re.search(r"(?<![\w-])[ПP]-(\d{2}|TK\d+|G\d+)(?![\d])", s)
    if m:
        return "П-" + m.group(1)
    m = re.search(r"(?<![\w-])G-(\d{3})(?!\d)", s)
    return "G-" + m.group(1) if m else None


def find_task(s):
    m = re.search(r"(?<![\w-])TK-(\d+)", s)
    return "TK-" + m.group(1) if m else None


def journal_entry(ch, ctx_head=None):
    """Запись журнала / строка реестра → поля. Задача и проект — из заголовка (строки), иначе из заголовка раздела; тело только для проекта."""
    body = ch["body"]
    if ch.get("header") is not None:
        cells = split_cells(body.split("\n")[0])
        hdr = ch["header"]
        fields = {hdr[j] if j < len(hdr) and hdr[j] else "col%d" % (j + 1): v for j, v in enumerate(cells)}
        vals = list(fields.values())
        title = " · ".join(v for v in vals[:4] if v)[:240]
        ts = parse_ts(vals[0]) if vals else None
        if ts is None:
            for v in vals[1:3]:
                ts = parse_ts(v)
                if ts:
                    break
    else:
        fields = None
        title = re.sub(r"^#+\s*", "", first_line(body)).strip()[:240]
        ts = parse_ts(first_line(body)[:40])
    hyp = None
    if fields:
        for k in ("гипотеза", "вопрос", "что мерили", "эксперимент"):
            if fields.get(k):
                hyp = fields[k]
                break
    ctx = ctx_head or ""
    proj = find_project(title) or find_project(ctx) or find_project(body)
    kind = "experiment" if ch.get("mode") == "registry" else entry_kind(title)
    task = find_task(title) or find_task(ctx)
    if not task:
        tks = set(re.findall(r"(?<![\w-])TK-\d+", body))
        task = tks.pop() if len(tks) == 1 else None  # from the body — only if there is a single task there
    return {"ts": ts, "task": task, "project": proj, "kind": kind, "hypothesis": hyp,
            "title": title or "(без заголовка)", "fields": fields, **parse_marks(kind, title, body, fields, proj)}


# ── marking the fields of an imported entry: verdict, $ at a 500 $ stake, trades, Sharpe, «found on this data».
# A field is filled only if the text is unambiguous; otherwise it is empty and parsed holds the reason (п. 9: do not invent).

NUM_RX = r"[−+-]?\d{1,3}(?:[  ]\d{3})+(?:,\d+)?|[−+-]?\d+(?:[,.]\d+)?"
V_LIST_RX = re.compile(r"«?работает»?\s*/\s*«?не работает»?\s*/\s*«?не ясно»?")
V_RULES = (  # (verdict, a pattern over the fold text); what is found is cut out before the next rules — negations before assertions
    ("описательно", r"описательн\w*|не вердикт|вердикта нет"),  # in the whole text — only at the start of a phrase (verdict_classes)
    ("не работает", r"не работает|(?<!не )опроверг\w*|не подтвердил\w*|не держит\w*|не годит\w*"),
    ("не ясно", r"не ясно|неясн\w*|мало данных|в шуме"),
    ("работает", r"(?<!не )\bработает\b|(?<!не )\bподтверждено\b(?!\s*0)|(?<!не )\bподтвердил\w*|\bзелен\w*|(?<!не )\bгодится\b"),
)
# no unambiguous mapping to the four values: «not confirmed» (unclear or does not work), the registry traffic light «red»
# (= lower bound ≤ 0), the «…» cell mark in the Chronicle, the cell count «refuted 38, passed 10»
V_SKIP_RX = re.compile(r"не подтвержд\w*|\bкрасн\w*|«[^»]{0,40}»\s+в летописи|(?:опровергнут\w*|прошл\w*|не определен\w*)\s+\d+"
                       r"|«[^»]{0,30}»\s+(?:недостиж|невозмож)\w*")
SAME_DATA_RX = re.compile(r"найден\w* (?:отбором )?на (?:этих|тех же) данных|на тех же данных|по тем же данным|найден\w* постфактум|"
                          r"выбран\w* на тех же|найдено на авг")
NO_VERDICT_KINDS = ("prereg", "amend", "freeze")


def ru_num(s):
    return float(s.replace("−", "-").replace(" ", "").replace(" ", "").replace(",", "."))


def verdict_classes(text, whole=False):
    """whole — весь текст записи, а не выделенный вывод: «описательно» считается, только если с него начинается фраза."""
    t = V_SKIP_RX.sub(" ", V_LIST_RX.sub(" ", fold(text)))
    found = {}
    for cls, pat in V_RULES:
        if whole and cls == "описательно":
            pat = r"(?:^|[.;:(]\s*)описательн\w*|не вердикт|вердикта нет"
        m = re.search(pat, t)
        if m:
            found[cls] = m.group(0)
        t = re.sub(pat, " ", t)
    return found


MONEY_RX = re.compile(r"(?<![\w$/.,])(%s)\s?\$(?!\s?/)(?!\s*(?:на сделку|в сутки|за сутки|тыс|млн|млрд))"
                      r"|([−+-]?)\$\s?(%s)(?![\d,.]*\s*(?:/|тыс|млн|млрд|на сделку|в сутки|k\b))" % (NUM_RX, NUM_RX))
NOT_SUM_RX = re.compile(r"(?:ставк\w*|номинал\w*|позици\w*|счёт|сч[её]т|лот\w*|Δ\w*|не)\s*[(=:]?\s*$")


def money_values(text):
    """Суммы в $ — не в сутки и не на сделку, не интервалы […], не тыс. / млн, не ставка / номинал / Δ."""
    t = re.sub(r"\[[^\]]*\]", " ", text)
    out = set()
    for m in MONEY_RX.finditer(t):
        if NOT_SUM_RX.search(t[max(0, m.start() - 12):m.start()]):
            continue
        out.add(ru_num(m.group(1)) if m.group(1) else ru_num((m.group(2) or "") + m.group(3)))
    return out


def clause_pairs(text):
    """Фразы, где рядом названы и число сделок, и сумма $: [(сделок, $, Шарп | None, фраза)] — числа одного объекта."""
    out = []
    for cl in re.split(r";|\.\s|\n|·", re.sub(r"\[[^\]]*\]", "", text)):  # an interval […; …] does not split the phrase
        if re.search(r"(?i)плюсов|минусов|прибыльн|убыточн", cl):  # part of the trades by outcome — not the total of the object
            continue
        tc, mv = trade_counts(cl), money_values(cl)
        if len(tc) == 1 and len(mv) == 1:
            sv = sharpe_values(cl)
            out.append((next(iter(tc)), next(iter(mv)), next(iter(sv)) if len(sv) == 1 else None, cl.strip()))
    return out


def trade_counts(text):
    return {int(ru_num(m.group(1))) for m in
            re.finditer(r"(?<!из )(?<![\d,.])(\d{1,3}(?:[  ]\d{3})+|\d+)\s+сдел(?:ок|ки|ка)\b(?!\s+в сутки)", text)}


def sharpe_values(text):
    return {ru_num(m.group(1)) for m in re.finditer(r"(?i)(?:sharpe|шарп\w*)(?:\s+годовой)?\s*[=:]?\s*(%s)(?![\d-])" % NUM_RX, text)}


def parse_marks(kind, title, body, fields, project):
    """Поля записи из текста: verdict, usd, trades, sharpe, same_data и parsed = {поле: откуда взято | «—: почему пусто»}."""
    why, out = {}, {}
    if kind in NO_VERDICT_KINDS:
        why["verdict"] = "—: вид записи без вердикта (%s)" % kind
    elif fields and "что мерили" in fields:
        why["verdict"] = "—: замер (строка M реестра), не вердикт"
    elif "не вердикт" in fold(title) or "ОПИСАТЕЛЬНО" in title or re.search(r"(?:\(|;\s)описательн", title):  # not «D 20 — descriptive»
        out["verdict"], why["verdict"] = "описательно", "заголовок: " + title[:120]
    else:
        src = body
        if fields:
            cell = (fields.get("вердикт") or "").strip("* ")
            src = cell if cell not in ("—", "") else (fields.get("результат") or "")
        bold = " · ".join(re.findall(r"\*\*(.+?)\*\*", src, re.S))
        vc = verdict_classes(bold) if bold else {}
        if len(vc) != 1:  # what is highlighted in bold is the main conclusion; if there is not exactly one verdict there, or none — the whole text
            vc = verdict_classes(src, whole=True)
        if len(vc) == 1:
            (out["verdict"], q), = vc.items()
            why["verdict"] = "«%s»" % q
        else:
            why["verdict"] = ("—: несколько вердиктов (стороны / клетки): " + ", ".join("%s «%s»" % kv for kv in vc.items())
                              if vc else "—: вердикт словами не назван")
    # Numbers — of one object only: trades and $ in one phrase of the main conclusion (bold; for a freeze — the whole text), one phrase.
    # $ at a 500 $ stake: the П-42 engine (notional 500 $, trade.rs NOTIONAL_U) or the registry «P&L $1000» × 0.5; other stakes are not recomputed.
    text = body if not fields else " | ".join(v for k, v in fields.items() if k not in ("n", "P&L $1000"))
    bold = " · ".join(re.findall(r"\*\*(.+?)\*\*", text, re.S))
    pairs = {(t, u, s): cl for t, u, s, cl in clause_pairs(bold)}
    where = "жирный вывод"
    if not pairs and kind == "freeze":
        pairs, where = {(t, u, s): cl for t, u, s, cl in clause_pairs(text)}, "заморожено"
    pnl = (fields or {}).get("P&L $1000")
    n_cell = (fields or {}).get("n")
    if pnl is not None and re.fullmatch(r"\W*(?:[−+-]?\$\s?%s|%s\s?\$)\W*(?:\([^()]*\))?\s*" % (NUM_RX, NUM_RX), pnl):
        out["usd"], why["usd"] = round(next(iter(money_values(pnl))) / 2, 2), "P&L $1000 × 0,5: " + pnl[:120]
        if n_cell is not None and re.fullmatch(r"\s*\d+\s*", n_cell):
            out["trades"], why["trades"] = int(n_cell), "ячейка n"
        else:
            why["trades"] = "—: ячейка n — не одно число (стороны / наборы)"
    elif len(pairs) == 1 and (project == "П-42" or pnl is not None):
        (t, u, s), cl = next(iter(pairs.items()))
        out["trades"], out["usd"] = t, (round(u / 2, 2) if pnl is not None else u)
        why["trades"] = why["usd"] = "%s: %s" % (where, cl[:160])
        if s is not None:
            out["sharpe"], why["sharpe"] = s, why["usd"]
    else:
        r = ("—: ставка не названа (не движок П-42)" if pairs and project != "П-42" else
             "—: в главном выводе сделок и $ одного объекта %d" % len(pairs) if pairs else
             "—: в главном выводе нет фразы «N сделок … $» (числа по сторонам / клеткам / срезам или их нет)")
        why["usd"] = why["trades"] = r
    if "sharpe" not in why:
        why["sharpe"] = "—: Шарп не назван рядом с числами главного вывода"
    m = SAME_DATA_RX.search(fold(body))  # by the words of the text; «none» is not inferred from silence
    if m and re.match(r"\s*:\s*нет\b", fold(body)[m.end():]):
        out["same_data"], why["same_data"] = 0, "«%s: нет»" % m.group(0)
    elif m:
        out["same_data"], why["same_data"] = 1, "«%s»" % m.group(0)
    else:
        why["same_data"] = "—: в тексте не сказано"
    out["parsed"] = why
    return out


def section_chunks(text):
    """Протокол → [preamble frame?] + разделы по заголовкам вне блоков кода; склейка = исходный файл."""
    lines = text.splitlines(keepends=True)
    chunks, cur, fence = [], None, None
    for i, ln in enumerate(lines):
        fm = FENCE_RE.match(ln)
        if fm:
            fence = None if fence == fm.group(1) else (fence or fm.group(1))
        hm = HEAD_RE.match(ln.rstrip("\n")) if fence is None and not fm else None
        if hm:
            cur = {"kind": "psec", "lines": [], "line": i + 1, "level": len(hm.group(1)), "heading": hm.group(2)}
            chunks.append(cur)
        elif cur is None:
            cur = {"kind": "frame", "lines": [], "line": i + 1}
            chunks.append(cur)
        cur["lines"].append(ln)
    for ch in chunks:
        ch["text"] = "".join(ch.pop("lines"))
    return chunks


SEC_KINDS = (("правило вердикта", "verdict_rule"), ("вердикт", "verdict_rule"), ("ворот", "gates"), ("гейт", "gates"),
             ("бюджет испытаний", "alpha"), ("шум", "alpha"), ("множественност", "alpha"), ("α", "alpha"), ("альф", "alpha"),
             ("правил", "rules"), ("определени", "rules"), ("оси", "rules"), ("метрик", "rules"), ("данн", "data"), ("вселенн", "data"),
             ("гипотез", "hypothesis"), ("вопрос", "hypothesis"), ("отступлени", "amendment"), ("поправк", "amendment"), ("правк", "amendment"))
# English forms (TK-838): tried ONLY for a heading without a Cyrillic letter, and on word boundaries — a Russian heading classifies exactly as before
# (a Russian heading that names «Gate» (the exchange) or a `data/` path must not become «gates» / «data»)
SEC_KINDS_EN = tuple((re.compile(r"\b(?:%s)\b" % p), k) for p, k in (
    (r"verdict rules?", "verdict_rule"), (r"verdicts?", "verdict_rule"), (r"rulings?", "amendment"), (r"gates?", "gates"), (r"trial budgets?", "alpha"), (r"noise", "alpha"),
    (r"multiplicity", "alpha"), (r"multiple testing", "alpha"), (r"rules?", "rules"), (r"definitions?", "rules"), (r"axes", "rules"), (r"axis", "rules"),
    (r"metrics?", "rules"), (r"universe", "data"), (r"data", "data"), (r"hypothes[ie]s", "hypothesis"), (r"questions?", "hypothesis"),
    (r"deviations?", "amendment"), (r"amendments?", "amendment")))
HAS_CYR = re.compile("[А-Яа-яЁё]")
NEG_BEFORE = re.compile(r"(?<![a-z])(?:no|not|without|non|never)\s+(?:(?:a|an|the|any|yet)\s+)*$")   # «no verdict», «not a pre-registration»


def en_key(rules, text):
    """The kind of the first English key that matches `text` and is not negated («no verdict read», «not a pre-registration»); None when none."""
    for rx, k in rules:
        if any(not NEG_BEFORE.search(text[:m.start()].lower()) for m in rx.finditer(text)):
            return k
    return None


def section_kind(heading):
    hl = fold(heading)
    k = next((k for kw, k in SEC_KINDS if kw in hl), None)
    if k is None and not HAS_CYR.search(heading):
        k = en_key(SEC_KINDS_EN, hl)
    return k or "other"


def section_meta(heading, body):
    m = re.match(r"^(?:§\s*)?(\d+(?:\.\d+)*[a-zа-я]?)[.\s)]", heading + " ")  # «11a.» — also a number
    kind = section_kind(heading)
    am = re.search(r"α\s*(?:=|≤|<)\s*([0-9][0-9,.]*(?:\s*·\s*10\S*)?)", body)
    pre = bool(PRE_RE.search(heading) or PRE_RE.search(body[:600]))
    at = None
    if pre:
        mm = re.search(r"(\d{2})\.(\d{2})\.(\d{4})(?:\s+(\d{1,2}):(\d{2}))?", heading) or re.search(r"(\d{2})\.(\d{2})\.(\d{4})(?:\s+(\d{1,2}):(\d{2}))?", body[:600])
        if mm:
            try:
                d = datetime.datetime(int(mm.group(3)), int(mm.group(2)), int(mm.group(1)))
                at = d.strftime("%Y-%m-%d") + ("T%02d:%s+04:00" % (int(mm.group(4)), mm.group(5)) if mm.group(4) else "")
            except ValueError:
                at = None
    hm = HEAD_RE.match(first_line(body))
    return {"num": m.group(1) if m else None, "kind": kind, "alpha": am.group(1).strip() if am else None,
            "prereg": 1 if pre else 0, "prereg_at": at, "level": len(hm.group(1)) if hm else None}


def protocol_short(stem):
    m = re.match(r"^P-([0-9]{2}|TK\d+|G\d+)", stem)
    return "P-" + m.group(1) if m else stem


REF_PATTERNS = (
    re.compile(r"(?<![\w-])(TK-\d+)"),
    re.compile(r"(?<![\w-])(G-\d{3})(?!\d)"),
    re.compile(r"(?<![\w-])([ВS]-\d+)(?!\d)"),
)
PATH_RE = re.compile(r"(?<![\w/.-])((?:docs|tools|kb|src|study|\.claude)/[\w./@{}-]*\w)")
SHA_IN_TEXT_RE = re.compile(r"`([0-9a-f]{7,40})`|(?:коммит[а-я]*|commit|ветк[а-я]* \S+ на|на)\s+`?([0-9a-f]{7,40})`?")
SEC_REF_RE = re.compile(r"(?:([ПP])-(\d{2}|TK\d+)\s*(?:v\d+\s*)?)?§\s*(\d+(?:\.\d+)*\d|\d+)")


def extract_refs(text, ctx_proto, kb, entry_date):
    """Упоминания в тексте → кандидаты ссылок (проверяются потом: kb — по датам решений, git — по объектам, § — в БД)."""
    refs, shas, paths = [], set(), set()
    for rx in REF_PATTERNS:
        for m in rx.finditer(text):
            refs.append(m.group(1))
    for m in re.finditer(r"(?<![\w-])[ПP]-(\d{2})(?!\d)", text):
        refs.append("P-" + m.group(1))
    for m in SEC_REF_RE.finditer(text):
        proto = ("P-" + m.group(2)) if m.group(2) else ctx_proto
        if proto:
            refs.append(("psec-ref", proto, m.group(3)))
    for m in SHA_IN_TEXT_RE.finditer(text):
        s = m.group(1) or m.group(2)
        if s and re.search(r"[a-f]", s) and re.search(r"\d", s):
            shas.add(s)
    for m in PATH_RE.finditer(text):
        p = re.sub(r"[.,:;)]+$", "", m.group(1))
        if "{" not in p and "*" not in p:
            paths.add(p)
    out = []
    for r in refs:
        if isinstance(r, tuple):
            out.append(r)
            continue
        if r.startswith(("В-", "S-")):
            out.append(decision_ref(r, kb, entry_date))
        else:
            out.append(r)
    return [r for r in out if r], shas, paths


def decision_ref(r, kb, entry_date):
    """«В-N» в тексте: карточка В-N, если решение принято не позже записи; иначе S-N (старый реестр SETTLED) при том же условии."""
    num = r.split("-", 1)[1]
    for cand in ([r] if r.startswith("S-") else [r, "S-" + num]):
        c = kb.get(cand)
        if c and (not entry_date or not c[4] or c[4] <= entry_date[:10]):
            return cand
    return None


# ───────────────────────── git and kb (client) ─────────────────────────

def repo_root():
    try:
        out = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, cwd=str(HERE))
        if out.returncode == 0:
            return Path(out.stdout.strip())
    except OSError:
        pass
    return None


class Git:
    def __init__(self, root):
        self.root = root
        self._files = None
        self._cut = {}

    def _run(self, args, inp=None):
        return subprocess.run(["git"] + args, cwd=str(self.root), capture_output=True, input=inp, encoding="utf-8")

    def at(self, commit, path):
        """Файл есть в коммите (удалённый из дерева, но в истории git — TK-661)."""
        return bool(commit) and self._run(["cat-file", "-e", "%s:%s" % (commit, path)]).returncode == 0

    def cut_deleted(self, sha):
        """TK-993: пути, удалённые коммитом `sha` относительно его первого родителя (без поиска переименований); нет коммита → пусто."""
        if sha not in self._cut:
            r = self._run(["diff", "--name-only", "--diff-filter=D", "--no-renames", "-z", sha + "^", sha])
            self._cut[sha] = {x for x in r.stdout.split("\0") if x} if r.returncode == 0 else set()
        return self._cut[sha]

    def renamed_to(self, path):
        """TK-993: во что git переименовал `path` в коммите, который его последним убрал (R…); не переименован → None."""
        sha = self._run(["log", "-1", "--format=%H", "--diff-filter=D", "--", path]).stdout.strip()
        if not sha:
            return None
        tok = self._run(["show", "-M", "--name-status", "-z", "--format=", sha]).stdout.split("\0")
        i = 0
        while i < len(tok):
            st = tok[i]
            if st and st[0] in "RC" and i + 2 < len(tok):
                if tok[i + 1] == path:
                    return tok[i + 2]
                i += 3
            else:
                i += 2
        return None

    def commits(self, shas):
        """→ {sha: True/False}: объект-коммит есть в репозитории."""
        shas = sorted(set(shas))
        if not shas:
            return {}
        r = self._run(["cat-file", "--batch-check=%(objecttype)"], "\n".join(s + "^{commit}" for s in shas) + "\n")
        res = r.stdout.splitlines()
        return {s: (i < len(res) and res[i].strip() == "commit") for i, s in enumerate(shas)}

    def files(self):
        if self._files is None:
            fs = set()
            for rev in ("HEAD", "master"):
                r = self._run(["ls-tree", "-r", "--name-only", "-z", rev])
                if r.returncode == 0:
                    fs.update(x for x in r.stdout.split("\0") if x)
            self._files = fs
            self._dirs = {str(Path(f).parent.as_posix()) for f in fs}
            more = set()
            for d in self._dirs:
                p = d
                while "/" in p:
                    p = p.rsplit("/", 1)[0]
                    more.add(p)
            self._dirs |= more
        return self._files

    def file_ok(self, p):
        p = p.split("#", 1)[0].rstrip("/")
        p = re.sub(r":\d+(-\d+)?$", "", p)
        return p in self.files() or p in self._dirs or (self.root / p).exists()


def load_kb_nodes(root):
    """Карточки kb через tools/kb.py → [(id, type, status, title, date, path)]."""
    sys.path.insert(0, str(root / "tools"))
    try:
        import kb as kbmod
    finally:
        sys.path.pop(0)
    k = kbmod.Kb(root / "kb")
    cards, _ = kbmod.load_cards(k)
    return [(c.id, c.type, c.status, c.title, c.date, c.path) for c in cards]


DEFAULT_SOURCES = ("docs/research/JOURNAL.md", "docs/plan/EXPERIMENTS.md")


ARCHIVE_DIR = "docs/archive/chronicle-2026-11-20"
STUB_MARK = "<!-- chron-stub -->"


def archive_map(root, paths):
    """Файл-заглушка или удалённая заглушка (TK-982) → читать снимок из docs/archive/chronicle-2026-11-20/<имя>."""
    out = {}
    for rel in paths:
        f = root / rel
        if (not f.exists() and (root / ARCHIVE_DIR / Path(rel).name).exists()) or (f.exists() and STUB_MARK in f.read_text(encoding="utf-8")[:2000]):
            out[rel] = "%s/%s" % (ARCHIVE_DIR, Path(rel).name)
    return out


def protocol_files(root):
    return sorted(p.relative_to(root).as_posix() for p in (root / "docs" / "research").glob("P-*.md"))


def build_docs(root, paths, kb_nodes, git, archive_map=None):
    """Файлы → документы для import_docs: разбор, ссылки (проверенные по git и kb; § — разрешит БД). archive_map: путь в БД → откуда читать."""
    kb = {n[0]: n for n in kb_nodes}
    docs, all_shas = [], set()
    pending = []
    for rel in paths:
        src = (archive_map or {}).get(rel, rel)
        raw = (root / src).read_bytes().replace(b"\r\n", b"\n")  # canon — the git blob (LF); CRLF — a trace of a checkout with autocrlf
        text = raw.decode("utf-8")
        d = {"path": rel, "sha256": hashlib.sha256(raw).hexdigest(), "bytes": len(raw), "chunks": []}
        is_proto = Path(rel).name.startswith("P-")
        if is_proto:
            stem = Path(rel).stem
            short = protocol_short(stem)
            title = next((HEAD_RE.match(l).group(2) for l in text.splitlines() if HEAD_RE.match(l)), stem)
            d["protocol"] = {"id": stem, "short": short, "title": title, "main": False}
            raws = section_chunks(text)
            ctx = short
        else:
            mode = "journal" if rel.endswith("JOURNAL.md") else "registry"
            raws = chunk_lines(text, mode)
            for ch in raws:
                ch["mode"] = mode
            ctx = None
        ctx_head = None
        nums = []  # stack (level, number) — the number of the subsection «7.» inside §13.28 → «13.28 п. 7»
        for ch in raws:
            if ch["kind"] == "frame":
                d["chunks"].append({"kind": "frame", "text": ch["text"]})
                heads = [l for l in ch["text"].splitlines() if l.startswith("#")]
                if heads:
                    ctx_head = heads[-1]
                continue
            if is_proto:
                body = ch["text"]
                suffix = ""
                sec = dict(section_meta(ch["heading"], body), heading=ch["heading"], level=ch["level"])
                while nums and nums[-1][0] >= ch["level"]:
                    nums.pop()
                parent = next((x[1] for x in reversed(nums) if x[1]), None)
                if sec["num"] and parent and "." in parent and not sec["num"].startswith(parent.split(" ")[0] + ".") and "." not in sec["num"]:
                    sec["num"] = "%s п. %s" % (parent.split(" ")[0], sec["num"])
                pre_parent = nums[-1] if nums and nums[-1][2] else None
                if pre_parent and not sec["prereg"] and not AFTER_RE.search(fold(ch["heading"])):
                    sec["prereg"], sec["prereg_at"] = 1, pre_parent[3]  # a subsection of a «before the run» section is also before the run, unless marked «after the run»
                elif pre_parent and sec["prereg"] and not sec["prereg_at"]:
                    sec["prereg_at"] = pre_parent[3]  # its own «before the run» label without a date — the date of the section (§13.28 п. 8, TK-647)
                nums.append((ch["level"], sec["num"], sec["prereg"], sec["prereg_at"]))
                out = {"kind": "psec", "body": body, "suffix": suffix, "line": ch["line"], "sec": sec}
                date = sec["prereg_at"]
            else:
                body, suffix = split_suffix(ch["text"])
                ch["body"] = body
                e = journal_entry(ch, ctx_head if ch["mode"] == "registry" else None)
                out = {"kind": "entry", "body": body, "suffix": suffix, "line": ch["line"], "entry": e}
                date = e["ts"]
                ctx_e = e["project"].replace("П-", "P-") if e["project"] else None
            refs, shas, fpaths = extract_refs(body, ctx if is_proto else ctx_e, kb, date)
            all_shas |= shas
            pending.append((out, refs, shas, fpaths))
            d["chunks"].append(out)
        docs.append(d)
    ok = git.commits(all_shas) if git else {}
    for out, refs, shas, fpaths in pending:
        links = list(refs)
        links += ["commit:" + s for s in sorted(shas) if ok.get(s)]
        if git:
            links += ["file:" + p for p in sorted(fpaths) if git.file_ok(p)]
        out["links"] = [list(r) if isinstance(r, tuple) else r for r in links]
        out["unverified"] = len(shas) - sum(1 for s in shas if ok.get(s)) + (len(fpaths) - sum(1 for p in fpaths if git and git.file_ok(p)))
    # the main file of a protocol — the shortest path among files with the same P-NN
    by_short = {}
    for d in docs:
        if d.get("protocol"):
            by_short.setdefault(d["protocol"]["short"], []).append(d)
    for short, ds in by_short.items():
        ds.sort(key=lambda d: (len(d["path"]), d["path"]))
        ds[0]["protocol"]["main"] = True
    return docs


# ───────────────────────── storage call: locally or on srv over ssh ─────────────────────────

def local_db():
    p = os.environ.get("CHRON_DB")
    if p:
        return p
    return SRV_DB if Path(SRV_DB).parent.is_dir() else None  # on srv the directory /data/chron always exists (chron_deploy.sh)


def ssh_cmd():
    home = Path.home()
    key = os.environ.get("CHRON_SSH_KEY") or (home / ".ssh" / "id_rsa").as_posix()
    kh = os.environ.get("CHRON_KNOWN_HOSTS") or (home / ".ssh" / "known_hosts").as_posix()
    return ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=20", "-o", "UserKnownHostsFile=" + kh, "-i", key,
            os.environ.get("CHRON_HOST", SRV_HOST)]


def call(op, *args, **kw):
    """Метод Store: в этом процессе (БД рядом) или этим же файлом на srv по ssh (stdin = вызов + исходник)."""
    db = local_db()
    if db:
        conn = connect(db, ro=op in RO_OPS)
        try:
            return getattr(Store(conn), op)(*args, **kw)
        finally:
            conn.close()
    payload = base64.b64encode(json.dumps({"op": op, "args": args, "kw": kw}, ensure_ascii=False).encode("utf-8")).decode()
    src = Path(__file__).read_text(encoding="utf-8")
    prog = "RPC = %r\n" % payload + src
    r = subprocess.run(ssh_cmd() + ["CHRON_RPC=1 python3 -"], input=prog.encode("utf-8"), capture_output=True)
    out = r.stdout.decode("utf-8", "replace")
    m = re.search(r"^CHRON-RESULT (.*)$", out, re.M)
    if not m:
        raise ChronError("srv: нет ответа (код %d): %s" % (r.returncode, (r.stderr.decode("utf-8", "replace") or out)[-800:]))
    res = json.loads(m.group(1))
    if "error" in res:
        raise ChronError(res["error"])
    return res["ok"]


RO_OPS = {"query", "search", "links_of", "get", "protocol_text", "protocol_has_drop_basis", "psec_lacks_drop_basis", "drop_basis_report", "protocols", "links_all", "stats", "fields_report", "check_db", "reconstruct",
          "exists", "label", "metrics_query", "metrics_coverage", "metrics_sources", "entries_for_metrics", "cells_lookup", "cells_count", "file_moves",
          "sections_stats", "sections_of", "tr_originals", "tr_nodes", "tr_stats", "tr_sizes", "hyp_list", "hyp_get", "hyp_facets", "hyp_resolve", "fmap_list", "fmap_runs", "known", "known_unassigned", "schema_info"}


def rpc_main():
    req = json.loads(base64.b64decode(globals()["RPC"]).decode("utf-8"))
    os.environ.setdefault("CHRON_DB", SRV_DB)
    try:
        if req["op"] not in RO_OPS | {"add_entry", "add_psec", "edit_psec", "lock_psec", "flag_psec", "num_psec", "add_metrics", "add_gaps", "add_metric_fixes", "cells_put", "sync_kb", "import_docs",
                                      "new_protocol", "relink", "optimize", "sections_fill", "sections_set", "tr_put", "hyp_add", "hyp_import", "hyp_set", "hyp_set_many", "fmap_import"}:
            raise ChronError("операция %s недоступна" % req["op"])
        res = {"ok": call(req["op"], *req["args"], **req["kw"])}
    except (ChronError, sqlite3.Error) as e:
        res = {"error": str(e)}
    sys.stdout.write("CHRON-RESULT " + json.dumps(res, ensure_ascii=False, default=str) + "\n")
    return 0


# ───────────────────────── commands ─────────────────────────

def author():
    return os.environ.get("CHRON_AUTHOR") or os.environ.get("BB_THREAD_ID") or os.environ.get("USER") or os.environ.get("USERNAME")


def read_body(a):
    if getattr(a, "body_file", None):
        return sys.stdin.read() if a.body_file == "-" else Path(a.body_file).read_text(encoding="utf-8")
    return getattr(a, "body", None) or ""


def verify_git_links(links):
    """commit:/file: из ввода — проверить по git до записи (битая → отказ)."""
    root = repo_root()
    need = [canon_ref(l) for l in links]
    gitl = [n for n in need if isinstance(n, str) and node_kind(n) in ("commit", "file")]
    if not gitl:
        return
    if not root:
        raise ChronError("ссылки на коммит/файл проверяются по git — запусти из репозитория")
    g = Git(root)
    ok = g.commits([n[7:] for n in gitl if n.startswith("commit:")])
    bad = [n for n in gitl if (n.startswith("commit:") and not ok.get(n[7:])) or (n.startswith("file:") and not g.file_ok(n[5:]))]
    if bad:
        raise ChronError("нет в git: %s" % ", ".join(bad))


def metrics_module():
    sys.path.insert(0, str(HERE))
    try:
        import chron_metrics
        return chron_metrics
    finally:
        sys.path.pop(0)


def parse_metrics(args):
    """--metric … → строки чисел; источник проверяется по git (файл есть, коммит есть; без коммита — последний коммит файла)."""
    if not args:
        return []
    cm = metrics_module()
    rows = []
    for x in args:
        try:
            rows.append(cm.parse_metric_arg(x))
        except (ValueError, KeyError) as e:
            raise ChronError(str(e) if str(e) else "--metric: неверное значение в «%s»" % x)
    root = repo_root()
    if not root:
        raise ChronError("--metric проверяется по git — запусти из репозитория")
    g, repo = Git(root), cm.Repo(root)
    for r in rows:
        path = re.sub(r":\d+(-\d+)?$", "", r["src"])
        if r["src_commit"] and not g.commits([r["src_commit"]]).get(r["src_commit"]):
            raise ChronError("--metric: коммита нет: %s" % r["src_commit"])
        if not g.file_ok(path) and not g.at(r["src_commit"], path):
            raise ChronError("--metric: файла нет в git: %s" % r["src"])
        r["src_commit"] = r["src_commit"] or repo.commit(path)
        if not path.endswith(cm.DATA_EXT) and not r["from_text"]:
            raise ChronError("--metric: %s — не файл результатов (JSON / CSV); число из текста — с text=1" % r["src"])
        if r["from_text"]:
            m = re.search(r":(\d+(?:-\d+)?)$", r["src"])
            try:
                cm.check_text_line(cm.read_at(repo, path, r["src_commit"]), r.get("src_ptr") or (m.group(1) if m else None), r, "--metric %s" % r["src"])
            except ValueError as e:
                raise ChronError(str(e))
    return rows


def cmd_add(a):
    links = list(a.link or [])
    verify_git_links(links)
    metrics = parse_metrics(a.metric)
    e = {"ts": a.ts, "task": a.task, "project": a.project.replace("P-", "П-", 1) if a.project else None, "kind": a.kind,
         "hypothesis": a.hyp, "verdict": a.verdict, "usd": a.usd, "trades": a.trades, "sharpe": a.sharpe,
         "same_data": 1 if a.same_data else (0 if a.not_same_data else None), "title": a.title, "body": read_body(a),
         "corrects": a.corrects, "vessel": a.vessel}
    print(call("add_entry", e, [canon_ref(l) if not isinstance(canon_ref(l), tuple) else list(canon_ref(l)) for l in links], author(), metrics,
               add_sec_ctx(a.task), parse_sections(a.section)))
    return 0


SECTION_EN = {"level": "Уровень", "signal and filters": "Сигнал и фильтры", "entry": "Вход", "exit": "Выход", "portfolio": "Портфель",
              "execution and costs": SEC_COST, "none": NO_SEC}   # English forms of the Config section names (TK-838): the DB keeps the Russian enum


def parse_sections(v):
    """--section «Вход, Выход» → ['Вход', 'Выход'] (или None); the English forms (`Entry, Exit`) are mapped to the stored Russian names."""
    return [SECTION_EN.get(x.strip().lower(), x.strip()) for x in re.split(r"[,;]", v) if x.strip()] if v else None


def add_sec_ctx(task):
    """Контекст разметки для новой записи / раздела (ключи keys.tsv + П-42 ли задача). Вне репозитория разметки нет — `sections fill` дома догонит."""
    root = repo_root()
    if not root or not (root / KEYS_TSV).is_file():
        print("chron: нет %s рядом — раздел «Конфига» не проставлен (потом: chron.py sections fill)" % KEYS_TSV, file=sys.stderr)
        return None
    return sec_ctx(root, task)


SIDE_RU = {"long": "лонг", "short": "шорт", "both": "обе"}


def fmt_num(v, nd=2):
    return "—" if v is None else ("%.*f" % (nd, v)).replace("-", "−")


def mean_derived(m):
    """$ / сделку = Σ $ / сделок (посчитан из них; в источнике не напечатан или совпадает) — помечается «= Σ/n»."""
    n, u, x = m.get("trades"), m.get("usd"), m.get("mean_usd")
    return bool(n) and u is not None and x is not None and abs(x - u / n) <= 1e-9 * max(1.0, abs(x))


def fmt_metric_row(m, with_entry=True):
    return "%s%-5s %-22s %-6s %-9s %6s %9s %8s %6s %-11s %s%s%s%s" % (
        ("L-%-5s " % m["entry"]) if with_entry else "", SIDE_RU.get(m["side"], "—"), (m["cell"] or "—")[:22], m["uni"] or "—", (m["win"] or "—")[:9],
        m["trades"] if m["trades"] is not None else "—", fmt_num(m["usd"]), fmt_num(m["mean_usd"], 3) + ("=Σ/n" if mean_derived(m) else ""), fmt_num(m["sharpe"]), m["verdict"] or "—",
        "найдено на этих данных " if m["same_data"] == 1 else "", "«из текста» " if m["from_text"] else "", m["src"],
        ("@%s" % m["src_commit"] if m["src_commit"] else "") + ("#%s" % m["src_ptr"] if m["src_ptr"] else ""))


def metric_filters(a):
    f = {k: getattr(a, k, None) for k in ("entry", "project", "side", "uni", "win", "cell", "verdict", "same_data", "text", "min_trades", "src", "sort", "cells")}
    f["limit"] = a.n
    return f


def cmd_metrics(a):
    if a.coverage:
        cov = call("metrics_coverage")
        print("%-9s %6s %9s %8s %9s %8s %7s | строк: сторона вселенная окно $ $/сд Шарп вердикт найдено «из текста»" % (
            "проект", "записей", "с числами", "из файла", "из текста", "с итогом", "с числ.") + " | с итогом без чисел, пометка «нет чисел»")
        for c in cov:
            print("%-9s %6d %9d %8d %9d %8d %7d | %5d: %d %d %d %d %d %d %d %d %d | %d" % (
                c["project"], c["entries"], c["with_metrics"], c["from_files"], c["text_only"], c["outcome"], c["outcome_with"], c["rows"],
                c["side"], c["uni"], c["win"], c["usd"], c["mean_usd"], c["sharpe"], c["verdict"], c["same_data"], c["from_text"] or 0,
                c["outcome_gap"] or 0))
        t = {k: sum(c[k] or 0 for c in cov) for k in ("entries", "with_metrics", "from_files", "text_only", "outcome", "outcome_with", "outcome_gap", "rows")}
        t["outcome_none"] = t["outcome"] - t["outcome_with"] - t["outcome_gap"]
        print("всего: записей %(entries)d, с числами %(with_metrics)d (из файла %(from_files)d, только из текста %(text_only)d); "
              "с итогом (verdict / result / experiment) %(outcome)d, из них с числами %(outcome_with)d, без чисел с пометкой %(outcome_gap)d, "
              "без объяснения %(outcome_none)d; строк %(rows)d" % t)
        return 0
    res = call("metrics_query", metric_filters(a))
    for m in res["rows"]:
        print(fmt_metric_row(m))
    print("— %d из %d" % (len(res["rows"]), res["total"]), file=sys.stderr)
    return 0


def read_keys(path):
    """Файл ключей клеток: JSON-массив строк (или объект — его ключи); иначе по ключу в строке."""
    text = Path(path).read_text(encoding="utf-8")
    try:
        v = json.loads(text)
    except ValueError:
        return [x for x in text.splitlines() if x.strip()]
    if isinstance(v, dict):
        v = list(v)
    if not isinstance(v, list) or not all(isinstance(x, str) for x in v):
        raise ChronError("%s: нужен JSON-массив строк (ключей клеток)" % path)
    return v


def cmd_cells_lookup(a):
    """Что из клеток уже посчитано и лежит в БД (TK-674): печатает найденные ключи JSON-массивом; --rows — строки целиком {ключ: строка}."""
    keys = read_keys(a.keys_file)
    bins = [b for b in (a.bin or "").split(",") if b.strip()]
    found = call("cells_lookup", a.side, a.uni, a.win, keys, [b.strip() for b in bins] or None)
    print(json.dumps(found if a.rows else [k for k in dict.fromkeys(keys) if k in found], ensure_ascii=False, sort_keys=bool(a.rows)))
    print("— найдено %d из %d" % (len(found), len(set(keys))), file=sys.stderr)
    return 0


def cmd_cells_count(a):
    bins = [b.strip() for b in (a.bin or "").split(",") if b.strip()]
    rows = call("cells_count", bins or None)
    print("%-6s %-10s %-14s %-34s %9s" % ("сторона", "вселенная", "окно", "бинарник", "клеток"))
    for r in rows:
        print("%-6s %-10s %-14s %-34s %9d" % (r["side"], r["uni"], r["win"], r["bin"], r["n"]))
    print("всего клеток %d" % sum(r["n"] for r in rows))
    return 0


def entry_text_metrics(ents, root):
    """Числа, разобранные из текста записи при переносе (entry.usd / trades / sharpe, TK-646) → строка «из текста», источник — строка снимка."""
    out = []
    for e in ents:
        if e["usd"] is None and e["trades"] is None:
            continue
        m = re.match(r"^(.*):(\d+)$", e["src"] or "")
        if not m:
            continue
        f = root / m.group(1)
        path = "%s/%s" % (ARCHIVE_DIR, Path(m.group(1)).name) if (not f.exists() and (root / ARCHIVE_DIR / Path(m.group(1)).name).exists()) or (f.exists() and STUB_MARK in f.read_text(encoding="utf-8")[:2000]) else m.group(1)
        why = json.loads(e["parsed"] or "{}").get("usd", "")
        r = {"entry": e["id"], "side": None, "cell": "итог записи", "uni": None, "win": None, "trades": e["trades"], "usd": e["usd"],
             "mean_usd": (e["usd"] / e["trades"]) if e["usd"] is not None and e["trades"] else None, "sharpe": e["sharpe"], "verdict": e["verdict"],
             "same_data": e["same_data"], "from_text": 1, "src": path, "src_commit": None, "src_ptr": "строка %s" % m.group(2),
             "extra": {"parsed": why[:200]} if why else None}
        r["h"] = sha(json.dumps([e["id"]] + [r.get(k) for k in METRIC_COLS], ensure_ascii=False, default=str))
        out.append(r)
    return out


def cmd_metrics_import(a):
    """Числа записей из файлов результатов в git (chron_metrics) → таблица metric на srv; повтор не дублирует."""
    root = repo_root()
    if not root:
        raise ChronError("metrics-import — из репозитория")
    cm = metrics_module()
    ents = call("entries_for_metrics")
    rows, _ = cm.build(root, ents)
    rows += entry_text_metrics(ents, root)
    if a.entry:
        keep = {int(x.lstrip("LЛ-")) for x in a.entry}
        rows = [r for r in rows if r["entry"] in keep]
    by = {}
    for r in rows:
        by.setdefault(r["entry"], [0, 0])[r["from_text"]] += 1
    print("строк %d (из файлов %d, «из текста» %d), записей %d, файлов %d" % (
        len(rows), sum(v[0] for v in by.values()), sum(v[1] for v in by.values()), len(by), len({r["src"] for r in rows})))
    if a.dry_run:
        for eid in sorted(by):
            print("  L-%-5d из файлов %5d  из текста %4d" % (eid, by[eid][0], by[eid][1]))
        return 0
    res = {"new": 0, "same": 0}
    for i in range(0, len(rows), 4000):  # in chunks: a single ssh call does not bloat
        x = call("add_metrics", rows[i:i + 4000], author())
        res["new"] += x["new"]
        res["same"] += x["same"]
    print("записано новых %d, уже были %d" % (res["new"], res["same"]))
    return 0


def cmd_metrics_spec(a):
    """Явная опись чисел (TK-661): файл с нестандартными ключами (удалённый — из истории git по коммиту), строки текста записи
    «из текста», пометки «нет чисел» с причиной → metric / metric_gap; повтор не дублирует."""
    root = repo_root()
    if not root:
        raise ChronError("metrics-spec — из репозитория")
    cm = metrics_module()
    spec = json.loads(Path(a.spec).read_text(encoding="utf-8"))
    try:
        rows, gaps = cm.spec_rows(root, spec, call("entries_for_metrics"))
    except (ValueError, KeyError) as e:
        raise ChronError("опись: %s" % e)
    by = {}
    for r in rows:
        by.setdefault(r["entry"], [0, 0])[r["from_text"]] += 1
    print("строк %d (из файлов %d, «из текста» %d), записей %d; пометок «нет чисел» %d" % (
        len(rows), sum(v[0] for v in by.values()), sum(v[1] for v in by.values()), len(by), len(gaps)))
    if a.dry_run:
        for eid in sorted(set(by) | {g["entry"] for g in gaps}):
            v = by.get(eid, [0, 0])
            print("  L-%-5d из файлов %4d  из текста %4d  %s" % (eid, v[0], v[1], ", ".join(g["reason"] for g in gaps if g["entry"] == eid)))
        return 0
    x = call("add_metrics", rows, author()) if rows else {"new": 0, "same": 0}
    y = call("add_gaps", gaps, author()) if gaps else {"new": 0, "same": 0}
    fx = [{k: r.get(k) for k in ("entry", "src", "cell", "replaces", "h")} for r in rows if r.get("replaces")]
    z = call("add_metric_fixes", fx, author()) if fx else {"new": 0, "same": 0}
    print("записано чисел новых %d, уже были %d; пометок новых %d, уже были %d; замен новых %d, уже были %d" % (
        x["new"], x["same"], y["new"], y["same"], z["new"], z["same"]))
    return 0


def fmt_entry_row(r, orig=False):
    v = r.get("verdict") or "—"
    corr = " → исправлена L-%s" % r["corrected_by"] if r.get("corrected_by") else ""
    title = r["title"] if orig or not r.get("title_en") else r["title_en"] + " [translated]"   # TK-838: the English title when it exists, marked
    return "L-%-5s %-17s %-7s %-7s %-11s %s%s" % (r["id"], (r.get("ts") or "")[:16], r.get("project") or "", r.get("task") or "", v, title[:110], corr)


def filters(a):
    return {"q": getattr(a, "query", None), "project": a.project.replace("P-", "П-", 1) if a.project else None, "task": a.task,
            "verdict": a.verdict, "kind": a.kind, "since": a.since, "until": a.until, "limit": a.n}


def cmd_find(a):
    res = call("query", filters(a))
    for r in res["rows"]:
        print(fmt_entry_row(r, a.orig))
    if a.sections:
        for n in call("search", a.query, ["PS"], a.n):
            print("%-8s %s" % (n, call("label", n, not a.orig)))
    print("— %d из %d" % (len(res["rows"]), res["total"]), file=sys.stderr)
    return 0


cmd_list = cmd_find


def cmd_show(a):
    r = call("get", canon_ref(a.id) if not isinstance(canon_ref(a.id), tuple) else list(canon_ref(a.id)), tr=not a.orig)
    if a.json:
        print(json.dumps(r, ensure_ascii=False, indent=1, default=str))
        return 0
    n = r["node"]
    if "entry" in r:
        e = r["entry"]
        print("%s · %s · %s · %s · вид %s · вердикт %s" % (n, e["ts"] or "без даты", e["project"] or "—", e["task"] or "—", e["kind"], e["verdict"] or "—"))
        if e.get("vessel"):
            print("vessel: %s" % e["vessel"])
        nums = [("$", e["usd"]), ("сделок", e["trades"]), ("Шарп", e["sharpe"])]
        if any(v is not None for _, v in nums) or e["same_data"] is not None:
            print("  " + "  ".join("%s %s" % (k, v) for k, v in nums if v is not None) + ("  найдено на этих данных" if e["same_data"] == 1 else ""))
        t = r.get("tr")
        if t:   # the mark goes above the hypothesis line: every line below it may be English
            print(tr_mark(t))
        if e["hypothesis"]:
            print("гипотеза: " + ((t or {}).get("hypothesis") or e["hypothesis"]))
        if e["corrects"]:
            print("исправляет L-%d" % e["corrects"])
        if r["corrected_by"]:
            print("исправлена: " + ", ".join("L-%d" % x for x in r["corrected_by"]))
        print("источник: %s · автор %s · записано %s" % (e["src"] or "chron add", e["author"] or "—", e["created"]))
        print()
        if t:
            print("title: " + t["title"])
            print(t["body"] or t["title"])
        else:
            print(e["body"] or e["title"])
        if r.get("metrics"):
            print("\nчисла (%d из %d; все — `chron.py metrics --entry %s`):" % (len(r["metrics"]), r["metrics_total"], n))
            for m in r["metrics"]:
                print("  " + fmt_metric_row(m, with_entry=False))
        for fx in r.get("metric_fixes") or []:
            print("  заменена строка #%d (%s) → #%d (%s): %s" % (fx["metric"], fx["old_ptr"], fx["replaced_by"], fx["new_ptr"], fx["reason"]))
        for gp in r.get("gaps") or []:
            print("\n%s: %s%s%s" % ("снята: числа добавлены (было «нет чисел»)" if gp.get("lifted") else "нет чисел", gp["reason"], " — " + gp["note"] if gp["note"] else "",
                                         " (%s%s)" % (gp["src"], " " + gp["src_ptr"] if gp["src_ptr"] else "") if gp["src"] else ""))
    elif "psec" in r:
        s = r["psec"]
        print("%s · %s §%s · %s%s%s" % (n, s["short"], s["num"] or "—", s["kind"], " · до счёта %s" % (s["prereg_at"] or "") if s["prereg"] else "",
                                     " · неизменяем" if s["locked"] else " · черновик"))
        if s["amends"]:
            print("поправка к PS-%d" % s["amends"])
        for f in r.get("nums", []):
            print("номер исправлен %s: «%s» — %s" % (f["created"], f["num"], f["reason"]))
        for f in r.get("flags", []):
            print("флаг исправлен %s: %s%s — %s" % (f["created"], "до счёта" if f["prereg"] else "не до счёта",
                                                  " %s" % f["prereg_at"] if f["prereg_at"] else "", f["reason"]))
        if r["amended_by"]:
            print("поправки: " + ", ".join("PS-%d" % x for x in r["amended_by"]))
        print()
        t = r.get("tr")
        if t:
            print(tr_mark(t, s["locked"]))
            sys.stdout.write(t["body"] if t["body"].endswith("\n") else t["body"] + "\n")
        else:
            print(s["body"])
    else:
        if r.get("protocol"):
            p = r["protocol"]
            print("%s — %s (%d разделов)" % (p["id"], p["title"], len(r["sections"])))
            for s in r["sections"]:
                print("  PS-%-5d %s%s %s%s" % (s["id"], "  " * max(0, s["level"] - 2), s["num"] or "", s["heading"][:100], " [до счёта]" if s["prereg"] else ""))
        if r.get("kb"):
            k = r["kb"]
            print("kb: %s · %s · %s · %s" % (k["id"], k["type"], k["status"], k["title"]))
        for p in r.get("protocols") or []:
            print("протокол: %s — %s" % (p["id"], p["title"]))
        for e in r.get("entries") or []:
            print(fmt_entry_row(e))
    print_links(r["links"])
    return 0


BINDING_NOTE = "; the Russian original is the binding text"   # an immutable («before the run») section: the translation is a reading aid only


def tr_mark(t, locked=False):
    return "[translated from the original (%s, %s)%s%s; `--orig` gives the Russian text]" % (
        t.get("author") or "—", t.get("created"), BINDING_NOTE if locked else "", "; STALE: the original changed after the translation" if t.get("stale") else "")


def print_links(l):
    if l["out"]:
        print("\nссылки:")
        for x in l["out"]:
            print("  → %-28s %-9s %s" % (x["node"], x["rel"], x["label"][:100]))
    if l["in"]:
        print("\nобратные ссылки:")
        for x in l["in"]:
            print("  ← %-28s %-9s %s" % (x["node"], x["rel"], x["label"][:100]))


def cmd_links(a):
    ref = canon_ref(a.id)
    n = call("get", list(ref) if isinstance(ref, tuple) else ref)
    print(n["node"])
    print_links(n["links"])
    return 0


def cmd_psec(a):
    if a.psec_cmd == "add":
        verify_git_links(a.link or [])
        s = {"protocol": a.protocol, "num": a.num, "heading": a.heading, "body": read_body(a), "prereg": a.prereg,
             "amends": a.amends, "after": a.after, "level": a.level, "create_title": a.new_title}
        if not s["body"].strip():
            raise ChronError("пустой раздел")
        if s["heading"] and not s["body"].lstrip().startswith("#"):
            s["body"] = "%s %s\n\n%s" % ("#" * (a.level or 3), s["heading"], s["body"])
        if not s["body"].endswith("\n"):
            s["body"] += "\n"
        if a.prereg and not drop_basis_in(a.heading, s["body"]) and not call("protocol_has_drop_basis", a.protocol):  # В-350: no «Drop basis», no pre-registration
            raise ChronError(DROP_BASIS_MSG)
        print(call("add_psec", s, [canon_ref(l) if not isinstance(canon_ref(l), tuple) else list(canon_ref(l)) for l in (a.link or [])], author(),
                   add_sec_ctx(None), parse_sections(a.section)))
    elif a.psec_cmd == "edit":
        print(call("edit_psec", a.id, read_body(a)))
    elif a.psec_cmd == "lock":
        if call("psec_lacks_drop_basis", a.id):  # В-350: `lock` makes a draft «before the run» (CHRONICLE.md): the same gate as `add --prereg`
            raise ChronError(DROP_BASIS_MSG)
        print(call("lock_psec", a.id))
    elif a.psec_cmd == "flag":
        if a.prereg == "1" and call("psec_lacks_drop_basis", a.id):
            raise ChronError(DROP_BASIS_MSG)
        print(call("flag_psec", a.id, a.prereg == "1", a.at, a.reason, author()))
    elif a.psec_cmd == "num":
        print(call("num_psec", a.id, a.num, a.reason, author()))
    return 0


def cmd_sections(a):
    """Разделы «Конфига» записей и разделов протоколов (TK-818): fill — разметить неразмеченное; stats — покрытие; set — вручную."""
    if a.sections_cmd == "fill":
        root = repo_root()
        if not root:
            raise ChronError("sections fill — из репозитория (ключи движка и карточки задач)")
        r = call("sections_fill", sec_ctx(root), bool(a.retag), bool(a.dry_run), author())
        print("%s: узлов %d, размечено сейчас %d; по разделам: %s; «—» в П-42 без ключей %d, вне П-42 %d" % (
            "dry-run" if a.dry_run else "разметка", r["nodes"], r["tagged"], ", ".join("%s %d" % kv for kv in sorted(r["by_section"].items(), key=lambda kv: -kv[1])) or "—",
            r["none_in_scope"], r["out_of_scope"]))
    elif a.sections_cmd == "set":
        print(call("sections_set", a.node, parse_sections(a.sections), author()))
    else:
        st = call("sections_stats")
        print("%-24s %8s %8s" % ("раздел", "записей", "разд.PS"))
        for sec, v in st["sections"].items():
            print("%-24s %8d %8d" % (sec, v["L"], v["PS"]))
        print("записей %d (в нескольких разделах %d), разделов протоколов %d; без разметки: записей %d, разделов %d" % (
            st["nodes"]["L"], st["multi"]["L"], st["nodes"]["PS"], st["untagged"]["L"], st["untagged"]["PS"]))
        print("«—» у записей: " + ", ".join("%s %d" % kv for kv in st["none_reasons"].items()))
    return 0


def cmd_protocol(a):
    if a.protocol_cmd == "new":
        print(call("new_protocol", a.id, a.title))
    elif a.protocol_cmd == "show":
        sys.stdout.write(call("protocol_text", a.id, tr=not a.orig)["text"])
    else:
        for p in call("protocols"):
            print("%-48s %-8s %4d разделов, до счёта %3d  %s" % (p["id"], p["short"], p["sections"], p["prereg"] or 0, p["title"][:80]))
    return 0


def sources(root, a):
    if a.paths:
        return list(a.paths)
    return list(DEFAULT_SOURCES) + protocol_files(root)


def cmd_import(a):
    root = repo_root()
    if not root:
        raise ChronError("import-md — из репозитория")
    paths = sources(root, a)
    kb_nodes = load_kb_nodes(root)
    amap = archive_map(root, paths)
    amap.update(dict(x.split("=", 1) for x in (a.read_from or [])))
    docs = build_docs(root, paths, kb_nodes, Git(root), amap)
    expect = {d["path"]: sum(1 for c in d["chunks"] if c["kind"] != "frame") for d in docs}
    if a.dry_run:
        for d in docs:
            print("%-60s строк %4d  рамок %3d" % (d["path"], expect[d["path"]], sum(1 for c in d["chunks"] if c["kind"] == "frame")))
        return 0
    st = call("import_docs", docs, [list(n) for n in kb_nodes])
    bad = 0
    tot = {"rows": 0, "new": 0, "reused": 0, "amended": 0, "links": 0, "unresolved": 0}
    for d in docs:
        s = st[d["path"]]
        for k in tot:
            tot[k] += s.get(k, 0)
        same = s["back_sha256"] == d["sha256"]
        if not same or s["rows"] != expect[d["path"]]:
            bad += 1
        if a.verbose or not same:
            print("%-60s в файле %4d → строк %4d (новых %d, совпало %d, поправок %d) ссылок %d  байт в байт: %s"
                  % (d["path"], expect[d["path"]], s["rows"], s["new"], s["reused"], s["amended"], s["links"], "да" if same else "НЕТ"))
    unres = {}
    for d in docs:
        for k, v in st[d["path"]].get("unresolved_by", {}).items():
            unres[k] = unres.get(k, 0) + v
    if unres:
        print("неразрешённые упоминания по видам: " + ", ".join("%s %d" % kv for kv in sorted(unres.items(), key=lambda kv: -kv[1])))
    unver = sum(c.get("unverified", 0) for d in docs for c in d["chunks"] if c["kind"] != "frame")
    print("перенос: файлов %d, строк %d (новых %d, совпало %d, поправок %d), ссылок %d, неразрешённых упоминаний %d, коммитов/файлов не найдено в git %d;"
          " восстановлено байт в байт %d из %d"
          % (len(docs), tot["rows"], tot["new"], tot["reused"], tot["amended"], tot["links"], tot["unresolved"], unver, len(docs) - bad, len(docs)))
    return 1 if bad else 0


def cmd_export(a):
    sys.stdout.write(call("reconstruct", a.path))
    return 0


def cmd_sync_kb(a):
    root = repo_root()
    print("kb: узлов %d" % call("sync_kb", [list(n) for n in load_kb_nodes(root)]))
    return 0


def cmd_check(a):
    """Целостность: БД (битые ссылки на записи/разделы/протоколы/карточки, триггеры, FTS, снимки) + коммиты и файлы по git. Код 1 при ошибках."""
    issues = list(call("check_db", full=bool(a.full)))
    root = repo_root()
    links = call("links_all")
    gitl = [(s, d) for s, d, _ in links if node_kind(d) in ("commit", "file")]
    cut_hit = []   # TK-993: (what, label) — the file was deleted by a recorded cut; not an error, a separate count
    if root:
        g = Git(root)
        moves = call("file_moves")
        ok = g.commits([d[7:] for _, d in gitl if d.startswith("commit:")])
        for s, d in gitl:
            if d.startswith("commit:") and not ok.get(d[7:]):
                issues.append("битая ссылка: %s → %s (нет в git)" % (s, d))
            elif d.startswith("file:") and not file_present(g, d[5:], moves):
                lab = removed_by_cut(g, d[5:], RECORDED_CUTS)
                if lab:
                    cut_hit.append(("%s → %s" % (s, d), lab))
                else:
                    issues.append("битая ссылка: %s → %s (нет в git)" % (s, d))
        msrc = call("metrics_sources")
        okc = g.commits([c for _, c in msrc if c])
        for src, c in msrc:
            path = re.sub(r":\d+(-\d+)?$", "", src)
            if not file_present(g, path, moves) and not (c and okc.get(c) and g.at(c, path)):
                lab = removed_by_cut(g, path, RECORDED_CUTS)
                if lab:
                    cut_hit.append(("число: %s" % src, lab))
                else:
                    issues.append("число: файла нет в git: %s" % src)
            if c and not okc.get(c):
                issues.append("число: коммита нет: %s (%s)" % (c, src))
    else:
        print("chron: не в репозитории — ссылки на коммиты и файлы (%d) не проверены" % len(gitl), file=sys.stderr)
    new_db, old_db = call("drop_basis_report")
    for n, pr in new_db:
        issues.append("В-350: %s (%s) is pre-registered since %s and the protocol has no «Drop basis» section" % (n, pr, DROP_BASIS_FROM))
    if old_db:
        print("warning: %d pre-registered sections (registered before %s) are in protocols with no «Drop basis» section (В-350; not an error)" % (len(old_db), DROP_BASIS_FROM))
    for i in issues:
        print(i)
    if cut_hit:
        per = {}
        for _, lab in cut_hit:
            per[lab] = per.get(lab, 0) + 1
        print("removed by a recorded cut: %d (%s)" % (len(cut_hit), ", ".join("%s: %d" % kv for kv in sorted(per.items()))))
        if getattr(a, "cuts", False):
            for what, lab in cut_hit:
                print("  [%s] %s" % (lab, what))
    print("chron check: ссылок %d, ошибок %d" % (len(links), len(issues)))
    return 1 if issues else 0


def cmd_relink(a):
    """Перенос файла / каталога в git (TK-704): ссылки file: и источники чисел остаются как записаны, `check` находит файл по новому пути.
    Только после коммита переноса: новый путь должен быть в git. Пары — `OLD NEW` или файл `--from` (строка «старый<TAB>новый»); `--dry-run` — только счёт затронутого."""
    pairs = []
    if a.old:
        pairs.append(norm_move(a.old, a.new or ""))
    if a.src:
        for ln in Path(a.src).read_text(encoding="utf-8").splitlines():
            if ln.strip() and not ln.lstrip().startswith("#"):
                parts = ln.split("\t") if "\t" in ln else ln.split()
                if len(parts) != 2:
                    raise ChronError("строка «%s»: нужно «старый<TAB>новый»" % ln)
                pairs.append(norm_move(*parts))
    if not pairs:
        raise ChronError("relink: пары не заданы (OLD NEW или --from файл)")
    root = repo_root()
    if root and not a.no_verify:
        g = Git(root)
        bad = [n for _, n in pairs if not g.file_ok(n)]
        if bad:
            raise ChronError("нового пути нет в git (сначала закоммитить перенос): %s" % ", ".join(bad[:5]))
    known = {o: n for o, n in call("file_moves")}
    links = {(s, d) for s, d, _ in call("links_all") if d.startswith("file:")}
    msrc = {re.sub(r":\d+(-\d+)?$", "", src) for src, _ in call("metrics_sources")}
    tot_l = tot_m = 0
    for old, new in pairs:
        n_l = sum(1 for _, d in links if move_under(PATH_TAIL_RE.match(d[5:]).group(1), old))
        n_m = sum(1 for p in msrc if move_under(p, old))
        tot_l, tot_m = tot_l + n_l, tot_m + n_m
        print("%s → %s: ссылок file: %d, источников чисел %d%s" % (old, new, n_l, n_m, " (уже записан)" if known.get(old) == new else ""))
    print("пар %d, ссылок file: %d, источников чисел %d" % (len(pairs), tot_l, tot_m))
    if not a.dry_run:
        r = call("relink", [list(p) for p in pairs], a.reason, author())
        print("записано переносов новых %d, уже были %d" % (r["new"], r["same"]))
    return 0


def cmd_optimize(a):
    """Индексы под запросы (TK-704): создаются недостающие и удаляется заменённый. Каждый индекс — отдельная транзакция, на время сборки запись в БД ждёт
    (окно ≈ 1 мин на индекс на 4,7 ГБ) — запускать в тихое окно, когда писатели не идут. `--dry-run` — только что будет сделано."""
    r = call("optimize", dry_run=bool(a.dry_run))
    for name, what, secs in r["steps"]:
        print("%-16s %-9s%s" % (name, what, "" if what in ("есть", "создастся", "удалится") else " %.1f с" % secs))
    print("БД: %.1f → %.1f МБ%s" % (r["mb_before"], r["mb_after"], " (dry-run)" if a.dry_run else ""))
    return 0


def cmd_stats(a):
    for k, v in call("stats").items():
        print("%-18s %s" % (k, v))
    return 0


def id_ranges(ids):
    out, s = [], None
    for i, x in enumerate(ids):
        if s is None:
            s = x
        if i + 1 == len(ids) or ids[i + 1] != x + 1:
            out.append("L-%d" % s if s == x else "L-%d…%d" % (s, x))
            s = None
    return ", ".join(out)


def cmd_fields(a):
    r = call("fields_report")
    print("перенесённых записей %d; заполнено: %s" % (r["total"], ", ".join("%s %d" % kv for kv in r["filled"].items())))
    for f, rs in r["why"].items():
        for reason, ids in sorted(rs.items(), key=lambda kv: -len(kv[1])):
            print("  %-9s пусто %3d — %s%s" % (f, len(ids), reason, (": " + id_ranges(ids)) if a.ids else ""))
    return 0


BACKUP_JSONL = ("protocol", "entry", "psec", "psec_flag", "psec_num", "metric", "metric_gap", "metric_fix", "link", "doc", "chunk", "kb_node", "tr", "hyp", "hyp_alias", "hyp_log", "fmap_run", "fmap", "fmap_concl", "fmap_month")


def slim_copy(db, dst):
    """Летопись без клеток бэктеста (TK-704): новая БД текущей схемы + все таблицы живой, кроме строк metric с ckey (клетки — 4+ ГБ, пересчитываются;
    их полный снимок — раз в неделю). Одна транзакция чтения живой БД; счётчики таблиц сверяются. → {таблица: строк}."""
    conn = connect(dst)
    try:
        conn.execute("PRAGMA foreign_keys=OFF")  # infl_obs.cell / infl_inter.cell refer to cells that are not in the trimmed copy
        conn.execute("ATTACH DATABASE ? AS live", (str(db),))
        conn.execute("BEGIN")
        tables = [r[0] for r in conn.execute("SELECT name FROM main.sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE 'fts_%' AND name <> 'fts'")]
        counts = {}
        conn.execute("DELETE FROM main.meta")   # the new DB holds the boundary rows of its own migration (v17); the live ones are copied below
        for t in tables:
            cols = ", ".join(r[1] for r in conn.execute("PRAGMA main.table_info(%s)" % t))
            where = " WHERE ckey IS NULL" if t == "metric" else ""
            conn.execute("INSERT INTO main.%s (%s) SELECT %s FROM live.%s%s" % (t, cols, cols, t, where))
            counts[t] = conn.execute("SELECT count(*) FROM main.%s" % t).fetchone()[0]
            if t != "metric" and counts[t] != conn.execute("SELECT count(*) FROM live.%s" % t).fetchone()[0]:
                raise ChronError("урезанная копия: в таблице %s строк не столько, сколько в БД" % t)
        conn.execute("INSERT INTO main.fts(node, title, body) SELECT node, title, body FROM live.fts")
        counts["fts"] = conn.execute("SELECT count(*) FROM main.fts").fetchone()[0]
        conn.execute("INSERT INTO main.fts_tr(node, title, body) SELECT node, title, body FROM live.fts_tr")   # TK-838
        counts["fts_tr"] = conn.execute("SELECT count(*) FROM main.fts_tr").fetchone()[0]
        conn.execute("COMMIT")
        conn.execute("DETACH DATABASE live")
        if conn.execute("PRAGMA integrity_check").fetchone()[0] != "ok":
            raise ChronError("урезанная копия не прошла integrity_check")
        conn.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        conn.execute("PRAGMA journal_mode=DELETE")
        return counts
    finally:
        conn.close()


def cmd_backup(a):
    """Снимок БД + JSONL → каталог (srv). Каждую ночь — летопись без клеток бэктеста (десятки МБ) и её JSONL; полная копия с клетками — в день
    недели `--full-day` или с `--full` (4+ ГБ: хранится `--keep-full` штук). С --box — rsync в Storage Box. TK-704: до этого каждую ночь писалась полная копия."""
    db = local_db()
    if not db:
        raise ChronError("backup — на srv (рядом с БД)")
    out = Path(a.dir)
    out.mkdir(parents=True, exist_ok=True)
    day = datetime.datetime.now(TZ)
    stamp = day.strftime("%Y-%m-%d")
    connect(db, ro=True).close()  # old schema — migrate before copying
    dst = out / ("chron-%s.sqlite" % stamp)
    for f in (dst, Path(str(dst) + "-wal"), Path(str(dst) + "-shm")):
        if f.exists():
            f.unlink()
    tmp = Path(str(dst) + ".tmp")
    for f in (tmp, Path(str(tmp) + "-wal"), Path(str(tmp) + "-shm")):
        if f.exists():
            f.unlink()
    n = slim_copy(db, tmp)
    jl = out / ("chron-%s.jsonl" % stamp)
    chk = sqlite3.connect(str(tmp))
    chk.row_factory = sqlite3.Row
    with open(str(jl) + ".tmp", "w", encoding="utf-8") as f:
        for t in BACKUP_JSONL:
            for r in chk.execute("SELECT * FROM %s" % t):
                f.write(json.dumps({"t": t, **dict(r)}, ensure_ascii=False) + "\n")
    chk.close()
    os.replace(str(tmp), str(dst))
    os.replace(str(jl) + ".tmp", str(jl))
    print("backup: %s (записей %d, разделов %d, ссылок %d, чисел без клеток %d, %.1f МБ)" % (
        dst, n["entry"], n["psec"], n["link"], n["metric"], dst.stat().st_size / 1e6))
    if a.full or day.weekday() == a.full_day:
        full = out / ("chron-full-%s.sqlite" % stamp)
        src = connect(db, ro=True)
        ftmp = Path(str(full) + ".tmp")
        if ftmp.exists():
            ftmp.unlink()
        dstc = sqlite3.connect(str(ftmp))
        src.backup(dstc)
        dstc.close()
        src.close()
        chk = sqlite3.connect(str(ftmp))
        ok = chk.execute("PRAGMA integrity_check").fetchone()[0]
        chk.close()
        if ok != "ok":
            raise ChronError("полная копия не прошла integrity_check: %s" % ok)
        os.replace(str(ftmp), str(full))
        print("backup full: %s (%.1f ГБ)" % (full, full.stat().st_size / 1e9))
    for pat, keep in (("chron-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].sqlite", a.keep), ("chron-full-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].sqlite", a.keep_full)):
        for old in sorted(out.glob(pat))[:-keep]:
            old.unlink()
            j = old.with_suffix(".jsonl")
            if j.exists():
                j.unlink()
    if a.box:
        r = subprocess.run(["rsync", "-a", "--delete", "-e", "ssh -F /root/.ssh/config", str(out) + "/", a.box], capture_output=True, text=True)
        if r.returncode:
            raise ChronError("rsync в Storage Box: %s" % r.stderr[-400:])
        print("box: %s" % a.box)
    return 0


# ───────────────────────── translations (TK-838 / В-249) ─────────────────────────

TR_FIELDS = ("title", "hypothesis", "body")
TR_REF = re.compile(r"^(?:L|PS)-\d+$")


def tr_tools():
    sys.path.insert(0, str(HERE))
    try:
        import translate_check
        import translate_units
        return translate_units, translate_check
    finally:
        sys.path.pop(0)


def tr_owner_quote(q, src):
    """A Cyrillic «…» that must stay verbatim: the line of the original names the owner (владел / owner), or the quote is a sentence (≥ 5 words)."""
    tu, _ = tr_tools()
    if len(q.split()) >= 5:
        return True
    return any(("«%s»" % q) in ln and tu.OWNER_WORD.search(ln) for ln in src.split("\n"))


def tr_check(src, dst):
    """Differences between an original text and its translation that make the translation refused ([] = accepted): numbers byte for byte (В-251), identifiers,
    code, paths, links, identifier-like tokens, the structure lines, the owner's quotes, no Russian prose left (a Russian label stays inside «…»)."""
    tu, tc = tr_tools()
    out = tu.protected_diff(src, dst, False)
    a, _ = tc.extract(src, False)
    b, res = tc.extract(dst, True)
    for tok, n in (a["structure"] - b["structure"]).items():
        out.append("structure lost x%d: %s" % (n, tok))
    for tok, n in (b["structure"] - a["structure"]).items():
        out.append("structure added x%d: %s" % (n, tok))
    for i, sa, sb, same in tc.exact_number_diff(src, dst):
        if not same:
            out.append("numbers (byte for byte) line %d: original %s, translation %s" % (i, sa[:8], sb[:8]))
    for q in tu.lost_quotes(src, dst):
        if tr_owner_quote(q, src):
            out.append("quote lost (stays verbatim in Russian): «%s»" % q[:80])
    src_tok = {f for ln in src.splitlines() for t in tc.cyr_tokens(ln) for f in tc.token_forms(t)}
    for i, line in res:
        left = [t for t in tc.cyr_tokens(line) if not tr_label_ok(t, src_tok, tc)]
        if left:
            out.append("Russian left, line %d: %s [left: %s]" % (i, line[:100], " ".join(left[:6])))
    return out


def tr_label_ok(tok, src_tok, tc):
    """A Cyrillic token that may stay: a label as the original writes it (`В0`, `Э200`, `А`, `ρ_ось`) — at most 2 Cyrillic letters plus a digit / upper case,
    or an identifier with an underscore — and the original has the same token. A plain Russian word (`и`, `при`) never stays."""
    return any(f in src_tok and re.search(r"[0-9_]|[А-ЯЁ]", f) and (len(tc.CYR.findall(f)) <= 2 or "_" in f) for f in tc.token_forms(tok))


def tr_read(path):
    with open(path, encoding="utf-8", newline="") as fh:   # no newline translation: the sha of the original is of its exact characters
        return fh.read()


def tr_nodes_from(a):
    nodes = []
    for x in a.nodes or []:
        nodes += [t for t in re.split(r"[\s,]+", x) if t]
    if a.nodes_file:
        nodes += [t for t in re.split(r"[\s,]+", Path(a.nodes_file).read_text(encoding="utf-8")) if t]
    if a.used:   # data/translate/used.tsv (tools/translate_used.py): kind, key, opens, sessions, chars, cyrillic — the chronicle rows opened by ≥ N sessions
        for ln in Path(a.used).read_text(encoding="utf-8").splitlines()[1:]:
            c = ln.split("\t")
            if len(c) >= 4 and c[0] == "chron" and TR_REF.match(c[1]) and int(c[3] or 0) >= a.min_sessions and c[1] not in nodes:
                nodes.append(c[1])
    bad = [n for n in nodes if not TR_REF.match(n)]
    if bad:
        raise ChronError("not an entry / section: %s" % ", ".join(bad))
    return nodes


def cmd_tr(a):
    if a.tr_cmd == "sizes":
        for k, v in call("tr_sizes").items():
            print("%-16s rows %5d  chars %9d  Cyrillic %9d" % (k, v["rows"], v["chars"], v["cyrillic"]))
    elif a.tr_cmd == "stats":
        st = call("tr_stats")
        print("%-16s %8s %11s %6s" % ("", "total", "translated", "stale"))
        for k in ("entries", "sections", "sections_locked", "protocols"):
            v = st[k]
            print("%-16s %8d %11d %6d  %s" % (k, v["total"], v["translated"], v["stale"], "%.0f %%" % (100.0 * v["translated"] / v["total"]) if v["total"] else "—"))
        print("rows in tr: %d (a re-translation adds a row; the last one wins)" % st["rows"])
    elif a.tr_cmd == "export":
        out = Path(a.out)
        nodes = tr_nodes_from(a) or (call("tr_nodes", True) if a.missing else [])
        if not nodes:
            raise ChronError("no nodes: give --nodes / --nodes-file / --used or --missing")
        orig = call("tr_originals", nodes)
        (out / "ru").mkdir(parents=True, exist_ok=True)
        man, chars, skipped = {}, 0, []
        for n in nodes:
            o = orig[n]
            if o is None:
                raise ChronError("no such node: %s" % n)
            if o["translated"] and not o["stale"] and not a.redo:
                skipped.append(n)
                continue
            fields = [f for f in TR_FIELDS if (o[f] or "").strip()]
            for f in fields:
                with open(out / "ru" / ("%s.%s.txt" % (n, f)), "w", encoding="utf-8", newline="") as fh:
                    fh.write(o[f])
                chars += len(o[f])
            man[n] = {"sha": o["sha"], "fields": fields, "chars": sum(len(o[f]) for f in fields), "locked": o["locked"]}
        (out / "manifest.json").write_text(json.dumps({"nodes": man}, ensure_ascii=False, indent=1), encoding="utf-8")
        print("export: %d nodes, %d chars → %s (already translated, skipped: %d)" % (len(man), chars, out, len(skipped)))
    elif a.tr_cmd == "import":
        d = Path(a.dir)
        man = json.loads((d / "manifest.json").read_text(encoding="utf-8"))["nodes"]
        rows, refused, pending = [], [], 0
        for n, m in man.items():
            src, dst = {}, {}
            for f in m["fields"]:
                src[f] = tr_read(d / "ru" / ("%s.%s.txt" % (n, f)))
                fp = d / "en" / ("%s.%s.txt" % (n, f))
                if fp.exists():
                    dst[f] = tr_read(fp)
            if not dst:
                pending += 1
                continue
            if tr_sha({k: src.get(k) for k in TR_FIELDS}) != m["sha"]:
                refused.append((n, ["the exported original was edited in ru/ (sha differs from the manifest)"]))
                continue
            miss = [f for f in m["fields"] if f not in dst]
            if miss:
                refused.append((n, ["no translation file for: " + ", ".join(miss)]))
                continue
            row = {"node": n, "lang": "en", "orig_sha": m["sha"]}
            bad = []
            for f in m["fields"]:
                t = dst[f].replace("\r\n", "\n")
                t = t.rstrip("\n") + ("\n" if src[f].endswith("\n") else "")   # the translation ends as the original ends
                row[f] = t
                bad += ["%s: %s" % (f, x) for x in tr_check(src[f].replace("\r\n", "\n"), t)]
            if bad:
                refused.append((n, bad))
            else:
                rows.append(row)
        for n, why in refused:
            print("REFUSED %s" % n)
            for w in why[:12]:
                print("    " + w)
        if a.dry_run:
            print("dry-run: accepted %d, refused %d, pending %d" % (len(rows), len(refused), pending))
        else:
            r = call("tr_put", rows, author()) if rows else {"new": 0, "same": 0, "refused": []}
            for n, why in r["refused"]:
                print("REFUSED by the store %s: %s" % (n, why))
            print("import: new %d, same %d, refused by the check %d, refused by the store %d, pending %d" % (r["new"], r["same"], len(refused), len(r["refused"]), pending))
            refused = refused + r["refused"]
        return 1 if refused else 0
    return 0


# ───────────────────────── the hypothesis bank (TK-970) ─────────────────────────

HYP_OPT = (("title", "--title"), ("class", "--class"), ("era", "--era"), ("source", "--source"), ("src_date", "--date"), ("found_by", "--found-by"),
           ("status", "--status"), ("verdict", "--verdict"), ("next_step", "--next"), ("notes", "--notes"), ("fable_reval", "--fable-reval"),
           ("vessel", "--vessel"), ("task", "--task"))


def hyp_fields_of(a):
    return {k: getattr(a, k) for k, _ in HYP_OPT if getattr(a, k, None) is not None}


def hyp_line(r):
    return "%-6s %-11s %-24s %s%s" % (r["id"], r["status"], (r.get("found_by") or "—")[:24], r["title"],
                                      ("  [%s]" % r["aliases"]) if r.get("aliases") else "")


def hyp_read_tsv(path):
    """TSV with a header: the first column — H-NNN or an alias (ref / id / alias), the others — field names (fable_reval, status, next_step, notes …)
    or «aliases» (added, «;»-separated). An empty cell — no change."""
    text = sys.stdin.read() if path == "-" else Path(path).read_text(encoding="utf-8")
    lines = [l for l in text.splitlines() if l.strip()]
    if not lines:
        raise ChronError("hyp set --from: an empty file")
    head = [h.strip() for h in lines[0].split("\t")]
    for h in head[1:]:
        if h not in HYP_FIELDS and h != "aliases":
            raise ChronError("hyp set --from: unknown column %s (fields: %s, aliases)" % (h, ", ".join(HYP_FIELDS)))
    items = []
    for i, l in enumerate(lines[1:], 2):
        cells = l.split("\t")
        if len(cells) > len(head):
            raise ChronError("hyp set --from: line %d has more cells than the header" % i)
        cells += [""] * (len(head) - len(cells))
        f = {h: c.strip() for h, c in zip(head[1:], cells[1:]) if c.strip() and h != "aliases"}
        al = [x.strip() for h, c in zip(head[1:], cells[1:]) if h == "aliases" for x in c.split(";") if x.strip()]
        items.append({"ref": cells[0].strip(), "fields": f, "add_aliases": al})
    return items


def cmd_hyp(a):
    c = a.hyp_cmd
    if c == "add":
        f = hyp_fields_of(a)
        if not f.get("title"):
            raise ChronError("hyp add: --title is required")
        print(call("hyp_add", f, a.alias or [], author=author()))
        return 0
    if c == "import":
        rows = json.loads(Path(a.file).read_text(encoding="utf-8"))
        if not isinstance(rows, list):
            raise ChronError("hyp import: a JSON array of rows is expected")
        res = call("hyp_import", rows, author=author(), dry_run=bool(a.dry_run))
        print("hyp import%s: new %d, already in the bank %d" % (" (dry run)" if a.dry_run else "", res["new"], res["same"]))
        return 0
    if c == "list":
        rows = call("hyp_list", {"status": a.status, "class": a.cls, "era": a.era, "found_by": a.found_by, "q": a.q, "vessel": a.vessel})
        if a.json:
            print(json.dumps(rows, ensure_ascii=False, indent=1))
            return 0
        for r in rows[:a.n] if a.n else rows:
            print(hyp_line(r))
        cnt = {}
        for r in rows:
            cnt[r["status"]] = cnt.get(r["status"], 0) + 1
        print("— %d rows: %s" % (len(rows), " · ".join("%s %d" % (s, cnt[s]) for s in HYP_STATUSES if s in cnt)))
        return 0
    if c == "show":
        r = call("hyp_get", a.id)
        if a.json:
            print(json.dumps(r, ensure_ascii=False, indent=1))
            return 0
        print("%s · %s" % (r["id"], r["title"]))
        for k, label in (("status", "status"), ("class", "class"), ("era", "era"), ("found_by", "found by"), ("source", "source"), ("src_date", "date"),
                         ("vessel", "vessel"), ("task", "task"), ("verdict", "verdict"), ("next_step", "next step"), ("fable_reval", "Fable re-validation"), ("notes", "notes"), ("aliases", "aliases")):
            print("  %-20s %s" % (label, r.get(k) or "—"))
        print("  history:")
        for x in r["log"]:
            print("    %s %s %s: %s → %s" % (x["created"][:16], x["author"] or "—", x["field"], x["old"] if x["old"] is not None else "—", x["new"] if x["new"] is not None else "—"))
        return 0
    if c == "set":
        if a.src:
            if a.id or hyp_fields_of(a) or a.alias or a.move_alias:
                raise ChronError("hyp set --from: no id and no field flags together with the file")
            items = hyp_read_tsv(a.src)
        else:
            if not a.id:
                raise ChronError("hyp set: give H-NNN (or an alias) or --from file.tsv")
            items = [{"ref": a.id, "fields": hyp_fields_of(a), "add_aliases": a.alias or [], "move_aliases": a.move_alias or []}]
        res = call("hyp_set_many", items, author=author(), dry_run=bool(a.dry_run))
        n = sum(1 for r in res if r["changed"])
        for r in res:
            if r["changed"]:
                print("%s: %s" % (r["id"], ", ".join(r["changed"])))
        print("hyp set%s: rows %d, changed %d" % (" (dry run)" if a.dry_run else "", len(res), n))
        return 0
    if c == "stats":
        fc = call("hyp_facets")
        print("hypotheses %d: %s" % (fc["total"], " · ".join("%s %d" % (s, fc["counts"][s]) for s in HYP_STATUSES if s in fc["counts"])))
        return 0
    raise ChronError("hyp: unknown command %s" % c)


def cmd_known(a):
    """TK-1066: one screen per vessel — every status group, dropped and «не работает» included (a worse-by-profit variant is material to reason over, never hidden).
    TK-1082: every row carries era / class (stored fields) and the dates made / derived L-verdict (empty = one of three labelled states); `--unassigned` lists the rows with no vessel."""
    cut = lambda t, n: (t if len(t) <= n else t[:n - 1] + "…")
    tag = lambda r: "era %s · class %s · made %s · derived L-verdict %s" % (r.get("era") or "—", r.get("class") or "—", r.get("made") or "—",
                                                                         r.get("last_verdict") or r.get("last_verdict_note") or "—")
    legend = ("columns: era / class = the stored hyp.era / hyp.class («—» = empty); made = hyp.src_date, the date in the source («—» = empty); "
              "derived L-verdict = NOT a stored field: the newest date of the L-N entries named in hyp.verdict; no date is shown as «no verdict» (hyp.verdict empty) · "
              "«verdict without L-N» (TK- / PS- ids only, no dated entry) · «L-N without a date» (an L-N id with no entry date)")
    if a.unassigned:
        k = call("known_unassigned")
        if a.json:
            print(json.dumps(k, ensure_ascii=False, indent=1))
            return 0
        print("unassigned: %d hypothesis rows without a vessel, of %d" % (len(k["rows"]), k["total"]))
        print(legend)
        for r in k["rows"]:
            print("  %-6s %-12s %s | %s" % (r["id"], r["status"], cut(r["title"], 90), tag(r)))
        for key in ("status", "era", "class"):
            cnt = {}
            for r in k["rows"]:
                cnt[r.get(key) or "—"] = cnt.get(r.get(key) or "—", 0) + 1
            print("by %s: %s" % (key, " · ".join("%s %d" % kv for kv in sorted(cnt.items(), key=lambda kv: (-kv[1], kv[0])))))
        cnt = {}
        for r in k["rows"]:
            x = "dated" if r.get("last_verdict") else r.get("last_verdict_note") or "—"
            cnt[x] = cnt.get(x, 0) + 1
        print("by derived L-verdict: %s" % " · ".join("%s %d" % kv for kv in sorted(cnt.items(), key=lambda kv: (-kv[1], kv[0]))))
        return 0
    k = call("known", a.vessel)
    if a.json:
        print(json.dumps(k, ensure_ascii=False, indent=1))
        return 0
    n_all = sum(len(v) for v in k["groups"].values())
    print("vessel %s: %d hypothesis rows, %d tagged entries" % (k["vessel"], n_all, len(k["entries"])))
    print(legend)
    order = list(Store.KNOWN_GROUPS) + [s for s in k["groups"] if s not in Store.KNOWN_GROUPS]
    for st in order:
        rows = k["groups"].get(st) or []
        if not rows:
            continue
        print("\n%s (%d)%s" % (st, len(rows), "" if st in Store.KNOWN_GROUPS else " — other status"))
        for r in rows:
            print("  %-6s %s | %s | %s | next: %s" % (r["id"], cut(r["title"], 70), r.get("verdict") or "—", tag(r), cut((r.get("next_step") or "—").replace("\n", " "), 80)))
    if k["entries"]:
        print("\nentries tagged: " + " ".join("L-%d%s" % (e["id"], "(%s)" % e["verdict"] if e.get("verdict") else "") for e in k["entries"]))
    print("unassigned: %d (hypothesis rows without a vessel, of %d)" % (k["unassigned"], k["total"]))
    return 0


def cmd_migrate(a):
    """TK-1066: bring the DB to the current schema (opening it does it; a current DB is left as it is) and print what is there. Idempotent."""
    i = call("schema_info")
    ok = "vessel" in i["entry"] and "vessel" in i["hyp"] and "task" in i["hyp"]
    print("chron schema v%d (code v%d): entry.vessel %s, hyp.vessel %s, hyp.task %s; rows older than L-%s / H-%s need no vessel" % (
        i["version"], SCHEMA_VERSION, "vessel" in i["entry"], "vessel" in i["hyp"], "task" in i["hyp"],
        i["meta"].get("vessel_after_entry", "?"), i["meta"].get("vessel_after_hyp", "?")))
    return 0 if ok and i["version"] == SCHEMA_VERSION else 1


def fmap_line(r):
    def yr(y):
        if r.get("y%s_months" % y) is None:
            return "—"
        g = lambda k: r.get("y%s_%s" % (y, k)) or 0
        return "1 %+d·%+.0f 2 %+d·%+.0f 3 %+.0f 4 %+d·%+.0f = %+.2f %%/mo" % (g("st_n"), g("st_usd"), g("sm_n"), g("sm_usd"), g("sz_usd"), g("w_n"), g("w_usd"), g("pct"))
    return "%-6s %-11s %-12s %s" % (r["hyp"], r["claim"], r["cell"], r.get("item") or "— no stored trades") + "".join(
        "\n         %s: %s" % kv for kv in (("2025", yr("25")), ("2026", yr("26")), ("paid", "%s · both years: %s" % (r.get("paid") or "—", r.get("sep") or "—"))))


def cmd_map(a):
    c = a.map_cmd
    if c == "import":
        payload = json.loads(Path(a.file).read_text(encoding="utf-8"))
        res = call("fmap_import", payload, author=author(), dry_run=bool(a.dry_run))
        print("map import%s: run %s, rows %d, conclusions %d" % (" (dry run)" if a.dry_run else "", res["run"], res["rows"], res["concl"]))
        return 0
    if c == "runs":
        for r in call("fmap_runs"):
            print("run %d  %s  %s  rows %d  %s" % (r["id"], r["created"][:16], r["author"] or "—", r["n"], r["note"] or ""))
        return 0
    if c in ("list", "show"):
        f = {"run": a.run, "claim": getattr(a, "claim", None), "cell": getattr(a, "cell", None), "q": getattr(a, "q", None), "main": getattr(a, "main", False)}
        if c == "show":
            f["hyp"] = a.id
        res = call("fmap_list", f)
        if a.json:
            print(json.dumps(res, ensure_ascii=False, indent=1))
            return 0
        if not res["run"]:
            print("map: empty")
            return 0
        for r in res["rows"]:
            print(fmap_line(r))
            if c == "show":
                for k, v in (("check", r.get("cell_check")), ("source", r.get("source")), ("note", r.get("note"))):
                    print("         %s: %s" % (k, v or "—"))
        cnt = {}
        for r in res["rows"]:
            cnt[r["cell"]] = cnt.get(r["cell"], 0) + 1
        print("— run %d: %d rows; %s" % (res["run"], len(res["rows"]), " · ".join("%s %d" % (k, cnt[k]) for k in FMAP_CELLS if k in cnt)))
        if c == "list" and a.concl:
            for x in res["concl"]:
                print("[%s] %s" % (x["kind"], x["text"]))
        return 0
    raise ChronError("map: unknown command %s" % c)


# ───────────────────────── main ─────────────────────────

def main(argv=None):
    p = argparse.ArgumentParser(prog="chron", description="летопись выводов и протоколов (SQLite на srv)")
    sp = p.add_subparsers(dest="cmd", required=True)

    def flt(s, q=False):
        if q:
            s.add_argument("query", nargs="?" if q == "opt" else None, default="")
        s.add_argument("--project")
        s.add_argument("--task")
        s.add_argument("--verdict", help="работает | не работает | не ясно | описательно | — (не размечено)")
        s.add_argument("--kind")
        s.add_argument("--since", help="ГГГГ-ММ-ДД")
        s.add_argument("--until", help="ГГГГ-ММ-ДД")
        s.add_argument("-n", type=int, default=50)
        s.add_argument("--orig", action="store_true", help="the Russian originals (default: the English translation where it exists)")

    s = sp.add_parser("add", help="новая запись (неизменяемая)")
    s.add_argument("--title", required=True)
    s.add_argument("--kind", default="verdict", choices=KINDS)
    s.add_argument("--task")
    s.add_argument("--project", help="П-NN / G-NNN")
    s.add_argument("--hyp", help="гипотеза")
    s.add_argument("--verdict", type=verdict_norm, choices=VERDICTS, help="работает | не работает | не ясно | описательно (also: works | does not work | unclear | descriptive)")
    s.add_argument("--usd", type=float, help="$ на ставку 500 $")
    s.add_argument("--trades", type=int)
    s.add_argument("--sharpe", type=float)
    g = s.add_mutually_exclusive_group()
    g.add_argument("--same-data", action="store_true", help="найдено на этих данных")
    g.add_argument("--not-same-data", action="store_true")
    s.add_argument("--body")
    s.add_argument("--body-file", help="файл с текстом; «-» — stdin")
    s.add_argument("--link", action="append", help="L-N, PS-N, «P-42 §13.28», TK-NNN, В-NNN, карточка kb, SHA коммита, путь файла (повторяемо)")
    s.add_argument("--corrects", help="L-N: эта запись исправляет ту")
    s.add_argument("--vessel", help="TK-1066, the vessel the result settles in: %s (several: comma separated; «none» — outside П-42); required for a new П-42 verdict (`chron.py check`)" % " | ".join(VESSELS))
    s.add_argument("--ts", help="когда сделано (по умолчанию — сейчас, GMT+4)")
    s.add_argument("--section", help="раздел Конфига вручную (TK-818; вместо разметки по ключам): " + " / ".join(SECTIONS + (NO_SEC,)) + "; несколько — через запятую")
    s.add_argument("--metric", action="append", help="число записи (повторяемо): «side=long; cell=L_n24; uni=h775; win=01.07–13.11; trades=181; usd=294.31;"
                   " sharpe=5.11; verdict=не ясно; same_data=1; src=файл[@коммит][#место]»; text=1 — «из текста» (src = файл:строка)")
    s.set_defaults(fn=cmd_add)
    s = sp.add_parser("find", help="поиск по тексту + фильтры")
    flt(s, q=True)
    s.add_argument("--sections", action="store_true", help="искать и в разделах протоколов")
    s.set_defaults(fn=cmd_find)
    s = sp.add_parser("list", help="список записей по фильтрам")
    flt(s, q="opt")
    s.set_defaults(fn=cmd_list, sections=False)
    s = sp.add_parser("show", help="запись / раздел / протокол / узел + ссылки")
    s.add_argument("id")
    s.add_argument("--json", action="store_true")
    s.add_argument("--orig", action="store_true", help="the Russian original (default: the English translation where it exists)")
    s.set_defaults(fn=cmd_show)
    s = sp.add_parser("links", help="ссылки узла в обе стороны")
    s.add_argument("id")
    s.set_defaults(fn=cmd_links)
    s = sp.add_parser("psec", help="разделы протоколов")
    ps = s.add_subparsers(dest="psec_cmd", required=True)
    x = ps.add_parser("add", help="новый раздел (с --prereg — сразу неизменяемый, «до счёта»)")
    x.add_argument("protocol", help="P-42 или id протокола")
    x.add_argument("--num")
    x.add_argument("--heading")
    x.add_argument("--level", type=int)
    x.add_argument("--body")
    x.add_argument("--body-file")
    x.add_argument("--prereg", action="store_true", help="записано ДО счёта: раздел неизменяем")
    x.add_argument("--amends", help="PS-N / «P-42 §13.28»: поправка к разделу")
    x.add_argument("--after", help="PS-N: поставить после раздела")
    x.add_argument("--link", action="append")
    x.add_argument("--new-title", help="создать протокол с этим заголовком, если его нет")
    x.add_argument("--section", help="раздел Конфига вручную (TK-818; вместо разметки по ключам); несколько — через запятую")
    x = ps.add_parser("edit", help="заменить текст черновика (не «до счёта»)")
    x.add_argument("id")
    x.add_argument("--body")
    x.add_argument("--body-file")
    x = ps.add_parser("lock", help="пометить «до счёта» — дальше только поправки")
    x.add_argument("id")
    x = ps.add_parser("num", help="исправить номер раздела (строка только добавляется; действует последняя)")
    x.add_argument("id")
    x.add_argument("--num", required=True)
    x.add_argument("--reason", required=True)
    x = ps.add_parser("flag", help="исправить флаг «до счёта» (строка только добавляется; действует последняя)")
    x.add_argument("id")
    x.add_argument("--prereg", choices=("0", "1"), required=True)
    x.add_argument("--at", help="когда записан до счёта (ГГГГ-ММ-ДД[THH:MM+04:00])")
    x.add_argument("--reason", required=True)
    s.set_defaults(fn=cmd_psec)
    s = sp.add_parser("sections", help="разделы Конфига у записей и разделов протоколов (TK-818): fill | stats | set")
    ps = s.add_subparsers(dest="sections_cmd", required=True)
    x = ps.add_parser("fill", help="разметить записи и разделы без разметки по ключам движка (повтор ничего не меняет)")
    x.add_argument("--retag", action="store_true", help="пересчитать и размеченные (ручной выбор не трогается)")
    x.add_argument("--dry-run", action="store_true")
    ps.add_parser("stats", help="покрытие по разделам")
    x = ps.add_parser("set", help="раздел вручную у существующей записи / раздела протокола")
    x.add_argument("node", help="L-N / PS-N")
    x.add_argument("sections", help="раздел (несколько — через запятую)")
    s.set_defaults(fn=cmd_sections)
    s = sp.add_parser("protocol", help="протоколы: list | new | show")
    ps = s.add_subparsers(dest="protocol_cmd", required=True)
    ps.add_parser("list")
    x = ps.add_parser("new")
    x.add_argument("id")
    x.add_argument("title")
    x = ps.add_parser("show", help="протокол целиком (Markdown)")
    x.add_argument("id")
    x.add_argument("--orig", action="store_true", help="the Russian originals (default: the English translation of a section where it exists, marked)")
    s.set_defaults(fn=cmd_protocol)
    s = sp.add_parser("import-md", help="перенос md в БД (JOURNAL, EXPERIMENTS, P-*.md); повторный — только новое")
    s.add_argument("paths", nargs="*")
    s.add_argument("--read-from", action="append", help="путь=откуда_читать (снимок в docs/archive)")
    s.add_argument("--dry-run", action="store_true")
    s.add_argument("-v", "--verbose", action="store_true")
    s.set_defaults(fn=cmd_import)
    s = sp.add_parser("export-md", help="восстановить перенесённый md из БД (байт в байт)")
    s.add_argument("path")
    s.set_defaults(fn=cmd_export)
    sp.add_parser("sync-kb", help="обновить узлы kb (карточки) в БД").set_defaults(fn=cmd_sync_kb)
    s = sp.add_parser("check", help="целостность и битые ссылки; код 1 при ошибках")
    s.add_argument("--full", action="store_true", help="integrity_check всей БД (с таблицей клеток ≈ 4 мин); по умолчанию — таблицы без неё")
    s.add_argument("--cuts", action="store_true", help="TK-993: перечислить ссылки на файлы, удалённые записанной чисткой (RECORDED_CUTS) — не ошибки")
    s.set_defaults(fn=cmd_check)
    s = sp.add_parser("optimize", help="индексы под запросы check / клеток (TK-704); запись ждёт на время сборки — в тихое окно")
    s.add_argument("--dry-run", action="store_true", help="что будет сделано, без изменений")
    s.set_defaults(fn=cmd_optimize)
    sp.add_parser("stats").set_defaults(fn=cmd_stats)
    s = sp.add_parser("metrics", help="числа записей (сторона × клетка × вселенная × окно): фильтры, сортировка, --coverage")
    s.add_argument("--entry", help="L-N")
    s.add_argument("--project")
    s.add_argument("--side", choices=("long", "short", "both", "—"))
    s.add_argument("--uni")
    s.add_argument("--win")
    s.add_argument("--cell", help="подстрока клетки")
    s.add_argument("--verdict", help="работает | не работает | не ясно | описательно | —")
    s.add_argument("--same-data", dest="same_data", choices=("0", "1", "—"))
    s.add_argument("--text", choices=("0", "1"), help="1 — только «из текста», 0 — только из файлов")
    s.add_argument("--min-trades", dest="min_trades", type=int)
    s.add_argument("--cells", action="store_true", help="только клетки хранилища (ckey, TK-674); без флага в общем списке их нет, по --entry показаны все")
    s.add_argument("--src", help="подстрока пути источника")
    s.add_argument("--sort", default="-date", help="usd | sharpe | trades | mean | date | entry; «-» — по убыванию")
    s.add_argument("-n", type=int, default=100)
    s.add_argument("--coverage", action="store_true", help="покрытие по проектам")
    s.set_defaults(fn=cmd_metrics)
    s = sp.add_parser("cells-lookup", help="клетки бэктеста, уже посчитанные и лежащие в БД (TK-674): сначала это, потом счёт")
    s.add_argument("--side", required=True, choices=("long", "short", "both"))
    s.add_argument("--uni", required=True)
    s.add_argument("--win", required=True)
    s.add_argument("--bin", help="md5 бинарника движка (через запятую); без него — любого")
    s.add_argument("--keys-file", required=True, help="JSON-массив ключей клеток (или по ключу в строке)")
    s.add_argument("--rows", action="store_true", help="печатать строки целиком {ключ: строка}, не только найденные ключи")
    s.set_defaults(fn=cmd_cells_lookup)
    s = sp.add_parser("cells-count", help="сколько клеток бэктеста в БД: сторона × вселенная × окно × бинарник")
    s.add_argument("--bin", help="md5 бинарника движка (через запятую)")
    s.set_defaults(fn=cmd_cells_count)
    s = sp.add_parser("metrics-import", help="числа записей из файлов результатов в git → БД (повтор не дублирует)")
    s.add_argument("--entry", action="append", help="только эти L-N")
    s.add_argument("--dry-run", action="store_true")
    s.set_defaults(fn=cmd_metrics_import)
    s = sp.add_parser("metrics-spec", help="явная опись чисел и пометок «нет чисел» (JSON в git, TK-661) → БД (повтор не дублирует)")
    s.add_argument("spec")
    s.add_argument("--dry-run", action="store_true")
    s.set_defaults(fn=cmd_metrics_spec)
    s = sp.add_parser("relink", help="перенос файла / каталога в git: ссылки file: и источники чисел находятся по новому пути (TK-704)")
    s.add_argument("old", nargs="?", help="старый путь (каталог — «/» на конце)")
    s.add_argument("new", nargs="?", help="новый путь")
    s.add_argument("--from", dest="src", help="файл пар: «старый<TAB>новый» в строке")
    s.add_argument("--reason", help="почему перенесено (например TK-705)")
    s.add_argument("--dry-run", action="store_true", help="только сколько ссылок и источников затронуто")
    s.add_argument("--no-verify", action="store_true", help="не проверять, что новый путь уже в git")
    s.set_defaults(fn=cmd_relink)
    s = sp.add_parser("fields", help="перенесённые записи: заполненные поля и почему пусто")
    s.add_argument("--ids", action="store_true", help="номера записей по каждой причине")
    s.set_defaults(fn=cmd_fields)
    s = sp.add_parser("backup", help="снимок БД без клеток + JSONL каждую ночь, полная копия раз в неделю (srv)")
    s.add_argument("--dir", default="/data/chron/backup")
    s.add_argument("--keep", type=int, default=30, help="сколько ночных копий без клеток хранить")
    s.add_argument("--keep-full", type=int, default=2, help="сколько полных копий (с клетками) хранить")
    s.add_argument("--full-day", type=int, default=6, help="день недели полной копии (0 — понедельник … 6 — воскресенье, GMT+4)")
    s.add_argument("--full", action="store_true", help="полная копия сейчас")
    s.add_argument("--box", help="rsync-цель, напр. box:chron/")
    s.set_defaults(fn=cmd_backup)
    s = sp.add_parser("tr", help="translations beside the originals (TK-838): sizes | stats | export | import")
    ps = s.add_subparsers(dest="tr_cmd", required=True)
    ps.add_parser("sizes", help="characters and Cyrillic characters of the texts a translation covers")
    ps.add_parser("stats", help="translated / total: entries, sections (before-the-run ones too), protocols")
    x = ps.add_parser("export", help="the originals of nodes as files <dir>/ru/<node>.<field>.txt + manifest.json (the sha of each original)")
    x.add_argument("--out", required=True)
    x.add_argument("--nodes", action="append", help="L-N / PS-N, comma or space separated (repeatable)")
    x.add_argument("--nodes-file")
    x.add_argument("--used", help="data/translate/used.tsv: the chronicle nodes opened by ≥ --min-sessions sessions")
    x.add_argument("--min-sessions", type=int, default=3)
    x.add_argument("--missing", action="store_true", help="all nodes without a current translation, newest first")
    x.add_argument("--redo", action="store_true", help="export nodes that already have a current translation too")
    x = ps.add_parser("import", help="<dir>/en/<node>.<field>.txt → the store; refused: the original changed, a number / id / code / path / link / owner quote differs, Russian prose left")
    x.add_argument("dir")
    x.add_argument("--dry-run", action="store_true")
    s.set_defaults(fn=cmd_tr)
    s = sp.add_parser("hyp", help="the hypothesis bank (TK-970): add | import | list | show | set | stats")
    ps = s.add_subparsers(dest="hyp_cmd", required=True)

    def hyp_opts(x, title_required=False):
        x.add_argument("--title", required=title_required, help="one line, plain trading words")
        x.add_argument("--class", dest="class")
        x.add_argument("--era", help="pre-P-42 Bybit densities | pre-P-42 G-016 DEX→CEX | pre-P-42 G-017 pumps | P-42")
        x.add_argument("--source", help="where the idea is recorded (repo path)")
        x.add_argument("--date", dest="src_date", help="YYYY-MM-DD the idea was recorded")
        x.add_argument("--found-by", dest="found_by", help="«owner», «coordinator», «Fable 09.12», TK-NNN …")
        x.add_argument("--status", help=" · ".join(HYP_STATUSES) + " (also works / candidate / unclear / does not work)")
        x.add_argument("--verdict", help="TK-NNN, L-N, PS-N the status rests on (space / comma separated)")
        x.add_argument("--next", dest="next_step", help="the next step")
        x.add_argument("--notes")
        x.add_argument("--fable-reval", dest="fable_reval", help="the Fable re-validation of 09.12")
        x.add_argument("--vessel", help="the vessel(s) the idea settles in: %s (several: comma separated; «none» — a row outside П-42)" % " | ".join(VESSELS))
        x.add_argument("--task", help="TK-NNN of the task that handles / settled the idea (several: space separated)")
        x.add_argument("--alias", action="append", help="an old id of the idea (repeatable): Г-01, G16-A001, g017:H-001, plan1205:H1, lever:S1, Fable:A1")
    x = ps.add_parser("add", help="a new hypothesis → H-NNN")
    hyp_opts(x, title_required=True)
    x = ps.add_parser("import", help="a JSON array of rows {fields…, aliases: [...]}; a row whose alias is in the bank is skipped")
    x.add_argument("file")
    x.add_argument("--dry-run", action="store_true")
    x = ps.add_parser("list", help="rows by filters")
    x.add_argument("q", nargs="?", default="", help="substring of the title / notes / next step / aliases")
    x.add_argument("--status")
    x.add_argument("--class", dest="cls")
    x.add_argument("--era")
    x.add_argument("--found-by", dest="found_by")
    x.add_argument("--vessel", help="rows that carry this vessel")
    x.add_argument("-n", type=int, default=0, help="print at most N rows (0 — all)")
    x.add_argument("--json", action="store_true")
    x = ps.add_parser("show", help="one row + aliases + history (H-NNN or an alias)")
    x.add_argument("id")
    x.add_argument("--json", action="store_true")
    x = ps.add_parser("set", help="change fields of a row (every change is logged); batch: --from file.tsv (header: id, then field names / aliases)")
    x.add_argument("id", nargs="?", help="H-NNN or an alias")
    hyp_opts(x)
    x.add_argument("--move-alias", dest="move_alias", action="append", help="move an alias from another row to this one (dedupe)")
    x.add_argument("--from", dest="src", help="TSV: first column H-NNN / alias, other columns — fields (fable_reval, status, next_step …) or aliases; «-» — stdin")
    x.add_argument("--dry-run", action="store_true")
    ps.add_parser("stats", help="rows by status")
    s.set_defaults(fn=cmd_hyp)
    s = sp.add_parser("known", help="TK-1066: what the bank holds on one vessel — rows by status (dropped and «не работает» shown), verdict ids, era / class / dates (TK-1082), next step, `unassigned: N`; `--unassigned` — the rows with no vessel")
    g = s.add_mutually_exclusive_group(required=True)
    g.add_argument("--vessel", help=" | ".join(VESSELS))
    g.add_argument("--unassigned", action="store_true", help="TK-1082: the hypothesis rows with no vessel — id, status, title, era, class, dates, and counts by status / era / class")
    s.add_argument("--json", action="store_true")
    s.set_defaults(fn=cmd_known)
    s = sp.add_parser("migrate", help="TK-1066: bring the DB to the current schema (v17: vessel / task); repeat is a no-op")
    s.set_defaults(fn=cmd_migrate)
    s = sp.add_parser("map", help="the feature map (TK-974): import | list | show | runs")
    ps = s.add_subparsers(dest="map_cmd", required=True)
    x = ps.add_parser("import", help="JSON {note, src, rows: [...], concl: [...]} → a new run (rows are only added)")
    x.add_argument("file")
    x.add_argument("--dry-run", action="store_true")
    x = ps.add_parser("list", help="rows of the latest run (or --run N) by filters")
    x.add_argument("q", nargs="?", default="", help="substring of the item / title / payment / note")
    x.add_argument("--claim", help=" · ".join(FMAP_CLAIMS))
    x.add_argument("--cell", help=" · ".join(FMAP_CELLS))
    x.add_argument("--main", action="store_true", help="decisive items only")
    x.add_argument("--concl", action="store_true", help="print the conclusions too")
    x.add_argument("--run", type=int)
    x.add_argument("--json", action="store_true")
    x = ps.add_parser("show", help="all items of one bank row (H-NNN or an alias)")
    x.add_argument("id")
    x.add_argument("--run", type=int)
    x.add_argument("--json", action="store_true")
    ps.add_parser("runs", help="loads of the map")
    s.set_defaults(fn=cmd_map)
    a = p.parse_args(argv)
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")
    try:
        return a.fn(a)
    except (ChronError, sqlite3.Error) as e:
        print("chron: %s" % e, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(rpc_main() if os.environ.get("CHRON_RPC") and "RPC" in globals() else main())
