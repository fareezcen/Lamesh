//! Recursive-descent parser for main, string bindings and print statements.
use lamesh_lexer::{Kind, Token};
use lamesh_source::{Diagnostic, Span};
#[derive(Debug)]
pub struct Program {
    pub statements: Vec<Stmt>,
}
#[derive(Debug)]
pub enum Expr {
    String(String, Span),
    Name(String, Span),
}
#[derive(Debug)]
pub enum Stmt {
    Let {
        name: String,
        span: Span,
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
    fn expr(&mut self) -> Result<Expr, Diagnostic> {
        let t = self.current().clone();
        match t.kind {
            Kind::Ident(s) => {
                self.pos += 1;
                Ok(Expr::Name(s, t.span))
            }
            Kind::String(s) => {
                self.pos += 1;
                Ok(Expr::String(s, t.span))
            }
            _ => Err(Diagnostic::new("E0100", "expected string or name", t.span)),
        }
    }
}
/// Parse an entire token stream, rejecting trailing input.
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
            if ty != "String" {
                return Err(Diagnostic::new("E0201", "only String is supported", ts));
            }
            p.take(Kind::Equal)?;
            let value = p.expr()?;
            p.take(Kind::Semicolon)?;
            statements.push(Stmt::Let { name, span, value });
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
            let e = p.expr()?;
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
