//! `alpha breakout convert|run|hand` (П-42). `run` reads the `.b42` cache, computes variants in parallel (the shared
//! levels and signals — once per key), writes per variant: `<out>/<id>/<side>-trades.csv`, `<side>-daily.csv`,
//! `meta.json`; the shared `<out>/summary.csv`.

use super::data::{self, Sym, HALF_DAYS, START_DAY};
use super::fingerprint::fingerprint;
use super::levels::{build_levels, Level};
use super::params::{parse_variant, LevelCfg, Params, SigCfg};
use super::portfolio::{self, settle, PortResult};
use super::sigcache::SigCacheOpts;
use super::signals::{scan, sort_sigs, Sig, SigCtr};
use super::store::StoreOpts;
use super::trade::simulate;
use super::{par_map, Side};
use anyhow::{bail, Context, Result};
use clap::Subcommand;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::hash::Hash;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

#[derive(Debug, Subcommand)]
pub enum BreakoutCommand {
    /// Каталог `<SYM>/<день>.csv` + `funding.csv` → кэш `<SYM>.b42` (один раз; перезапуск — когда дозакачан фандинг).
    Convert {
        #[arg(long)]
        src: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
    },
    /// TK-899: every `.b42` of a cache (a full file or a reference into the merged `.m42` store) → a full `.b42` in `out` (gate / rollback; set `P42_T0`).
    B42Expand {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-899: daily klines zips `<src>/<SYM>/<SYM>-1m-<day>.zip` of the grid (`P42_T0` + 80 days) → the merged store `<store>/<SYM>.m42` (a day already there must be equal).
    BarsAdd {
        #[arg(long)]
        src: PathBuf,
        #[arg(long)]
        store: PathBuf,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// TK-1125: funding rows `<funding>/<SYM>.csv` (endpoint format) after the last row of `<store>/<SYM>.m42` appended to its funding block; the rows the store already holds must be equal.
    BarsFund {
        #[arg(long)]
        funding: PathBuf,
        #[arg(long)]
        store: PathBuf,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// TK-899: a window cache of references into the merged store for the grid `P42_T0` + 80 days, bars up to `--end` (exclusive day).
    BarsRef {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        end: String,
        #[arg(long)]
        symbols: Option<String>,
    },
    /// Варианты из файла (`<id> ключ=значение …` на строку) → сделки, суточный P&L, счётчики.
    Run {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        variants: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
        /// Список символов через запятую (проверки на малом); по умолчанию — все.
        #[arg(long)]
        symbols: Option<String>,
    },
    /// Шаг B (§13.2): те же варианты, но сигнал, вход и выходы — по сделкам Binance aggTrades.
    Tick {
        #[arg(long)]
        cache: PathBuf,
        /// Каталог `<МОНЕТА>/<МОНЕТА>-aggTrades-<день>.zip`.
        #[arg(long)]
        trades: PathBuf,
        #[arg(
            long,
            required_unless_present = "jobs",
            requires = "out",
            conflicts_with = "jobs"
        )]
        variants: Option<PathBuf>,
        #[arg(
            long,
            required_unless_present = "jobs",
            requires = "variants",
            conflicts_with = "jobs"
        )]
        out: Option<PathBuf>,
        /// TK-1054: a campaign in one process — a file of jobs, a line `<variants file> <out directory>` (whitespace-separated; `#…` and empty lines are skipped).
        /// The window is loaded once; the jobs run one after another over the loaded data, the phase 1 signals of one `(SigCfg, side)` are computed once for all jobs
        /// (in memory), the parsed trade days and price-step GCDs stay. Every job writes the same files as a separate `--variants F --out D` call.
        #[arg(long)]
        jobs: Option<PathBuf>,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long)]
        symbols: Option<String>,
        /// Предел памяти кэша распакованных суток, ГБ.
        #[arg(long, default_value_t = 24)]
        cap_gb: usize,
        /// §13.21: таблица признаков кандидатов `sym,sig_ms,<признак>,…` для фильтров `fa/fo/fv`. TK-883: `@hot` — столбец `h3` (горячий последний час) считает движок сам из своих сделок (`ftab-live.csv` в `--out`). TK-886: тот же `@hot` даёт столбцы `s0004` (сигнал в 00:00–03:59 GMT+4, пропуск) и `h3n` (горячий час ИЛИ ночь); `fa=s0004` не читает сделки. TK-885: и столбцы `m3`, `s1` (рост за 3 дня 13,5…33,8 %, размер ×1,5), `zm` — только в `ftab-live.csv`.
        #[arg(long)]
        ftab: Option<PathBuf>,
        /// TK-607 (L1): склад разобранных суток сделок (`<МОНЕТА>/<МОНЕТА>-<дата>.tk`): первое чтение суток пишет файл, дальше —
        /// чтение без `unzip` и CSV. Без ключа — прежний путь.
        #[arg(long)]
        tick_store: Option<PathBuf>,
        /// Потолок объёма склада, ГБ (при достижении склад только читается).
        #[arg(long, default_value_t = 3)]
        tick_store_cap_gb: u64,
        /// Запись в склад прекращается, когда свободного места на его диске меньше, ГБ.
        #[arg(long, default_value_t = 5)]
        tick_store_min_free_gb: u64,
        /// TK-607 (L2): кэш сигналов фазы 1 по `(SigCfg, сторона)`; запись и чтение — только при совпадении ключа (бинарь, сетка, монеты, `.b42`,
        /// все суточные zip окна). Запись прекращается при свободном месте < `--tick-store-min-free-gb`.
        #[arg(long)]
        sig_cache: Option<PathBuf>,
        /// TK-743: журнал заявок сделок — рядом с `<side>-trades.csv` файлы `<side>-orders.csv` (все заявки входа и выхода: поставлена / сдвинута / исполнена / снята) и
        /// `<side>-setup.csv` (уровни сетапа каждой сделки). Сделки и деньги те же байт в байт; без ключа файлов нет.
        #[arg(long)]
        keep_orders: bool,
        /// TK-776: граф блоков `graph.json` v1 — база вариантов вместо витрины; ключи строки варианта — поверх блоков.
        #[arg(long)]
        graph: Option<PathBuf>,
        /// TK-825: внешние входы `id,sym,sig_ms,side,lp_e8` вместо сигналов фазы 1 (нули аудита): каждая строка — сигнал, дальше обычный путь `run_tick`; без ключа выход прежний.
        #[arg(long)]
        ext_entries: Option<PathBuf>,
    },
    /// TK-790: совместная сетка входов П-42 §13.84 одним проходом по окну (клетки в `cells.bin`; `--dump` — сделки клеток для гейта «байт в байт»).
    Grid {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        trades: PathBuf,
        #[arg(long)]
        symbols: Option<String>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 7)]
        threads: usize,
        #[arg(long, default_value_t = 24)]
        cap_gb: usize,
        #[arg(long)]
        tick_store: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        tick_store_cap_gb: u64,
        #[arg(long, default_value_t = 5)]
        tick_store_min_free_gb: u64,
        #[arg(long)]
        graph: PathBuf,
        /// Файл наборов уровней: строка `<id> tf=… k=… d=… n_bounce=… tau=… [lz=0]`.
        #[arg(long)]
        levels: PathBuf,
        /// Отрезок суток входа `lo:hi` (сутки от T0 окна, включительно); повторяемый.
        #[arg(long = "seg")]
        segs: Vec<String>,
        /// Файл клеток для выгрузки сделок (строка `<метка> <id набора> e e2 natr t1h t24 win`, индексы осей).
        #[arg(long)]
        dump: Option<PathBuf>,
        /// TK-1116: таблица признаков для `fa / fo / fv` в строках наборов уровней — csv движка или `@hot` (живые `h3`, `s0004`, `h3n`, `s1`), как `breakout tick --ftab`.
        #[arg(long)]
        ftab: Option<PathBuf>,
        /// TK-1116: ось e, значения через запятую по возрастанию (не более 5; по умолчанию 0.05,0.1,0.15,0.2,0.3). Оси пишутся в `axes.json` рядом с `cells.bin`.
        #[arg(long, value_delimiter = ',')]
        e_axis: Vec<f64>,
        /// TK-1116: список клеток (строка `[метка] <id набора> e e2 natr t1h t24 win`, индексы осей, формат `--dump`): считаются только они, наборы без клеток пропущены; без списка — все клетки.
        #[arg(long)]
        cells: Option<PathBuf>,
        /// TK-1116: ось natr_min, значения через запятую по возрастанию (не более 16, > 0); по умолчанию 0.1,0.2,0.3,0.4. Оси пишутся в `axes.json`; индексы `--cells` / `--dump` — по этим осям.
        #[arg(long, value_delimiter = ',')]
        natr_axis: Vec<f64>,
        /// TK-1116: ось t1h (по умолчанию 0.3,0.4,0.5,0.6,0.7), как `--natr-axis`.
        #[arg(long, value_delimiter = ',')]
        t1h_axis: Vec<f64>,
        /// TK-1116: ось t24 (по умолчанию 20,50,100; значения > 0: `t24 = 0` в движке — правило выключено), как `--natr-axis`.
        #[arg(long, value_delimiter = ',')]
        t24_axis: Vec<f64>,
        /// TK-1116: сторона сделок `short` (по умолчанию) или `long`; одна сторона на запуск (`P42_SIDES` у `breakout tick`). Дамп клетки — `<сторона>-trades.csv`.
        #[arg(long, default_value = "short")]
        side: String,
    },
    /// TK-1108: the grid engine — exit × portfolio variants (hundreds of millions in one run) over per-signal tables that `breakout tick` writes with `P42_XTABLE=<dir>`
    /// (`kb/task/TK-1108/format.md`). `--check` compares the table's base config with the engine's own outcomes, `--parity` writes per-trade files of the `--variants` cell lines.
    Xgrid {
        /// Table directories (one per window).
        #[arg(long = "table", required = true)]
        tables: Vec<PathBuf>,
        #[arg(long)]
        graph: Option<PathBuf>,
        /// The engine variant line the tables were built with (`name key=value …`); for a batch directory (`P42_XBATCH`) the config of that name.
        #[arg(long, required_unless_present = "entries", conflicts_with = "entries")]
        entry: Option<String>,
        /// TK-1112: the entry configs of a batch (`P42_XBATCH` directories in `--table`): a file with one engine variant line per config, the lines the batch was built from. The spec's `en = <id> …` axis
        /// (`en = all`: every line) walks them in ONE run over the batch's superset table — the exit work is done once per signal of the union, not once per config; the result of each config is
        /// bit-equal to a run of that config alone with `--entry`.
        #[arg(long)]
        entries: Option<PathBuf>,
        /// Cartesian spec file: `key = v1 v2 …` or `key = lo:hi:step`, one axis per line.
        #[arg(long)]
        spec: Option<PathBuf>,
        /// Explicit engine cell lines instead of a spec.
        #[arg(long)]
        variants: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        #[arg(long, default_value_t = 100)]
        topk: usize,
        /// First-come single place across windows (the reader's `fc`).
        #[arg(long)]
        fc: bool,
        /// `sum16` | `worst` | `robust`.
        #[arg(long, default_value = "sum16")]
        rank: String,
        /// Binary dump of every box of equal variants (112 bytes each: id, cells, the metrics) into `<out>/dump/`.
        #[arg(long)]
        dump: bool,
        /// Self-check of the table's base exit config against the engine's own per-signal outcomes stored in the table.
        #[arg(long)]
        check: bool,
        /// Write the trade list of every `--variants` cell (full-precision money) for the trade-by-trade parity against the engine.
        #[arg(long)]
        parity: bool,
        /// Margin-box proof: re-walk this many cells of every box (both corners first) one by one and compare every metric bit for bit (0 — off).
        #[arg(long, default_value_t = 0)]
        verify_boxes: usize,
        /// The speed ladder, for measuring: 1 reference kernel and every variant walked one by one, 2 + margin boxes, 3 + segment kernel, 4 + outcomes on demand, 5 + event kernel, 6 + blocks of exit configs run lot by lot, 7 + the decomposed event kernel (the exit as the earliest of independent triggers, each searched once per lot), 8 + the block's configs in groups (each group's search once per lot, a config is array reads and a minimum), 9 + one matrix of 16-byte outcomes for the block (a row a signal) and the R heads as price-ordinal pairs, 10 = 8 + the rule exits (`xr`) served by the block's tables (a lot's exit is the own trigger before the rule's moment or the rule's, found from the group tables and kept in the result cache). 11 = 10 + the group tables of the whole run built once (each lot's stop, trail, return, take-multiple and rule-column search per distinct key, group-major) in place of the same searches in every block, the trigger of a config without a breakeven as the minimum of three table reads per lot (stop and trail pair, take, return), and the outcomes of eight signals written to a config's buffer together. 12 = 11 + the group tables built by one pool over all windows (no thread start per window), the outcomes of a lot kept in one table of the run by (lot, class, trigger) so a block reads the outcome another block or thread already computed (`XGRID_VERIFY_RES=1` recomputes every outcome the table gives and compares it), the return search of a lot shared by the ladders of one first take multiple, and a config with no second lot settled in one pass; the default.
        #[arg(long, default_value_t = 12)]
        rung: u8,
        /// Exit configs per block at rung 6 and above (the per-lot searches and results are shared inside a block). 0 — the rung's own: 128 at rung 6 and 7, 512 at rung 8 to 12 (there at most a sixth of a thread's share of the exit configs, not under 16, so a small spec still keeps the threads busy).
        #[arg(long, default_value_t = 0)]
        eblock: usize,
        /// Rule columns (`xcols`, comma list of fire-column names): write `<out>/xe.csv` — the engine's external-exit file `P42_XE` (cell k = the k-th name) for the parity of the rule exits (`xx=k`) — and stop.
        #[arg(long)]
        xe_cols: Option<String>,
        /// TK-1112 part D: the null built into the sweep — draws of the sign-flip null with re-selection redrawn from the sweep's own per-month panel (`xgrid/nullrun.rs`), its p value for the best row and for the
        /// four registered walk-forward picks into `run.json` (`null`) and `null.txt`; top.csv and the dumps are the same with it on and off. 0 — off.
        #[arg(long, default_value_t = 400)]
        null_draws: u32,
        #[arg(long, default_value_t = 1112)]
        null_seed: u64,
        /// Training months before the first fold of the null's walk-forward picks.
        #[arg(long, default_value_t = 5)]
        null_min_train: usize,
        /// The budget of rows (boxes with different month nets, counted per thread: a row two threads saw counts twice) the null's panel keeps in memory, about 100 bytes each; a sweep past it reports «не посчитано» for the null and still runs.
        #[arg(long, default_value_t = 40_000_000)]
        null_max_rows: u64,
        /// Count the distinct result vectors (the ledger field) even with `--null-draws 0`: the evaluator then hashes every emitted box (one multiply-fold hash and a set insert per box, the same budget). Without
        /// it and without the null the evaluator does not hash anything and the field is «не посчитано».
        #[arg(long)]
        count_distinct: bool,
        /// TK-1112 part D: the critic's null on the mask and rule axes (`xgrid/signull.rs`, record `tk1108-turbo-critic-plugin` §3 row D): draws of the same count of signals per window and month — for a filter
        /// entry (`from=` line) as one more mask column, for a rule exit as the timer column of the same age on the same count of signals — against the best applicable rows of the sweep; into `run.json`
        /// (`signal_null`) and `signal_null.txt`; «не применимо» when none of them has a filter entry or a rule. 0 — off. Top.csv and the dumps are the same with it on and off.
        #[arg(long, default_value_t = 400)]
        signal_null_draws: usize,
        #[arg(long, default_value_t = 1112)]
        signal_null_seed: u64,
        /// TK-1117: the identity of the feature code (a number, 0 — none) mixed with the column of each filter entry into its draw stream, so two features never draw the same numbers (the family null needs it) and a rerun of
        /// the same feature draws the same bits.
        #[arg(long, default_value_t = 0)]
        signal_null_stream: u64,
        /// How many of the best applicable rows of the sweep the signal-level null judges (the place of the best of them among the best rows of the draws is reported when more than one).
        #[arg(long, default_value_t = 1)]
        signal_null_cells: usize,
        /// The first draws walked a second time on the reference kernel (rung 1) and compared bit for bit.
        #[arg(long, default_value_t = 2)]
        signal_null_verify: usize,
        /// The first draws whose drawn subsets are written to `signull-panel.json` with their pools (the stored panel of `tools/p42/tk1112/signull_reference.py`).
        #[arg(long, default_value_t = 0)]
        signal_null_panel: usize,
        /// Memory for the pools and the drawn columns of a block of cells, MB (the cells are taken in blocks when they do not fit; the result does not depend on it).
        #[arg(long, default_value_t = 2048)]
        signal_null_mem_mb: u64,
        /// TK-1114 part N (F3): judge this many cells drawn by the seed from the cells of the sweep that have an action — stratified by rule column and entry in proportion to their sizes, blind to the score — and
        /// report the real best of the sample against the draws' best of the same sample (exact for that sub-sweep at any K); 0 — the `--signal-null-cells` best rows (a best-of-K chosen by the real score).
        #[arg(long, default_value_t = 0)]
        signal_null_sample: usize,
        /// TK-1114 part N (F4): write `signull-ident.csv` — the identity (window, symbol, level, signal ms) of the rows each judged action changes (`need`) and of its pool, for the check against the engine's trades.
        #[arg(long)]
        signal_null_ident: bool,
    },
    /// TK-1112 part D: the null of runs already on disk (`xgrid --dump`): the same panel and the same null as the one built into a sweep, from the box dumps; `--reference` also runs `select::flip_null` on the panel of
    /// all boxes and compares the two.
    Xsweepnull {
        /// Run directories (each with `dump/`), comma list.
        #[arg(long, value_delimiter = ',', required = true)]
        runs: Vec<PathBuf>,
        /// The base cell: `<run dir>:<id of the first variant of its box>`.
        #[arg(long)]
        base: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 400)]
        draws: u32,
        #[arg(long, default_value_t = 1112)]
        seed: u64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        #[arg(long, default_value_t = 5)]
        min_train: usize,
        #[arg(long, default_value = "sum16")]
        rank: String,
        #[arg(long)]
        reference: bool,
    },
    /// TK-1110 G0: the join of the evaluator's box dumps (`xgrid --dump`) to the walk-forward panels and the registered reading of a sweep
    /// (`kb/task/TK-1110/protocol.md` §10, §11, A1 – A6): per panel the 4 procedures + the rolling and reversed side rows, the difference null, the lead counts.
    Xselect {
        /// Panel file: `panel <NAME> line=<K0N|K5N|…> base=<run dir>:<variant id> runs=<run dir>[,<run dir>…]`.
        #[arg(long)]
        panels: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 200)]
        draws: u32,
        #[arg(long, default_value_t = 1110)]
        seed: u64,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        #[arg(long, default_value_t = 5)]
        min_train: usize,
    },
    /// TK-1108 part C: the rule columns of an xgrid table (`xcols.json` + `xcols.bin` beside `xtable.bin`, `kb/task/TK-1108/format.md`): per signal the first-bar / age / BTC-bounce / tape / stuck /
    /// timer columns from the raw tick store (`--ticks <root>`, repeatable: the first root that has the coin-day file wins).
    Xcols {
        /// Table directories (one per window); the columns are written into the same directory.
        #[arg(long = "table", required = true)]
        tables: Vec<PathBuf>,
        #[arg(long = "ticks")]
        ticks: Vec<PathBuf>,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// Check the existing columns of the tables against their rows (`rows_key`) and the native columns against the registry, build nothing.
        #[arg(long)]
        check: bool,
        /// TK-1112: import value columns from an engine `--ftab` CSV (`sym,sig_ms,<feature>…[,asof_ms]`; `{window}` in the path = the table's window) into the imported part `xcols.<tag>`.
        #[arg(long)]
        from_ftab: Option<String>,
        /// The ftab columns to import: comma list of `name[=native][:scale[:known_at]]` (scale default 1000, known_at default `signal`; `=native` compares the import with that column).
        #[arg(long)]
        ftab_names: Option<String>,
        /// TK-1112: import fire columns from an engine `P42_XE` CSV (`cell,sym,sig_ms,t_ms[,asof_ms]`) into the imported part; the exit fill is read from the tape (`--ticks`).
        #[arg(long)]
        from_xe: Option<String>,
        /// The xe cells in order (cell k = the k-th name): comma list of `name[=native]`.
        #[arg(long)]
        xe_names: Option<String>,
        /// Name of the imported part (`xcols.<tag>.json`); default the stem of the source file.
        #[arg(long)]
        tag: Option<String>,
        /// TK-1112: export value columns (comma list) of the tables as engine ftab files `<out>/ftab-<window>.csv`.
        #[arg(long)]
        ftab_cols: Option<String>,
        /// Output directory of `--ftab-cols`.
        #[arg(long)]
        out: Option<PathBuf>,
        /// TK-1116: write the per-signal cube of the same pass (1-s path, 1-min bars before the entry, the exit-side fill index, BTC minute closes) into `<dir>/<window>/` and `<dir>/btc/`; the native
        /// columns are byte-equal with and without it. With `--check-cube`: compare the cube's fills with the table's 14 engine-checked fire columns, build nothing.
        #[arg(long)]
        cube: Option<PathBuf>,
        /// With `--cube`: check the cube against the tables (`xcols.bin`) instead of building.
        #[arg(long)]
        check_cube: bool,
    },
    /// TK-1108 part T: convert xgrid table directories to the mapped format `xtable.xm` (`xgrid/table_map.rs`): a fixed-layout file the evaluator maps without a copy or a parse, with the lot index
    /// stored. One-time per table directory (`breakout tick` with `P42_XTABLE` writes it by itself); a map that no longer belongs to its `xtable.bin` is replaced.
    Xmap {
        /// Table directories (one per window; a batch directory converts its `super/` table).
        #[arg(long = "table", required = true)]
        tables: Vec<PathBuf>,
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// Rewrite maps that are fresh too.
        #[arg(long)]
        force: bool,
        /// After converting, open every map and compare it with the old files row by row.
        #[arg(long)]
        check: bool,
    },
    /// TK-778: резидентный движок одного окна — минутки, склад и сигналы в памяти; запросы `breakout tick …` с теми же данными окна — через сокет Unix
    /// (`tools/p42/tk700_holdout.py`, `P42_ENGINE_SERVE`). Файлы запроса — те же байты, что у `breakout tick`.
    Serve {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        trades: PathBuf,
        #[arg(long, default_value_t = 6)]
        threads: usize,
        #[arg(long)]
        symbols: Option<String>,
        /// Предел памяти разобранных суток сделок, ГБ (на результат не влияет).
        #[arg(long, default_value_t = 4)]
        cap_gb: usize,
        #[arg(long)]
        tick_store: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        tick_store_cap_gb: u64,
        #[arg(long, default_value_t = 5)]
        tick_store_min_free_gb: u64,
        /// Сокет Unix запросов (появляется, когда данные загружены).
        #[arg(long)]
        sock: PathBuf,
        /// Простой без запросов, с, после которого процесс выходит.
        #[arg(long, default_value_t = 1800)]
        idle_s: u64,
        /// Свободная память машины (MemAvailable), ГБ, ниже которой процесс без запроса выходит.
        #[arg(long, default_value_t = 8)]
        min_avail_gb: u64,
    },
    /// TK-776 V2: каталог видов блоков графа v2 (гнёзда, выходы, ключи: умолчание и «выкл.») — `catalog.json` страницы.
    Keys {
        /// JSON (`catalog.json`); без ключа — строки `вид ключ умолчание выкл.`.
        #[arg(long)]
        json: bool,
    },
    /// TK-776: граф блоков v1 (`docs/findings/p42-graph-v1-2026-11-29.md`).
    Graph {
        #[command(subcommand)]
        cmd: GraphCommand,
    },
    /// TK-607: однократное заполнение склада суточных сделок по каталогам zip (разжатие в процессе с проверкой CRC32 zip, один разбор
    /// движка, запись). `P42_T0` — не позже самой ранней даты. Лежащие файлы пропускаются.
    StoreFill {
        /// Каталог `<МОНЕТА>/<МОНЕТА>-aggTrades-<день>.zip`; ключ повторяется.
        #[arg(long = "trades", required = true)]
        trades: Vec<PathBuf>,
        #[arg(long)]
        store: PathBuf,
        #[arg(long, default_value_t = 2)]
        threads: usize,
        /// Запись прекращается (прогон останавливается), когда свободного места на диске склада меньше, ГБ.
        #[arg(long, default_value_t = 40)]
        min_free_gb: u64,
        /// Потолок объёма склада, ГБ.
        #[arg(long, default_value_t = 1000)]
        cap_gb: u64,
        /// Каталог отчёта (`report.txt`, `errors.txt`).
        #[arg(long)]
        report: PathBuf,
        /// Только первые N заданий (проверка на малом).
        #[arg(long)]
        limit: Option<usize>,
    },
    /// TK-908: all levels of the window built by `levels::build_levels` (keys `--set k=v`, e.g. `tf=240`) → CSV, one row per price version:
    /// `sym,lv,born,end,from,px_e8` (minutes of the window grid; alive at minute t: born ≤ t < end, price = the last version with from ≤ t).
    LevelsDump {
        #[arg(long)]
        cache: PathBuf,
        /// Comma-separated coins (default — every `.b42` of the cache).
        #[arg(long)]
        symbols: Option<String>,
        #[arg(long)]
        side: String,
        #[arg(long = "set")]
        set: Vec<String>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// Одна сделка базы по монете со всеми шагами и арифметикой P&L.
    Hand {
        #[arg(long)]
        cache: PathBuf,
        #[arg(long)]
        sym: String,
        #[arg(long)]
        side: String,
        #[arg(long, default_value_t = 0)]
        nth: usize,
        /// Переопределения `ключ=значение`.
        #[arg(long = "set")]
        set: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum GraphCommand {
    /// Строка ключей движка (`k=v …`, как в `--variants` без id) → `graph.json` v1: все ключи всех блоков.
    Export {
        #[arg(long, allow_hyphen_values = true)]
        keys: String,
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "short")]
        side: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Граф → строка ключей (отличия от витрины) и отпечаток параметров (`fingerprint`); `--keys` — поверх графа, как строка варианта.
    Lower {
        graph: PathBuf,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        keys: String,
        /// TK-776 V1: печатать только строку ключей (для страницы и ворот), без отпечатка.
        #[arg(long)]
        print_keys: bool,
    },
}

fn keys_cmd(json: bool) -> Result<()> {
    let cat = super::graph::v2::catalog()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&cat)?);
        return Ok(());
    }
    for (kind, v) in cat["kinds"].as_object().into_iter().flatten() {
        for k in v["keys"].as_array().into_iter().flatten() {
            println!("{kind} {} {} {}", k["key"], k["def"], k["off"]);
        }
    }
    Ok(())
}

