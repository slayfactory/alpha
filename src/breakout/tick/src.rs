//! Лента сделок: разбор строк aggTrades (`parse_*`), чтение суток из zip и склада (`ZipSrc`, LRU суток), `TradeSrc`.

use super::ticksize::GcdSteps;
use super::DAY_MS;
use crate::breakout::data::{day_string, parse_dec};
use crate::breakout::memo::MoveMemo;
use crate::breakout::store::{DayHead, DayTrades, QtyRaw, SrcMeta, TickStore};
use anyhow::{bail, Context, Result};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Одна агрегированная сделка: цена ×1e8, время — мс от начала суток файла, `bm` = `is_buyer_maker`
/// (агрессор — продавец).
///
/// TK-683: 12 байт вместо 16 — `bm` лежит в старшем бите `off` (мс суток < 2^27), выравнивание 4: сутки сделок занимают на четверть
/// меньше памяти (`--cap-gb` вмещает на треть больше суток). На поле `px` нельзя брать ссылку (не выровнено) — только копия.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(C, packed(4))]
pub struct Tick {
    pub px: i64,
    ob: u32,
}

impl Tick {
    const BM: u32 = 1 << 31;

    #[inline(always)]
    pub fn new(px: i64, off: u32, bm: bool) -> Tick {
        debug_assert!(off < Self::BM);
        Tick {
            px,
            ob: off | (u32::from(bm) << 31),
        }
    }

    #[inline(always)]
    pub fn off(&self) -> u32 {
        self.ob & !Self::BM
    }

    #[inline(always)]
    pub fn bm(&self) -> bool {
        self.ob & Self::BM != 0
    }
}

impl std::fmt::Debug for Tick {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let px = self.px;
        f.debug_struct("Tick")
            .field("px", &px)
            .field("off", &self.off())
            .field("bm", &self.bm())
            .finish()
    }
}

/// Источник сделок: сутки монеты (0 = 01.09) по времени; `None` — файла нет.
pub trait TradeSrc: Sync {
    fn day(&self, sym: &str, day: usize) -> Option<Arc<Vec<Tick>>>;

    /// TK-683: ступени НОД цен суток (для `tick_at`); источник с памятью считает их один раз на сутки за запуск.
    fn gcd_steps(&self, sym: &str, day: usize) -> Option<Arc<GcdSteps>> {
        self.day(sym, day).map(|v| Arc::new(GcdSteps::of(&v)))
    }

    /// TK-706: память исходов хода на запуск (`memo.rs`); `None` — исходы считаются каждый раз (источники тестов, `P42_MEMO=0`).
    fn move_memo(&self) -> Option<&MoveMemo> {
        None
    }

    /// TK-808 (`pl = 3`): сутки сделок с количеством (POC проторговки); `None` — количества нет.
    fn qty_day(&self, _sym: &str, _day: usize) -> Option<Arc<DayTrades>> {
        None
    }

    /// TK-1115 (phase-2 tail): the size in bytes of the source file of a day (zip, else the plain csv) from the file system alone — nothing is read; 0 when the day has no file or the source has none. It orders
    /// work (the rows of the biggest days first), never decides a result.
    fn day_weight(&self, _sym: &str, _day: usize) -> u64 {
        0
    }

    /// TK-1115 part LS (row cache): the stamp of the source file of a day (`size:mtime`, `-` when the day has no file); `None` — the source has no files (a test source): the row cache is not used with it.
    fn day_stamp(&self, _sym: &str, _day: usize) -> Option<String> {
        None
    }
}

#[derive(Debug, Default, Clone)]
pub struct LoadStat {
    pub files: u64,
    pub rows: u64,
    pub unsorted_files: u64,
    pub out_of_day: u64,
    pub bad_rows: u64,
    pub errors: u64,
}

impl LoadStat {
    fn add(&mut self, o: &LoadStat) {
        self.files += o.files;
        self.rows += o.rows;
        self.unsorted_files += o.unsorted_files;
        self.out_of_day += o.out_of_day;
        self.bad_rows += o.bad_rows;
        self.errors += o.errors;
    }
}

