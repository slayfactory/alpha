// TK-1125 critic (H-550): the vendor's liquidation files as one flat file: coin, side, trade time, event time, qty, avg price. Nothing is dropped but exact doubles.
use parquet::{file::reader::{FileReader, SerializedFileReader}, record::RowAccessor};
use std::{collections::BTreeMap, fs, io::Write, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
fn main() {
    let mut files: Vec<_> = fs::read_dir("/data/liq-vendor/all").unwrap().map(|e| e.unwrap().path()).filter(|p| p.file_name().unwrap().to_str().unwrap() >= "2026-10-01").collect(); files.sort();
    let got: Mutex<BTreeMap<String, Vec<[f64; 5]>>> = Mutex::new(BTreeMap::new()); let next = AtomicUsize::new(0); let bad = AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..2 { s.spawn(|| loop { let i = next.fetch_add(1, Ordering::Relaxed); if i >= files.len() { break }
        let Ok(r) = SerializedFileReader::new(fs::File::open(&files[i]).unwrap()) else { bad.fetch_add(1, Ordering::Relaxed); println!("unreadable {}", files[i].display()); continue };
        let sc = r.metadata().file_metadata().schema_descr(); let c = |n: &str| sc.columns().iter().position(|c| c.name() == n).unwrap(); let (a, b, t, e, q, p) = (c("sym"), c("side"), c("trade_time"), c("event_time"), c("qty"), c("avg_px"));
        let mut loc: BTreeMap<String, Vec<[f64; 5]>> = BTreeMap::new();
        for x in r.get_row_iter(None).unwrap() { let x = x.unwrap(); loc.entry(x.get_string(a).unwrap().clone()).or_default().push([x.get_long(e).unwrap() as f64, x.get_long(t).unwrap() as f64, if x.get_string(b).unwrap() == "SELL" { -1.0 } else { 1.0 }, x.get_double(q).unwrap(), x.get_double(p).unwrap()]); }
        let mut g = got.lock().unwrap(); for (k, v) in loc { g.entry(k).or_default().extend(v); } }); });
    let g = got.into_inner().unwrap(); let dir = "/dev/shm/tk1125-critic-who"; fs::create_dir_all(dir).unwrap(); let (mut n, mut d) = (0, 0);
    let mut o = std::io::BufWriter::new(fs::File::create(format!("{dir}/liq.bin")).unwrap()); let mut names = String::new();
    for (i, (k, mut v)) in g.into_iter().enumerate() { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); let m = v.len(); v.dedup(); d += m - v.len(); n += v.len(); names += &format!("{k}\n"); for r in v { o.write_all(&(i as f64).to_le_bytes()).unwrap(); for y in r { o.write_all(&y.to_le_bytes()).unwrap(); } } }
    fs::write(format!("{dir}/liq.names"), names).unwrap(); println!("files {} unreadable {} rows {n} doubles {d}", files.len(), bad.load(Ordering::Relaxed));
}
