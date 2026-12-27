// TK-1125 H-601, the verifier's own warm book before each send, on February - July and the seen days: the vendor's raw hours, changes of 90 minutes alone, crossed levels
// dropped (the one changed longer ago). No crate of the project. The $ from the blow's extreme (its price included) to our stop.
// usage: bk <asks.tsv: coin, at, sd, extreme, stop> <threads> > behind.tsv   (a name outside ASCII is given percent-encoded: two coins were asked so)
use anyhow::{Context, Result};
use bytes::Bytes;
use parquet::{column::reader::ColumnReader, data_type::ByteArray, file::reader::{FileReader, SerializedFileReader}};
use std::{collections::BTreeMap, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
type Side = BTreeMap<u64, (f64, i64)>;
const H: i64 = 3_600_000;
fn date(d: i64) -> String { let z = d + 719_468; let e = z.div_euclid(146_097); let o = z.rem_euclid(146_097); let y = (o - o / 1460 + o / 36_524 - o / 146_096) / 365; let doy = o - (365 * y + y / 4 - y / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", y + e * 400 + i64::from(m <= 2)) }
fn get(coin: &str, h: i64) -> Result<Option<Vec<u8>>> {
    anyhow::ensure!((1_769_904_000_000..1_785_542_400_000).contains(&(h * H)), "not an hour of 1 February - 31 July");
    let url = format!("https://api.cryptohftdata.com/v1/download?file=binance_futures/{}/{:02}/{coin}_orderbook.parquet", date(h.div_euclid(24)), h.rem_euclid(24));
    for _ in 0..4 {
        let o = Command::new("bash").arg("-c").arg("printf 'X-API-Key: %s' \"$CRYPTOHFTDATA_API_KEY\" | curl -s -m 60 --retry 3 -o /dev/null -r 0-0 --max-filesize 10 -H @- -w '%{http_code} %{redirect_url}' \"$0\"").arg(&url).stderr(Stdio::null()).output()?;
        let s = String::from_utf8(o.stdout)?; let (c, r) = s.split_once(' ').unwrap_or((&s, ""));
        if c == "404" { return Ok(None) }
        if c == "302" { let b = Command::new("curl").args(["-sf", "-m", "300", "--retry", "3", r]).stderr(Stdio::null()).output()?; if b.status.success() && !b.stdout.is_empty() { return Ok(Some(b.stdout)) } }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    anyhow::bail!("no answer for {coin} {h}")
}
fn txt(r: &mut ColumnReader, n: usize) -> Result<Vec<ByteArray>> { let ColumnReader::ByteArrayColumnReader(c) = r else { anyhow::bail!("not text") }; let (mut v, mut d) = (vec![], vec![]); c.read_records(n, Some(&mut d), None, &mut v)?; anyhow::ensure!(d.iter().all(|x| *x == 1) || d.is_empty(), "a null in a text column"); Ok(v) }
fn int(r: &mut ColumnReader, n: usize) -> Result<Vec<i64>> { let ColumnReader::Int64ColumnReader(c) = r else { anyhow::bail!("not an integer") }; let (mut v, mut d) = (vec![], vec![]); let (rows, _, _) = c.read_records(n, Some(&mut d), None, &mut v)?; if d.is_empty() || v.len() == rows { return Ok(v) } let mut i = v.into_iter(); Ok(d.iter().map(|x| if *x == 1 { i.next().unwrap() } else { i64::MIN }).collect()) }
struct Ask { at: i64, sd: i64, ext: f64, stop: f64 }
fn read(w: &(Side, Side), a: &Ask) -> String {
    let since = a.at - 99 - 90 * 60_000; let k = |s: &Side| -> Vec<(u64, f64, i64)> { s.iter().filter(|x| x.1.1 >= since).map(|x| (*x.0, x.1.0, x.1.1)).collect() };
    let (mut b, s) = (k(&w.0), k(&w.1)); b.reverse(); let (mut i, mut j) = (0, 0);
    while i < b.len() && j < s.len() && b[i].0 >= s[j].0 { let (x, y) = (b[i].2, s[j].2); if x <= y { i += 1 } if y <= x { j += 1 } }
    if i >= b.len() || j >= s.len() { return format!("oneside\t{}\t{}\t0", b.len() - i, s.len() - j) }
    let f = |p: u64| p as f64 / 1e10; let (best, v) = if a.sd > 0 { (f(b[i].0), &b[i..]) } else { (f(s[j].0), &s[j..]) };
    let (lo, hi) = if a.sd > 0 { (a.stop, a.ext) } else { (a.ext, a.stop) };
    let usd: f64 = v.iter().filter(|x| f(x.0) >= lo * (1.0 - 1e-9) && f(x.0) <= hi * (1.0 + 1e-9)).map(|x| f(x.0) * x.1).sum();
    format!("book\t{best}\t{usd:.4}\t{}", i + j)
}
fn one(coin: &str, asks: &[Ask]) -> Result<Vec<String>> {
    let (h0, h1) = ((asks[0].at - 100 - 90 * 60_000).div_euclid(H), asks[0].at.div_euclid(H)); let mut w: (Side, Side) = Default::default(); let (mut lt, mut k, mut out, mut had) = (i64::MIN, 0, vec![], false);
    for h in h0..=h1 { let Some(raw) = get(coin, h)? else { continue }; if h == h1 { had = true }
        let plain = if raw.starts_with(b"PAR1") { Bytes::from(raw) } else { Bytes::from(zstd::stream::decode_all(&raw[..])?) };
        let f = SerializedFileReader::new(plain)?; let names: Vec<String> = f.metadata().file_metadata().schema_descr().columns().iter().map(|c| c.name().to_string()).collect();
        let c = |n: &str| names.iter().position(|x| x == n).with_context(|| n.to_string()); let at = [c("transaction_time")?, c("event_type")?, c("side")?, c("price")?, c("quantity")?];
        for g in 0..f.num_row_groups() { let g = f.get_row_group(g)?; let mut left = g.metadata().num_rows() as usize; let mut r = Vec::new(); for i in at { r.push(g.get_column_reader(i)?) }
            while left > 0 { let n = left.min(65_536); left -= n; let t = int(&mut r[0], n)?; let e = txt(&mut r[1], n)?; let s = txt(&mut r[2], n)?; let p = txt(&mut r[3], n)?; let q = txt(&mut r[4], n)?; anyhow::ensure!(t.len() == n && e.len() == n && s.len() == n && p.len() == n && q.len() == n, "short batch");
                for i in 0..n { if e[i].data() == b"snapshot" { continue } let x = lt.max(t[i]); while k < asks.len() && x > asks[k].at { out.push(read(&w, &asks[k])); k += 1 } lt = x;
                    let num = |b: &ByteArray| -> Result<f64> { Ok(std::str::from_utf8(b.data())?.parse()?) }; let (pr, qt) = ((num(&p[i])? * 1e10).round() as u64, num(&q[i])?); let m = if s[i].data() == b"bid" { &mut w.0 } else { &mut w.1 }; if qt > 0.0 { m.insert(pr, (qt, x)); } else { m.remove(&pr); } }
                if k == asks.len() { return Ok(out) } } } }
    while out.len() < asks.len() { let i = out.len(); out.push(if had { read(&w, &asks[i]) } else { "nofile\t0\t0\t0".into() }) }
    Ok(out)
}
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect(); let mut by: BTreeMap<(String, i64), Vec<Ask>> = BTreeMap::new();
    for l in std::fs::read_to_string(&a[1])?.lines() { let c: Vec<&str> = l.split('\t').collect(); let at: i64 = c[1].parse()?; by.entry((c[0].into(), at.div_euclid(H))).or_default().push(Ask { at, sd: c[2].parse()?, ext: c[3].parse()?, stop: c[4].parse()? }) }
    let mut v: Vec<_> = by.into_iter().collect(); for x in &mut v { x.1.sort_by_key(|y| y.at) }
    let (n, lock) = (AtomicUsize::new(0), Mutex::new(()));
    std::thread::scope(|s| for _ in 0..a[2].parse::<usize>().unwrap() { s.spawn(|| loop { let i = n.fetch_add(1, Ordering::Relaxed); let Some(((c, _), q)) = v.get(i) else { break }; match one(c, q) { Ok(r) => { let _g = lock.lock().unwrap(); for (q, r) in q.iter().zip(r) { println!("{c}\t{}\t{}\t{}\t{}\t{r}", q.at, q.sd, q.ext, q.stop) } } Err(e) => { eprintln!("FAILED {c} {}: {e:#}", q[0].at) } } }); });
    eprintln!("groups {}", v.len()); Ok(())
}