/// Цена aggTrades ×1e8: обычная десятичная строка или запись Java `9.16E-4` (так Binance пишет цены < 0,001).
pub fn parse_px(b: &[u8]) -> Option<i64> {
    let Some(k) = b.iter().position(|&c| c == b'E' || c == b'e') else {
        return parse_dec(b, 8);
    };
    let (m, e) = (&b[..k], &b[k + 1..]);
    let (eneg, e) = match e.first()? {
        b'-' => (true, &e[1..]),
        b'+' => (false, &e[1..]),
        _ => (false, e),
    };
    if e.is_empty() || e.len() > 3 {
        return None;
    }
    let mut exp = 0i32;
    for &c in e {
        let d = c.wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        exp = exp * 10 + i32::from(d);
    }
    if eneg {
        exp = -exp;
    }
    let (mut mant, mut fd, mut dot) = (0i64, 0i32, false);
    for &c in m {
        if c == b'.' && !dot {
            dot = true;
            continue;
        }
        let d = c.wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        mant = mant.checked_mul(10)?.checked_add(i64::from(d))?;
        fd += i32::from(dot);
    }
    let shift = exp - fd + 8;
    if shift >= 0 {
        mant.checked_mul(10i64.checked_pow(shift as u32)?)
    } else {
        Some(10i64.checked_pow((-shift) as u32).map_or(0, |p| mant / p))
    }
}

/// Неотрицательная десятичная строка (в том числе `1.5E-4`) → `(мантисса, знаков после точки)`: значение = мантисса / 10^знаков,
/// хвостовые нули дробной части убраны; `None` — не число или не помещается в `u64`/`u8`.
pub fn dec_parts(b: &[u8]) -> Option<(u64, u8)> {
    let (m, e) = match b.iter().position(|&c| c == b'E' || c == b'e') {
        Some(k) => (&b[..k], Some(&b[k + 1..])),
        None => (b, None),
    };
    let mut exp = 0i32;
    if let Some(e) = e {
        let (neg, e) = match e.first()? {
            b'-' => (true, &e[1..]),
            b'+' => (false, &e[1..]),
            _ => (false, e),
        };
        if e.is_empty() || e.len() > 3 {
            return None;
        }
        for &c in e {
            let d = c.wrapping_sub(b'0');
            if d > 9 {
                return None;
            }
            exp = exp * 10 + i32::from(d);
        }
        if neg {
            exp = -exp;
        }
    }
    let (mut mant, mut dec, mut dot, mut any) = (0u64, 0i32, false, false);
    for &c in m {
        if c == b'.' && !dot {
            dot = true;
            continue;
        }
        let d = c.wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        mant = mant.checked_mul(10)?.checked_add(u64::from(d))?;
        dec += i32::from(dot);
        any = true;
    }
    if !any {
        return None;
    }
    dec -= exp;
    while dec > 0 && mant % 10 == 0 {
        mant /= 10;
        dec -= 1;
    }
    if dec < 0 {
        mant = mant.checked_mul(10u64.checked_pow(dec.unsigned_abs())?)?;
        dec = 0;
    }
    u8::try_from(dec).ok().map(|d| (mant, d))
}

/// A trade time at or above this is in microseconds (10^14 µs = 1973-03-03; 10^14 ms = year 5138): Binance spot from 2025-01-01.
const US_FROM: i64 = 100_000_000_000_000;

/// CSV суток (`agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker`) → сделки.
/// Spot aggTrades (TK-907): no header, the same first 7 columns + `is_best_match`, `True`/`False`, time in µs from 2025-01-01.
pub fn parse_trades(rd: impl BufRead, day: usize, st: &mut LoadStat) -> Result<Vec<Tick>> {
    parse_rows(rd, day, st, None)
}

