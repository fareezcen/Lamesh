//! Recursive-descent statements and precedence-based expression parsing.
use lamesh_lexer::{Kind, Token};
use lamesh_source::{Diagnostic, Span};
#[derive(Debug)]
pub struct Program {
    pub statements: Vec<Stmt>,
    pub functions: Vec<Function>,
    pub declarations: Vec<Declaration>,
}
#[derive(Debug)]
pub enum Declaration {
    Struct {
        name: String,
        span: Span,
        fields: Vec<(String, Type)>,
    },
    Enum {
        name: String,
        span: Span,
        variants: Vec<(String, Vec<Type>)>,
    },
}
#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub span: Span,
    pub params: Vec<(String, Span, Type)>,
    pub result: Type,
    pub body: Vec<Stmt>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Named(String),
    Struct(String, Vec<(String, Type)>),
    Enum(String, Vec<(String, Vec<Type>)>),
    Array(Box<Type>, usize),
    Tuple(Vec<Type>),
    String,
    Char,
    I8,
    I16,
    I32,
    I64,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
    F64,
    F32,
    Bool,
}
/// A value with its explicit integer width and signedness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntValue {
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
}
impl IntValue {
    pub fn ty(self) -> Type {
        match self {
            Self::I8(_) => Type::I8,
            Self::I16(_) => Type::I16,
            Self::I32(_) => Type::I32,
            Self::I64(_) => Type::I64,
            Self::I128(_) => Type::I128,
            Self::U8(_) => Type::U8,
            Self::U16(_) => Type::U16,
            Self::U32(_) => Type::U32,
            Self::U64(_) => Type::U64,
            Self::U128(_) => Type::U128,
        }
    }
    pub fn parse(
        digits: &str,
        suffix: &str,
        negative: bool,
        span: Span,
    ) -> Result<Self, Diagnostic> {
        let text = if negative {
            format!("-{digits}")
        } else {
            digits.to_owned()
        };
        match suffix {
            "i8" => text.parse::<i8>().map(Self::I8),
            "i16" => text.parse::<i16>().map(Self::I16),
            "i32" => text.parse::<i32>().map(Self::I32),
            "i64" => text.parse::<i64>().map(Self::I64),
            "i128" => text.parse::<i128>().map(Self::I128),
            "u8" => text.parse::<u8>().map(Self::U8),
            "u16" => text.parse::<u16>().map(Self::U16),
            "u32" => text.parse::<u32>().map(Self::U32),
            "u64" => text.parse::<u64>().map(Self::U64),
            "u128" => text.parse::<u128>().map(Self::U128),
            _ => return Err(Diagnostic::new("E0005", "unknown integer suffix", span)),
        }
        .map_err(|_| Diagnostic::new("E0005", "integer literal out of range", span))
    }
}
impl Type {
    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
                | Self::I128
                | Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::U128
        )
    }
    pub fn is_signed_integer(&self) -> bool {
        matches!(
            self,
            Self::I8 | Self::I16 | Self::I32 | Self::I64 | Self::I128
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,
    And,
    Or,
    NotEqual,
    LessEqual,
    Greater,
    GreaterEqual,
    Rem,
    Add,
    Sub,
    Mul,
    Div,
    Equal,
    Less,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    BitNot,
}
#[derive(Debug)]
pub enum Expr {
    Record(String, Vec<(String, Expr)>, Span),
    Variant(String, String, Vec<Expr>, Span),
    Member(Box<Expr>, String, Span),
    Array(Vec<Expr>, Span),
    Tuple(Vec<Expr>, Span),
    Index(Box<Expr>, Box<Expr>, Span),
    Field(Box<Expr>, usize, Span),
    String(String, Span),
    Char(char, Span),
    Integer(i64, Span),
    TypedInteger(IntValue, Span),
    Float(u64, Span),
    Float32(u32, Span),
    Bool(bool, Span),
    Name(String, Span),
    Call(String, Vec<Expr>, Span),
    Binary(Box<Expr>, BinOp, Box<Expr>, Span),
    Unary(UnaryOp, Box<Expr>, Span),
}
impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Self::Record(_, _, s)
            | Self::Variant(_, _, _, s)
            | Self::Member(_, _, s)
            | Self::Array(_, s)
            | Self::Tuple(_, s)
            | Self::Index(_, _, s)
            | Self::Field(_, _, s)
            | Self::Char(_, s)
            | Self::String(_, s)
            | Self::Integer(_, s)
            | Self::TypedInteger(_, s)
            | Self::Float(_, s)
            | Self::Float32(_, s)
            | Self::Bool(_, s)
            | Self::Name(_, s)
            | Self::Call(_, _, s)
            | Self::Binary(_, _, _, s)
            | Self::Unary(_, _, s) => *s,
        }
    }
}
#[derive(Debug)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Vec<Stmt>,
    pub span: Span,
}
#[derive(Debug)]
pub enum Pattern {
    Wildcard,
    Variant {
        ty: String,
        variant: String,
        bindings: Vec<(String, Span)>,
    },
}
#[derive(Debug)]
pub enum Stmt {
    Let {
        name: String,
        span: Span,
        mutable: bool,
        ty: Type,
        value: Expr,
    },
    Match {
        value: Expr,
        arms: Vec<MatchArm>,
        span: Span,
    },
    Print(Expr),
    Return(Expr),
    Assign {
        name: String,
        span: Span,
        value: Expr,
    },
    AssignField {
        name: String,
        span: Span,
        fields: Vec<String>,
        value: Expr,
    },
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    If {
        condition: Expr,
        then_block: Vec<Stmt>,
        else_block: Vec<Stmt>,
    },
}
struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    suppress_empty_record: bool,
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
    fn ty(&mut self) -> Result<Type, Diagnostic> {
        if self.current().kind == Kind::LBracket {
            self.take(Kind::LBracket)?;
            let element = self.ty()?;
            self.take(Kind::Semicolon)?;
            let token = self.current().clone();
            let count = if let Kind::Integer(n) = token.kind {
                self.pos += 1;
                n.parse::<usize>()
                    .map_err(|_| Diagnostic::new("E0201", "invalid array length", token.span))?
            } else {
                return Err(Diagnostic::new(
                    "E0100",
                    "expected array length",
                    token.span,
                ));
            };
            self.take(Kind::RBracket)?;
            return Ok(Type::Array(Box::new(element), count));
        }
        if self.current().kind == Kind::LParen {
            self.take(Kind::LParen)?;
            let mut items = Vec::new();
            if self.current().kind != Kind::RParen {
                loop {
                    items.push(self.ty()?);
                    if self.current().kind != Kind::Comma {
                        break;
                    }
                    self.take(Kind::Comma)?;
                    if self.current().kind == Kind::RParen {
                        break;
                    }
                }
            }
            self.take(Kind::RParen)?;
            return Ok(Type::Tuple(items));
        }
        let (name, _span) = self.ident()?;
        match name.as_str() {
            "String" => Ok(Type::String),
            "Char" => Ok(Type::Char),
            "I8" => Ok(Type::I8),
            "I16" => Ok(Type::I16),
            "I32" => Ok(Type::I32),
            "I128" => Ok(Type::I128),
            "U8" => Ok(Type::U8),
            "U16" => Ok(Type::U16),
            "U32" => Ok(Type::U32),
            "U64" => Ok(Type::U64),
            "U128" => Ok(Type::U128),
            "I64" => Ok(Type::I64),
            "F64" => Ok(Type::F64),
            "F32" => Ok(Type::F32),
            "Bool" => Ok(Type::Bool),
            _ => Ok(Type::Named(name)),
        }
    }
    fn block(&mut self) -> Result<Vec<Stmt>, Diagnostic> {
        self.take(Kind::LBrace)?;
        let mut statements = Vec::new();
        while self.current().kind != Kind::RBrace {
            if self.current().kind == Kind::Match {
                let start = self.take(Kind::Match)?.span.start;
                self.suppress_empty_record = true;
                let value = self.expr(0)?;
                self.suppress_empty_record = false;
                self.take(Kind::LBrace)?;
                let mut arms = Vec::new();
                while self.current().kind != Kind::RBrace {
                    let (name, span) = self.ident()?;
                    let pattern = if name == "_" {
                        Pattern::Wildcard
                    } else {
                        self.take(Kind::ColonColon)?;
                        let (variant, _) = self.ident()?;
                        let mut bindings = Vec::new();
                        if self.current().kind == Kind::LParen {
                            self.take(Kind::LParen)?;
                            if self.current().kind != Kind::RParen {
                                loop {
                                    bindings.push(self.ident()?);
                                    if self.current().kind != Kind::Comma {
                                        break;
                                    }
                                    self.take(Kind::Comma)?;
                                }
                            }
                            self.take(Kind::RParen)?;
                        }
                        Pattern::Variant {
                            ty: name,
                            variant,
                            bindings,
                        }
                    };
                    self.take(Kind::FatArrow)?;
                    let body = self.block()?;
                    arms.push(MatchArm {
                        pattern,
                        body,
                        span,
                    });
                    if self.current().kind != Kind::Comma {
                        break;
                    }
                    self.take(Kind::Comma)?;
                }
                let end = self.take(Kind::RBrace)?.span.end;
                statements.push(Stmt::Match {
                    value,
                    arms,
                    span: Span { start, end },
                });
            } else if self.current().kind == Kind::Return {
                self.take(Kind::Return)?;
                let value = self.expr(0)?;
                self.take(Kind::Semicolon)?;
                statements.push(Stmt::Return(value));
            } else if self.current().kind == Kind::While {
                self.take(Kind::While)?;
                self.suppress_empty_record = true;
                let condition = self.expr(0)?;
                self.suppress_empty_record = false;
                let body = self.block()?;
                statements.push(Stmt::While { condition, body });
            } else if self.current().kind == Kind::If {
                self.take(Kind::If)?;
                self.suppress_empty_record = true;
                let condition = self.expr(0)?;
                self.suppress_empty_record = false;
                let then_block = self.block()?;
                let else_block = if self.current().kind == Kind::Else {
                    self.take(Kind::Else)?;
                    self.block()?
                } else {
                    Vec::new()
                };
                statements.push(Stmt::If {
                    condition,
                    then_block,
                    else_block,
                });
            } else if self.current().kind == Kind::Let {
                self.take(Kind::Let)?;
                let mutable = if self.current().kind == Kind::Mut {
                    self.take(Kind::Mut)?;
                    true
                } else {
                    false
                };
                let (name, span) = self.ident()?;
                self.take(Kind::Colon)?;
                let ty = self.ty()?;
                self.take(Kind::Equal)?;
                let value = self.expr(0)?;
                self.take(Kind::Semicolon)?;
                statements.push(Stmt::Let {
                    name,
                    span,
                    mutable,
                    ty,
                    value,
                });
            } else {
                let (name, span) = self.ident()?;
                if self.current().kind == Kind::Dot {
                    let mut fields = Vec::new();
                    while self.current().kind == Kind::Dot {
                        self.take(Kind::Dot)?;
                        fields.push(self.ident()?.0);
                    }
                    self.take(Kind::Equal)?;
                    let value = self.expr(0)?;
                    self.take(Kind::Semicolon)?;
                    statements.push(Stmt::AssignField {
                        name,
                        span,
                        fields,
                        value,
                    });
                } else if self.current().kind == Kind::Equal {
                    self.take(Kind::Equal)?;
                    let value = self.expr(0)?;
                    self.take(Kind::Semicolon)?;
                    statements.push(Stmt::Assign { name, span, value });
                } else {
                    if name != "print" {
                        return Err(Diagnostic::new(
                            "E0102",
                            "expected print or assignment",
                            span,
                        ));
                    }
                    self.take(Kind::LParen)?;
                    let value = self.expr(0)?;
                    self.take(Kind::RParen)?;
                    self.take(Kind::Semicolon)?;
                    statements.push(Stmt::Print(value));
                }
            }
        }
        self.take(Kind::RBrace)?;
        Ok(statements)
    }
    fn nested_expr(&mut self) -> Result<Expr, Diagnostic> {
        let previous = self.suppress_empty_record;
        self.suppress_empty_record = false;
        let result = self.expr(0);
        self.suppress_empty_record = previous;
        result
    }
    fn expr(&mut self, min_bp: u8) -> Result<Expr, Diagnostic> {
        let t = self.current().clone();
        let left = match t.kind {
            Kind::Minus | Kind::Bang | Kind::BitNot => {
                self.pos += 1;
                let op = match t.kind {
                    Kind::Minus => UnaryOp::Neg,
                    Kind::Bang => UnaryOp::Not,
                    _ => UnaryOp::BitNot,
                };
                if op == UnaryOp::Neg {
                    if let Kind::TypedInteger(ref digits, ref suffix) = self.current().kind {
                        let end = self.current().span.end;
                        let span = Span {
                            start: t.span.start,
                            end,
                        };
                        let parsed = IntValue::parse(digits, suffix, true, span)?;
                        self.pos += 1;
                        return self.expr_tail(Expr::TypedInteger(parsed, span), min_bp);
                    }
                }
                // The magnitude of I64::MIN cannot be represented as a positive I64.
                if op == UnaryOp::Neg {
                    if let Kind::Integer(ref digits) = self.current().kind {
                        if digits == "9223372036854775808" {
                            let end = self.current().span.end;
                            self.pos += 1;
                            let literal = Expr::Integer(
                                i64::MIN,
                                Span {
                                    start: t.span.start,
                                    end,
                                },
                            );
                            return self.expr_tail(literal, min_bp);
                        }
                    }
                }
                let operand = self.expr(13)?;
                let span = Span {
                    start: t.span.start,
                    end: operand.span().end,
                };
                Expr::Unary(op, Box::new(operand), span)
            }
            Kind::Ident(s) => {
                self.pos += 1;
                if self.current().kind == Kind::ColonColon {
                    self.take(Kind::ColonColon)?;
                    let (variant, name_span) = self.ident()?;
                    let mut args = Vec::new();
                    let mut end = name_span.end;
                    if self.current().kind == Kind::LParen {
                        self.take(Kind::LParen)?;
                        if self.current().kind != Kind::RParen {
                            loop {
                                args.push(self.nested_expr()?);
                                if self.current().kind != Kind::Comma {
                                    break;
                                }
                                self.take(Kind::Comma)?;
                            }
                        }
                        end = self.take(Kind::RParen)?.span.end;
                    }
                    Expr::Variant(
                        s,
                        variant,
                        args,
                        Span {
                            start: t.span.start,
                            end,
                        },
                    )
                } else if self.current().kind == Kind::LBrace
                    && ((!self.suppress_empty_record
                        && matches!(
                            self.tokens.get(self.pos + 1).map(|t| &t.kind),
                            Some(Kind::RBrace)
                        ))
                        || (matches!(
                            self.tokens.get(self.pos + 1).map(|t| &t.kind),
                            Some(Kind::Ident(_))
                        ) && matches!(
                            self.tokens.get(self.pos + 2).map(|t| &t.kind),
                            Some(Kind::Colon)
                        )))
                {
                    self.take(Kind::LBrace)?;
                    let mut fields = Vec::new();
                    while self.current().kind != Kind::RBrace {
                        let (name, _) = self.ident()?;
                        self.take(Kind::Colon)?;
                        let value = self.expr(0)?;
                        fields.push((name, value));
                        if self.current().kind != Kind::Comma {
                            break;
                        }
                        self.take(Kind::Comma)?;
                        if self.current().kind == Kind::RBrace {
                            break;
                        }
                    }
                    let end = self.take(Kind::RBrace)?.span.end;
                    Expr::Record(
                        s,
                        fields,
                        Span {
                            start: t.span.start,
                            end,
                        },
                    )
                } else if self.current().kind == Kind::LParen {
                    self.take(Kind::LParen)?;
                    let mut args = Vec::new();
                    if self.current().kind != Kind::RParen {
                        loop {
                            args.push(self.nested_expr()?);
                            if self.current().kind != Kind::Comma {
                                break;
                            }
                            self.take(Kind::Comma)?;
                        }
                    }
                    let end = self.take(Kind::RParen)?.span.end;
                    Expr::Call(
                        s,
                        args,
                        Span {
                            start: t.span.start,
                            end,
                        },
                    )
                } else {
                    Expr::Name(s, t.span)
                }
            }
            Kind::Char(c) => {
                self.pos += 1;
                Expr::Char(c, t.span)
            }
            Kind::String(s) => {
                self.pos += 1;
                Expr::String(s, t.span)
            }
            Kind::Bool(b) => {
                self.pos += 1;
                Expr::Bool(b, t.span)
            }
            Kind::Float32(s) => {
                self.pos += 1;
                let number: f32 = s
                    .parse()
                    .map_err(|_| Diagnostic::new("E0006", "invalid F32 literal", t.span))?;
                if !number.is_finite() {
                    return Err(Diagnostic::new("E0006", "F32 literal out of range", t.span));
                }
                Expr::Float32(number.to_bits(), t.span)
            }
            Kind::Float(s) => {
                self.pos += 1;
                let number: f64 = s
                    .parse()
                    .map_err(|_| Diagnostic::new("E0006", "invalid F64 literal", t.span))?;
                if !number.is_finite() {
                    return Err(Diagnostic::new("E0006", "F64 literal out of range", t.span));
                }
                Expr::Float(number.to_bits(), t.span)
            }
            Kind::TypedInteger(digits, suffix) => {
                self.pos += 1;
                Expr::TypedInteger(IntValue::parse(&digits, &suffix, false, t.span)?, t.span)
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
            Kind::LBracket => {
                self.pos += 1;
                let mut values = Vec::new();
                if self.current().kind != Kind::RBracket {
                    loop {
                        values.push(self.expr(0)?);
                        if self.current().kind != Kind::Comma {
                            break;
                        }
                        self.take(Kind::Comma)?;
                        if self.current().kind == Kind::RBracket {
                            break;
                        }
                    }
                }
                let end = self.take(Kind::RBracket)?.span.end;
                Expr::Array(
                    values,
                    Span {
                        start: t.span.start,
                        end,
                    },
                )
            }
            Kind::LParen => {
                self.pos += 1;
                if self.current().kind == Kind::RParen {
                    let end = self.take(Kind::RParen)?.span.end;
                    Expr::Tuple(
                        Vec::new(),
                        Span {
                            start: t.span.start,
                            end,
                        },
                    )
                } else {
                    let first = self.nested_expr()?;
                    if self.current().kind != Kind::Comma {
                        self.take(Kind::RParen)?;
                        first
                    } else {
                        let mut values = vec![first];
                        while self.current().kind == Kind::Comma {
                            self.take(Kind::Comma)?;
                            if self.current().kind == Kind::RParen {
                                break;
                            }
                            values.push(self.expr(0)?);
                        }
                        let end = self.take(Kind::RParen)?.span.end;
                        Expr::Tuple(
                            values,
                            Span {
                                start: t.span.start,
                                end,
                            },
                        )
                    }
                }
            }
            _ => return Err(Diagnostic::new("E0100", "expected expression", t.span)),
        };
        self.expr_tail(left, min_bp)
    }
    fn expr_tail(&mut self, mut left: Expr, min_bp: u8) -> Result<Expr, Diagnostic> {
        loop {
            if min_bp <= 14 && self.current().kind == Kind::LBracket {
                self.take(Kind::LBracket)?;
                let index = self.expr(0)?;
                let end = self.take(Kind::RBracket)?.span.end;
                let span = Span {
                    start: left.span().start,
                    end,
                };
                left = Expr::Index(Box::new(left), Box::new(index), span);
                continue;
            }
            if min_bp <= 14 && self.current().kind == Kind::Dot {
                self.take(Kind::Dot)?;
                let token = self.current().clone();
                if let Kind::Ident(ref name) = token.kind {
                    self.pos += 1;
                    let span = Span {
                        start: left.span().start,
                        end: token.span.end,
                    };
                    left = Expr::Member(Box::new(left), name.clone(), span);
                    continue;
                }
                let field = if let Kind::Integer(n) = token.kind {
                    self.pos += 1;
                    n.parse::<usize>()
                        .map_err(|_| Diagnostic::new("E0100", "invalid tuple index", token.span))?
                } else {
                    return Err(Diagnostic::new("E0100", "expected tuple index", token.span));
                };
                let span = Span {
                    start: left.span().start,
                    end: token.span.end,
                };
                left = Expr::Field(Box::new(left), field, span);
                continue;
            }
            let (op, bp) = match self.current().kind {
                Kind::OrOr => (BinOp::Or, 1),
                Kind::AndAnd => (BinOp::And, 2),
                Kind::BitOr => (BinOp::BitOr, 3),
                Kind::BitXor => (BinOp::BitXor, 4),
                Kind::BitAnd => (BinOp::BitAnd, 5),
                Kind::EqualEqual => (BinOp::Equal, 6),
                Kind::NotEqual => (BinOp::NotEqual, 6),
                Kind::Less => (BinOp::Less, 7),
                Kind::LessEqual => (BinOp::LessEqual, 7),
                Kind::Greater => (BinOp::Greater, 7),
                Kind::GreaterEqual => (BinOp::GreaterEqual, 7),
                Kind::ShiftLeft => (BinOp::ShiftLeft, 8),
                Kind::ShiftRight => (BinOp::ShiftRight, 8),
                Kind::Plus => (BinOp::Add, 9),
                Kind::Minus => (BinOp::Sub, 9),
                Kind::Star => (BinOp::Mul, 11),
                Kind::Slash => (BinOp::Div, 11),
                Kind::Percent => (BinOp::Rem, 11),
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
    let mut p = Parser {
        tokens,
        pos: 0,
        suppress_empty_record: false,
    };
    let mut main = None;
    let mut functions = Vec::new();
    let mut declarations = Vec::new();
    while p.current().kind != Kind::Eof {
        if p.current().kind == Kind::Struct || p.current().kind == Kind::Enum {
            let is_struct = p.current().kind == Kind::Struct;
            p.pos += 1;
            let (name, span) = p.ident()?;
            p.take(Kind::LBrace)?;
            let mut fields = Vec::new();
            let mut variants = Vec::new();
            while p.current().kind != Kind::RBrace {
                let (item, _) = p.ident()?;
                if is_struct {
                    p.take(Kind::Colon)?;
                    fields.push((item, p.ty()?));
                } else {
                    let mut payload = Vec::new();
                    if p.current().kind == Kind::LParen {
                        p.take(Kind::LParen)?;
                        if p.current().kind != Kind::RParen {
                            loop {
                                payload.push(p.ty()?);
                                if p.current().kind != Kind::Comma {
                                    break;
                                }
                                p.take(Kind::Comma)?;
                            }
                        }
                        p.take(Kind::RParen)?;
                    }
                    variants.push((item, payload));
                }
                if p.current().kind != Kind::Comma {
                    break;
                }
                p.take(Kind::Comma)?;
            }
            p.take(Kind::RBrace)?;
            declarations.push(if is_struct {
                Declaration::Struct { name, span, fields }
            } else {
                Declaration::Enum {
                    name,
                    span,
                    variants,
                }
            });
            continue;
        }
        p.take(Kind::Fn)?;
        let (name, span) = p.ident()?;
        p.take(Kind::LParen)?;
        let mut params = Vec::new();
        if p.current().kind != Kind::RParen {
            loop {
                let (param, param_span) = p.ident()?;
                p.take(Kind::Colon)?;
                let ty = p.ty()?;
                params.push((param, param_span, ty));
                if p.current().kind != Kind::Comma {
                    break;
                }
                p.take(Kind::Comma)?;
            }
        }
        p.take(Kind::RParen)?;
        if name == "main" {
            if !params.is_empty() || main.is_some() {
                return Err(Diagnostic::new(
                    "E0101",
                    "main must be unique and take no arguments",
                    span,
                ));
            }
            main = Some(p.block()?);
        } else {
            p.take(Kind::Arrow)?;
            let result = p.ty()?;
            let body = p.block()?;
            functions.push(Function {
                name,
                span,
                params,
                result,
                body,
            });
        }
    }
    p.take(Kind::Eof)?;
    let statements = main.ok_or_else(|| {
        Diagnostic::new("E0101", "missing main function", Span { start: 0, end: 0 })
    })?;
    Ok(Program {
        statements,
        functions,
        declarations,
    })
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
