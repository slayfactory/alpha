//! GET through the machine's `curl`, with the one rule of a public source: a 403 or 429 stops the whole pass (every stream), nothing is retried against a refusal.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::Duration;

static REFUSED: AtomicBool = AtomicBool::new(false);
const TRIES: u32 = 5;

/// The body of `url`; `None` = 404. `tmp` is a scratch file of the caller's own (removed after).
pub fn get(url: &str, tmp: &Path) -> Result<Option<Vec<u8>>> {
    let mut last = String::new();
    for attempt in 1..=TRIES {
        if REFUSED.load(Ordering::Relaxed) {
            bail!("stopped: the source refused (403 / 429)");
        }
        let out = Command::new("curl")
            .args(["-sS", "--globoff", "--max-time", "600", "-o"])
            .arg(tmp)
            .args(["-w", "%{http_code}", url])
            .output()
            .context("run curl")?;
        let code = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if out.status.success() {
            match code.as_str() {
                "200" => {
                    let body = fs::read(tmp).with_context(|| format!("read {}", tmp.display()))?;
                    fs::remove_file(tmp)?;
                    return Ok(Some(body));
                }
                "404" => {
                    let _ = fs::remove_file(tmp);
                    return Ok(None);
                }
                "403" | "429" => {
                    REFUSED.store(true, Ordering::Relaxed);
                    let _ = fs::remove_file(tmp);
                    bail!("{url}: {code} - refused, the pass stops");
                }
                _ => {}
            }
        }
        let _ = fs::remove_file(tmp);
        last = format!("{code} {}", String::from_utf8_lossy(&out.stderr).trim());
        sleep(Duration::from_secs(u64::from(attempt) * 3));
    }
    bail!("{url}: {TRIES} tries, {last}")
}