/// То же и количество (TK-609): сделки те же, что у `parse_trades`, плюс количество по строкам и флаги точности.
pub fn parse_trades_full(rd: impl BufRead, day: usize, mut st: LoadStat) -> Result<DayTrades> {
    let mut raw = QtyRaw::default();
    let ticks = parse_rows(rd, day, &mut st, Some(&mut raw))?;
    Ok(DayTrades::new(ticks, raw, st))
}

fn parse_rows(
    mut rd: impl BufRead,
    day: usize,
    st: &mut LoadStat,
    mut col: Option<&mut QtyRaw>,
) -> Result<Vec<Tick>> {
    let base = crate::breakout::data::t0_ms() + day as i64 * DAY_MS;
    let mut v: Vec<Tick> = Vec::new();
    let mut line: Vec<u8> = Vec::with_capacity(128);
    let mut prev = 0u32;
    let mut unsorted = false;
    loop {
        line.clear();
        if rd.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if !line.first().is_some_and(u8::is_ascii_digit) {
            continue;
        }
        let mut f = line.split(|&c| c == b',');
        let (_, Some(p), q, _, _, Some(t), Some(b)) = (
            f.next(),
            f.next(),
            f.next(),
            f.next(),
            f.next(),
            f.next(),
            f.next(),
        ) else {
            st.bad_rows += 1;
            if st.bad_rows == 1 {
                eprintln!(
                    "плохая строка (день {day}): {}",
                    String::from_utf8_lossy(&line).trim_end()
                );
            }
            continue;
        };
        let (Some(px), Some(ts)) = (parse_px(p), parse_dec(t, 0)) else {
            st.bad_rows += 1;
            if st.bad_rows == 1 {
                eprintln!(
                    "плохая строка (день {day}): {}",
                    String::from_utf8_lossy(&line).trim_end()
                );
            }
            continue;
        };
        // TK-907: Binance spot files from 2025-01-01 carry microseconds (16 digits); futures and older spot — milliseconds (13).
        let ts = if ts >= US_FROM { ts / 1000 } else { ts };
        let off = ts - base;
        if !(0..DAY_MS).contains(&off) {
            st.out_of_day += 1;
            continue;
        }
        let off = off as u32;
        if off < prev {
            unsorted = true;
        }
        prev = off;
        // futures write `true` / `false`, spot `True` / `False` (TK-907)
        v.push(Tick::new(px, off, matches!(b.first(), Some(b't' | b'T'))));
        if let Some(c) = col.as_deref_mut() {
            c.push(p, px, q);
        }
        st.rows += 1;
    }
    if unsorted {
        st.unsorted_files += 1;
        match col {
            Some(c) => c.sort_with(&mut v),
            None => v.sort_by_key(|x| x.off()),
        }
    }
    Ok(v)
}

/// TK-683: ячейка суток — грузит один поток, остальные ждут его результат (потоки вариантов идут по одним и тем же сигналам
/// и раньше разбирали одни и те же сутки каждый сам).
type DaySlot = Arc<OnceLock<Option<Arc<Vec<Tick>>>>>;
type GcdMap = HashMap<(String, usize), Arc<OnceLock<Option<Arc<GcdSteps>>>>>;

struct Lru {
    /// Было ли вытеснение суток (память под сутки исчерпана).
    evicted: bool,
    map: HashMap<(String, usize), DaySlot>,
    order: VecDeque<(String, usize)>,
    bytes: usize,
}

impl Lru {
    /// Вытеснение сверх `cap`: самые старые сутки уходят из `map`.
    ///
    /// TK-683: сутки, которые сейчас держит вариант или которые ещё грузятся, не вытесняются (память они не вернут, а в счёте
    /// `bytes` перестанут быть) — уходят в конец очереди; за один вызов очередь обходится не больше одного раза.
    fn shrink(&mut self, cap: usize) {
        let mut left = self.order.len();
        while self.bytes > cap && self.order.len() > 1 && left > 0 {
            left -= 1;
            self.evicted = true;
            let Some(k) = self.order.pop_front() else {
                break;
            };
            let busy = self.map.get(&k).is_some_and(|s| match s.get() {
                Some(Some(v)) => Arc::strong_count(v) > 1,
                Some(None) => false,
                None => true,
            });
            if busy {
                self.order.push_back(k);
                continue;
            }
            if let Some(old) = self.map.remove(&k) {
                if let Some(Some(v)) = old.get() {
                    self.bytes = self.bytes.saturating_sub(day_bytes(v));
                }
            }
        }
    }
}