fn graph_cmd(cmd: GraphCommand) -> Result<()> {
    use super::graph;
    use super::params::parse_variant_on;
    match cmd {
        GraphCommand::Export {
            keys,
            name,
            side,
            out,
        } => {
            let (_, p) = parse_variant(&format!("g {keys}"))?;
            let text = graph::export(&p, &name, &side, &keys)?;
            let back = graph::lower(&serde_json::from_str(&text)?)?;
            if fingerprint(&back) != fingerprint(&p) || back != p {
                bail!("граф: выгрузка → опускание не равно ключам (ошибка выгрузки)");
            }
            fs::write(&out, text).with_context(|| out.display().to_string())?;
            println!(
                "{}: блоков {}, ключи «{}»",
                out.display(),
                graph::BLOCKS.len(),
                graph::keys_line(&p)?
            );
            Ok(())
        }
        GraphCommand::Lower {
            graph: g,
            keys,
            print_keys,
        } => {
            let base = graph::load(&g)?;
            let (_, p) = parse_variant_on(&format!("g {keys}"), &base)?;
            println!("{}", graph::keys_line(&p)?);
            if !print_keys {
                println!("{}", fingerprint(&p));
            }
            Ok(())
        }
    }
}

pub fn dispatch(cmd: BreakoutCommand) -> Result<()> {
    match cmd {
        BreakoutCommand::Convert { src, out, threads } => {
            let t0 = Instant::now();
            let stats = data::convert(&src, &out, threads)?;
            let rows: usize = stats.iter().map(|s| s.rows).sum();
            let (hw, ha, hb): (usize, usize, usize) = stats.iter().fold((0, 0, 0), |a, s| {
                (a.0 + s.holes_warm, a.1 + s.holes_a, a.2 + s.holes_b)
            });
            let nf: usize = stats.iter().map(|s| s.funding_rows).sum();
            let nofund = stats.iter().filter(|s| s.funding_rows == 0).count();
            let skip: usize = stats.iter().map(|s| s.skipped).sum();
            println!(
                "convert: символов {}, строк {rows}, пропущено строк {skip}, дыр внутри листинга: прогрев {hw}, A {ha}, B {hb}; фандинг строк {nf}, без фандинга монет {nofund}; {:.1} с",
                stats.len(),
                t0.elapsed().as_secs_f64()
            );
            Ok(())
        }
        BreakoutCommand::BarsAdd {
            src,
            store,
            threads,
        } => {
            let st = super::bars42::add_klines(&src, &store, threads)?;
            let f: usize = st.iter().map(|s| s.files).sum();
            let a: usize = st.iter().map(|s| s.added).sum();
            let s2: usize = st.iter().map(|s| s.same).sum();
            let sk: usize = st.iter().map(|s| s.skipped).sum();
            println!(
                "bars-add: coins {}, zips {f}, days added {a}, already equal {s2}, skipped lines {sk}",
                st.len()
            );
            Ok(())
        }
        BreakoutCommand::BarsFund {
            funding,
            store,
            threads,
        } => {
            let st = super::bars42::add_funding(&funding, &store, threads)?;
            let a: usize = st.iter().map(|s| s.appended).sum();
            let s2: usize = st.iter().map(|s| s.same).sum();
            let im: usize = st.iter().map(|s| s.inside_missing).sum();
            let ns = st.iter().filter(|s| s.no_store).count();
            let ch = st.iter().filter(|s| s.appended > 0).count();
            println!(
                "bars-fund: coins {}, files changed {ch}, rows appended {a}, already equal {s2}, missing inside the old block {im}, no .m42 {ns}",
                st.len()
            );
            Ok(())
        }
        BreakoutCommand::BarsRef {
            store,
            out,
            end,
            symbols,
        } => {
            let only: Option<Vec<String>> = symbols.map(|s| {
                s.split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect()
            });
            let n = super::bars42::write_refs(&store, &out, &end, only.as_deref())?;
            println!("bars-ref: {n} references → {}", out.display());
            Ok(())
        }
        BreakoutCommand::B42Expand { cache, out } => {
            let n = super::bars42::expand(&cache, &out)?;
            println!("b42-expand: {n} files → {}", out.display());
            Ok(())
        }
        BreakoutCommand::Run {
            cache,
            variants,
            out,
            threads,
            symbols,
        } => run(&cache, &variants, &out, threads, symbols),
        BreakoutCommand::Tick {
            cache,
            trades,
            variants,
            out,
            jobs,
            threads,
            symbols,
            cap_gb,
            ftab,
            tick_store,
            tick_store_cap_gb,
            tick_store_min_free_gb,
            sig_cache,
            keep_orders,
            graph,
            ext_entries,
        } => super::tick_cli::run(
            &cache,
            &trades,
            &super::tick_cli::jobs_of(variants, out, jobs.as_deref())?,
            threads,
            symbols,
            cap_gb,
            ftab.as_deref(),
            tick_store.map(|dir| StoreOpts {
                dir,
                cap_gb: tick_store_cap_gb,
                min_free_gb: tick_store_min_free_gb,
            }),
            sig_cache.map(|dir| SigCacheOpts {
                dir,
                min_free_gb: tick_store_min_free_gb,
            }),
            keep_orders,
            graph.as_deref(),
            ext_entries.as_deref(),
            &super::run_env::RunEnv::from_env()?,
        ),
        BreakoutCommand::Grid {
            cache,
            trades,
            symbols,
            out,
            threads,
            cap_gb,
            tick_store,
            tick_store_cap_gb,
            tick_store_min_free_gb,
            graph,
            levels,
            segs,
            dump,
            ftab,
            e_axis,
            cells,
            natr_axis,
            t1h_axis,
            t24_axis,
            side,
        } => {
            let side = super::grid::side_of(&side)?;
            let mut sg = Vec::new();
            for s in &segs {
                let (a, b) = s
                    .split_once(':')
                    .ok_or_else(|| anyhow::anyhow!("--seg lo:hi, получено «{s}»"))?;
                sg.push((a.parse::<i64>()?, b.parse::<i64>()?));
            }
            if sg.is_empty() {
                anyhow::bail!("grid: нужен хотя бы один --seg lo:hi");
            }
            super::grid::run(super::grid::GridOpts {
                cache,
                trades,
                symbols,
                out,
                threads,
                cap_gb,
                store: tick_store.map(|dir| StoreOpts {
                    dir,
                    cap_gb: tick_store_cap_gb,
                    min_free_gb: tick_store_min_free_gb,
                }),
                graph,
                levels,
                segs: sg,
                dump,
                ftab,
                e_axis,
                cells,
                natr_axis,
                t1h_axis,
                t24_axis,
                side,
            })
        }
        BreakoutCommand::Xgrid {
            tables,
            graph,
            entry,
            entries,
            spec,
            variants,
            out,
            threads,
            topk,
            fc,
            rank,
            dump,
            check,
            parity,
            verify_boxes,
            rung,
            eblock,
            xe_cols,
            null_draws,
            null_seed,
            null_min_train,
            null_max_rows,
            count_distinct,
            signal_null_draws,
            signal_null_seed,
            signal_null_stream,
            signal_null_cells,
            signal_null_verify,
            signal_null_panel,
            signal_null_mem_mb,
            signal_null_sample,
            signal_null_ident,
        } => super::xgrid::run(super::xgrid::XOpts {
            tables,
            graph,
            entry: entry.unwrap_or_default(),
            entries,
            spec,
            variants,
            out,
            threads,
            topk,
            fc,
            rank,
            dump,
            check,
            parity,
            verify_boxes,
            rung,
            eblock,
            xe_cols,
            null_draws,
            null_seed,
            null_min_train,
            null_max_rows,
            count_distinct,
            signal_null: super::xgrid::signull::Cfg {
                draws: signal_null_draws,
                seed: signal_null_seed,
                stream: signal_null_stream,
                cells: signal_null_cells,
                verify: signal_null_verify,
                mem_bytes: signal_null_mem_mb << 20,
                panel_draws: signal_null_panel,
                sample: signal_null_sample,
                ident: signal_null_ident,
                ..super::xgrid::signull::Cfg::default()
            },
        }),
        BreakoutCommand::Xsweepnull {
            runs,
            base,
            out,
            draws,
            seed,
            threads,
            min_train,
            rank,
            reference,
        } => super::xgrid::nullrun::run_stored(super::xgrid::nullrun::StoredOpts {
            runs,
            base,
            draws,
            seed,
            threads,
            min_train,
            rank,
            reference,
            out,
        }),
        BreakoutCommand::Xselect {
            panels,
            out,
            draws,
            seed,
            threads,
            min_train,
        } => super::xgrid::xselect::run(super::xgrid::xselect::XsOpts {
            panels,
            out,
            draws,
            seed,
            threads,
            min_train,
        }),
        BreakoutCommand::Xcols {
            tables,
            ticks,
            threads,
            check,
            from_ftab,
            ftab_names,
            from_xe,
            xe_names,
            tag,
            ftab_cols,
            out,
            cube,
            check_cube,
        } => super::xgrid::xcols::run(super::xgrid::xcols::XcOpts {
            tables,
            ticks,
            threads,
            check,
            from_ftab,
            ftab_names,
            from_xe,
            xe_names,
            tag,
            ftab_cols,
            out,
            cube,
            check_cube,
        }),
        BreakoutCommand::Xmap {
            tables,
            threads,
            force,
            check,
        } => super::xgrid::table::map::run(super::xgrid::table::map::XmOpts {
            tables,
            threads,
            force,
            check,
        }),
        #[cfg(unix)]
        BreakoutCommand::Serve {
            cache,
            trades,
            threads,
            symbols,
            cap_gb,
            tick_store,
            tick_store_cap_gb,
            tick_store_min_free_gb,
            sock,
            idle_s,
            min_avail_gb,
        } => super::serve::serve(super::serve::ServeOpts {
            cache,
            trades,
            threads,
            symbols,
            cap_gb,
            store: tick_store.map(|dir| StoreOpts {
                dir,
                cap_gb: tick_store_cap_gb,
                min_free_gb: tick_store_min_free_gb,
            }),
            sock,
            idle_s,
            min_avail_gb,
        }),
        #[cfg(not(unix))]
        BreakoutCommand::Serve { .. } => anyhow::bail!("breakout serve — только Unix"),
        BreakoutCommand::Graph { cmd } => graph_cmd(cmd),
        BreakoutCommand::Keys { json } => keys_cmd(json),
        BreakoutCommand::StoreFill {
            trades,
            store,
            threads,
            min_free_gb,
            cap_gb,
            report,
            limit,
        } => super::store_fill::run(&super::store_fill::FillOpts {
            roots: trades,
            store: StoreOpts {
                dir: store,
                cap_gb,
                min_free_gb,
            },
            threads,
            report,
            limit,
        }),
        BreakoutCommand::Hand {
            cache,
            sym,
            side,
            nth,
            set,
        } => hand(&cache, &sym, &side, nth, &set),
        BreakoutCommand::LevelsDump {
            cache,
            symbols,
            side,
            set,
            out,
            threads,
        } => levels_dump(&cache, symbols.as_deref(), &side, &set, &out, threads),
    }
}

