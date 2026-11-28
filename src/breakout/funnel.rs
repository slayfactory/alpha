//! TK-749 (`P42_FUNNEL=<от>:<до>`, даты ISO, сутки UTC включительно): воронка «сколько уровней (сетапов) убито каким правилом». Только счётчики и файл `<сторона>-funnel.csv`;
//! сигналы, сделки и деньги от ключа не зависят (без `P42_FUNNEL` — ни счётчиков, ни файла). Один вариант и одна сторона за прогон (счётчики общие на процесс).
//!
//! Единица — уровень (сетап: кластер пивотов с ценой): счёт по минутам периода `[от, до]` сетки движка. Этапы воронки уровней — «лучший достигнутый»: уровень живой в периоде
//! (есть минута с данными, не убитая) → цена вошла в зону входа → фильтр монеты (NATR) → потолок волатильности и окно часа → оборот за час → оборот за сутки → ожидание после постановки
//! (`fw`) → касание → проторговка = кандидат. Уровень, у которого ни одна минута не прошла очередное правило, «срезан» им. Уровень, до зоны не дошедший, — по причине конца жизни.
//! Формирование уровня (события периода): пивот подтверждён → присоединился к живому уровню / новая попытка → пивотов меньше `n` в допуске → закол → уровень рождён.

use anyhow::{bail, Context, Result};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

// формирование (события периода)
pub const PIV: usize = 0;
pub const JOIN: usize = 1;
pub const TRY: usize = 2;
pub const SMALL: usize = 3;
pub const ZAKOL: usize = 4;
pub const BORN: usize = 5;
// живые уровни периода и причины, по которым зона так и не была достигнута
pub const ALIVE: usize = 6;
pub const NOAPP_PP: usize = 7;
/// Причины конца жизни `Level::why` 1…4 — индексы `NOAPP_WHY + why − 1`: 1 — `li` / членов < n, 2 — прокол основного, 3 — закрытие часа за уровнем, 4 — внутренний вышел.
pub const NOAPP_WHY: usize = 8;
pub const NOAPP_NONE: usize = 12;
/// Достигнутые этапы: `REACH + (этап − 1)`, этапы 1…8 (`STAGE_*`).
pub const REACH: usize = 13;
pub const N: usize = 21;

/// Биты маски несданных правил минуты (`tick::gate_stage`).
pub const G_NATR: u8 = 0;
pub const G_VXHR: u8 = 1;
pub const G_T1H: u8 = 2;
pub const G_T24: u8 = 3;
pub const G_WAIT: u8 = 4;
pub const G_TOUCH: u8 = 5;
pub const G_SHARE: u8 = 6;
pub const G_CLOSE: u8 = 7;

pub const STAGE_ZONE: u8 = 1;
pub const STAGE_NATR: u8 = 2;
pub const STAGE_VXHR: u8 = 3;
pub const STAGE_T1H: u8 = 4;
pub const STAGE_T24: u8 = 5;
/// Дальше — `5 + вердикт fw` (0 ожидание, 1 касание, 2 проторговка); 8 — кандидат.
pub const STAGE_CAND: u8 = 8;

pub const NAMES: [&str; N] = [
    "pivots",
    "joined",
    "tried",
    "small",
    "zakol",
    "born",
    "alive",
    "noapp_pp",
    "noapp_li",
    "noapp_pierce",
    "noapp_close",
    "noapp_inner",
    "noapp_none",
    "r_zone",
    "r_natr",
    "r_vxhr",
    "r_t1h",
    "r_t24",
    "r_wait",
    "r_touch",
    "r_cons",
];

static ON: AtomicBool = AtomicBool::new(false);
static LO: AtomicUsize = AtomicUsize::new(0);
static HI: AtomicUsize = AtomicUsize::new(0);
static CNT: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
static ROWS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Пороги правил варианта (одни на процесс): имена — `THR_NAMES`.
static THR: [AtomicI64; 7] = [const { AtomicI64::new(0) }; 7];
const THR_NAMES: [&str; 7] = [
    "thr_natr",
    "thr_t1h",
    "thr_t24",
    "thr_wait",
    "thr_fk",
    "thr_share",
    "thr_fb_pm",
];

