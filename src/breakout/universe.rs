//! TK-754 (`P42_UNIVERSE=<от>:<до>`, даты ISO, сутки UTC включительно): вселенная кандидатов для интерактивной «Воронки» (:8090). Движок один раз считает для каждого сетапа (уровня) каждую минуту
//! в зоне входа с ослабленными пороговыми правилами и по каждой — независимый исход сделки (без `busy`, без лимитов портфеля, без паузы монеты); браузер выбирает минуту входа и считает итог по любому набору порогов
//! на сетке, не запуская движок. Без `P42_UNIVERSE` движок не меняется ни на байт (все хуки — только при включённом режиме).
//!
//! Модель (критик `crit-754.md`, решения 1–2):
//! - пороговые правила односторонние («значение не меньше порога»), минута входа сетапа — первая минута зоны, где сданы все; значения правил на минуте квантуются на сетку (`q[ось]` — сколько ступеней сдано);
//! - зона входа — не минутное, а ленточное правило: сигнал — первая сделка минуты с расстоянием до уровня ≤ зоны (`tick::first_signal`), поэтому от зоны зависит и тик входа, и исход.
//!   Зона — свои задания (ступени сетки `ZONES`), у каждого свой сигнал; строка вселенной — один сигнал (сетап, минута, тик) с набором ступеней зоны `zmask`, где он первый;
//! - «минуту входа» выбирает только строка с исходом (сигнал есть, вход принят, ряд NATR выхода есть): минута без исхода порог не сдаёт и не закрывает следующие;
//! - граница Парето: строка отбрасывается на ступени зоны `k`, если более ранняя строка сетапа на той же ступени сдаёт по всем осям не меньше (она при любых порогах входит раньше); `kmask` — ступени, где строка нужна.
//!
//! Модули (TK-809, аудит D9): корень — сетки осей, хуки фазы 1 (`on`, `quant`, `note`) и вход `run`; `jobs` — задания (ступени зоны);
//! `coin` — счёт монеты (исходы, Парето, строки); `io` — запись (`flush`, `local`), порт страницы.

mod coin;
mod io;
mod jobs;

pub(super) use coin::*;
pub use io::*;
pub(super) use jobs::*;

use super::data::Sym;
use super::funnel::FunLocal;
use super::levels::Level;
use super::params::{pm, Params, SigCfg};
use super::tick::{mul_div, squeeze_of, TickResult, TradeSrc};
use super::{funnel, par_map, Side};
use anyhow::{bail, Result};
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Mutex;

/// Ступени зоны входа, % от уровня (ключ `e`): по заданию на ступень; предел — `track` (2 %).
pub const ZONES: [&str; 12] = [
    "0.05", "0.1", "0.15", "0.2", "0.25", "0.3", "0.4", "0.5", "0.75", "1", "1.5", "2",
];
/// Ступени фильтра монеты NATR, % (ключ `natr_min`).
pub const NATR: [&str; 20] = [
    "0.05", "0.1", "0.15", "0.2", "0.25", "0.3", "0.35", "0.4", "0.45", "0.5", "0.55", "0.6",
    "0.65", "0.7", "0.75", "0.8", "0.85", "0.9", "0.95", "1",
];
/// Ступени оборота за час, млн $ (ключ `t1h`).
pub const T1H: [&str; 7] = ["0.1", "0.2", "0.3", "0.5", "0.75", "1", "2"];
/// Ступени оборота за сутки, млн $ (ключ `t24`).
pub const T24: [&str; 5] = ["3", "6", "12", "24", "48"];
/// Ступени ожидания после постановки, минуты (ключ `fw`); во вселенной `fw = 1`, ожидание 1 минута — «выкл.».
pub const WAIT: [usize; 6] = [5, 10, 15, 30, 60, 120];
/// Ступени доли проторговки, % (ключ `fm`); окно `fk = 30` минут, допуск `fb = 1 %`.
pub const SHARE: [usize; 3] = [10, 25, 50];
/// Окно проторговки, касания и закрытия у уровня вселенной (ключи `fk`, `fb`).
pub const FK: usize = 30;
pub const FB: &str = "1";
/// TK-756: ступени сжатия NATR `R ×1000` (правило `r ≤ R`) — от мягкой к жёсткой (1,0 … 0,5): минута сдаёт ступень `j`, если `r ≤ RS[j]`, значит сданные ступени — префикс (как у осей «не меньше»).
pub const RS: [i64; 6] = [1000, 900, 800, 700, 600, 500];
/// Оси вектора: NATR, оборот час, оборот сутки, ожидание, доля, касание за `FK` минут (`ft=1`), нет закрытия на уровне или за ним за `FK` минут (`fc=1`);
/// TK-756: сжатие NATR к базе суток `r24`, трёх суток `r72` и к постановке уровня `rlife` (правило «не больше»: ступени `RS`).
pub const NAX: usize = 10;
pub const AX_NAMES: [&str; NAX] = [
    "natr", "t1h", "t24", "wait", "share", "touch", "close", "r24", "r72", "rlife",
];