type Cache<K, V> = Mutex<HashMap<K, Arc<OnceLock<Arc<V>>>>>;

fn cached<K: Hash + Eq + Clone, V>(c: &Cache<K, V>, k: &K, f: impl FnOnce() -> V) -> Arc<V> {
    let cell = {
        let mut g = match c.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.entry(k.clone()).or_default().clone()
    };
    cell.get_or_init(|| Arc::new(f())).clone()
}

type Levels = Vec<Vec<Level>>;
type SigSet = (Vec<Sig>, SigCtr);

fn get_levels(
    c: &Cache<(LevelCfg, Side), Levels>,
    syms: &[Sym],
    lv: &LevelCfg,
    side: Side,
    inner: usize,
) -> Arc<Levels> {
    cached(c, &(lv.clone(), side), || {
        let idx: Vec<usize> = (0..syms.len()).collect();
        par_map(&idx, inner, |&i| build_levels(&syms[i], lv, side))
    })
}

fn get_sigs(
    lc: &Cache<(LevelCfg, Side), Levels>,
    sc: &Cache<(SigCfg, Side), SigSet>,
    syms: &[Sym],
    cfg: &SigCfg,
    side: Side,
    inner: usize,
) -> Arc<SigSet> {
    cached(sc, &(cfg.clone(), side), || {
        let levels = get_levels(lc, syms, &cfg.lv, side, inner);
        let idx: Vec<usize> = (0..syms.len()).collect();
        let parts = par_map(&idx, inner, |&i| {
            let mut v = Vec::new();
            let mut c = SigCtr::default();
            scan(&syms[i], i as u16, &levels[i], cfg, side, &mut v, &mut c);
            (v, c)
        });
        let mut all = Vec::new();
        let mut ctr = SigCtr::default();
        for (v, c) in parts {
            all.extend(v);
            ctr.add(&c);
        }
        sort_sigs(&mut all);
        (all, ctr)
    })
}