fn day_bytes(v: &Arc<Vec<Tick>>) -> usize {
    v.len() * std::mem::size_of::<Tick>()
}

/// Итог `ZipSrc::fold_day`: нет файла zip / склад не дал сутки (промах, отступления, повреждение) / сутки свёрнуты.
pub enum Fold {
    NoZip,
    Miss,
    Done(DayHead),
}

/// Сутки из `<dir>/<МОНЕТА>/<МОНЕТА>-aggTrades-<день>.zip` (распаковка внешним `unzip -p`), с ограничением памяти.
pub struct ZipSrc {
    dir: PathBuf,
    cap_bytes: usize,
    lru: Mutex<Lru>,
    /// TK-683: ступени НОД суток — на весь запуск (десятки байт на сутки), вытеснение суток из `lru` их не трогает.
    gcds: Mutex<GcdMap>,
    pub stat: Mutex<LoadStat>,
    /// TK-607 (L1): склад разобранных суток; без него — прежний путь (`unzip` + CSV).
    store: Option<Arc<TickStore>>,
    /// TK-683: каталог файлов ступеней НОД суток (`<каталог>/<МОНЕТА>/<день>-<размер>-<mtime zip>.gcd`): тик монеты (`tick_at`) берёт НОД
    /// прежних суток, не разбирая их сделки. Имя файла несёт отпечаток zip — другой zip даёт другой файл.
    gcd_dir: Option<PathBuf>,
    /// TK-683: время потоков в `day`, нс: разбор суток (загрузчик) и ожидание чужого разбора (вместе с ожиданием разрешения на счёт).
    pub load_ns: AtomicU64,
    pub wait_ns: AtomicU64,
    /// TK-706: память исходов хода на весь запуск (общая для рабочих всех вариантов).
    memo: Option<MoveMemo>,
}

impl ZipSrc {
    pub fn new(dir: PathBuf, cap_bytes: usize) -> ZipSrc {
        ZipSrc {
            dir,
            cap_bytes,
            lru: Mutex::new(Lru {
                evicted: false,
                map: HashMap::new(),
                order: VecDeque::new(),
                bytes: 0,
            }),
            gcds: Mutex::new(HashMap::new()),
            stat: Mutex::new(LoadStat::default()),
            store: None,
            gcd_dir: None,
            load_ns: AtomicU64::new(0),
            wait_ns: AtomicU64::new(0),
            memo: None,
        }
    }

    /// TK-706: включить память исходов хода (`MoveMemo::of(&RunEnv)`; `None` — выключена).
    pub fn with_memo(mut self, memo: Option<MoveMemo>) -> ZipSrc {
        self.memo = memo;
        self
    }

    pub fn with_store(mut self, store: Arc<TickStore>) -> ZipSrc {
        self.store = Some(store);
        self
    }

    pub fn with_gcd_dir(mut self, dir: PathBuf) -> ZipSrc {
        self.gcd_dir = Some(dir);
        self
    }

    /// TK-778 (`breakout serve`): начало нового запроса резидентного движка — своя память исходов хода, счётчики загрузки с нуля;
    /// разобранные сутки (`lru`) и ступени НОД остаются (на результат не влияют: те же сутки — те же сделки).
    pub fn reset_run(&mut self, memo: Option<MoveMemo>) {
        self.memo = memo;
        if let Ok(mut s) = self.stat.lock() {
            *s = LoadStat::default();
        }
        if let Ok(mut l) = self.lru.lock() {
            l.evicted = false;
        }
        self.load_ns.store(0, std::sync::atomic::Ordering::Relaxed);
        self.wait_ns.store(0, std::sync::atomic::Ordering::Relaxed);
    }

