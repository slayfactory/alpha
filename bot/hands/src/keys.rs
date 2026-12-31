//! The account's key, from a file whose path is in [`PATH_VAR`]: the first line is the API key, then the PEM of the Ed25519 private
//! key. A file that others may read is refused. Nothing here prints or returns any part of it in an error.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use alpha_bot_wire::{Account, Key};

/// The variable that names the key file.
pub const PATH_VAR: &str = "ALPHA_BINANCE_KEY_FILE";

fn refused(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("key file: {why}"))
}

/// Base64 without the line ends.
fn base64(text: &[u8]) -> Option<Vec<u8>> {
    let (mut out, mut v, mut bits) = (Vec::new(), 0_u32, 0);
    for &c in text.iter().filter(|c| !c.is_ascii_whitespace()) {
        let six = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        v = (v << 6 | u32::from(six)) & 0xffff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((v >> bits) as u8);
        }
    }
    Some(out)
}

/// The account of the file at `path`: a logged-on session.
pub fn load(path: &Path) -> io::Result<Account> {
    let mode = std::fs::metadata(path)?.permissions().mode();
    if mode & 0o077 != 0 {
        return Err(refused("others may read or write it; chmod 600"));
    }
    let text = std::fs::read_to_string(path)?;
    let (api_key, pem) = text
        .split_once('\n')
        .ok_or_else(|| refused("one line only"))?;
    let body = pem
        .split_once("-----BEGIN PRIVATE KEY-----")
        .and_then(|(_, rest)| rest.split_once("-----END PRIVATE KEY-----"))
        .ok_or_else(|| refused("no PEM of a private key"))?
        .0;
    let der = base64(body.as_bytes()).ok_or_else(|| refused("the PEM is not base64"))?;
    let key = Key::ed25519_pkcs8(&der).ok_or_else(|| refused("not an Ed25519 key"))?;
    Account::new(api_key.trim().as_bytes(), key, true).ok_or_else(|| refused("bad API key"))
}

pub fn from_env() -> io::Result<Account> {
    let path =
        std::env::var_os(PATH_VAR).ok_or_else(|| refused("ALPHA_BINANCE_KEY_FILE is not set"))?;
    load(Path::new(&path))
}