fn write_outputs(dir: &std::path::Path, syms: &[Sym], side: Side, r: &PortResult) -> Result<()> {
    let mut t = String::from("sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day\n");
    for x in &r.trades {
        let _ = writeln!(
            t,
            "{},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{}",
            syms[x.sym as usize].name,
            x.level,
            x.sig_min,
            x.entry_min,
            x.exit_min,
            x.entry_px,
            x.kind.name(),
            x.takes,
            x.gross,
            x.fees,
            x.funding,
            x.net,
            x.entry_min as usize / 1440 - START_DAY
        );
    }
    fs::write(dir.join(format!("{}-trades.csv", side.name())), t)?;
    let mut d = String::from("day,pnl\n");
    for (i, v) in r.daily.iter().enumerate() {
        let _ = writeln!(d, "{i},{v:.6}");
    }
    fs::write(dir.join(format!("{}-daily.csv", side.name())), d)?;
    let mut cd = String::from(
        "sym,day,pnl
",
    );
    for ((si, day), v) in &r.coinday {
        let _ = writeln!(cd, "{},{day},{v:.6}", syms[*si as usize].name);
    }
    fs::write(dir.join(format!("{}-coinday.csv", side.name())), cd)?;
    Ok(())
}

/// Среднее (пустой ряд — 0); общее у `breakout run` и `breakout tick` (TK-809, аудит D9: был дубль в `tick_cli`).
pub(crate) fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

