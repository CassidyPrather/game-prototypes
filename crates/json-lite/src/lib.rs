//! A small JSON reader.
//!
//! Enough to read the data files a prototype ships beside its wasm, without
//! a hundred kilobytes of serialisation framework in every download. It
//! reads whole documents into a [`Json`] tree and looks things up by path;
//! it does not write, and a file it cannot read is `None`, since the only
//! files it meets are the repository's own.

use std::collections::BTreeMap;

/// One value.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Self>),
    Map(BTreeMap<String, Self>),
}

/// What an absent field reads as.
static NULL: Json = Json::Null;

impl Json {
    /// Read a whole document.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut r = Reader {
            bytes: text.as_bytes(),
            at: 0,
        };
        let value = r.value(0)?;
        r.space();
        (r.at == r.bytes.len()).then_some(value)
    }

    /// A field of a map, or `Null`.
    #[must_use]
    pub fn get(&self, key: &str) -> &Self {
        match self {
            Self::Map(m) => m.get(key).unwrap_or(&NULL),
            _ => &NULL,
        }
    }

    /// An entry of a list, or `Null`.
    #[must_use]
    pub fn at(&self, index: usize) -> &Self {
        self.list().get(index).unwrap_or(&NULL)
    }

    /// A list's entries; nothing for anything else.
    #[must_use]
    pub fn list(&self) -> &[Self] {
        match self {
            Self::List(l) => l,
            _ => &[],
        }
    }

    /// A map's fields, in name order; nothing for anything else.
    pub fn fields(&self) -> impl Iterator<Item = (&str, &Self)> {
        let map = match self {
            Self::Map(m) => Some(m),
            _ => None,
        };
        map.into_iter().flatten().map(|(k, v)| (k.as_str(), v))
    }

    /// The text, or nothing.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Text(t) => t,
            _ => "",
        }
    }

    /// The number, or zero.
    #[must_use]
    pub const fn number(&self) -> f64 {
        match self {
            Self::Number(n) => *n,
            _ => 0.0,
        }
    }

    /// The number as a float for drawing with.
    #[must_use]
    pub const fn f32(&self) -> f32 {
        self.number() as f32
    }

    /// The number as a count or an offset. Negative reads as zero.
    // The clamp is what makes the cast safe, and `as` saturates besides.
    #[allow(clippy::cast_sign_loss)]
    #[must_use]
    pub const fn size(&self) -> usize {
        self.number().max(0.0) as usize
    }
}

/// Deeper than any file here goes; a guard against a runaway document.
const DEEPEST: u32 = 64;

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn space(&mut self) {
        while self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn eat(&mut self, want: u8) -> Option<()> {
        self.space();
        (self.peek()? == want).then(|| self.at += 1)
    }

    fn word(&mut self, word: &str, value: Json) -> Option<Json> {
        self.bytes[self.at..]
            .starts_with(word.as_bytes())
            .then(|| self.at += word.len())
            .map(|()| value)
    }

    fn value(&mut self, depth: u32) -> Option<Json> {
        if depth > DEEPEST {
            return None;
        }
        self.space();
        match self.peek()? {
            b'{' => self.map(depth),
            b'[' => self.array(depth),
            b'"' => self.string().map(Json::Text),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'n' => self.word("null", Json::Null),
            _ => self.number(),
        }
    }

    fn map(&mut self, depth: u32) -> Option<Json> {
        self.eat(b'{')?;
        let mut out = BTreeMap::new();
        if self.eat(b'}').is_some() {
            return Some(Json::Map(out));
        }
        loop {
            self.space();
            let key = self.string()?;
            self.eat(b':')?;
            out.insert(key, self.value(depth + 1)?);
            if self.eat(b',').is_none() {
                self.eat(b'}')?;
                return Some(Json::Map(out));
            }
        }
    }

    fn array(&mut self, depth: u32) -> Option<Json> {
        self.eat(b'[')?;
        let mut out = Vec::new();
        if self.eat(b']').is_some() {
            return Some(Json::List(out));
        }
        loop {
            out.push(self.value(depth + 1)?);
            if self.eat(b',').is_none() {
                self.eat(b']')?;
                return Some(Json::List(out));
            }
        }
    }

    fn string(&mut self) -> Option<String> {
        if self.peek()? != b'"' {
            return None;
        }
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let b = self.peek()?;
            self.at += 1;
            match b {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let e = self.peek()?;
                    self.at += 1;
                    let ch = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => self.escape()?,
                        other => char::from(other),
                    };
                    out.extend(ch.encode_utf8(&mut [0; 4]).bytes());
                }
                _ => out.push(b),
            }
        }
    }

    /// The four digits after `\u`, and the second half of a pair if there
    /// is one.
    fn escape(&mut self) -> Option<char> {
        let high = self.hex()?;
        if !(0xD800..0xDC00).contains(&high) {
            return char::from_u32(high);
        }
        if self.bytes.get(self.at..self.at + 2)? != b"\\u" {
            return None;
        }
        self.at += 2;
        let low = self.hex()?.checked_sub(0xDC00)?;
        char::from_u32(0x1_0000 + ((high - 0xD800) << 10) + low)
    }

    fn hex(&mut self) -> Option<u32> {
        let digits = self.bytes.get(self.at..self.at + 4)?;
        self.at += 4;
        u32::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()
    }

    fn number(&mut self) -> Option<Json> {
        let start = self.at;
        while self
            .peek()
            .is_some_and(|b| b.is_ascii_digit() || b"+-.eE".contains(&b))
        {
            self.at += 1;
        }
        std::str::from_utf8(&self.bytes[start..self.at])
            .ok()?
            .parse()
            .ok()
            .map(Json::Number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_every_kind_of_value() {
        let j = Json::parse(
            r#" { "a": [1, -2.5, 3e2], "b": {"c": "x\n\"y\" \u2019 \ud83d\ude00"}, "d": true, "e": null, "f": [], "g": {} } "#,
        )
        .expect("it parses");
        assert!((j.get("a").at(1).number() + 2.5).abs() < 1e-9);
        assert_eq!(j.get("a").at(2).size(), 300);
        assert_eq!(j.get("b").get("c").text(), "x\n\"y\" \u{2019} \u{1F600}");
        assert_eq!(j.get("d"), &Json::Bool(true));
        assert_eq!(j.get("missing").get("deeper").at(3), &Json::Null);
        assert_eq!(j.fields().count(), 6);
    }

    #[test]
    fn it_refuses_a_broken_document() {
        for bad in [
            "",
            "{",
            "[1,",
            "[1 2]",
            "{\"a\" 1}",
            "\"open",
            "[1] x",
            "nul",
            "\"\\ud83d\"",
        ] {
            assert_eq!(Json::parse(bad), None, "{bad}");
        }
        assert_eq!(Json::parse(&"[".repeat(5000)), None);
    }
}
