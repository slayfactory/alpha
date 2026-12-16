// Hour of the day (UTC) of the signal: the Rust snippet of the idea lane (TK-1115 part L), the same function as `hour_utc.py`.
// SCALE: hour_utc=1
fn feature(w: &Win) -> Vec<(String, Vec<f64>)> {
    let h: Vec<f64> = (0..w.n()).map(|i| ((w.sig_epoch_ms(i) / 3_600_000) % 24) as f64).collect();
    vec![("hour_utc".to_string(), h)]
}
