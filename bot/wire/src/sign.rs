//! The account's key and the signature of a text. The key comes from the caller; nothing here reads a file or prints it.

use ring::hmac;
use ring::signature::Ed25519KeyPair;

use crate::num::Sink;

/// HMAC (the system's secret: each request is signed) or Ed25519 (the only kind `session.logon` takes).
pub enum Key {
    Hmac(hmac::Key),
    Ed25519(Ed25519KeyPair),
}

impl Key {
    pub fn hmac(secret: &[u8]) -> Key {
        Key::Hmac(hmac::Key::new(hmac::HMAC_SHA256, secret))
    }

    /// From the DER of a PKCS#8 private key (the body of its PEM).
    pub fn ed25519_pkcs8(der: &[u8]) -> Option<Key> {
        Ed25519KeyPair::from_pkcs8_maybe_unchecked(der)
            .ok()
            .map(Key::Ed25519)
    }
}

/// The API key, its secret, and whether the order connection is a logged-on session.
pub struct Account {
    api_key: Vec<u8>,
    pub key: Key,
    /// Requests of a logged-on session carry neither key nor signature.
    pub session: bool,
}

/// The kind alone: no byte of a key or a secret reaches a log.
impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Key::Hmac(_) => "Key::Hmac",
            Key::Ed25519(_) => "Key::Ed25519",
        })
    }
}

impl std::fmt::Debug for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Account({:?}, session {})", self.key, self.session)
    }
}

impl Account {
    /// `None` for an API key with a byte a JSON string would not carry, or a session asked of an HMAC key.
    pub fn new(api_key: &[u8], key: Key, session: bool) -> Option<Account> {
        let plain = !api_key.is_empty() && api_key.iter().all(u8::is_ascii_alphanumeric);
        if !plain || (session && matches!(key, Key::Hmac(_))) {
            return None;
        }
        Some(Account {
            api_key: api_key.to_vec(),
            key,
            session,
        })
    }

    pub fn api_key(&self) -> &[u8] {
        &self.api_key
    }

    /// The signature as the request carries it: hex for HMAC, base64 for Ed25519; `url` = percent-coded for a query string.
    pub fn sign(&self, text: &[u8], url: bool, out: &mut impl Sink) {
        match &self.key {
            Key::Hmac(k) => hex(hmac::sign(k, text).as_ref(), out),
            Key::Ed25519(pair) => base64(pair.sign(text).as_ref(), url, out),
        }
    }
}

fn hex(bytes: &[u8], out: &mut impl Sink) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for &b in bytes {
        let at = |n: u8| HEX.get(usize::from(n & 15)).copied().unwrap_or(b'0');
        out.put(&[at(b >> 4), at(b)]);
    }
}

fn base64(bytes: &[u8], url: bool, out: &mut impl Sink) {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for chunk in bytes.chunks(3) {
        let mut v = 0_u32;
        for (i, &b) in chunk.iter().enumerate() {
            v |= u32::from(b) << (16 - 8 * i);
        }
        for i in 0..4 {
            let c = if i <= chunk.len() {
                let six = usize::try_from((v >> (18 - 6 * i)) & 63).unwrap_or(0);
                A.get(six).copied().unwrap_or(b'A')
            } else {
                b'='
            };
            match c {
                b'+' if url => out.put(b"%2B"),
                b'/' if url => out.put(b"%2F"),
                b'=' if url => out.put(b"%3D"),
                _ => out.put(&[c]),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_documentations_hmac_example() {
        // general-info, «SIGNED request example (HMAC)»: its own made-up secret.
        let account = Account::new(
            b"dbefbc809e3e83c283a984c3a1459732ea7db1360ca80c5c2c8867408d28cc83",
            Key::hmac(b"2b5eb11e18796d12d88f13dc27dbbd02c2cc51ff7059765ed9821957d82bb4d9"),
            false,
        )
        .unwrap();
        let mut out = Vec::new();
        account.sign(
            b"symbol=BTCUSDT&side=BUY&type=LIMIT&quantity=1&price=9000&timeInForce=GTC&recvWindow=5000&timestamp=1591702613943",
            false,
            &mut out,
        );
        assert_eq!(
            out,
            b"3c661234138461fcc7a7d8746c6558c9842d4e10870d2ecbedf7777cad694af9"
        );
    }

    #[test]
    fn the_documentations_hmac_example_of_the_websocket_api() {
        // websocket-api, «SIGNED request example (HMAC)»: the parameters sorted by name, its own made-up secret.
        let account = Account::new(
            b"vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A",
            Key::hmac(b"NhqPtmdSJYdKjVHjA7PZj4Mge3R5YNiP1e3UZjInClVN65XAbvqqM6A7H5fATj0j"),
            false,
        )
        .unwrap();
        let mut out = Vec::new();
        account.sign(
            b"apiKey=vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A&price=52000.00&quantity=0.01000000&recvWindow=100&side=SELL&symbol=BTCUSDT&timeInForce=GTC&timestamp=1645423376532&type=LIMIT",
            false,
            &mut out,
        );
        assert_eq!(
            out,
            b"aa1b5712c094bc4e57c05a1a5c1fd8d88dcd628338ea863fec7b88e59fe2db24"
        );
    }

    #[test]
    fn base64_and_its_url_form() {
        let mut out = Vec::new();
        base64(&[0xfb, 0xff, 0xfe, 0x00], false, &mut out);
        assert_eq!(out, b"+//+AA==");
        out.clear();
        base64(&[0xfb, 0xff, 0xfe, 0x00], true, &mut out);
        assert_eq!(out, b"%2B%2F%2F%2BAA%3D%3D");
    }

    #[test]
    fn a_session_needs_ed25519() {
        assert!(Account::new(b"abc", Key::hmac(b"s"), true).is_none());
        assert!(Account::new(b"a\"b", Key::hmac(b"s"), false).is_none());
    }
}
