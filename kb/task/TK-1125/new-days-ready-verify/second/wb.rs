// TK-1125 verifier, SEEN DAYS ONLY (refuses hours before 1 October 2026 and after 18 December): the book of one moment three ways from the vendor's raw hours.
// full = the hour's own snapshot rows and the changes after them; warm = the changes of 90 minutes alone (as `book warm`); fixed = warm, and where
// a bid stands at or over an ask the one changed longer ago is dropped, until none does.
// usage: wb <coin> <usual near> <warm near> <ms> <file h-2> <file h-1> <file h>
use anyhow::{Context, Result};
use bytes::Bytes;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::RowAccessor;
use std::collections::BTreeMap;
type Side = BTreeMap<u64, (f64, i64)>; // price x 1e10 -> size, time of the last change
fn px(s: &str) -> Result<u64> { Ok((s.parse::<f64>()? * 1e10).round() as u64) }
fn near(b: &Side, a: &Side) -> String {
    let f = |p: u64| p as f64 / 1e10;
    let (Some(&bb), Some(&ba)) = (b.keys().next_back(), a.keys().next()) else { return "no book".into() };
    let nb: f64 = b.iter().filter(|(&p, _)| f(p) >= f(bb) * 0.98).map(|(&p, v)| f(p) * v.0).sum();
    let na: f64 = a.iter().filter(|(&p, _)| f(p) <= f(ba) * 1.02).map(|(&p, v)| f(p) * v.0).sum();
    format!("bid {} ask {} within 2 %: {:.0} / {:.0}", f(bb), f(ba), nb, na)
}
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let t0: i64 = a[3].parse()?;
    anyhow::ensure!((1_790_812_800_000 + 7_200_000..1_797_638_400_000).contains(&t0), "not a seen day");
    let since = t0 - 100 - 90 * 60_000;
    let (mut fb, mut fa, mut wb, mut wa): (Side, Side, Side, Side) = Default::default();
    let (mut was, mut breaks, mut lu, mut lt, mut stop) = (false, String::new(), -1i64, 0i64, false);
    for path in &a[4..] {
        if stop || path == "-" { continue; }
        let raw = std::fs::read(path)?;
        let plain = if raw.starts_with(b"PAR1") { Bytes::from(raw) } else { Bytes::from(zstd::stream::decode_all(&raw[..])?) };
        let f = SerializedFileReader::new(plain)?;
        let names: Vec<String> = f.metadata().file_metadata().schema_descr().columns().iter().map(|c| c.name().to_string()).collect();
        let c = |n: &str| names.iter().position(|x| x == n).with_context(|| n.to_string());
        let (tx, ty, u, pu, sd, p, q) = (c("transaction_time")?, c("event_type")?, c("final_update_id")?, c("prev_final_update_id")?, c("side")?, c("price")?, c("quantity")?);
        for r in f.get_row_iter(None)? {
            let r = r?;
            let snap = r.get_string(ty)? == "snapshot";
            let t = r.get_long(tx).unwrap_or(lt);
            if t > t0 { stop = true; break; }
            let (price, size, bid) = (px(r.get_string(p)?)?, r.get_string(q)?.parse::<f64>()?, r.get_string(sd)? == "bid");
            if snap { if !was { fb.clear(); fa.clear(); } }
            else {
                let id = r.get_long(u)?;
                if id != lu { if lu >= 0 && r.get_long(pu)? != lu { breaks += &format!(" {} s before, silence {} s;", (t0 - t) / 1000, (t - lt) / 1000); } lu = id; }
            }
            was = snap;
            lt = lt.max(t);
            for (s, on) in [(if bid { &mut fb } else { &mut fa }, true), (if bid { &mut wb } else { &mut wa }, !snap)] {
                if on { if size > 0.0 { s.insert(price, (size, t)); } else { s.remove(&price); } }
            }
        }
    }
    wb.retain(|_, v| v.1 >= since); wa.retain(|_, v| v.1 >= since);
    let warm = near(&wb, &wa);
    let mut gone = 0;
    while let (Some((&b, &vb)), Some((&s, &vs))) = (wb.iter().next_back(), wa.iter().next()) {
        if b < s { break; }
        if vb.1 < vs.1 { wb.remove(&b); } else if vs.1 < vb.1 { wa.remove(&s); } else { wb.remove(&b); wa.remove(&s); }
        gone += 1;
    }
    println!("{} {} | stored usual {} warm {}\n   full  {}\n   warm  {}\n   fixed {} ({} levels dropped)\n   breaks in 90 min:{}", a[0], t0, a[1], a[2], near(&fb, &fa), warm, near(&wb, &wa), gone, if breaks.is_empty() { " none" } else { &breaks });
    Ok(())
}