/// Ключи, которые считает только `breakout tick` (по сделкам ленты): минутный движок их отвергает, а не игнорирует.
pub(super) fn reject_tick_only(p: &Params, line: &str) -> Result<()> {
    if p.port.reentry > 0 {
        bail!("reentry считает только `breakout tick`: {line}");
    }
    if p.sig.lv.pk || p.sig.lv.pp {
        bail!("pk и pp считает только `breakout tick`: {line}");
    }
    if p.sig.ap != 0 || p.sig.pb {
        bail!("ap и pb считает только `breakout tick`: {line}");
    }
    if p.sig.fresh_on() {
        bail!("fh/fm (свежий уровень) считает только `breakout tick`: {line}");
    }
    if p.sig.nc24 != 0 {
        bail!("nc24 (TK-847, aggTrades за 24 ч) считает только `breakout tick`: {line}");
    }
    if p.exit.take_grid_opts() {
        bail!("tpg/tpk/ns считает только `breakout tick`: {line}");
    }
    if p.exit.ent_w_ms != 0 || p.exit.ent_x_bp != 0 {
        bail!("ew/ex (вход по ленте) считает только `breakout tick`: {line}");
    }
    if p.exit.lvl_exit_opts() || p.exit.tx_x_pm != 0 || p.exit.rt_s != 0 {
        bail!("ls/tt/tb/rf/rs/bm/e2 (§13.19), nx/sl/cw/cl/ch/cm (§13.31), tu (TK-649), lt/av/ax/sx (TK-789) считает только `breakout tick`: {line}");
    }
    if p.exit.natr_stop_opts() {
        bail!("sn/sg/sb/sr/sd/tj (§13.21) считает только `breakout tick`: {line}");
    }
    if p.exit.vf != 0 {
        bail!("vf/vs/va/vb/vp/v0/vm/vz/vr (TK-676, стоп от волатильности) считает только `breakout tick`: {line}");
    }
    if p.sig.ug.is_some() || p.exit.ue.is_some() {
        bail!("ug/ue (TK-776, единицы живости и выхода) считает только `breakout tick`: {line}");
    }
    if p.has_v3_units() {
        bail!("utp…uxb, uvx, upr, ulsl, ev/vs/vz текстом (TK-776 V3, единицы механик) считает только `breakout tick`: {line}");
    }
    if !p.exit.tr {
        bail!("tr=0 (TK-776 V2, трейл снят) считает только `breakout tick`: {line}");
    }
    if p.exit.tl != 0 {
        bail!("tl (v22, трейл лимиткой) считает только `breakout tick`: {line}");
    }
    if p.exit.rm != 0 || p.exit.rx_pm != 0 {
        bail!("rm/rx (TK-870, выход возврата лимиткой) считает только `breakout tick`: {line}");
    }
    if p.exit.rw_min != 0 || p.exit.rre != 0 {
        bail!("rw/rre (TK-1038, пауза возврата от пробоя, перепродажа на ретесте) считает только `breakout tick`: {line}");
    }
    if !p.port.busy {
        bail!("busy=0 (§13.21) считает только `breakout tick`: {line}");
    }
    if p.port.pr != 0 || p.port.pw_ms != 0 {
        bail!("pr/pw (TK-679, приоритет кандидатов) считает только `breakout tick`: {line}");
    }
    if p.filt.on() {
        bail!("fa/fo/fv (§13.21, фильтр признаков) считает только `breakout tick`: {line}");
    }
    if p.mk != 0 {
        bail!("mk (§13.28, вход лимиткой) считает только `breakout tick`: {line}");
    }
    if p.ek != 0 {
        bail!("ek (TK-660, вход по подтверждению) считает только `breakout tick`: {line}");
    }
    if p.xb != 0 || p.sig.fg_m != 0 || p.exit.tpp || p.exit.trp {
        bail!("xb/fg/tpp/trp (TK-669) считает только `breakout tick`: {line}");
    }
    if p.exit.tn_pct != 0 || p.exit.tno_m != 0 {
        bail!("tn/tno (TK-697, тейк у следующего уровня) считает только `breakout tick`: {line}");
    }
    if p.exit.e1t != 0 {
        bail!("e1t (TK-688, вход одной лимиткой у уровня) считает только `breakout tick`: {line}");
    }
    if p.sig.nf != 0 || p.sig.ev != 0 {
        bail!("nf/ev/ea/el/eh (TK-681) считает только `breakout tick`: {line}");
    }
    if p.sig.vx_pm != 0 || p.sig.hw_min != 0 {
        bail!("vx/hr/hw (TK-738) считает только `breakout tick`: {line}");
    }
    if p.sig.nq != 0 {
        bail!("nq/nr/nb (TK-756) считает только `breakout tick`: {line}");
    }
    if p.sig.lv.lm != 0
        || p.sig.lv.lz
        || p.sig.lv.li
        || p.sig.lv.bt
        || p.sig.lv.kd != 0
        || p.sig.fw_min != 0
    {
        bail!("lm/lz/li/bt/kd/fw (TK-747, TK-751, TK-774) считает только `breakout tick`: {line}");
    }
    if p.sig.fq_min != 0 || p.sig.fq_b_pm != 0 || p.sig.ra_pm != 0 || p.sig.ra_w != 0 {
        bail!("fq/fqb/ra/raw (TK-761) считает только `breakout tick`: {line}");
    }
    if p.sig.kc != 0 || p.sig.ov_m != 0 {
        bail!("kc/ov (TK-811, слабый пробой) считает только `breakout tick`: {line}");
    }
    Ok(())
}

