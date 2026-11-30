//! TK-804 (аудит TK-762 D4–D6): ключи движка из одного источника.
//!
//! Описание каждого ключа `Params::set` (поле Params, единица, раздел «Конфига», пояснение, допустимые значения, подсказка) —
//! `keys.tsv`; тип — `BLOCKS`, умолчание — `Params::base()`, «выкл.» — `Params::off()`. Именованные наборы ключей (якоря,
//! база v1-own, база «Воронки») — `presets.json`. Всё вместе печатает `alpha breakout keys --json` (поля `keys`, `presets`);
//! этот вывод лежит в `tools/p42/engine_keys.json` (Python: `engine_keys.py`) и `trades-app/src/ctor/catalog.json` (страница),
//! тест `generated_files_are_fresh` держит оба файла равными выводу. Не горячий путь: только разбор при печати каталога.

use super::{get, Ty, BLOCKS};
use crate::breakout::params::{parse_variant, Params};
use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};

/// Таблица ключей (табуляция; строки `#` — комментарии).
pub const KEYS_TSV: &str = include_str!("../keys.tsv");
/// Именованные наборы ключей: `keys` — свои ключи, `base` — набор, ключи которого идут первыми, `over` — якорь, поверх которого
/// набор задан (строка прогона = якорь + набор), `theta` — тот же набор ступенями сетки «Воронки».
pub const PRESETS_JSON: &str = include_str!("../presets.json");
/// Подсказка «Конфига» — не длиннее (клик-тест страницы, TK-760).
pub const TIP_WORDS: usize = 8;

/// Строка `keys.tsv`.
pub struct KeyRow {
    pub key: &'static str,
    pub field: &'static str,
    pub unit: &'static str,
    pub section: &'static str,
    pub note: &'static str,
    pub allowed: &'static str,
    pub tip: &'static str,
}

/// Строки `keys.tsv` в порядке файла.
pub fn rows() -> Result<Vec<KeyRow>> {
    let mut out = Vec::new();
    for (i, l) in KEYS_TSV.lines().enumerate() {
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let c: Vec<&'static str> = l.split('\t').collect();
        let [key, field, unit, section, note, allowed, tip] = c[..] else {
            bail!("keys.tsv:{}: ожидалось 7 полей, есть {}", i + 1, c.len());
        };
        out.push(KeyRow {
            key,
            field,
            unit,
            section,
            note,
            allowed,
            tip,
        });
    }
    Ok(out)
}

fn ty_of(key: &str) -> Option<(&'static str, Ty)> {
    BLOCKS
        .iter()
        .find_map(|b| b.keys.iter().find(|e| e.0 == key).map(|e| (b.kind, e.1)))
}

fn ty_text(t: Ty) -> &'static str {
    match t {
        Ty::Int => "int",
        Ty::Flag => "flag",
        Ty::Milli => "milli",
        Ty::Musd => "musd",
        Ty::Hour => "hour",
        Ty::Str => "str",
        Ty::LoHi => "lohi",
        Ty::OptNum => "optnum",
        Ty::Spec => "spec",
    }
}

/// Поле `keys` вывода `breakout keys --json`: по ключу — блок графа v1, тип, поле, единица, раздел, пояснение, допустимое,
/// подсказка, умолчание (`def`) и «выкл.» (`off`) в единицах строки ключей.
pub fn table() -> Result<Value> {
    let (base, off) = (Params::base(), Params::off());
    let mut out = Vec::new();
    for r in rows()? {
        let Some((block, ty)) = ty_of(r.key) else {
            bail!("keys.tsv: ключа {} нет в BLOCKS (Params::set)", r.key);
        };
        out.push(json!({
            "key": r.key, "block": block, "ty": ty_text(ty), "field": r.field, "unit": r.unit, "section": r.section,
            "note": r.note, "allowed": r.allowed, "tip": r.tip, "def": get(&base, r.key)?, "off": get(&off, r.key)?,
        }));
    }
    Ok(Value::Array(out))
}

/// Поле `presets`: наборы из `presets.json` с раскрытой строкой `line` (база, затем свои ключи; без якоря `over`).
pub fn presets() -> Result<Value> {
    let raw: Value = serde_json::from_str(PRESETS_JSON).context("presets.json")?;
    let Some(m) = raw.as_object() else {
        bail!("presets.json: ожидался объект");
    };
    let mut out = Map::new();
    for (name, p) in m.iter().filter(|(n, _)| !n.starts_with('_')) {
        let mut p = p.clone();
        p["line"] = Value::from(preset_line(m, name, 0)?);
        out.insert(name.clone(), p);
    }
    Ok(Value::Object(out))
}

fn preset_line(m: &Map<String, Value>, name: &str, depth: usize) -> Result<String> {
    if depth > 8 {
        bail!("presets.json: цикл base у {name}");
    }
    let Some(p) = m.get(name) else {
        bail!("presets.json: нет набора {name}");
    };
    let own = p["keys"].as_str().unwrap_or_default();
    Ok(match p.get("base").and_then(Value::as_str) {
        Some(b) => {
            let b = preset_line(m, b, depth + 1)?;
            [b.as_str(), own]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" ")
        }
        None => own.to_string(),
    })
}

/// Полная строка набора: якорь `over` (раскрытый), затем сам набор.
pub fn preset_full(name: &str) -> Result<String> {
    let all = presets()?;
    let Some(p) = all.get(name) else {
        bail!("нет набора {name}");
    };
    let line = p["line"].as_str().unwrap_or_default();
    Ok(match p.get("over").and_then(Value::as_str) {
        Some(o) => format!("{} {line}", preset_full(o)?),
        None => line.to_string(),
    })
}

/// Каждый набор разбирается движком и проходит `validate` (проверка для тестов и `keys --json`).
pub fn check_presets() -> Result<()> {
    let all = presets()?;
    for name in all.as_object().into_iter().flatten().map(|(n, _)| n) {
        parse_variant(&format!("p {}", preset_full(name)?))
            .with_context(|| format!("набор {name}"))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
