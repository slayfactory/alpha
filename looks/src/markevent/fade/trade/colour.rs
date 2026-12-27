//! The colour of the live exit: the engine's own reader (`macd_exit`, `mr=P`, 12/104/42 on closed 0.25 s bars), asked only for the end
//! of the bar that breaks the colour (`Shape::t_sig`). No second reader.

use alpha::wickentry::macd::{macd_exit, MacdCfg, MacdMode, PosIn, RULE_P};
use alpha::wickentry::walk::Exit;

pub(super) const LIVE: MacdCfg = MacdCfg {
    mode: MacdMode::Only,
    rule: RULE_P,
    fast: 12,
    slow: 104,
    sig: 42,
    lat_ms: 0,
    ..MacdCfg::OFF
};

/// The warm-up of the slow average at these periods, ms, and more.
pub const WARM_MS: i64 = 1_100_000;

/// The end of the bar that breaks the colour after the fill, and whether the lot was filled already in its colour and waited for a new
/// cross. Our fill is not a print: one is put into the tape at the fill's ms with the price printed last, which changes no bar's close.
/// `off` is the bars' offset in ms.
pub fn break_at(t: &[i64], p: &[f64], fill: i64, side: f64, off: i64) -> (Option<i64>, bool) {
    let i = t.partition_point(|&v| v <= fill);
    let Some(&price) = i.checked_sub(1).and_then(|k| p.get(k)) else {
        return (None, false);
    };
    let (mut t, mut p) = (t.to_vec(), p.to_vec());
    t.insert(i, fill);
    p.insert(i, price);
    let pos = PosIn {
        t: &t,
        p: &p,
        ie: i,
        entry_p: price,
        sd: side,
        lat: super::way::LATENCY,
        tick: 1e-8,
        stop: 0.0,
        arm_t: i64::MIN,
        bm: None,
    };
    let walked = Exit {
        kx: 0,
        kt: 0,
        xp: 0.0,
        how: 0,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
        standing: None,
    };
    let cfg = MacdCfg {
        off_ms: off,
        ..LIVE
    };
    match macd_exit(&pos, &cfg, Some(walked)) {
        Some((_, shape)) => (
            (shape.t_sig > 0).then_some(shape.t_sig),
            shape.p_entry_fav > 0.5,
        ),
        None => (None, false),
    }
}
