//! A frame of the combined raw-trade stream -> a trade, without allocating: the hand parser of the speed bench
//! (`tools/p42/tk1125/robot-speed`, TK-1125: 0.28 us at the middle against 0.88 of `serde_json`), with the trade id. Prices and
//! quantities: integers of 1e-8.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Trade {
    pub coin: u16,
    pub px: i64,
    pub qty: i64,
    pub t_ms: i64,
    pub id: u64,
    pub buyer_maker: bool,
    /// `X` is `MARKET`.
    pub market: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parsed {
    Trade(Trade),
    /// A trade of a symbol that is not in the table.
    Unknown,
    /// Not a trade: the answer to a subscription, another event.
    Other,
    /// A trade with a field missing or unreadable.
    Bad,
}

const SLOTS: usize = 4096;
/// Coins the table takes.
pub const MAX_COINS: usize = SLOTS / 2;
const NAME: usize = 32;

/// Symbol -> coin index, open addressing; nothing is allocated by a look-up or an insert.
pub struct Symbols {
    key: Vec<[u8; NAME]>,
    coin: Vec<u16>,
    len: usize,
}

fn key(s: &[u8]) -> Option<([u8; NAME], usize)> {
    let mut k = [0u8; NAME];
    k.get_mut(..s.len())?.copy_from_slice(s);
    let mut h = 0u64;
    for (i, w) in k.chunks_exact(8).enumerate() {
        let mut a = [0u8; 8];
        a.copy_from_slice(w);
        h ^= u64::from_le_bytes(a).rotate_left(17 * i as u32);
    }
    Some((k, (h.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 52) as usize))
}

impl Default for Symbols {
    fn default() -> Self {
        Symbols {
            key: vec![[0; NAME]; SLOTS],
            coin: vec![u16::MAX; SLOTS],
            len: 0,
        }
    }
}

impl Symbols {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The coin's index: the old one, or the next free one. `None` = the table is full or the name is too long.
    pub fn insert(&mut self, name: &[u8]) -> Option<u16> {
        if let Some(c) = self.get(name) {
            return Some(c);
        }
        if self.len >= MAX_COINS {
            return None;
        }
        let (k, mut at) = key(name)?;
        while self.coin[at % SLOTS] != u16::MAX {
            at += 1;
        }
        let c = self.len as u16;
        self.key[at % SLOTS] = k;
        self.coin[at % SLOTS] = c;
        self.len += 1;
        Some(c)
    }

    pub fn get(&self, name: &[u8]) -> Option<u16> {
        let (k, mut at) = key(name)?;
        loop {
            let c = *self.coin.get(at % SLOTS)?;
            if c == u16::MAX {
                return None;
            }
            if self.key.get(at % SLOTS) == Some(&k) {
                return Some(c);
            }
            at += 1;
        }
    }
}

fn byte(b: &[u8], i: usize) -> u8 {
    b.get(i).copied().unwrap_or(0)
}

/// Digits from `i` on.
fn integer(b: &[u8], i: &mut usize) -> Option<u64> {
    let start = *i;
    let mut v = 0u64;
    while byte(b, *i).wrapping_sub(b'0') < 10 {
        v = v
            .checked_mul(10)?
            .checked_add(u64::from(byte(b, *i) - b'0'))?;
        *i += 1;
    }
    (*i > start).then_some(v)
}

/// A decimal string with an exponent (`4.475E-4`, as the archive writes small prices) to 1e-8 units; `e` = where its mantissa
/// ends.
fn with_exponent(b: &[u8], from: usize, e: usize, i: &mut usize) -> Option<i64> {
    *i = e + 1;
    let down = byte(b, *i) == b'-';
    *i += usize::from(down || byte(b, *i) == b'+');
    let exp = i32::try_from(integer(b, i)?).ok().filter(|&x| x <= 30)?;
    let (mut v, mut places, mut after) = (0i128, 0i32, false);
    for &c in b.get(from..e)? {
        if c == b'.' {
            after = true;
        } else if places < 30 {
            v = v.checked_mul(10)?.checked_add(i128::from(c - b'0'))?;
            places += i32::from(after);
        }
    }
    let scale = 8 - places + if down { -exp } else { exp };
    let by = 10i128.checked_pow(scale.unsigned_abs());
    let v = if scale >= 0 {
        v.checked_mul(by?)?
    } else {
        by.map_or(0, |by| v / by)
    };
    i64::try_from(v).ok()
}

/// A decimal string to 1e-8 units, digits past the eighth place dropped.
pub fn fixed(b: &[u8], i: &mut usize) -> Option<i64> {
    let from = *i;
    let mut v = i64::try_from(integer(b, i)?).ok()?;
    let mut places = 0u32;
    if byte(b, *i) == b'.' {
        *i += 1;
        while byte(b, *i).wrapping_sub(b'0') < 10 {
            if places < 8 {
                v = v
                    .checked_mul(10)?
                    .checked_add(i64::from(byte(b, *i) - b'0'))?;
                places += 1;
            }
            *i += 1;
        }
    }
    if byte(b, *i) | 0x20 == b'e' {
        return with_exponent(b, from, *i, i);
    }
    v.checked_mul(10i64.pow(8 - places))
}

/// The position of the next quote at or after `i`, or the end.
fn quote(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && byte(b, i) != b'"' {
        i += 1;
    }
    i
}

