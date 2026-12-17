//! UTF-8 lexer for the initial language subset.
use lamesh_source::{Diagnostic, Span};
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Ident(String),
    Integer(String),
    TypedInteger(String, String),
    Float(String),
    Float32(String),
    Bool(bool),
    Char(char),
    BitAnd,
    BitOr,
    BitXor,
    BitNot,
    ShiftLeft,
    ShiftRight,
    Bang,
    AndAnd,
    OrOr,
    Percent,
    NotEqual,
    LessEqual,
    Greater,
    GreaterEqual,
    Plus,
    Minus,
    Star,
    Slash,
    EqualEqual,
    Less,
    String(String),
    Match,
    FatArrow,
    Struct,
    Enum,
    ColonColon,
    Return,
    Comma,
    Arrow,
    While,
    Mut,
    If,
    Else,
    Fn,
    Let,
    LBracket,
    RBracket,
    Dot,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Colon,
    Semicolon,
    Equal,
    Eof,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub span: Span,
}
fn number(source: &str, start: usize) -> Result<(Kind, usize), Diagnostic> {
    let bytes = source.as_bytes();
    let mut i = start;
    let invalid = |end| Diagnostic::new("E0005", "malformed numeric literal", Span { start, end });
    let radix = if source[start..].starts_with("0x") {
        16
    } else if source[start..].starts_with("0b") {
        2
    } else if source[start..].starts_with("0o") {
        8
    } else {
        10
    };
    if radix != 10 {
        i += 2;
    }
    let digits_start = i;
    let scan = |i: &mut usize, radix: u32| {
        while *i < bytes.len() && ((bytes[*i] as char).is_digit(radix) || bytes[*i] == b'_') {
            *i += 1;
        }
    };
    scan(&mut i, radix);
    let digits = &source[digits_start..i];
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return Err(invalid(i));
    }
    if radix != 10 {
        if bytes.get(i).is_some_and(u8::is_ascii_digit) {
            return Err(invalid(i + 1));
        }
        let value = u128::from_str_radix(&digits.replace('_', ""), radix)
            .map_err(|_| invalid(i))?
            .to_string();
        let end = i;
        if bytes.get(i).is_some_and(|b| matches!(*b, b'i' | b'u')) {
            i += 1;
            while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            return Ok((Kind::TypedInteger(value, source[end..i].to_owned()), i));
        }
        return Ok((Kind::Integer(value), i));
    }
    let mut is_float = false;
    if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
        is_float = true;
        i += 1;
        let start_fraction = i;
        scan(&mut i, 10);
        let part = &source[start_fraction..i];
        if part.ends_with('_') || part.contains("__") {
            return Err(invalid(i));
        }
    }
    if bytes.get(i).is_some_and(|b| matches!(*b, b'e' | b'E')) {
        is_float = true;
        i += 1;
        if bytes.get(i).is_some_and(|b| matches!(*b, b'+' | b'-')) {
            i += 1;
        }
        let exponent = i;
        scan(&mut i, 10);
        let part = &source[exponent..i];
        if part.is_empty() || part.starts_with('_') || part.ends_with('_') || part.contains("__") {
            return Err(invalid(i));
        }
    }
    let end = i;
    if is_float {
        let value = source[start..end].replace('_', "");
        if source[i..].starts_with("f32") {
            i += 3;
            Ok((Kind::Float32(value), i))
        } else {
            Ok((Kind::Float(value), i))
        }
    } else if bytes.get(i).is_some_and(|b| matches!(*b, b'i' | b'u')) {
        i += 1;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        Ok((
            Kind::TypedInteger(
                source[start..end].replace('_', ""),
                source[end..i].to_owned(),
            ),
            i,
        ))
    } else {
        Ok((Kind::Integer(source[start..i].replace('_', "")), i))
    }
}

