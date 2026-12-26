const D: i64 = 86_400_000;
fn date(d: i64) -> String { let z = d + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", yoe + era * 400 + i64::from(m <= 2)) }
fn pipe(b: &[u8]) -> Vec<u8> { let mut c = Command::new("zstd").args(["-dcq"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap(); let mut i = c.stdin.take().unwrap(); let mut o = vec![]; std::thread::scope(|s| { s.spawn(move || { let _ = i.write_all(b); }); c.stdout.take().unwrap().read_to_end(&mut o).unwrap(); }); c.wait().unwrap(); o }
#[derive(Clone, Copy)] struct P { t: i64, p: i64, sell: bool }
fn day(coin: &str, d: i64) -> Vec<P> {
    let Ok(b) = fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return vec![] }; assert_eq!(&b[0..4], b"TK42");
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize; let (n, ca) = (u(28), u(68)); let a = pipe(&b[96..96 + ca]);
    let mut i = 16; let get = |i: &mut usize| { let (mut v, mut s) = (0u64, 0); loop { let c = a[*i]; *i += 1; v |= u64::from(c & 127) << s; if c < 128 { return v } s += 7 } };
    let mut p = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap()); let mut t = d * D; let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = get(&mut i); let w = get(&mut i); p += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; t += (w >> 1) as i64; o.push(P { t, p, sell: w & 1 == 1 }) } o
}