/// Пороги правил варианта для вкладки «Воронка»: NATR ×1e8, оборот ×1e5 $, ожидание и окно — минуты, доля — %, допуск — на 100 000 цены.
pub fn set_thr(v: [i64; 7]) {
    for (a, x) in THR.iter().zip(v) {
        a.store(x, Relaxed);
    }
}

/// Счётчики одного прохода (уровни монеты / кандидаты монеты): копятся локально, в общие кладутся одним `flush`.
#[derive(Clone, Debug)]
pub struct FunLocal {
    /// Период — минуты сетки `[lo, hi)`.
    pub lo: usize,
    pub hi: usize,
    pub n: [u64; N],
    /// Строки уровней периода (`ROW_HEADER`).
    pub rows: Vec<String>,
    /// TK-754 (`P42_UNIVERSE`): записи кандидат-минут вселенной (`universe::UniRec`); `Some` — режим вселенной (счётчики воронки не ведутся).
    pub uni: Option<Vec<super::universe::UniRec>>,
}

impl FunLocal {
    pub fn new(lo: usize, hi: usize) -> FunLocal {
        FunLocal {
            lo,
            hi,
            n: [0; N],
            rows: Vec::new(),
            uni: None,
        }
    }

    /// Локальные записи вселенной (TK-754): период `[lo, hi)` — минуты сетки.
    pub fn new_uni(lo: usize, hi: usize) -> FunLocal {
        FunLocal {
            uni: Some(Vec::new()),
            ..FunLocal::new(lo, hi)
        }
    }

    /// Отметить маску `mk` в наборе увиденных масок уровня (256 бит).
    pub fn seen_mask(&self, set: &mut [u64; 4], mk: u8) {
        set[usize::from(mk >> 6)] |= 1u64 << (mk & 63);
    }

    pub fn inside(&self, t: usize) -> bool {
        self.uni.is_none() && t >= self.lo && t < self.hi
    }

    /// TK-754: минута `t` в периоде вселенной (режим `P42_UNIVERSE`).
    pub fn uni_in(&self, t: usize) -> bool {
        self.uni.is_some() && t >= self.lo && t < self.hi
    }

    /// Уровень закончил проход: `best` — лучший этап (0 — до зоны не дошёл), `pp` — убит минутным проколом внутри периода, `why` — причина конца жизни, если конец в периоде (иначе 0).
    pub fn level_done(&mut self, best: u8, pp: bool, why: u8) {
        self.n[ALIVE] += 1;
        if best == 0 {
            let k = if pp {
                NOAPP_PP
            } else if (1..=4).contains(&why) {
                NOAPP_WHY + usize::from(why) - 1
            } else {
                NOAPP_NONE
            };
            self.n[k] += 1;
        }
        for s in 1..=best {
            self.n[REACH + usize::from(s) - 1] += 1;
        }
    }
}