static ON: AtomicBool = AtomicBool::new(false);
static ROWS: Mutex<Vec<(String, Vec<UniRec>)>> = Mutex::new(Vec::new());

/// Кандидат-минута уровня во вселенной: `mask` — задания (ступени зоны), давшие кандидата на этой минуте; `q` — квантованный вектор значений правил.
#[derive(Clone, Debug)]
pub struct UniRec {
    pub li: u32,
    pub t: u32,
    pub mask: u16,
    pub q: [u8; NAX],
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

fn parse(s: &str) -> f64 {
    s.parse().unwrap_or(0.0)
}

/// Пороги сетки в единицах движка — тем же разбором, что у ключей (`Params::set`): NATR ×1e8 (`natr_min_pm × 1000`), оборот — ×1e5 $ (`млн × 1e6 × 1e5`).
pub struct Grids {
    pub natr: Vec<i64>,
    pub t1h: Vec<i64>,
    pub t24: Vec<i64>,
}

impl Grids {
    pub fn new() -> Grids {
        let u = |f: f64| (f * 1e6 * 1e5).round() as i64;
        Grids {
            natr: NATR.iter().map(|s| pm(parse(s)) * 1000).collect(),
            t1h: T1H.iter().map(|s| u(parse(s))).collect(),
            t24: T24.iter().map(|s| u(parse(s))).collect(),
        }
    }
}

impl Default for Grids {
    fn default() -> Self {
        Grids::new()
    }
}

/// Пороги сетки, посчитанные один раз на процесс.
pub fn grids() -> &'static Grids {
    static G: std::sync::OnceLock<Grids> = std::sync::OnceLock::new();
    G.get_or_init(Grids::new)
}

/// Квантованный вектор значений правил кандидат-минуты `t` уровня `lv` (версия цены `seg`, цена в длинной раме `lp`, сторона `s`, NATR закрытой минуты `nv` ×1e8, последнее касание).
/// Значения те же, что считает `tick::gate_stage`; ось — число ступеней сетки, которые минута сдаёт (0 — ни одной).
#[allow(clippy::too_many_arguments)]
pub fn quant(
    g: &Grids,
    sym: &Sym,
    cfg: &SigCfg,
    (lv, seg): (&Level, usize),
    (s, t, lp, nv): (i64, usize, i64, i64),
    last_touch: Option<usize>,
) -> [u8; NAX] {
    let n = |th: &[i64], v: i64| th.iter().filter(|&&x| v >= x).count() as u8;
    if lv.src != 0 {
        // уровни источника свежесть не проверяют — сданы все ступени
        return [
            NATR.len() as u8,
            T1H.len() as u8,
            T24.len() as u8,
            WAIT.len() as u8,
            SHARE.len() as u8,
            1,
            1,
            RS.len() as u8,
            RS.len() as u8,
            RS.len() as u8,
        ];
    }
    let lim = mul_div(lp.abs(), cfg.fr_b_pm, 100_000) as i64;
    let (mut n_in, mut n_data, mut beyond) = (0usize, 0usize, false);
    for m in t.saturating_sub(cfg.fr_k)..t {
        if sym.o[m] == 0 {
            continue;
        }
        n_data += 1;
        let c = s * sym.c[m];
        if c >= lp {
            beyond = true;
        } else if lp - c <= lim {
            n_in += 1;
        }
    }
    let set = lv.fresh_at(seg);
    // TK-787: окно `fw` / `fx` — от экстремума последнего присоединившегося пивота; `set` (подтверждение) — только для сжатия `nq = 2`
    let wait = t as i64 - lv.ext_at(seg) as i64;
    // TK-756: сжатие NATR — число ступеней `RS`, которые сдаёт `r`; нет значения — ни одной
    let rq = |r: i64| {
        if r < 0 {
            0
        } else {
            RS.iter().filter(|&&x| r <= x).count() as u8
        }
    };
    [
        n(&g.natr, nv),
        n(&g.t1h, sym.pq[t] - sym.pq[t - 60]),
        n(&g.t24, sym.pq[t] - sym.pq[t - 1440]),
        WAIT.iter().filter(|&&w| wait >= w as i64).count() as u8,
        SHARE
            .iter()
            .filter(|&&sh| n_data > 0 && n_in * 100 >= n_data * sh)
            .count() as u8,
        u8::from(last_touch.is_some_and(|m| m + cfg.fr_k >= t)),
        u8::from(!beyond),
        rq(squeeze_of(sym, 1, 1440, set, t)),
        rq(squeeze_of(sym, 1, 4320, set, t)),
        rq(squeeze_of(sym, 2, 1440, set, t)),
    ]
}

