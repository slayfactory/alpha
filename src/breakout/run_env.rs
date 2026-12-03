//! Окружение запуска движка (TK-806, аудит TK-762 D8): переменные `P42_*`, которые читает `breakout tick` (и `grid`, `serve`), читаются один раз —
//! `RunEnv::from_env` — и дальше идут явной структурой; `run-env.json` в каталоге прогона — запись прочитанного (для «Конфига прогона»).
//!
//! Исключение — `P42_T0` (начало сетки минуток): сетка общая на процесс и читается один раз в `data::grid_start` (её же ставят `feat::*` до первого
//! обращения); здесь значение только записывается. Не горячий путь: один раз на запуск.

use super::Side;
use anyhow::{Context, Result};
use serde_json::{json, Map, Value};

/// Окружение запуска; `RunEnv::default()` — без переменных (обе стороны, без воронки, память исходов включена).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEnv {
    /// `P42_T0=<YYYY-MM-DD>` — начало сетки (только запись, см. шапку).
    pub t0: Option<String>,
    /// TK-671 `P42_SIDES=long|short` — одна сторона; иначе обе.
    pub sides: Vec<Side>,
    /// TK-749 `P42_FUNNEL=<от>:<до>` — воронка уровней (`funnel::init`).
    pub funnel: Option<String>,
    /// TK-775 `P42_SW` — переключатели правил входа.
    pub sw: bool,
    /// TK-754 `P42_UNIVERSE=<спец>` — вселенная кандидатов (`universe::run`); `P42_UNIVERSE_STAT` — только замер.
    pub universe: Option<String>,
    pub universe_stat: bool,
    /// §13.18 `P42_SIGSX_ONLY` — только сигналы и дампы, без портфеля.
    pub sigsx_only: bool,
    /// TK-683 `P42_WIDE=<рабочих фазы 2>`.
    pub wide: Option<usize>,
    /// `P42_SIGS=<сутки от>:<до>` — дамп сигналов.
    pub sigs: Option<(usize, usize)>,
    /// §13.17 `P42_SIGSX=<сутки от>:<до>` — сигналы с уровнями.
    pub sigsx: Option<(usize, usize)>,
    /// `P42_EXC=<горизонт, мин>:<окно W, мин>`.
    pub exc: Option<(i64, usize)>,
    /// `P42_LEVELS` — дамп уровней.
    pub levels: bool,
    /// TK-855 `P42_WATCH` — levels alive at the coin's last data minute (`<side>-watch.csv`, paper bot «Под наблюдением»).
    pub watch: bool,
    /// `P42_DETAIL` — подробности сделок (`*-detail.jsonl`).
    pub detail: bool,
    /// TK-812 `P42_PDIAG` — шаг 0: проторговка, POC, линия, каскад, нога на минуте сигнала (`*-pdiag.csv`, `tick_cli/pdiag.rs`).
    pub pdiag: bool,
    /// TK-706 память исходов хода: `P42_MEMO=0` выключает; `P42_MEMO_VERIFY` — шаг сверки, `P42_MEMO_MAX` — предел записей (нет / не число — умолчание).
    pub memo: bool,
    pub memo_verify: Option<u64>,
    pub memo_max: Option<u64>,
}

impl Default for RunEnv {
    fn default() -> RunEnv {
        RunEnv {
            t0: None,
            sides: vec![Side::Long, Side::Short],
            funnel: None,
            sw: false,
            universe: None,
            universe_stat: false,
            sigsx_only: false,
            wide: None,
            sigs: None,
            sigsx: None,
            exc: None,
            levels: false,
            watch: false,
            detail: false,
            pdiag: false,
            memo: true,
            memo_verify: None,
            memo_max: None,
        }
    }
}

/// Пара `<a>:<b>` переменной `key`.
fn pair<A: std::str::FromStr, B: std::str::FromStr>(
    key: &str,
    v: &str,
    form: &str,
) -> Result<(A, B)>
where
    A::Err: std::error::Error + Send + Sync + 'static,
    B::Err: std::error::Error + Send + Sync + 'static,
{
    let (a, b) = v.split_once(':').with_context(|| format!("{key}={form}"))?;
    Ok((
        a.parse().with_context(|| format!("{key}={v}"))?,
        b.parse().with_context(|| format!("{key}={v}"))?,
    ))
}

