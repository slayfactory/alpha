//! The two kinds of key the made exchanges know, and what the exchange checks of a request before it carries it out. A made
//! exchange tells the kind as the real one does, by the key the request names (on a signed `GET`, by the signature's form).

#![allow(dead_code)]

use std::cell::Cell;

use alpha_bot_wire::json::{self, Val};
use alpha_bot_wire::{Account, Key};

/// The system-generated key and its made-up secret.
pub const HMAC_API_KEY: &str = "MADEUPHMACKEY";
pub const SECRET: &str = "NhqPtmdSJYdKjVHjA7PZj4Mge3R5YNiP1e3UZjInClVN65XAbvqqM6A7H5fATj0j";
/// The self-generated Ed25519 one.
pub const ED_API_KEY: &str = "MADEUPKEY";
/// Its private key: the PKCS#8 of a made-up seed of 32 bytes of 7.
pub const ED_PEM: [&str; 3] = [
    "-----BEGIN PRIVATE KEY-----",
    "MC4CAQAwBQYDK2VwBCIEIAcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcH",
    "-----END PRIVATE KEY-----",
];

thread_local! {
    static HMAC: Cell<bool> = const { Cell::new(false) };
}

/// Runs `test` with each kind of key: [`account`] gives that kind on this thread.
pub fn both(test: impl Fn()) {
    for hmac in [false, true] {
        use_hmac(hmac);
        eprintln!("with the {} key", if hmac { "HMAC" } else { "Ed25519" });
        test();
    }
    use_hmac(false);
}

/// A long walk runs with one kind alone, the one in use: [`both`] would double it.
pub fn in_use(test: impl Fn()) {
    use_hmac(true);
    test();
    use_hmac(false);
}

pub fn use_hmac(hmac: bool) {
    HMAC.set(hmac);
}

pub fn hmac() -> bool {
    HMAC.get()
}

pub fn api_key() -> &'static [u8] {
    if hmac() {
        HMAC_API_KEY.as_bytes()
    } else {
        ED_API_KEY.as_bytes()
    }
}

/// The account of this thread's kind.
pub fn account() -> Account {
    of(hmac())
}

fn of(hmac: bool) -> Account {
    let account = if hmac {
        Account::new(HMAC_API_KEY.as_bytes(), Key::hmac(SECRET.as_bytes()), false)
    } else {
        let mut der = vec![
            0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22,
            0x04, 0x20,
        ];
        der.extend([7; 32]);
        Account::new(
            ED_API_KEY.as_bytes(),
            Key::ed25519_pkcs8(&der).unwrap(),
            true,
        )
    };
    account.unwrap()
}

/// A stamp older than its window, or more than a second ahead: -1021.
fn in_time(stamp: Option<i64>, window: Option<i64>, now: i64) -> Result<(), i32> {
    let stamp = stamp.ok_or(-1102)?;
    let window = window.unwrap_or(5_000);
    if stamp < now - window || stamp > now + 1_000 {
        return Err(-1021);
    }
    Ok(())
}

/// Is `signature` that of `text` by the account of this kind? Both kinds sign one text one way.
fn signed_well(hmac: bool, text: &str, url: bool, signature: &[u8]) -> Result<(), i32> {
    let mut want = Vec::new();
    of(hmac).sign(text.as_bytes(), url, &mut want);
    if want == signature {
        Ok(())
    } else {
        Err(-1022)
    }
}

/// A request of the WebSocket API: `Err` = the exchange's code. A connection that is `logged` on asks without key and signature.
pub fn check_ws(request: &Val<'_>, now: i64, logged: bool) -> Result<(), i32> {
    let method = request.get(b"method").and_then(Val::text).unwrap_or(b"");
    let params = request.get(b"params").ok_or(-1102)?;
    let mut sorted: Vec<(String, String)> = Vec::new();
    let (mut key, mut signature, mut stamp, mut window) = (None, None, None, None);
    for (name, value) in params.fields() {
        let text = match value.text() {
            Some(s) => String::from_utf8_lossy(s).into_owned(),
            None => value.int().map_or_else(String::new, |v| v.to_string()),
        };
        match name {
            b"signature" => {
                signature = Some(text);
                continue;
            }
            b"apiKey" => key = Some(text.clone()),
            b"timestamp" => stamp = value.int(),
            b"recvWindow" => window = value.int(),
            _ => {}
        }
        sorted.push((String::from_utf8_lossy(name).into_owned(), text));
    }
    let logon = method == b"session.logon";
    if key.is_none() && signature.is_none() && logged && !logon {
        return in_time(stamp, window, now);
    }
    let hmac = match key.as_deref() {
        Some(HMAC_API_KEY) => true,
        Some(ED_API_KEY) => false,
        Some(_) => return Err(-2015),
        None => return Err(-2014),
    };
    // the key alone
    if method == b"userDataStream.start" {
        return Ok(());
    }
    let signature = signature.ok_or(-1022)?;
    in_time(stamp, window, now)?;
    sorted.sort();
    let text: Vec<String> = sorted.iter().map(|(n, v)| format!("{n}={v}")).collect();
    // `session.logon` takes Ed25519 alone
    if logon && hmac {
        return Err(-1022);
    }
    signed_well(hmac, &text.join("&"), false, signature.as_bytes())
}

/// [`check_ws`] of the request's text.
pub fn check_ws_text(request: &str, now: i64, logged: bool) -> Result<(), i32> {
    check_ws(&json::parse(request.as_bytes()).ok_or(-1100)?, now, logged)
}

/// The key a signature's form belongs to.
fn hmac_form(signature: &str) -> bool {
    signature.len() == 64 && signature.bytes().all(|c| c.is_ascii_hexdigit())
}

/// A signed request over HTTPS, `path?query`: the signature last, over all before it.
pub fn check_rest(path: &str, now: i64) -> Result<(), i32> {
    let query = path.split_once('?').map_or("", |p| p.1);
    let (signed, signature) = query.rsplit_once("&signature=").ok_or(-1022)?;
    let value = |name: &str| {
        signed
            .split('&')
            .find_map(|p| p.strip_prefix(name)?.strip_prefix('='))
            .and_then(|v| v.parse::<i64>().ok())
    };
    in_time(value("timestamp"), value("recvWindow"), now)?;
    signed_well(hmac_form(signature), signed, true, signature.as_bytes())
}

/// The key named in the head of a signed request (`X-MBX-APIKEY`) must be the one that signed it.
pub fn check_head(head: &str, path: &str) -> Result<(), i32> {
    let named = head
        .lines()
        .find_map(|l| l.strip_prefix("X-MBX-APIKEY: "))
        .ok_or(-2014)?
        .trim();
    let signature = path.rsplit_once("&signature=").map(|p| p.1);
    let of_the_signature = signature.map(|s| {
        if hmac_form(s) {
            HMAC_API_KEY
        } else {
            ED_API_KEY
        }
    });
    match of_the_signature {
        Some(key) if key != named => Err(-2015),
        _ if named != HMAC_API_KEY && named != ED_API_KEY => Err(-2015),
        _ => Ok(()),
    }
}