/// `+1` к счётчику `i`, если событие в минуте `t` попадает в период.
pub fn bump(fun: &mut Option<&mut FunLocal>, t: usize, i: usize) {
    if let Some(f) = fun.as_deref_mut().filter(|f| f.inside(t)) {
        f.n[i] += 1;
    }
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

/// Локальные счётчики прохода, если воронка включена.
pub fn local() -> Option<FunLocal> {
    on().then(|| FunLocal::new(LO.load(Relaxed), HI.load(Relaxed)))
}

pub fn flush(l: &FunLocal) {
    for (c, v) in CNT.iter().zip(l.n) {
        c.fetch_add(v, Relaxed);
    }
    if !l.rows.is_empty() {
        if let Ok(mut r) = ROWS.lock() {
            r.extend(l.rows.iter().cloned());
        }
    }
}

pub const ROW_HEADER: &str =
    "sym,level,born,end,why,price,first,pp_min,best,shadow,seen,shadow_seen,members,zone_min,zone_mask,zone_vals,segs\n";

/// Строка уровня: `(монета, номер уровня, первая живая минута периода, минута убийства проколом)`, уровень, `(лучший этап, лучший этап «тени»)`, `(виденные маски, маски тени)`.
/// Маски — четыре слова по 64 бита (hex через `:`): бит `m` — в периоде была минута с набором несданных правил `m`; маска 0 — кандидат. `zone` — первая минута периода в зоне входа, маска на ней и значения
/// правил на этой минуте (`tick::zone_vals`). `segs` — версии цены уровня `минута:цена` через `;` (в раме движка).
pub fn row(
    (name, li, first, pp): (&str, usize, usize, Option<usize>),
    lv: &super::levels::Level,
    (best, shadow): (u8, u8),
    (seen, sh): ([u64; 4], [u64; 4]),
    zone: Option<(usize, u8, &str)>,
) -> String {
    let hex = |m: [u64; 4]| format!("{:x}:{:x}:{:x}:{:x}", m[0], m[1], m[2], m[3]);
    let members: Vec<String> = lv.mem.first().map_or_else(Vec::new, |m| {
        m.iter().map(|(b, p)| format!("{b}:{p}")).collect()
    });
    let segs: Vec<String> = lv.segs.iter().map(|(m, p)| format!("{m}:{p}")).collect();
    format!(
        "{name},{li},{},{},{},{},{first},{},{best},{shadow},{},{},{},{},{},{},{}\n",
        lv.born,
        if lv.end == u32::MAX {
            -1
        } else {
            i64::from(lv.end)
        },
        lv.why,
        lv.segs.first().map_or(0, |x| x.1),
        pp.map_or(-1, |m| m as i64),
        hex(seen),
        hex(sh),
        members.join(";"),
        zone.map_or(-1, |z| z.0 as i64),
        zone.map_or(0, |z| z.1),
        zone.map_or("", |z| z.2),
        segs.join(";")
    )
}

/// Файл уровней периода: заголовок и строки по (монета, номер).
pub fn csv_rows() -> String {
    let mut v = ROWS.lock().map(|r| r.clone()).unwrap_or_default();
    v.sort_by_cached_key(|l| {
        let mut it = l.splitn(3, ',');
        (
            it.next().unwrap_or("").to_string(),
            it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0),
        )
    });
    let mut t = String::from(ROW_HEADER);
    for l in v {
        t.push_str(&l);
    }
    t
}

/// Период воронки в минутах сетки (`on()` — включена).
pub fn range() -> (usize, usize) {
    (LO.load(Relaxed), HI.load(Relaxed))
}

/// `<от>:<до>` — сутки UTC `YYYY-MM-DD`, обе включительно; минуты сетки — от начала сетки (`P42_T0`), не раньше начала счёта; `name` — ключ окружения для сообщений об ошибках.
pub fn period(spec: &str, name: &str) -> Result<(usize, usize)> {
    let (a, b) = spec
        .split_once(':')
        .with_context(|| format!("{name}=<от>:<до>"))?;
    let day = |s: &str| {
        chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
            .with_context(|| format!("{name}: дата {s}"))
    };
    let (a, b) = (day(a)?, day(b)?);
    if b < a {
        bail!("{name}: до < от");
    }
    let ms = |d: chrono::NaiveDate| {
        d.and_hms_opt(0, 0, 0)
            .map_or(0, |t| t.and_utc().timestamp_millis())
    };
    let t0 = super::data::t0_ms();
    let minute = |x: i64| ((x - t0).max(0) / 60_000) as usize;
    let lo = minute(ms(a)).max(super::data::START_MIN);
    let hi = minute(ms(b) + 86_400_000).min(super::data::N_MIN);
    if hi <= lo {
        bail!("{name}: период вне сетки окна");
    }
    Ok((lo, hi))
}

/// `P42_FUNNEL=<от>:<до>` — сутки UTC `YYYY-MM-DD`, обе включительно; минуты сетки — от начала сетки (`P42_T0`), не раньше начала счёта.
pub fn init(spec: &str) -> Result<()> {
    let (lo, hi) = period(spec, "P42_FUNNEL")?;
    LO.store(lo, Relaxed);
    HI.store(hi, Relaxed);
    ON.store(true, Relaxed);
    Ok(())
}

/// Строки `ключ,число` счётчиков уровней (общие на процесс).
pub fn csv_levels() -> String {
    let (lo, hi) = range();
    let mut t = format!("period_lo_min,{lo}\nperiod_hi_min,{hi}\n");
    for (n, c) in NAMES.iter().zip(&CNT) {
        t.push_str(&format!("{n},{}\n", c.load(Relaxed)));
    }
    for (n, c) in THR_NAMES.iter().zip(&THR) {
        t.push_str(&format!("{n},{}\n", c.load(Relaxed)));
    }
    t
}