fn text(b: &[u8], i: usize) -> (&[u8], usize) {
    let e = quote(b, i + 1);
    (b.get(i + 1..e).unwrap_or(&[]), e + 1)
}

/// The order of the keys is free; a key or a string holds no escaped quote (the exchange's trade frames).
pub fn frame(b: &[u8], sym: &Symbols) -> Parsed {
    let mut o = Trade::default();
    let (mut seen, mut trade, mut unknown) = (0u8, false, false);
    let mut i = 0;
    while i < b.len() {
        if byte(b, i) != b'"' {
            i += 1;
            continue;
        }
        let end = quote(b, i + 1);
        let k = if end == i + 2 { byte(b, i + 1) } else { 0 };
        i = end + 1;
        if byte(b, i) != b':' {
            continue;
        }
        i += 1;
        match k {
            b'e' => {
                let (v, next) = text(b, i);
                trade = v == b"trade";
                i = next;
            }
            b'T' => {
                if let Some(v) = integer(b, &mut i).and_then(|v| i64::try_from(v).ok()) {
                    o.t_ms = v;
                    seen |= 1;
                }
            }
            b's' => {
                let (v, next) = text(b, i);
                match sym.get(v) {
                    Some(c) => o.coin = c,
                    None => unknown = true,
                }
                seen |= 2;
                i = next;
            }
            b'p' | b'q' => {
                i += 1;
                if let Some(v) = fixed(b, &mut i) {
                    if k == b'p' {
                        o.px = v;
                        seen |= 4;
                    } else {
                        o.qty = v;
                        seen |= 8;
                    }
                }
                i += 1;
            }
            b'X' => {
                let (v, next) = text(b, i);
                o.market = v == b"MARKET";
                seen |= 16;
                i = next;
            }
            b'm' => {
                o.buyer_maker = byte(b, i) == b't';
                seen |= 32;
            }
            b't' => {
                if let Some(v) = integer(b, &mut i) {
                    o.id = v;
                    seen |= 64;
                }
            }
            _ => {
                // A string value is skipped whole, so that its text is never read as a key.
                if byte(b, i) == b'"' {
                    i = quote(b, i + 1) + 1;
                }
            }
        }
    }
    if !trade {
        Parsed::Other
    } else if seen != 127 {
        Parsed::Bad
    } else if unknown {
        Parsed::Unknown
    } else {
        Parsed::Trade(o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(names: &[&str]) -> Symbols {
        let mut s = Symbols::default();
        for n in names {
            s.insert(n.as_bytes()).unwrap();
        }
        s
    }

    #[test]
    fn exponents() {
        for (text, e8) in [
            ("4.475E-4", 44_750),
            ("1e-7", 10),
            ("1.2E+3", 120_000_000_000),
            ("1.5e0", 150_000_000),
            ("12345e-12", 1),
            ("9e-10", 0),
        ] {
            let mut at = 0;
            assert_eq!(fixed(text.as_bytes(), &mut at), Some(e8), "{text}");
            assert_eq!(at, text.len(), "{text}");
        }
        assert_eq!(fixed(b"1e40", &mut 0), None);
    }

    #[test]
    fn a_raw_trade_of_the_combined_stream() {
        let sym = table(&["BTCUSDT", "币安人生USDT"]);
        let f = r#"{"stream":"btcusdt@trade","data":{"e":"trade","E":1796342400125,"T":1796342400123,"s":"BTCUSDT","t":7123456789,"p":"103479.10","q":"0.002","X":"MARKET","m":true}}"#;
        assert_eq!(
            frame(f.as_bytes(), &sym),
            Parsed::Trade(Trade {
                coin: 0,
                px: 10_347_910_000_000,
                qty: 200_000,
                t_ms: 1_796_342_400_123,
                id: 7_123_456_789,
                buyer_maker: true,
                market: true,
            })
        );
        let g = r#"{"stream":"币安人生usdt@trade","data":{"e":"trade","E":1,"T":2,"s":"币安人生USDT","t":3,"p":"0","q":"0","X":"INSURANCE_FUND","m":false}}"#;
        assert!(
            matches!(frame(g.as_bytes(), &sym), Parsed::Trade(t) if t.coin == 1 && !t.market && t.id == 3)
        );
    }

    #[test]
    fn what_is_not_a_trade_of_ours() {
        let sym = table(&["AUSDT"]);
        assert_eq!(frame(br#"{"result":null,"id":1}"#, &sym), Parsed::Other);
        let unknown =
            br#"{"e":"trade","T":2,"s":"BUSDT","t":3,"p":"1","q":"1","X":"MARKET","m":false}"#;
        assert_eq!(frame(unknown, &sym), Parsed::Unknown);
        let cut = br#"{"e":"trade","T":2,"s":"AUSDT","p":"1","q":"1","X":"MARKET","m":false}"#;
        assert_eq!(frame(cut, &sym), Parsed::Bad);
    }

    #[test]
    fn an_insert_twice_is_one_coin() {
        let mut s = table(&["AUSDT", "BUSDT"]);
        assert_eq!(s.insert(b"AUSDT"), Some(0));
        assert_eq!(
            (s.len(), s.get(b"BUSDT"), s.get(b"CUSDT")),
            (2, Some(1), None)
        );
        assert_eq!(s.insert(&[b'x'; 33]), None);
    }
}
