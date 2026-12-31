//! Decision -> bytes: an `order.place` request of a WebSocket API. The text that does not change is prepared per coin
//! before the blow; price, quantity, time and id are written between the pieces. The key is a made-up test key.

use ring::hmac;
use ring::signature::Ed25519KeyPair;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    Hmac,
    Ed25519,
    /// A session logged on once: no signature and no key in the order.
    Session,
}

const API_KEY: &str = "BENCHbenchBENCHbenchBENCHbenchBENCHbenchBENCHbenchBENCHbench0000";

struct Template {
    /// `&positionSide=LONG&price=` .. per side.
    side: [(&'static str, &'static str); 2],
    symbol: String,
}

pub struct Orders {
    coins: Vec<Template>,
    hmac: hmac::Key,
    ed: Ed25519KeyPair,
    query: Vec<u8>,
}

#[inline]
fn int(out: &mut Vec<u8>, mut v: u64) {
    let mut b = [0u8; 20];
    let mut i = 20;
    loop {
        i -= 1;
        b[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    out.extend_from_slice(&b[i..]);
}

/// 1e-8 units as a decimal string without trailing zeros.
#[inline]
fn fixed(out: &mut Vec<u8>, v: u64) {
    int(out, v / 100_000_000);
    let mut frac = v % 100_000_000;
    if frac == 0 {
        return;
    }
    out.push(b'.');
    let mut k = 10_000_000;
    while frac > 0 {
        out.push(b'0' + (frac / k) as u8);
        frac %= k;
        k /= 10;
    }
}

#[derive(Clone, Copy)]
pub struct Fields {
    pub coin: u16,
    pub side: usize,
    pub px: i64,
    pub qty: i64,
    pub time: u64,
    pub id: u64,
}

impl Orders {
    pub fn new(coins: &[String]) -> Orders {
        let seed = [7u8; 32];
        Orders {
            coins: coins
                .iter()
                .map(|c| Template {
                    side: [("LONG", "BUY"), ("SHORT", "SELL")],
                    symbol: c.clone(),
                })
                .collect(),
            hmac: hmac::Key::new(
                hmac::HMAC_SHA256,
                b"bench-secret-bench-secret-bench-secret-bench-secret-bench-secret",
            ),
            ed: Ed25519KeyPair::from_seed_unchecked(&seed).unwrap(),
            query: Vec::with_capacity(512),
        }
    }

    /// The signature's text (parameters in name order).
    #[inline]
    fn query(&mut self, f: &Fields) {
        let t = &self.coins[f.coin as usize];
        let (pos, side) = t.side[f.side];
        let q = &mut self.query;
        q.clear();
        let mut s = |b: &str| q.extend_from_slice(b.as_bytes());
        s("apiKey=");
        s(API_KEY);
        s("&newClientOrderId=r");
        int(q, f.id);
        q.extend_from_slice(b"&positionSide=");
        q.extend_from_slice(pos.as_bytes());
        q.extend_from_slice(b"&price=");
        fixed(q, f.px as u64);
        q.extend_from_slice(b"&quantity=");
        fixed(q, f.qty as u64);
        q.extend_from_slice(b"&side=");
        q.extend_from_slice(side.as_bytes());
        q.extend_from_slice(b"&symbol=");
        q.extend_from_slice(t.symbol.as_bytes());
        q.extend_from_slice(b"&timeInForce=GTX&timestamp=");
        int(q, f.time);
        q.extend_from_slice(b"&type=LIMIT");
    }

    /// The JSON up to the signature (the whole request for a session).
    #[inline]
    pub fn json(&self, out: &mut Vec<u8>, f: &Fields, signed: bool) {
        let t = &self.coins[f.coin as usize];
        let (pos, side) = t.side[f.side];
        let s = |out: &mut Vec<u8>, b: &str| out.extend_from_slice(b.as_bytes());
        s(out, r#"{"id":"r"#);
        int(out, f.id);
        s(out, r#"","method":"order.place","params":{"#);
        if signed {
            s(out, r#""apiKey":""#);
            s(out, API_KEY);
            s(out, r#"","#);
        }
        s(out, r#""newClientOrderId":"r"#);
        int(out, f.id);
        s(out, r#"","positionSide":""#);
        s(out, pos);
        s(out, r#"","price":""#);
        fixed(out, f.px as u64);
        s(out, r#"","quantity":""#);
        fixed(out, f.qty as u64);
        s(out, r#"","side":""#);
        s(out, side);
        s(out, r#"","symbol":""#);
        s(out, &t.symbol);
        s(out, r#"","timeInForce":"GTX","timestamp":"#);
        int(out, f.time);
        s(out, r#","type":"LIMIT""#);
        if !signed {
            s(out, "}}");
        }
    }

    /// Signs and closes a signed request begun by `json`.
    #[inline]
    pub fn sign(&mut self, out: &mut Vec<u8>, f: &Fields, how: Sign) {
        if how == Sign::Session {
            return;
        }
        self.query(f);
        out.extend_from_slice(br#","signature":""#);
        match how {
            Sign::Hmac => {
                const HEX: &[u8] = b"0123456789abcdef";
                for &b in hmac::sign(&self.hmac, &self.query).as_ref() {
                    out.extend_from_slice(&[HEX[(b >> 4) as usize], HEX[(b & 15) as usize]]);
                }
            }
            _ => base64(out, self.ed.sign(&self.query).as_ref()),
        }
        out.extend_from_slice(br#""}}"#);
    }

    #[inline]
    pub fn build(&mut self, out: &mut Vec<u8>, f: &Fields, how: Sign) {
        self.json(out, f, how != Sign::Session);
        self.sign(out, f, how);
    }
}

fn base64(out: &mut Vec<u8>, b: &[u8]) {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for c in b.chunks(3) {
        let v = c
            .iter()
            .enumerate()
            .fold(0u32, |v, (i, &x)| v | u32::from(x) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= c.len() {
                A[(v >> (18 - 6 * i) & 63) as usize]
            } else {
                b'='
            });
        }
    }
}

/// A masked client text frame around `payload`.
#[inline]
pub fn ws_frame(out: &mut Vec<u8>, payload: &[u8], key: u32) {
    out.clear();
    out.push(0x81);
    if payload.len() < 126 {
        out.push(0x80 | payload.len() as u8);
    } else {
        out.push(0x80 | 126);
        out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    }
    let k = key.to_le_bytes();
    out.extend_from_slice(&k);
    let start = out.len();
    out.extend_from_slice(payload);
    let k8 = u64::from(key) | u64::from(key) << 32;
    let mut it = out[start..].chunks_exact_mut(8);
    for c in &mut it {
        let v = u64::from_le_bytes((&*c).try_into().unwrap()) ^ k8;
        c.copy_from_slice(&v.to_le_bytes());
    }
    for (i, b) in it.into_remainder().iter_mut().enumerate() {
        *b ^= k[i % 4];
    }
}
