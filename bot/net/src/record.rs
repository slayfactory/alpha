//! The TLS 1.3 record layer after the handshake. `rustls` makes the handshake and gives up its traffic keys; records are then
//! opened in place with `ring`. The reason: `rustls` copies every received record into a new buffer (`take_received_plaintext`),
//! and the first thread must allocate nothing.

use ring::aead::{
    Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM, AES_256_GCM, CHACHA20_POLY1305,
};
use rustls::ConnectionTrafficSecrets;
use std::io;

const HEAD: usize = 5;
const TAG: usize = 16;
/// The largest body a record may have: 2^14 bytes, the inner type and the room the standard gives the cipher.
const MAX_BODY: usize = (1 << 14) + 256;

pub const APPLICATION: u8 = 23;
pub const HANDSHAKE: u8 = 22;
pub const ALERT: u8 = 21;
const CHANGE_CIPHER: u8 = 20;
/// The handshake message that changes the keys: we do not follow it, the connection is replaced.
pub const KEY_UPDATE: u8 = 24;

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("TLS record: {what}"))
}

/// One direction's key, its IV and the number of the next record.
pub struct Half {
    key: LessSafeKey,
    iv: [u8; 12],
    seq: u64,
}

/// What a record held: its inner content type, where the content lies in the bytes given, and the record's whole length.
#[derive(Debug, PartialEq, Eq)]
pub struct Opened {
    pub kind: u8,
    pub start: usize,
    pub end: usize,
    pub used: usize,
}

impl Half {
    pub fn new(seq: u64, secrets: &ConnectionTrafficSecrets) -> io::Result<Half> {
        let (algorithm, key, iv) = match secrets {
            ConnectionTrafficSecrets::Aes128Gcm { key, iv } => (&AES_128_GCM, key, iv),
            ConnectionTrafficSecrets::Aes256Gcm { key, iv } => (&AES_256_GCM, key, iv),
            ConnectionTrafficSecrets::Chacha20Poly1305 { key, iv } => (&CHACHA20_POLY1305, key, iv),
            _ => return Err(bad("a cipher this layer does not know")),
        };
        let key = UnboundKey::new(algorithm, key.as_ref()).map_err(|_| bad("key"))?;
        Ok(Half {
            key: LessSafeKey::new(key),
            iv: iv.as_ref().try_into().map_err(|_| bad("iv"))?,
            seq,
        })
    }

    /// A half of the same cipher with a key of zeros, for a text that is sealed and thrown away ([`crate::conn::Conn::warm`]):
    /// it holds no secret and what it seals is never sent.
    pub fn spare(&self) -> io::Result<Half> {
        let algorithm = self.key.algorithm();
        let zeros = [0u8; 32];
        let key = zeros
            .get(..algorithm.key_len())
            .ok_or_else(|| bad("the key's length"))?;
        let key = UnboundKey::new(algorithm, key).map_err(|_| bad("key"))?;
        Ok(Half {
            key: LessSafeKey::new(key),
            iv: [0; 12],
            seq: 0,
        })
    }

    /// A spare half's count back to its first record: the same record is opened again ([`crate::conn::Conn::dry`]). Only for a
    /// key of zeros, whose nonces keep nothing secret.
    pub(crate) fn again(&mut self) {
        self.seq = 0;
    }

    fn nonce(&mut self) -> Nonce {
        let mut n = self.iv;
        for (a, b) in n.iter_mut().skip(4).zip(self.seq.to_be_bytes()) {
            *a ^= b;
        }
        self.seq += 1;
        Nonce::assume_unique_for_key(n)
    }

    /// Opens the first record of `b` in place; `None` = not all of it is here yet.
    pub fn open(&mut self, b: &mut [u8]) -> io::Result<Option<Opened>> {
        let Some(&[kind, _, _, hi, lo]) = b.first_chunk::<HEAD>() else {
            return Ok(None);
        };
        let len = usize::from(u16::from_be_bytes([hi, lo]));
        if len > MAX_BODY {
            return Err(bad("too long"));
        }
        let used = HEAD + len;
        let Some(record) = b.get_mut(..used) else {
            return Ok(None);
        };
        if kind == CHANGE_CIPHER {
            return Ok(Some(Opened {
                kind,
                start: HEAD,
                end: HEAD,
                used,
            }));
        }
        let (head, body) = record.split_at_mut(HEAD);
        let aad: [u8; HEAD] = head.try_into().map_err(|_| bad("head"))?;
        let nonce = self.nonce();
        let plain = self
            .key
            .open_in_place(nonce, Aad::from(aad), body)
            .map_err(|_| bad("does not open"))?;
        // Content, its type, then zeros of padding.
        let last = plain
            .iter()
            .rposition(|&x| x != 0)
            .ok_or_else(|| bad("no content type"))?;
        Ok(Some(Opened {
            kind: plain.get(last).copied().unwrap_or(0),
            start: HEAD,
            end: HEAD + last,
            used,
        }))
    }

    /// One application record of `data` into `out`; its length.
    pub fn seal(&mut self, data: &[u8], out: &mut [u8]) -> io::Result<usize> {
        let inner = data.len() + 1;
        let total = HEAD + inner + TAG;
        if inner > MAX_BODY - TAG {
            return Err(bad("too much for one record"));
        }
        let out = out.get_mut(..total).ok_or_else(|| bad("no room"))?;
        let (head, rest) = out.split_at_mut(HEAD);
        let (body, tag) = rest.split_at_mut(inner);
        let [hi, lo] = u16::try_from(inner + TAG)
            .map_err(|_| bad("too long"))?
            .to_be_bytes();
        head.copy_from_slice(&[APPLICATION, 3, 3, hi, lo]);
        let (content, kind) = body.split_at_mut(data.len());
        content.copy_from_slice(data);
        kind.copy_from_slice(&[APPLICATION]);
        let aad: [u8; HEAD] = [APPLICATION, 3, 3, hi, lo];
        let nonce = self.nonce();
        let t = self
            .key
            .seal_in_place_separate_tag(nonce, Aad::from(aad), body)
            .map_err(|_| bad("seal"))?;
        tag.copy_from_slice(t.as_ref());
        Ok(total)
    }
}