    /// Файл ступеней НОД суток; `None` — каталог не задан или zip суток нет.
    fn gcd_file(&self, name: &str, day: usize) -> Option<PathBuf> {
        let dir = self.gcd_dir.as_ref()?;
        let date = day_string(day);
        let zip = self
            .dir
            .join(name)
            .join(format!("{name}-aggTrades-{date}.zip"));
        let m = SrcMeta::of(&fs::metadata(zip).ok()?)?;
        Some(dir.join(name).join(format!(
            "{date}-{}-{}-{}.gcd",
            m.size, m.mtime_s, m.mtime_ns
        )))
    }

    /// TK-683: память под сутки (`cap_bytes`) уже исчерпана — загрузка впрок (разогрев) бесполезна.
    pub fn evicted(&self) -> bool {
        self.lru.lock().is_ok_and(|g| g.evicted)
    }

    /// Сутки, уже лежащие в памяти (без загрузки).
    fn loaded(&self, sym: &str, day: usize) -> Option<Arc<Vec<Tick>>> {
        let g = self.lru.lock().ok()?;
        g.map.get(&(sym.to_string(), day))?.get()?.clone()
    }

    /// Файл ступеней НОД не от этих суток (другой zip с тем же размером и временем): запуск помечается ошибкой загрузки и завершится отказом,
    /// файл переписывается по сделкам.
    fn gcd_foreign(&self, sym: &str, day: usize) {
        eprintln!(
            "ОШИБКА: файл ступеней НОД {sym} день {day} не от этих суток — пересчитан по сделкам"
        );
        if let Ok(mut g) = self.stat.lock() {
            g.errors += 1;
        }
    }

    /// Запись — через временный файл и переименование: соседний процесс видит файл целиком или не видит вовсе.
    fn gcd_write(&self, p: &std::path::Path, s: &GcdSteps) {
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        let ok = p.parent().is_some_and(|d| fs::create_dir_all(d).is_ok())
            && fs::write(&tmp, s.to_bytes()).is_ok()
            && fs::rename(&tmp, p).is_ok();
        if !ok {
            let _ = fs::remove_file(&tmp);
        }
    }

