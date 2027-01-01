//! A JSON reader over the message's own bytes, without allocation. A document is checked whole before anything is read from it, so that a cut
//! message never gives a shortened number: no prefix of an object is an object.

/// Deeper than anything the exchange sends.
const DEPTH: u32 = 12;

/// One value of a checked document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Val<'a>(&'a [u8]);

fn space(b: &[u8], mut i: usize) -> usize {
    while matches!(b.get(i), Some(b' ' | b'\t' | b'\r' | b'\n')) {
        i += 1;
    }
    i
}

/// The index after the string that starts at `i`.
fn string(b: &[u8], i: usize) -> Option<usize> {
    if *b.get(i)? != b'"' {
        return None;
    }
    let mut i = i + 1;
    loop {
        match *b.get(i)? {
            b'"' => return Some(i + 1),
            b'\\' => {
                b.get(i + 1)?;
                i += 2;
            }
            c if c < 0x20 => return None,
            _ => i += 1,
        }
    }
}

fn digits(b: &[u8], mut i: usize) -> Option<usize> {
    let from = i;
    while matches!(b.get(i), Some(c) if c.is_ascii_digit()) {
        i += 1;
    }
    (i > from).then_some(i)
}

fn number(b: &[u8], mut i: usize) -> Option<usize> {
    if b.get(i) == Some(&b'-') {
        i += 1;
    }
    i = digits(b, i)?;
    if b.get(i) == Some(&b'.') {
        i = digits(b, i + 1)?;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        i = digits(b, i)?;
    }
    Some(i)
}

/// The index after the value that starts at `i`.
fn value(b: &[u8], i: usize, depth: u32) -> Option<usize> {
    match *b.get(i)? {
        b'"' => string(b, i),
        b'{' | b'[' => {
            if depth == 0 {
                return None;
            }
            let object = *b.get(i)? == b'{';
            let close = if object { b'}' } else { b']' };
            let mut i = space(b, i + 1);
            if *b.get(i)? == close {
                return Some(i + 1);
            }
            loop {
                if object {
                    i = space(b, string(b, i)?);
                    if *b.get(i)? != b':' {
                        return None;
                    }
                    i = space(b, i + 1);
                }
                i = space(b, value(b, i, depth - 1)?);
                match *b.get(i)? {
                    b',' => i = space(b, i + 1),
                    c if c == close => return Some(i + 1),
                    _ => return None,
                }
            }
        }
        b't' => b.get(i..i + 4).filter(|w| *w == b"true").map(|_| i + 4),
        b'f' => b.get(i..i + 5).filter(|w| *w == b"false").map(|_| i + 5),
        b'n' => b.get(i..i + 4).filter(|w| *w == b"null").map(|_| i + 4),
        _ => number(b, i),
    }
}

/// The whole message is one value and nothing else.
pub fn parse(doc: &[u8]) -> Option<Val<'_>> {
    let from = space(doc, 0);
    let to = value(doc, from, DEPTH)?;
    (space(doc, to) == doc.len()).then_some(Val(doc.get(from..to)?))
}

/// The members of a checked object or array.
pub struct Members<'a> {
    b: &'a [u8],
    i: usize,
    object: bool,
}

impl<'a> Iterator for Members<'a> {
    /// (the key without its quotes, or empty in an array; the value)
    type Item = (&'a [u8], Val<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        let b = self.b;
        let mut i = space(b, self.i);
        if b.get(i) == Some(&b',') {
            i = space(b, i + 1);
        }
        if matches!(b.get(i), None | Some(b'}' | b']')) {
            return None;
        }
        let mut key: &[u8] = &[];
        if self.object {
            let end = string(b, i)?;
            key = b.get(i + 1..end - 1)?;
            i = space(b, space(b, end) + 1);
        }
        let end = value(b, i, DEPTH)?;
        self.i = end;
        Some((key, Val(b.get(i..end)?)))
    }
}

impl<'a> Val<'a> {
    fn members(self, open: u8) -> Members<'a> {
        let whole = self.0.first() == Some(&open);
        Members {
            b: if whole { self.0 } else { &[] },
            i: 1,
            object: open == b'{',
        }
    }

    /// The fields of an object; nothing for any other value.
    pub fn fields(self) -> Members<'a> {
        self.members(b'{')
    }

    /// The items of an array; nothing for any other value.
    pub fn items(self) -> Members<'a> {
        self.members(b'[')
    }

    /// The first field of this name.
    pub fn get(self, name: &[u8]) -> Option<Val<'a>> {
        self.fields().find(|(k, _)| *k == name).map(|(_, v)| v)
    }

    /// The bytes between the quotes of a string (escapes are left as they are: nothing the bot reads holds one).
    pub fn text(self) -> Option<&'a [u8]> {
        self.0.strip_prefix(b"\"")?.strip_suffix(b"\"")
    }

    /// A whole number, not below zero, written without a dot or an exponent.
    pub fn uint(self) -> Option<u64> {
        crate::num::parse_uint(self.0)
    }

    pub fn int(self) -> Option<i64> {
        i64::try_from(self.uint()?).ok()
    }

    /// An error code: may be negative.
    pub fn code(self) -> Option<i32> {
        match self.0.strip_prefix(b"-") {
            Some(rest) => i32::try_from(crate::num::parse_uint(rest)?)
                .ok()
                .map(|v| -v),
            None => i32::try_from(crate::num::parse_uint(self.0)?).ok(),
        }
    }

    pub fn flag(self) -> Option<bool> {
        match self.0 {
            b"true" => Some(true),
            b"false" => Some(false),
            _ => None,
        }
    }

    /// A decimal written as a string, the exchange's way with prices and coins.
    pub fn dec(self) -> Option<i64> {
        crate::num::parse_dec(self.text()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prefix_of_an_object_is_nothing() {
        let doc = br#"{"a":{"b":[1,2,{"c":"d\"e"}],"f":-1.5e-3,"g":true,"h":null},"i":12345}"#;
        assert!(parse(doc).is_some());
        for n in 0..doc.len() {
            assert!(parse(&doc[..n]).is_none(), "cut at {n}");
        }
        let v = parse(doc).unwrap();
        assert_eq!(v.get(b"i").and_then(Val::uint), Some(12_345));
        let a = v.get(b"a").unwrap();
        assert_eq!(a.get(b"b").unwrap().items().count(), 3);
        assert_eq!(a.get(b"g").and_then(Val::flag), Some(true));
        assert_eq!(a.get(b"f").and_then(Val::uint), None);
    }

    #[test]
    fn broken_is_nothing() {
        for bad in [
            &b""[..],
            b"{",
            b"}",
            b"{,}",
            b"{\"a\" 1}",
            b"{\"a\":}",
            b"{\"a\":1,}",
            b"[1 2]",
            b"{\"a\":1}x",
            b"{\"a\":01e}",
            b"\"\x01\"",
            b"[[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]",
        ] {
            assert!(parse(bad).is_none(), "{:?}", String::from_utf8_lossy(bad));
        }
    }
}
