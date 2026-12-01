//! Шаг цены: НОД цен суток (`PxGcd`), файл шагов (`GcdSteps`, `GCD_MAGIC`), шаг на момент (`tick_at`).

use super::maker::{MK_MIN_TRADES, MK_TICK_DAYS};
use super::src::{Tick, TradeSrc};
use super::DAY_MS;
use std::collections::HashMap;

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// §13.28: цены набора сделок для тика — НОД разностей к первой цене, первая цена, число сделок (`n = 0` — набор пуст).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PxGcd {
    pub g: i64,
    pub p0: i64,
    pub n: usize,
}

impl PxGcd {
    pub fn of(ticks: &[Tick]) -> PxGcd {
        let Some(first) = ticks.first() else {
            return PxGcd::default();
        };
        let mut g = 0;
        for t in ticks {
            if g != 1 {
                g = gcd(g, (t.px - first.px).abs());
            }
        }
        PxGcd {
            g,
            p0: first.px,
            n: ticks.len(),
        }
    }

    /// Объединение двух наборов: НОД всех разностей цен обоих наборов.
    pub fn merge(self, o: PxGcd) -> PxGcd {
        if self.n == 0 {
            return o;
        }
        if o.n == 0 {
            return self;
        }
        PxGcd {
            g: gcd(gcd(self.g, o.g), (o.p0 - self.p0).abs()),
            p0: self.p0,
            n: self.n + o.n,
        }
    }

    fn tick(self) -> Option<i64> {
        (self.n >= MK_MIN_TRADES && self.g > 0).then_some(self.g)
    }
}

/// TK-683: НОД каждого начала суток без повторного прохода по сделкам. НОД разностей к первой цене при добавлении сделок только
/// делится, поэтому меняется считаные разы: хранятся ступени (число сделок, после которого НОД стал таким; НОД).
const GCD_MAGIC: [u8; 4] = *b"GC42";
const GCD_HEAD_LEN: usize = 4 + 8 + 8 + 4;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GcdSteps {
    p0: i64,
    n: usize,
    steps: Vec<(usize, i64)>,
}

impl GcdSteps {
    pub fn of(ticks: &[Tick]) -> GcdSteps {
        let Some(first) = ticks.first() else {
            return GcdSteps::default();
        };
        let mut g = 0;
        let mut steps = Vec::new();
        for (i, t) in ticks.iter().enumerate() {
            if g != 1 {
                let d = (t.px - first.px).abs();
                // d кратно g — НОД прежний (частый случай: одно деление вместо цикла)
                if g == 0 || d % g != 0 {
                    g = gcd(g, d);
                    if g != 0 {
                        steps.push((i + 1, g));
                    }
                }
            }
        }
        GcdSteps {
            p0: first.px,
            n: ticks.len(),
            steps,
        }
    }

    /// Ступени посчитаны по этим суткам? Сверка файла ступеней с загруженными сделками: число сделок и первая цена.
    pub fn fits(&self, ticks: &[Tick]) -> bool {
        self.n == ticks.len() && ticks.first().is_none_or(|t| t.px == self.p0)
    }

    /// Запись в файл ступеней (`ZipSrc::gcd_file`): метка, первая цена, число сделок, ступени; числа — little-endian.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(GCD_HEAD_LEN + 16 * self.steps.len());
        b.extend_from_slice(&GCD_MAGIC);
        b.extend_from_slice(&self.p0.to_le_bytes());
        b.extend_from_slice(&(self.n as u64).to_le_bytes());
        b.extend_from_slice(&(self.steps.len() as u32).to_le_bytes());
        for &(k, g) in &self.steps {
            b.extend_from_slice(&(k as u64).to_le_bytes());
            b.extend_from_slice(&g.to_le_bytes());
        }
        b
    }

    /// Разбор `to_bytes`; запись другой длины или с чужой меткой — `None` (сутки будут разобраны заново).
    pub fn from_bytes(b: &[u8]) -> Option<GcdSteps> {
        let num = |i: usize| -> Option<[u8; 8]> { b.get(i..i + 8)?.try_into().ok() };
        if b.get(..4)? != GCD_MAGIC {
            return None;
        }
        let k = u32::from_le_bytes(b.get(20..24)?.try_into().ok()?) as usize;
        if b.len() != GCD_HEAD_LEN + 16 * k {
            return None;
        }
        let mut steps = Vec::with_capacity(k);
        for i in 0..k {
            let at = GCD_HEAD_LEN + 16 * i;
            steps.push((
                usize::try_from(u64::from_le_bytes(num(at)?)).ok()?,
                i64::from_le_bytes(num(at + 8)?),
            ));
        }
        Some(GcdSteps {
            p0: i64::from_le_bytes(num(4)?),
            n: usize::try_from(u64::from_le_bytes(num(12)?)).ok()?,
            steps,
        })
    }

    /// То же, что `PxGcd::of(&ticks[..k])`.
    pub fn prefix(&self, k: usize) -> PxGcd {
        let k = k.min(self.n);
        if k == 0 {
            return PxGcd::default();
        }
        let i = self.steps.partition_point(|s| s.0 <= k);
        PxGcd {
            g: if i == 0 { 0 } else { self.steps[i - 1].1 },
            p0: self.p0,
            n: k,
        }
    }

    /// То же, что `PxGcd::of(ticks)`.
    pub fn full(&self) -> PxGcd {
        self.prefix(self.n)
    }
}

/// §13.28: тик монеты на момент `t` — НОД разностей цен сделок строго до `t` за предыдущие `MK_TICK_DAYS` суток и сутки `t` до `t`;
/// окно меньше `MK_MIN_TRADES` сделок — последнее более раннее окно (то же правило, закончившееся сутками раньше), в котором тик определён.
/// Сделок позже `t` не читает. `cache` — НОД полных суток монеты (ключ — номер монеты и сутки).
pub fn tick_at(
    src: &dyn TradeSrc,
    name: &str,
    sym_i: u16,
    t: i64,
    cache: &mut HashMap<(u16, usize), PxGcd>,
) -> Option<i64> {
    let day = t.div_euclid(DAY_MS) as usize;
    let mut full = |d: usize| -> PxGcd {
        *cache.entry((sym_i, d)).or_insert_with(|| {
            src.gcd_steps(name, d)
                .map_or(PxGcd::default(), |s| s.full())
        })
    };
    let part = src.day(name, day).map_or(PxGcd::default(), |v| {
        let off = t - day as i64 * DAY_MS;
        let k = v.partition_point(|x| i64::from(x.off()) < off);
        src.gcd_steps(name, day)
            .map_or(PxGcd::default(), |s| s.prefix(k))
    });
    let mut w = part;
    for d in day.saturating_sub(MK_TICK_DAYS)..day {
        w = full(d).merge(w);
    }
    if let Some(g) = w.tick() {
        return Some(g);
    }
    for e in (0..day).rev() {
        let mut w = PxGcd::default();
        for d in e.saturating_sub(MK_TICK_DAYS)..=e {
            w = w.merge(full(d));
        }
        if let Some(g) = w.tick() {
            return Some(g);
        }
    }
    None
}