    /// Сутки монеты со склада или из zip. `full` — вместе с количеством (TK-609, `read_day`); без него — путь движка: со склада
    /// читается только блок сделок, а количество при первой загрузке разбирается лишь ради записи в склад и отбрасывается.
    fn load_day(&self, name: &str, day: usize, full: bool) -> Result<Option<DayTrades>> {
        let date = day_string(day);
        let p = self
            .dir
            .join(name)
            .join(format!("{name}-aggTrades-{date}.zip"));
        let Ok(md) = fs::metadata(&p) else {
            return self.load_csv(name, &date, day, full);
        };
        let meta = SrcMeta::of(&md);
        if let (Some(store), Some(meta)) = (&self.store, &meta) {
            let hit = if full {
                store.read_day(name, &date, meta)
            } else {
                store
                    .read(name, &date, meta)
                    .map(|(ticks, stat)| DayTrades {
                        ticks,
                        stat,
                        ..DayTrades::default()
                    })
            };
            if let Some(d) = hit {
                if let Ok(mut g) = self.stat.lock() {
                    g.add(&d.stat);
                }
                return Ok(Some(d));
            }
        }
        let mut child = Command::new("unzip")
            .arg("-p")
            .arg(&p)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("unzip {}", p.display()))?;
        let out = child.stdout.take().context("unzip: нет stdout")?;
        let rd = BufReader::with_capacity(1 << 20, out);
        let parsed = if full || self.store.is_some() {
            parse_trades_full(rd, day, LoadStat::default())
        } else {
            let mut st = LoadStat::default();
            parse_trades(rd, day, &mut st).map(|ticks| DayTrades {
                ticks,
                stat: st,
                ..DayTrades::default()
            })
        };
        let status = child.wait()?;
        let mut d = parsed?;
        if !status.success() {
            bail!("unzip {}: {status}", p.display());
        }
        d.stat.files = 1;
        if let (Some(store), Some(meta)) = (&self.store, &meta) {
            store.write(name, &date, meta, &d);
        }
        if let Ok(mut g) = self.stat.lock() {
            g.add(&d.stat);
        }
        if !full {
            d.qty = Vec::new();
        }
        Ok(Some(d))
    }

    /// TK-855 (paper bot): a live day — no zip yet, the plain `<SYM>-aggTrades-<day>.csv` (the zip's CSV, rows up to the moment) is read
    /// by the same parser; never read from or written to the tick store (the file grows). No `.csv` either — no day.
    fn load_csv(
        &self,
        name: &str,
        date: &str,
        day: usize,
        full: bool,
    ) -> Result<Option<DayTrades>> {
        let p = self
            .dir
            .join(name)
            .join(format!("{name}-aggTrades-{date}.csv"));
        let Ok(f) = fs::File::open(&p) else {
            return Ok(None);
        };
        let rd = BufReader::with_capacity(1 << 20, f);
        let mut d = if full {
            parse_trades_full(rd, day, LoadStat::default())?
        } else {
            let mut st = LoadStat::default();
            let ticks = parse_trades(rd, day, &mut st)?;
            DayTrades {
                ticks,
                stat: st,
                ..DayTrades::default()
            }
        };
        d.stat.files = 1;
        if let Ok(mut g) = self.stat.lock() {
            g.add(&d.stat);
        }
        if !full {
            d.qty = Vec::new();
        }
        Ok(Some(d))
    }

    /// Сутки с количеством, без кэша (потребитель решает сам, что держать в памяти): со склада или из zip с записью в склад.
    pub fn read_day(&self, name: &str, day: usize) -> Result<Option<DayTrades>> {
        self.load_day(name, day, true)
    }

    /// TK-609 (v6): сутки со склада свёрткой (`TickStore::fold_day`) — без массивов и без записи в склад.
    pub fn fold_day<F: FnMut(u32, i64, bool, u64)>(
        &self,
        name: &str,
        day: usize,
        start: impl FnOnce(&DayHead) -> Option<F>,
    ) -> Fold {
        let date = day_string(day);
        let p = self
            .dir
            .join(name)
            .join(format!("{name}-aggTrades-{date}.zip"));
        let Ok(md) = fs::metadata(&p) else {
            // TK-855: a live day `.csv` — not in the store, the caller reads it
            let csv = p.with_extension("csv");
            return if csv.exists() {
                Fold::Miss
            } else {
                Fold::NoZip
            };
        };
        match (&self.store, SrcMeta::of(&md)) {
            (Some(store), Some(meta)) => store
                .fold_day(name, &date, &meta, start)
                .map_or(Fold::Miss, Fold::Done),
            _ => Fold::Miss,
        }
    }
}

impl TradeSrc for ZipSrc {
    fn move_memo(&self) -> Option<&MoveMemo> {
        self.memo.as_ref()
    }

    fn qty_day(&self, sym: &str, day: usize) -> Option<Arc<DayTrades>> {
        self.read_day(sym, day)
            .ok()
            .flatten()
            .filter(|d| !d.ticks.is_empty() && d.qty.len() == d.ticks.len())
            .map(Arc::new)
    }

    fn day_weight(&self, sym: &str, day: usize) -> u64 {
        let p = self
            .dir
            .join(sym)
            .join(format!("{sym}-aggTrades-{}.zip", day_string(day)));
        fs::metadata(&p)
            .or_else(|_| fs::metadata(p.with_extension("csv")))
            .map_or(0, |m| m.len())
    }

    fn day_stamp(&self, sym: &str, day: usize) -> Option<String> {
        let date = day_string(day);
        let d = self.dir.join(sym);
        let st =
            crate::breakout::rowcache::file_stamp(&d.join(format!("{sym}-aggTrades-{date}.zip")));
        // a live day (the plain csv, still growing) has no stamp that says its content: the row is not cached
        (st != "-" || !d.join(format!("{sym}-aggTrades-{date}.csv")).exists()).then_some(st)
    }

