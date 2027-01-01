//! The account's key, from a file whose path is in [`PATH_VAR`]: the first line is the API key, then either the secret of a
//! system-generated (HMAC) key, 64 letters and digits, or the PEM of a self-generated Ed25519 private key; the kind is told by
//! the form. A file that others may read is refused. Nothing here prints or returns any part of it in an error.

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

/// A system-generated secret, as the exchange shows it.
const SECRET_LEN: usize = 64;

/// The key after the API key's line, and whether its order connections log on (Ed25519 alone can).
fn key_of(rest: &str) -> io::Result<(Key, bool)> {
    let secret = rest.trim();
    if secret.len() == SECRET_LEN && secret.bytes().all(|c| c.is_ascii_alphanumeric()) {
        return Ok((Key::hmac(secret.as_bytes()), false));
    }
    let body = rest
        .split_once("-----BEGIN PRIVATE KEY-----")
        .and_then(|(_, rest)| rest.split_once("-----END PRIVATE KEY-----"))
        .ok_or_else(|| refused("neither a secret of 64 letters and digits nor a PEM"))?
        .0;
    let der = base64(body.as_bytes()).ok_or_else(|| refused("the PEM is not base64"))?;
    let key = Key::ed25519_pkcs8(&der).ok_or_else(|| refused("not an Ed25519 key"))?;
    Ok((key, true))
}

/// The account of the file at `path`.
pub fn load(path: &Path) -> io::Result<Account> {
    let mode = std::fs::metadata(path)?.permissions().mode();
    if mode & 0o077 != 0 {
        return Err(refused("others may read or write it; chmod 600"));
    }
    let text = std::fs::read_to_string(path)?;
    let (api_key, rest) = text
        .split_once('\n')
        .ok_or_else(|| refused("one line only"))?;
    let (key, session) = key_of(rest)?;
    Account::new(api_key.trim().as_bytes(), key, session).ok_or_else(|| refused("bad API key"))
}

pub fn from_env() -> io::Result<Account> {
    let path =
        std::env::var_os(PATH_VAR).ok_or_else(|| refused("ALPHA_BINANCE_KEY_FILE is not set"))?;
    load(Path::new(&path))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up secret of the exchange's form.
    const SECRET: &str = "NhqPtmdSJYdKjVHjA7PZj4Mge3R5YNiP1e3UZjInClVN65XAbvqqM6A7H5fATj0j";

    fn read(name: &str, mode: u32, text: &str) -> io::Result<Account> {
        let path = std::env::temp_dir().join(format!("keys-{}-{name}", std::process::id()));
        std::fs::write(&path, text)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))?;
        let read = load(&path);
        std::fs::remove_file(&path)?;
        read
    }

    #[test]
    fn the_kind_is_told_by_the_form() {
        // the made-up seed of 32 bytes of 7
        let pem = "-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEIAcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcH\n-----END PRIVATE KEY-----\n";
        let ed = read("ed", 0o600, &format!("APIKEY\n{pem}")).expect("a PEM");
        assert!(ed.session && matches!(ed.key, Key::Ed25519(_)));
        for (i, text) in [
            format!("APIKEY\n{SECRET}\n"),
            format!("APIKEY\r\n{SECRET}\r\n"),
            format!("APIKEY\n{SECRET}"),
        ]
        .iter()
        .enumerate()
        {
            let h = read(&format!("hmac{i}"), 0o600, text).expect("a secret");
            assert!(!h.session && matches!(h.key, Key::Hmac(_)));
            assert_eq!(h.api_key(), b"APIKEY");
        }
    }

    #[test]
    fn anything_else_is_refused_without_a_part_of_it() {
        let long = format!("{SECRET}x");
        let spoiled = SECRET.replacen('N', "-", 1);
        for (i, (mode, text)) in [
            (0o600, format!("APIKEY\n{long}\n")),
            (0o600, format!("APIKEY\n{}\n", &SECRET[1..])),
            (0o600, format!("APIKEY\n{spoiled}\n")),
            (0o600, format!("APIKEY\n{SECRET}\nmore\n")),
            (0o600, format!("API-KEY\n{SECRET}\n")),
            (0o600, format!("{SECRET}\n")),
            (0o640, format!("APIKEY\n{SECRET}\n")),
        ]
        .iter()
        .enumerate()
        {
            let e = read(&format!("bad{i}"), *mode, text)
                .expect_err("refused")
                .to_string();
            assert!(e.starts_with("key file: "), "{e}");
            assert!(!e.contains(&SECRET[1..9]), "{e}");
            assert!(!e.contains("APIKEY") && !e.contains("API-KEY"), "{e}");
        }
    }
}
