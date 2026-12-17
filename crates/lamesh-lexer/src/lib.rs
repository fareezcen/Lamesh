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
    Return,
    Comma,
    Arrow,
    While,
    Mut,
    If,
    Else,
    Fn,
    Let,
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
            i += 1;
            while i < source.len() && source.as_bytes()[i].is_ascii_digit() {
                i += 1;
            }
            if i < source.len()
                && source.as_bytes()[i] == b'.'
                && source.as_bytes().get(i + 1).is_some_and(u8::is_ascii_digit)
            {
                i += 1;
                while i < source.len() && source.as_bytes()[i].is_ascii_digit() {
                    i += 1;
                }
                if source[i..].starts_with("f32") {
                    let text = source[start..i].to_owned();
                    i += 3;
                    Kind::Float32(text)
                } else {
                    Kind::Float(source[start..i].to_owned())
                }
            } else {
                let end = i;
                if i < source.len() && matches!(source.as_bytes()[i], b'i' | b'u') {
                    i += 1;
                    while i < source.len() && source.as_bytes()[i].is_ascii_digit() {
                        i += 1;
                    }
                    Kind::TypedInteger(source[start..end].to_owned(), source[end..i].to_owned())
                } else {
                    Kind::Integer(source[start..i].to_owned())
                }
            }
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
                '(' => Kind::LParen,
                ')' => Kind::RParen,
                '{' => Kind::LBrace,
                '}' => Kind::RBrace,
                ':' => Kind::Colon,
                ',' => Kind::Comma,
                ';' => Kind::Semicolon,
                '!' if source[i..].starts_with('=') => {
                    i += 1;
                    Kind::NotEqual
                }
                '!' => Kind::Bang,
                '&' if source[i..].starts_with('&') => {
                    i += 1;
                    Kind::AndAnd
                }
                '|' if source[i..].starts_with('|') => {
                    i += 1;
                    Kind::OrOr
                }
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