/// Запись кандидат-минуты `(li, t)` для задания-ступени зоны `k` (вектор считается один раз на минуту: он от зоны не зависит).
pub fn note(f: &mut FunLocal, li: u32, t: u32, k: usize, q: impl FnOnce() -> [u8; NAX]) {
    let Some(v) = f.uni.as_mut() else {
        return;
    };
    match v.last_mut() {
        Some(r) if r.li == li && r.t == t => r.mask |= 1 << k,
        _ => v.push(UniRec {
            li,
            t,
            mask: 1 << k,
            q: q(),
        }),
    }
}

/// Вселенная: по монетам параллельно — сигналы всех ступеней зоны, граница Парето с независимыми исходами; файлы `<out>/<id>/short-universe.csv`, `short-universe-setups.csv`, `short-universe-stat.csv`.
#[allow(clippy::too_many_arguments)]
pub fn run(
    spec: &str,
    syms: &[Sym],
    vs: &[(String, Params)],
    side: Side,
    src: &dyn TradeSrc,
    threads: usize,
    out: &Path,
    stat_only: bool,
) -> Result<()> {
    let t0 = std::time::Instant::now();
    if vs.len() != 1 {
        bail!("P42_UNIVERSE: один вариант");
    }
    let (id, p) = &vs[0];
    let (lo, hi) = funnel::period(spec, "P42_UNIVERSE")?;
    LO.store(lo, Relaxed);
    HI.store(hi, Relaxed);
    ON.store(true, Relaxed);
    let jobs = jobs(&p.sig, side)?;
    let free = free_port(&p.port);
    let idx: Vec<usize> = (0..syms.len()).collect();
    let parts = par_map(&idx, threads, |&i| {
        coin(i, syms, &jobs, p, &free, side, src, stat_only)
    });
    let dir = out.join(id);
    fs::create_dir_all(&dir)?;
    let mut text = String::from(ROW_HEADER);
    let mut stext = String::from(SETUP_HEADER);
    let mut tot = CoinOut::default();
    let mut max_rounds = 0usize;
    for c in &parts {
        text.push_str(&c.text);
        stext.push_str(&c.stext);
        tot.n_cand += c.n_cand;
        tot.n_sigs += c.n_sigs;
        tot.n_setups += c.n_setups;
        tot.n_sim += c.n_sim;
        tot.n_front += c.n_front;
        max_rounds = max_rounds.max(c.n_rounds);
    }
    eprintln!(
        "вселенная: кандидат-минут {}, различных сигналов {}, сетапов {}, смоделировано сделок {} (раундов не больше {max_rounds}), строк на границе Парето {}; {:.1} с",
        tot.n_cand,
        tot.n_sigs,
        tot.n_setups,
        tot.n_sim,
        tot.n_front,
        t0.elapsed().as_secs_f64()
    );
    let stat = format!(
        "key,value\ncand_minutes,{}\nsignals,{}\nsetups,{}\nsimulated,{}\nfront_rows,{}\nmax_rounds,{max_rounds}\ntotal_s,{:.1}\n",
        tot.n_cand,
        tot.n_sigs,
        tot.n_setups,
        tot.n_sim,
        tot.n_front,
        t0.elapsed().as_secs_f64()
    );
    // стандартные файлы прогона (пустые): обвязка `tk700_mass.py` читает `<сторона>-trades.csv` и `-daily.csv`
    super::tick_cli::write_outputs(&dir, syms, side, &TickResult::empty())?;
    fs::write(dir.join(format!("{}-universe-stat.csv", side.name())), stat)?;
    if !stat_only {
        fs::write(dir.join(format!("{}-universe.csv", side.name())), text)?;
        fs::write(
            dir.join(format!("{}-universe-setups.csv", side.name())),
            stext,
        )?;
    }
    Ok(())
}
