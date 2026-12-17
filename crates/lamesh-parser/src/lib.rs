//! Recursive-descent statements and precedence-based expression parsing.
use lamesh_lexer::{Kind, Token};
use lamesh_source::{Diagnostic, Span};
#[derive(Debug)]
pub struct Program {
    pub statements: Vec<Stmt>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    String,
    I64,
    Bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Equal,
    Less,
}
#[derive(Debug)]
pub enum Expr {
    String(String, Span),
    Integer(i64, Span),
    Bool(bool, Span),
    Name(String, Span),
    Binary(Box<Expr>, BinOp, Box<Expr>, Span),
}
impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Self::String(_, s)
            | Self::Integer(_, s)
            | Self::Bool(_, s)
            | Self::Name(_, s)
            | Self::Binary(_, _, _, s) => *s,
        }
    }
}
#[derive(Debug)]
pub enum Stmt {
    Let {
        name: String,
        span: Span,
        ty: Type,
        value: Expr,
    },
    Print(Expr),
}
struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}
impl Parser<'_> {
    fn current(&self) -> &Token {
        &self.tokens[self.pos]
    }
    fn take(&mut self, kind: Kind) -> Result<Token, Diagnostic> {
        let t = self.current().clone();
        if t.kind != kind {
            return Err(Diagnostic::new(
                "E0100",
                format!("expected {kind:?}, found {:?}", t.kind),
                t.span,
            ));
        }
        self.pos += 1;
        Ok(t)
    }
    fn ident(&mut self) -> Result<(String, Span), Diagnostic> {
        let t = self.current().clone();
        if let Kind::Ident(s) = t.kind {
            self.pos += 1;
            Ok((s, t.span))
        } else {
            Err(Diagnostic::new("E0100", "expected identifier", t.span))
        }
    }
    fn expr(&mut self, min_bp: u8) -> Result<Expr, Diagnostic> {
        let t = self.current().clone();
        let mut left = match t.kind {
            Kind::Ident(s) => {
                self.pos += 1;
                Expr::Name(s, t.span)
            }
            Kind::String(s) => {
                self.pos += 1;
                Expr::String(s, t.span)
            }
            Kind::Bool(b) => {
                self.pos += 1;
                Expr::Bool(b, t.span)
            }
            Kind::Integer(s) => {
                self.pos += 1;
                Expr::Integer(
                    s.parse().map_err(|_| {
                        Diagnostic::new("E0005", "integer literal out of I64 range", t.span)
                    })?,
                    t.span,
                )
            }
            Kind::LParen => {
                self.pos += 1;
                let e = self.expr(0)?;
                self.take(Kind::RParen)?;
                e
            }
            _ => return Err(Diagnostic::new("E0100", "expected expression", t.span)),
        };
        loop {
            let (op, bp) = match self.current().kind {
                Kind::EqualEqual => (BinOp::Equal, 1),
                Kind::Less => (BinOp::Less, 1),
                Kind::Plus => (BinOp::Add, 3),
                Kind::Minus => (BinOp::Sub, 3),
                Kind::Star => (BinOp::Mul, 5),
                Kind::Slash => (BinOp::Div, 5),
                _ => break,
            };
            if bp < min_bp {
                break;
            }
            self.pos += 1;
            let right = self.expr(bp + 1)?;
            let span = Span {
                start: left.span().start,
                end: right.span().end,
            };
            left = Expr::Binary(Box::new(left), op, Box::new(right), span);
        }
        Ok(left)
    }
}
/// Parse a complete token stream.
pub fn parse(tokens: &[Token]) -> Result<Program, Diagnostic> {
    if tokens.is_empty() || !matches!(tokens.last().map(|t| &t.kind), Some(Kind::Eof)) {
        return Err(Diagnostic::new(
            "E0100",
            "missing end of input",
            Span { start: 0, end: 0 },
        ));
    }
    let mut p = Parser { tokens, pos: 0 };
    p.take(Kind::Fn)?;
    let (name, span) = p.ident()?;
    if name != "main" {
        return Err(Diagnostic::new("E0101", "expected main function", span));
    }
    p.take(Kind::LParen)?;
    p.take(Kind::RParen)?;
    p.take(Kind::LBrace)?;
    let mut statements = Vec::new();
    while p.current().kind != Kind::RBrace {
        if p.current().kind == Kind::Let {
            p.take(Kind::Let)?;
            let (name, span) = p.ident()?;
            p.take(Kind::Colon)?;
            let (ty, ts) = p.ident()?;
            let ty = match ty.as_str() {
                "String" => Type::String,
                "I64" => Type::I64,
                "Bool" => Type::Bool,
                _ => return Err(Diagnostic::new("E0201", "unsupported type", ts)),
            };
            p.take(Kind::Equal)?;
            let value = p.expr(0)?;
            p.take(Kind::Semicolon)?;
            statements.push(Stmt::Let {
                name,
                span,
                ty,
                value,
            });
        } else {
            let (name, span) = p.ident()?;
            if name != "print" {
                return Err(Diagnostic::new(
                    "E0102",
                    "only print statements are supported",
                    span,
                ));
            }
            p.take(Kind::LParen)?;
            let e = p.expr(0)?;
            p.take(Kind::RParen)?;
            p.take(Kind::Semicolon)?;
            statements.push(Stmt::Print(e));
        }
    }
    p.take(Kind::RBrace)?;
    p.take(Kind::Eof)?;
    Ok(Program { statements })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_tokens_after_main() {
        let tokens = lamesh_lexer::lex("fn main() {} fn").unwrap();
        assert_eq!(parse(&tokens).unwrap_err().code, "E0100");
    }
}