/// Tokenize source; spans are byte offsets.
pub fn lex(source: &str) -> Result<Vec<Token>, Diagnostic> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < source.len() {
        let c = source[i..].chars().next().unwrap();
        if c.is_whitespace() {
            i += c.len_utf8();
            continue;
        }
        if source[i..].starts_with("//") {
            i += source[i..].find('\n').unwrap_or(source.len() - i);
            continue;
        }
        if source[i..].starts_with("/*") {
            let start = i;
            i += 2;
            let mut depth = 1usize;
            while i < source.len() && depth > 0 {
                if source[i..].starts_with("/*") {
                    depth += 1;
                    i += 2;
                } else if source[i..].starts_with("*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += source[i..].chars().next().unwrap().len_utf8();
                }
            }
            if depth != 0 {
                return Err(Diagnostic::new(
                    "E0004",
                    "unterminated block comment",
                    Span { start, end: i },
                ));
            }
            continue;
        }
        let start = i;
        let kind = if c.is_alphabetic() || c == '_' {
            i += c.len_utf8();
            while i < source.len() {
                let n = source[i..].chars().next().unwrap();
                if !n.is_alphanumeric() && n != '_' {
                    break;
                }
                i += n.len_utf8();
            }
            match &source[start..i] {
                "match" => Kind::Match,
                "struct" => Kind::Struct,
                "enum" => Kind::Enum,
                "fn" => Kind::Fn,
                "return" => Kind::Return,
                "while" => Kind::While,
                "mut" => Kind::Mut,
                "if" => Kind::If,
                "else" => Kind::Else,
                "let" => Kind::Let,
                "true" => Kind::Bool(true),
                "false" => Kind::Bool(false),
                s => Kind::Ident(s.to_owned()),
            }
        } else if c.is_ascii_digit() {
            let (kind, end) = number(source, start)?;
            i = end;
            kind
        } else if c == '\'' {
            i += 1;
            let ch = source[i..].chars().next().ok_or_else(|| {
                Diagnostic::new(
                    "E0007",
                    "unterminated character literal",
                    Span { start, end: i },
                )
            })?;
            i += ch.len_utf8();
            let ch = if ch == '\\' {
                let escaped = source[i..].chars().next().ok_or_else(|| {
                    Diagnostic::new(
                        "E0007",
                        "unterminated character literal",
                        Span { start, end: i },
                    )
                })?;
                i += escaped.len_utf8();
                match escaped {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    '0' => '\0',
                    '\\' => '\\',
                    '\'' => '\'',
                    _ => {
                        return Err(Diagnostic::new(
                            "E0002",
                            "invalid character escape",
                            Span { start, end: i },
                        ))
                    }
                }
            } else if ch == '\'' || ch == '\n' || ch == '\r' {
                return Err(Diagnostic::new(
                    "E0007",
                    "character literal must contain one character",
                    Span { start, end: i },
                ));
            } else {
                ch
            };
            if !source[i..].starts_with('\'') {
                return Err(Diagnostic::new(
                    "E0007",
                    "character literal must contain exactly one character",
                    Span { start, end: i },
                ));
            }
            i += 1;
            Kind::Char(ch)
        } else if c == '"' {
            i += 1;
            let mut s = String::new();
            let mut closed = false;
            while i < source.len() {
                let n = source[i..].chars().next().unwrap();
                i += n.len_utf8();
                if n == '"' {
                    closed = true;
                    break;
                }
                if n == '\\' {
                    if i >= source.len() {
                        break;
                    }
                    let esc = source[i..].chars().next().unwrap();
                    i += esc.len_utf8();
                    s.push(match esc {
                        'n' => '\n',
                        't' => '\t',
                        '"' => '"',
                        '\\' => '\\',
                        _ => {
                            return Err(Diagnostic::new(
                                "E0002",
                                "invalid escape",
                                Span {
                                    start: i - esc.len_utf8(),
                                    end: i,
                                },
                            ))
                        }
                    });
                } else {
                    s.push(n);
                }
            }
            if !closed {
                return Err(Diagnostic::new(
                    "E0001",
                    "unterminated string",
                    Span { start, end: i },
                ));
            }
            Kind::String(s)
        } else {
            i += c.len_utf8();
            match c {
                '[' => Kind::LBracket,
                ']' => Kind::RBracket,
                '.' => Kind::Dot,
                '(' => Kind::LParen,
                ')' => Kind::RParen,
                '{' => Kind::LBrace,
                '}' => Kind::RBrace,
                ':' if source[i..].starts_with(':') => {
                    i += 1;
                    Kind::ColonColon
                }
                ':' => Kind::Colon,
                ',' => Kind::Comma,
                ';' => Kind::Semicolon,
                '!' if source[i..].starts_with('=') => {
                    i += 1;
                    Kind::NotEqual
                }
                '!' => Kind::Bang,
                '<' if source[i..].starts_with('<') => {
                    i += 1;
                    Kind::ShiftLeft
                }
                '>' if source[i..].starts_with('>') => {
                    i += 1;
                    Kind::ShiftRight
                }
                '^' => Kind::BitXor,
                '~' => Kind::BitNot,
                '&' if source[i..].starts_with('&') => {
                    i += 1;
                    Kind::AndAnd
                }
                '|' if source[i..].starts_with('|') => {
                    i += 1;
                    Kind::OrOr
                }
                '&' => Kind::BitAnd,
                '|' => Kind::BitOr,
                '%' => Kind::Percent,
                '<' if source[i..].starts_with('=') => {
                    i += 1;
                    Kind::LessEqual
                }
                '>' if source[i..].starts_with('=') => {
                    i += 1;
                    Kind::GreaterEqual
                }
                '>' => Kind::Greater,
                '=' if source[i..].starts_with('>') => {
                    i += 1;
                    Kind::FatArrow
                }
                '=' if source[i..].starts_with('=') => {
                    i += 1;
                    Kind::EqualEqual
                }
                '=' => Kind::Equal,
                '+' => Kind::Plus,
                '-' if source[i..].starts_with('>') => {
                    i += 1;
                    Kind::Arrow
                }
                '-' => Kind::Minus,
                '*' => Kind::Star,
                '/' => Kind::Slash,
                '<' => Kind::Less,
                _ => {
                    return Err(Diagnostic::new(
                        "E0003",
                        format!("unexpected character {c:?}"),
                        Span { start, end: i },
                    ))
                }
            }
        };
        out.push(Token {
            kind,
            span: Span { start, end: i },
        });
    }
    out.push(Token {
        kind: Kind::Eof,
        span: Span { start: i, end: i },
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_escape_is_diagnostic() {
        assert_eq!(lex("\"\\q\"").unwrap_err().code, "E0002");
    }
}