    fn day(&self, sym: &str, day: usize) -> Option<Arc<Vec<Tick>>> {
        let key = (sym.to_string(), day);
        let slot: DaySlot = match self.lru.lock() {
            Ok(mut g) => match g.map.get(&key) {
                Some(slot) => slot.clone(),
                None => {
                    let slot = DaySlot::default();
                    g.map.insert(key.clone(), slot.clone());
                    g.order.push_back(key.clone());
                    slot
                }
            },
            Err(_) => DaySlot::default(),
        };
        let mut fresh = false;
        let loaded = match slot.get() {
            Some(v) => v.clone(),
            None => {
                // ожидающий чужой загрузки разрешение на счёт не держит (`P42_WIDE`); загрузчик берёт его на время разбора
                let t0 = std::time::Instant::now();
                let paused = crate::breakout::pause(day);
                let v = slot
                    .get_or_init(|| {
                        paused.work(|| {
                            fresh = true;
                            match self.load_day(sym, day, false) {
                                Ok(v) => v.map(|d| Arc::new(d.ticks)),
                                Err(e) => {
                                    eprintln!("ОШИБКА загрузки {sym} день {day}: {e:#}");
                                    if let Ok(mut g) = self.stat.lock() {
                                        g.errors += 1;
                                    }
                                    None
                                }
                            }
                        })
                    })
                    .clone();
                drop(paused);
                let ns = t0.elapsed().as_nanos() as u64;
                if fresh { &self.load_ns } else { &self.wait_ns }.fetch_add(ns, Ordering::Relaxed);
                v
            }
        };
        if !fresh {
            return loaded;
        }
        // TK-683: ступени НОД этих суток, взятые из файла до загрузки сделок, сверяются с ними (число сделок, первая цена)
        if let Some(v) = &loaded {
            let known = self
                .gcds
                .lock()
                .ok()
                .and_then(|g| g.get(&key).cloned())
                .and_then(|s| s.get().cloned().flatten());
            if known.is_some_and(|s| !s.fits(v)) {
                self.gcd_foreign(sym, day);
                let fixed = Arc::new(GcdSteps::of(v));
                if let Some(p) = self.gcd_file(sym, day) {
                    self.gcd_write(&p, &fixed);
                }
                if let Ok(mut g) = self.gcds.lock() {
                    g.insert(key.clone(), Arc::new(OnceLock::from(Some(fixed))));
                }
            }
        }
        if let Ok(mut g) = self.lru.lock() {
            // ячейку могли вытеснить, пока сутки грузились: тогда её объём не в счёте
            if g.map.get(&key).is_some_and(|s| Arc::ptr_eq(s, &slot)) {
                g.bytes += loaded.as_ref().map_or(0, day_bytes);
            }
            g.shrink(self.cap_bytes);
        }
        loaded
    }

    fn gcd_steps(&self, sym: &str, day: usize) -> Option<Arc<GcdSteps>> {
        let slot = match self.gcds.lock() {
            Ok(mut g) => g.entry((sym.to_string(), day)).or_default().clone(),
            Err(_) => Default::default(),
        };
        if let Some(v) = slot.get() {
            return v.clone();
        }
        let paused = crate::breakout::pause(day);
        slot.get_or_init(|| {
            paused.work(|| {
                let file = self.gcd_file(sym, day);
                let saved = file
                    .as_ref()
                    .and_then(|p| fs::read(p).ok())
                    .and_then(|b| GcdSteps::from_bytes(&b));
                if let Some(s) = saved {
                    // сутки уже в памяти — файл сверяется с ними; сутки, загруженные позже, сверяет `day`
                    match self.loaded(sym, day) {
                        Some(v) if !s.fits(&v) => self.gcd_foreign(sym, day),
                        _ => return Some(Arc::new(s)),
                    }
                }
                let steps = self.day(sym, day).map(|v| Arc::new(GcdSteps::of(&v)));
                if let (Some(p), Some(s)) = (&file, &steps) {
                    self.gcd_write(p, s);
                }
                steps
            })
        })
        .clone()
    }
}