impl RunEnv {
    /// Окружение процесса.
    pub fn from_env() -> Result<RunEnv> {
        RunEnv::from_vars(
            std::env::vars_os().filter_map(|(k, v)| {
                Some((k.into_string().ok()?, v.to_string_lossy().into_owned()))
            }),
        )
    }

    /// Окружение из пар `(имя, значение)` (переменные не `P42_*` пропускаются). Неверное значение — ошибка до счёта.
    pub fn from_vars(vars: impl IntoIterator<Item = (String, String)>) -> Result<RunEnv> {
        let mut e = RunEnv::default();
        for (k, v) in vars {
            match k.as_str() {
                "P42_T0" => e.t0 = Some(v),
                "P42_SIDES" => {
                    e.sides = match v.as_str() {
                        "long" => vec![Side::Long],
                        "short" => vec![Side::Short],
                        _ => vec![Side::Long, Side::Short],
                    }
                }
                "P42_FUNNEL" => e.funnel = Some(v),
                "P42_SW" => e.sw = true,
                "P42_UNIVERSE" => e.universe = Some(v),
                "P42_UNIVERSE_STAT" => e.universe_stat = true,
                "P42_SIGSX_ONLY" => e.sigsx_only = true,
                "P42_WIDE" => e.wide = Some(v.parse().with_context(|| format!("P42_WIDE={v}"))?),
                "P42_SIGS" => e.sigs = Some(pair("P42_SIGS", &v, "<от>:<до>")?),
                "P42_SIGSX" => e.sigsx = Some(pair("P42_SIGSX", &v, "<от>:<до>")?),
                "P42_EXC" => e.exc = Some(pair("P42_EXC", &v, "<горизонт, мин>:<окно W, мин>")?),
                "P42_LEVELS" => e.levels = true,
                "P42_WATCH" => e.watch = true,
                "P42_DETAIL" => e.detail = true,
                "P42_PDIAG" => e.pdiag = true,
                "P42_MEMO" => e.memo = v != "0",
                "P42_MEMO_VERIFY" => e.memo_verify = v.parse().ok(),
                "P42_MEMO_MAX" => e.memo_max = v.parse().ok(),
                _ => {}
            }
        }
        Ok(e)
    }

    /// Запись прочитанного — `run-env.json` прогона: заданные переменные в форме окружения.
    pub fn json(&self) -> Value {
        let mut m = Map::new();
        let mut put = |k: &str, v: String| {
            m.insert(k.into(), Value::String(v));
        };
        if let Some(v) = &self.t0 {
            put("P42_T0", v.clone());
        }
        if let [s] = self.sides[..] {
            put("P42_SIDES", s.name().into());
        }
        if let Some(v) = &self.funnel {
            put("P42_FUNNEL", v.clone());
        }
        if self.sw {
            put("P42_SW", "1".into());
        }
        if let Some(v) = &self.universe {
            put("P42_UNIVERSE", v.clone());
        }
        if self.universe_stat {
            put("P42_UNIVERSE_STAT", "1".into());
        }
        if self.sigsx_only {
            put("P42_SIGSX_ONLY", "1".into());
        }
        if let Some(v) = self.wide {
            put("P42_WIDE", v.to_string());
        }
        if let Some((a, b)) = self.sigs {
            put("P42_SIGS", format!("{a}:{b}"));
        }
        if let Some((a, b)) = self.sigsx {
            put("P42_SIGSX", format!("{a}:{b}"));
        }
        if let Some((a, b)) = self.exc {
            put("P42_EXC", format!("{a}:{b}"));
        }
        if self.levels {
            put("P42_LEVELS", "1".into());
        }
        if self.watch {
            put("P42_WATCH", "1".into());
        }
        if self.detail {
            put("P42_DETAIL", "1".into());
        }
        if self.pdiag {
            put("P42_PDIAG", "1".into());
        }
        if !self.memo {
            put("P42_MEMO", "0".into());
        }
        if let Some(v) = self.memo_verify {
            put("P42_MEMO_VERIFY", v.to_string());
        }
        if let Some(v) = self.memo_max {
            put("P42_MEMO_MAX", v.to_string());
        }
        json!({ "env": m })
    }
}
