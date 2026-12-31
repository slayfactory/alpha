//! Frame -> trade: the hand parser and the `serde_json` one it is compared with. Prices and quantities: integers of 1e-8.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Trade {
    pub coin: u16,
    pub px: i64,
    pub qty: i64,
    pub t: i64,
    pub buyer_maker: bool,
    /// `X` is `MARKET`.
    pub market: bool,
}

const SLOTS: usize = 4096;

/// Symbol -> coin index, open addressing, nothing allocated on a look-up.
pub struct Symbols {
    key: Vec<[u8; 24]>,
    coin: Vec<u16>,
}

#[inline]
fn key(s: &[u8]) -> ([u8; 24], usize) {
    let mut k = [0u8; 24];
    let n = s.len().min(24);
    k[..n].copy_from_slice(&s[..n]);
    let w = |i: usize| u64::from_le_bytes(k[i..i + 8].try_into().unwrap());
    let h =
        (w(0) ^ w(8).rotate_left(21) ^ w(16).rotate_left(42)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (k, (h >> 52) as usize)
}

impl Symbols {
    pub fn new(coins: &[String]) -> Symbols {
        assert!(coins.len() < SLOTS / 2);
        let mut s = Symbols {
            key: vec![[0; 24]; SLOTS],
            coin: vec![u16::MAX; SLOTS],
        };
        for (i, c) in coins.iter().enumerate() {
            assert!(c.len() <= 24);
            let (k, mut at) = key(c.as_bytes());
            while s.coin[at] != u16::MAX {
                at = (at + 1) % SLOTS;
            }
            (s.key[at], s.coin[at]) = (k, i as u16);
        }
        s
    }

    #[inline]
    pub fn get(&self, name: &[u8]) -> Option<u16> {
        let (k, mut at) = key(name);
        loop {
            if self.coin[at] == u16::MAX {
                return None;
            }
            if self.key[at] == k {
                return Some(self.coin[at]);
            }
            at = (at + 1) % SLOTS;
        }
    }
}

/// A decimal string to 1e-8 units; the end is the first byte that is no digit and no point.
#[inline]
fn fixed(b: &[u8], i: &mut usize) -> i64 {
    let mut v = 0i64;
    while b[*i].wrapping_sub(b'0') < 10 {
        v = v * 10 + i64::from(b[*i] - b'0');
        *i += 1;
    }
    let mut places = 0;
    if b[*i] == b'.' {
        *i += 1;
        while b[*i].wrapping_sub(b'0') < 10 {
            if places < 8 {
                v = v * 10 + i64::from(b[*i] - b'0');
                places += 1;
            }
            *i += 1;
        }
    }
    const P: [i64; 9] = [
        100_000_000,
        10_000_000,
        1_000_000,
        100_000,
        10_000,
        1_000,
        100,
        10,
        1,
    ];
    v * P[places]
}

#[inline]
fn until_quote(b: &[u8], mut i: usize) -> usize {
    while b[i] != b'"' {
        i += 1;
    }
    i
}

/// Order of the keys is free; a key or a string holds no escaped quote (the exchange's trade frames).
#[inline]
pub fn hand(b: &[u8], sym: &Symbols) -> Option<Trade> {
    let mut o = Trade::default();
    let mut seen = 0u8;
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'"' {
            i += 1;
            continue;
        }
        let end = until_quote(b, i + 1);
        let k = if end == i + 2 { b[i + 1] } else { 0 };
        i = end + 1;
        if b.get(i) != Some(&b':') {
            continue;
        }
        i += 1;
        match k {
            b'T' => {
                while b[i].wrapping_sub(b'0') < 10 {
                    o.t = o.t * 10 + i64::from(b[i] - b'0');
                    i += 1;
                }
                seen |= 1;
            }
            b's' => {
                let e = until_quote(b, i + 1);
                o.coin = sym.get(&b[i + 1..e])?;
                i = e + 1;
                seen |= 2;
            }
            b'p' => {
                i += 1;
                o.px = fixed(b, &mut i);
                i += 1;
                seen |= 4;
            }
            b'q' => {
                i += 1;
                o.qty = fixed(b, &mut i);
                i += 1;
                seen |= 8;
            }
            b'X' => {
                let e = until_quote(b, i + 1);
                o.market = &b[i + 1..e] == b"MARKET";
                i = e + 1;
                seen |= 16;
            }
            b'm' => {
                o.buyer_maker = b[i] == b't';
                seen |= 32;
            }
            _ => {
                // Skip a string value whole, so its text is never read as a key.
                if b[i] == b'"' {
                    i = until_quote(b, i + 1) + 1;
                }
            }
        }
    }
    (seen == 63).then_some(o)
}

#[derive(serde::Deserialize)]
struct Outer<'a> {
    #[serde(borrow)]
    data: Inner<'a>,
}

#[derive(serde::Deserialize)]
struct Inner<'a> {
    #[serde(rename = "T")]
    t: i64,
    s: &'a str,
    p: &'a str,
    q: &'a str,
    #[serde(rename = "X")]
    x: &'a str,
    m: bool,
}

/// `serde_json` into borrowed fields (no tree), the same integers.
#[inline]
pub fn serde(b: &[u8], sym: &Symbols) -> Option<Trade> {
    let o: Outer = serde_json::from_slice(b).ok()?;
    let d = o.data;
    let num = |s: &str| {
        let mut v = [0u8; 40];
        v[..s.len()].copy_from_slice(s.as_bytes());
        fixed(&v, &mut 0)
    };
    Some(Trade {
        coin: sym.get(d.s.as_bytes())?,
        px: num(d.p),
        qty: num(d.q),
        t: d.t,
        buyer_maker: d.m,
        market: d.x == "MARKET",
    })
}