fn run(
    cache: &Path,
    variants: &Path,
    out: &Path,
    threads: usize,
    symbols: Option<String>,
) -> Result<()> {
    let t0 = Instant::now();
    let only: Option<Vec<String>> = symbols.map(|s| s.split(',').map(str::to_string).collect());
    let syms = data::load_all(cache, threads, only.as_deref())?;
    let nfund = syms.iter().filter(|s| s.fund.is_empty()).count();
    eprintln!(
        "загружено символов {} за {:.1} с; без фандинга: {nfund}",
        syms.len(),
        t0.elapsed().as_secs_f64()
    );
    let text = fs::read_to_string(variants).with_context(|| variants.display().to_string())?;
    let mut vs: Vec<(String, Params)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let v = parse_variant(line).with_context(|| line.to_string())?;
        reject_tick_only(&v.1, line)?;
        vs.push(v);
    }
    if vs.is_empty() {
        bail!("нет вариантов");
    }
    fs::create_dir_all(out)?;
    let lc: Cache<(LevelCfg, Side), Levels> = Mutex::new(HashMap::new());
    let sc: Cache<(SigCfg, Side), SigSet> = Mutex::new(HashMap::new());
    let outer = threads.min(vs.len()).max(1);
    let inner = (threads / outer).max(1);
    let done = std::sync::atomic::AtomicUsize::new(0);
    let total = vs.len();
    let rows = par_map(&vs, outer, |(id, p)| -> Result<Vec<String>> {
        let dir = out.join(id);
        fs::create_dir_all(&dir)?;
        let mut rows = Vec::new();
        let mut meta = serde_json::Map::new();
        meta.insert("id".into(), id.clone().into());
        meta.insert("params".into(), fingerprint(p).into());
        for side in [Side::Long, Side::Short] {
            let sg = get_sigs(&lc, &sc, &syms, &p.sig, side, inner);
            let r = portfolio::run(&syms, &sg.0, side, &p.exit, &p.port);
            write_outputs(&dir, &syms, side, &r)?;
            let n = r.trades.len();
            let stops = r
                .trades
                .iter()
                .filter(|x| x.kind == super::trade::ExitKind::HardStop)
                .count();
            let total_net: f64 = r.daily.iter().sum();
            let ma = mean(&r.daily[..HALF_DAYS]);
            let mb = mean(&r.daily[HALF_DAYS..]);
            rows.push(format!(
                "{id},{},{n},{:.3},{:.4},{:.4},{:.4}",
                side.name(),
                total_net,
                ma,
                mb,
                if n > 0 { stops as f64 / n as f64 } else { 0.0 }
            ));
            meta.insert(
                side.name().into(),
                serde_json::json!({
                    "trades": n, "hard_stops": stops, "net_total": total_net,
                    "rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]": r.rej,
                    "signals_AB": sg.1.signals, "levels_total": sg.1.levels_total,
                    "levels_crossed_AB": sg.1.levels_crossed, "levels_skipped_AB": sg.1.levels_skipped,
                    "levels_skipped_geo_AB": sg.1.levels_skipped_geo,
                }),
            );
        }
        fs::write(dir.join("meta.json"), serde_json::to_string_pretty(&meta)?)?;
        let k = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        eprintln!("[{k}/{total}] {id}  {:.0} с", t0.elapsed().as_secs_f64());
        Ok(rows)
    });
    let mut summary =
        String::from("variant,side,trades,net_total,mean_day_A,mean_day_B,stop_share\n");
    for r in rows {
        for line in r? {
            summary.push_str(&line);
            summary.push('\n');
        }
    }
    fs::write(out.join("summary.csv"), summary)?;
    eprintln!(
        "готово: {total} вариантов, {:.1} с",
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

/// TK-908: CSV rows of the levels of one coin (`LevelsDump`): one row per price version.
pub(super) fn levels_csv(name: &str, levels: &[Level], out: &mut String) {
    for (i, lv) in levels.iter().enumerate() {
        for &(from, px) in &lv.segs {
            let _ = writeln!(out, "{name},{i},{},{},{from},{px}", lv.born, lv.end);
        }
    }
}

fn levels_dump(
    cache: &Path,
    symbols: Option<&str>,
    side: &str,
    set: &[String],
    out: &Path,
    threads: usize,
) -> Result<()> {
    let side = match side {
        "long" => Side::Long,
        "short" => Side::Short,
        _ => bail!("side: long|short"),
    };
    let mut p = Params::base();
    for kv in set {
        let Some((k, v)) = kv.split_once('=') else {
            bail!("ожидалось ключ=значение: {kv}");
        };
        p.set(k, v)?;
    }
    p.validate()?;
    let only: Option<Vec<String>> = symbols.map(|s| s.split(',').map(str::to_string).collect());
    let files = data::cache_files(cache, only.as_deref())?;
    let parts = par_map(&files, threads.max(1), |f| -> Result<String> {
        let syms = data::load_files(std::slice::from_ref(f), 1)?;
        let mut s = String::new();
        if let Some(sym) = syms.first() {
            levels_csv(&sym.name, &build_levels(sym, &p.sig.lv, side), &mut s);
        }
        Ok(s)
    });
    let mut all = String::from("sym,lv,born,end,from,px_e8\n");
    for part in parts {
        all.push_str(&part?);
    }
    fs::write(out, all).with_context(|| format!("{}", out.display()))?;
    Ok(())
}

fn hand(cache: &Path, sym: &str, side: &str, nth: usize, set: &[String]) -> Result<()> {
    let side = match side {
        "long" => Side::Long,
        "short" => Side::Short,
        _ => bail!("side: long|short"),
    };
    let syms = data::load_all(cache, 1, Some(&[sym.to_string()]))?;
    let Some(s) = syms.first() else {
        bail!("нет символа {sym}");
    };
    let mut p = Params::base();
    for kv in set {
        let Some((k, v)) = kv.split_once('=') else {
            bail!("ожидалось ключ=значение: {kv}");
        };
        p.set(k, v)?;
    }
    p.validate()?;
    let levels = build_levels(s, &p.sig.lv, side);
    let mut sigs = Vec::new();
    let mut ctr = SigCtr::default();
    scan(s, 0, &levels, &p.sig, side, &mut sigs, &mut ctr);
    sort_sigs(&mut sigs);
    println!(
        "{sym} {}: уровней {}, сигналов {}",
        side.name(),
        levels.len(),
        sigs.len()
    );
    let r = portfolio::run(&syms, &sigs, side, &p.exit, &p.port);
    let Some(tr) = r.trades.get(nth) else {
        bail!("сделок {} — нет №{nth}", r.trades.len());
    };
    let lv = &levels[tr.level as usize];
    println!(
        "сделка №{nth}: сигнал t={}, уровень #{} (рождён m={}, версии цены {:?}), расстояние до уровня по сигналу — см. строку входа",
        tr.sig_min, tr.level, lv.born, lv.segs
    );
    let natr = s
        .natr_for(p.exit.natr_p)
        .map_or(0, |v| i64::from(v[tr.sig_min as usize]));
    let mut trace = Vec::new();
    let out = simulate(
        s,
        side,
        tr.sig_min as usize,
        natr,
        &p.exit,
        Some(&mut trace),
    );
    for line in &trace {
        println!("{line}");
    }
    let Some(out) = out else {
        bail!("исход не получен")
    };
    let st = settle(s, side, &out);
    println!("— арифметика P&L ($500, комиссии 3,5/1,4 bps −10 %):");
    for leg in &out.legs {
        println!(
            "  нога m={} цена={} доля={:.6}$ {}",
            leg.min,
            leg.px,
            leg.u as f64 / 1e6,
            if leg.maker {
                "мейкер"
            } else {
                "тейкер"
            }
        );
    }
    println!(
        "  валовая {:.6}$, комиссии {:.6}$, фандинг {:.6}$, чистая {:.6}$",
        st.gross,
        st.fees,
        st.funding,
        st.gross - st.fees + st.funding
    );
    println!("  суточные приращения (день с 15.09, $):");
    for (d, v) in &st.daily {
        println!("    день {d}: {v:.6}");
    }
    let sum: f64 = st.daily.iter().map(|x| x.1).sum();
    println!("  сумма по суткам {sum:.6}$ (должна совпасть с чистой)");
    Ok(())
}
