//! TK-929 (`fzy`, `fzm`): the alt-market minute series for the far part — the file `P42_ALT` (built by `tools/p42/tk929/altidx.py`):
//! `ALT1`, the first minute `m0` (i64, UTC minutes since the epoch), `n` (u32), the chained index `I[n]` (i64, the sum of the per-minute median log return over all
//! contracts, ×1e9) and `alt24[n]` (i64, the median 24 h return of all contracts, thousandths of a percent; `i64::MIN` — none). Minute `m` closes at `(m + 1)·60 s`.
//! Read once per process; the engine times are relative to the grid start `P42_T0` (`data::t0_ms`).

use crate::breakout::data::t0_ms;
use std::sync::OnceLock;

const MIN_MS: i64 = 60_000;

/// The series: the first minute and the two columns.
pub struct AltSeries {
    pub m0: i64,
    pub idx: Vec<i64>,
    pub a24: Vec<i64>,
}

static ALT: OnceLock<AltSeries> = OnceLock::new();

/// Parses the file bytes; `None` — not an `ALT1` file or a short file.
pub fn parse(b: &[u8]) -> Option<AltSeries> {
    if b.get(..4)? != b"ALT1" {
        return None;
    }
    let m0 = i64::from_le_bytes(b.get(4..12)?.try_into().ok()?);
    let n = u32::from_le_bytes(b.get(12..16)?.try_into().ok()?) as usize;
    let col = |k: usize| -> Option<Vec<i64>> {
        let s = b.get(16 + k * 8 * n..16 + (k + 1) * 8 * n)?;
        Some(
            s.chunks_exact(8)
                .map(|c| i64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
                .collect(),
        )
    };
    Some(AltSeries {
        m0,
        idx: col(0)?,
        a24: col(1)?,
    })
}

/// Installs a series (tests); `false` — a series is already installed.
#[cfg(test)]
pub fn install(a: AltSeries) -> bool {
    ALT.set(a).is_ok()
}

/// The series of the process: the installed one or the file `P42_ALT` (a missing or bad file — a stop: a key that needs it cannot run silently without it).
#[allow(clippy::panic)]
fn series() -> &'static AltSeries {
    ALT.get_or_init(|| {
        let path = std::env::var("P42_ALT")
            .unwrap_or_else(|_| panic!("fzy / fzm need P42_ALT (tools/p42/tk929/altidx.py)"));
        let b = std::fs::read(&path).unwrap_or_else(|e| panic!("P42_ALT={path}: {e}"));
        parse(&b).unwrap_or_else(|| panic!("P42_ALT={path}: not an ALT1 file"))
    })
}

/// The absolute minute of the engine time `ms` (relative to `P42_T0`).
fn abs_min(ms: i64) -> i64 {
    (t0_ms() + ms).div_euclid(MIN_MS)
}

/// `fzm`: the median 24 h alt return at the last closed minute before the entry minute, thousandths of a percent; `None` — no value.
pub fn alt24_before(entry_ms: i64) -> Option<i64> {
    let a = series();
    let k = usize::try_from(abs_min(entry_ms) - 1 - a.m0).ok()?;
    a.a24.get(k).copied().filter(|&v| v != i64::MIN)
}

/// `fzy`: the first moment (engine ms) at which the alt index is `y_pm` thousandths of a percent above its low since the entry — the low starts at the last closed
/// minute before the entry minute, every later minute `m` updates it and is checked at its close `(m + 1)·60 s`; looked at up to `until_ms`. `i64::MAX` — no bounce.
pub fn bounce_due(entry_ms: i64, y_pm: i64, until_ms: i64) -> i64 {
    let a = series();
    let me = abs_min(entry_ms);
    let Ok(k0) = usize::try_from(me - 1 - a.m0) else {
        return i64::MAX;
    };
    let Some(&first) = a.idx.get(k0) else {
        return i64::MAX;
    };
    // ln(1 + y) ×1e9
    let thr = ((y_pm as f64 / 100_000.0).ln_1p() * 1e9).round() as i64;
    let t0 = t0_ms();
    let mut low = first;
    for (j, &v) in a.idx.iter().enumerate().skip(k0 + 1) {
        let close = (a.m0 + j as i64 + 1) * MIN_MS - t0;
        if close > until_ms {
            break;
        }
        low = low.min(v);
        if v - low >= thr {
            return close;
        }
    }
    i64::MAX
}
