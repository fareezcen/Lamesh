//! Typed control-flow LIR, lowering and validation.
use lamesh_parser::{BinOp, Expr, IntValue, Program as Ast, Stmt, Type, UnaryOp};
use lamesh_source::{Diagnostic, Span};
use std::collections::HashMap;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operand {
    String(String),
    Char(char),
    Integer(i64),
    TypedInteger(IntValue),
    Float(u64),
    Float32(u32),
    Bool(bool),
    Local(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    Store(usize, Operand),
    Binary {
        dst: usize,
        op: BinOp,
        left: Operand,
        right: Operand,
        span: Span,
    },
    Unary {
        dst: usize,
        op: UnaryOp,
        operand: Operand,
        span: Span,
    },
    Array {
        dst: usize,
        values: Vec<Operand>,
        element: Type,
    },
    Tuple {
        dst: usize,
        values: Vec<Operand>,
    },
    Index {
        dst: usize,
        array: Operand,
        index: Operand,
        span: Span,
    },
    Field {
        dst: usize,
        tuple: Operand,
        index: usize,
    },
    Record {
        dst: usize,
        ty: Type,
        values: Vec<Operand>,
    },
    Variant {
        dst: usize,
        ty: Type,
        variant: usize,
        values: Vec<Operand>,
    },
    Member {
        dst: usize,
        record: Operand,
        field: usize,
    },
    VariantIs {
        dst: usize,
        value: Operand,
        variant: usize,
    },
    VariantField {
        dst: usize,
        value: Operand,
        variant: usize,
        field: usize,
    },
    SetField {
        local: usize,
        path: Vec<usize>,
        value: Operand,
    },
    Print(Operand),
    Call {
        dst: usize,
        function: usize,
        args: Vec<Operand>,
        span: Span,
    },
    Return(Operand),
    BranchFalse {
        condition: Operand,
        target: usize,
    },
    Jump(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub locals: usize,
    pub instructions: Vec<Instruction>,
    pub functions: Vec<Function>,
    pub types: Vec<Type>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub params: Vec<Type>,
    pub result: Type,
    pub locals: usize,
    pub instructions: Vec<Instruction>,
}
fn binary_type(op: BinOp, left: Type, right: Type) -> Option<Type> {
    match op {
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
            if left.is_integer() && left == right =>
        {
            Some(left)
        }
        BinOp::Less | BinOp::LessEqual | BinOp::Greater | BinOp::GreaterEqual
            if left.is_integer() && left == right =>
        {
            Some(Type::Bool)
        }
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
            if left == Type::F64 && right == Type::F64 =>
        {
            Some(Type::F64)
        }
        BinOp::Less | BinOp::LessEqual | BinOp::Greater | BinOp::GreaterEqual
            if left == Type::F64 && right == Type::F64 =>
        {
            Some(Type::Bool)
        }
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
            if left == Type::F32 && right == Type::F32 =>
        {
            Some(Type::F32)
        }
        BinOp::Less | BinOp::LessEqual | BinOp::Greater | BinOp::GreaterEqual
            if left == Type::F32 && right == Type::F32 =>
        {
            Some(Type::Bool)
        }
        BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::ShiftLeft | BinOp::ShiftRight
            if left.is_integer() && left == right =>
        {
            Some(left)
        }
        BinOp::Equal | BinOp::NotEqual if left == right => Some(Type::Bool),
        _ => None,
    }
}
struct Lower {
    names: HashMap<String, (usize, Type, bool, Span)>,
    instructions: Vec<Instruction>,
    locals: usize,
    signatures: HashMap<String, (usize, Vec<Type>, Type)>,
    result: Option<Type>,
    types: HashMap<String, Type>,
}
fn resolve_type(ty: &Type, types: &HashMap<String, Type>) -> Result<Type, Diagnostic> {
    match ty {
        Type::Named(name) => {
            if types.contains_key(name) {
                Ok(ty.clone())
            } else {
                Err(Diagnostic::new(
                    "E0201",
                    format!("unknown type {name}"),
                    Span { start: 0, end: 0 },
                ))
            }
        }
        Type::Array(t, n) => Ok(Type::Array(Box::new(resolve_type(t, types)?), *n)),
        Type::Tuple(ts) => Ok(Type::Tuple(
            ts.iter()
                .map(|t| resolve_type(t, types))
                .collect::<Result<_, _>>()?,
        )),
        _ => Ok(ty.clone()),
    }
}
impl Lower {
    fn expr_expected(
        &mut self,
        expr: &Expr,
        expected: &Type,
    ) -> Result<(Operand, Type), Diagnostic> {
        match (expr, expected) {
            (Expr::Array(values, span), Type::Array(element, count)) if *count == values.len() => {
                let mut operands = Vec::new();
                for value in values {
                    let (op, actual) = self.expr_expected(value, element)?;
                    if &actual != element.as_ref() {
                        return Err(Diagnostic::new(
                            "E0203",
                            "array element type mismatch",
                            value.span(),
                        ));
                    }
                    operands.push(op);
                }
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Array {
                    dst,
                    values: operands,
                    element: (**element).clone(),
                });
                let _ = span;
                Ok((Operand::Local(dst), expected.clone()))
            }
            (Expr::Tuple(values, span), Type::Tuple(types)) if values.len() == types.len() => {
                let mut operands = Vec::new();
                for (value, ty) in values.iter().zip(types) {
                    let (op, actual) = self.expr_expected(value, ty)?;
                    if &actual != ty {
                        return Err(Diagnostic::new(
                            "E0203",
                            "tuple field type mismatch",
                            value.span(),
                        ));
                    }
                    operands.push(op);
                }
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Tuple {
                    dst,
                    values: operands,
                });
                let _ = span;
                Ok((Operand::Local(dst), expected.clone()))
            }
            _ => self.expr(expr),
        }
    }
    fn expr(&mut self, e: &Expr) -> Result<(Operand, Type), Diagnostic> {
        match e {
            Expr::Record(name, fields, span) => {
                let ty = self.types.get(name).cloned().ok_or_else(|| {
                    Diagnostic::new("E0201", format!("unknown type {name}"), *span)
                })?;
                let Type::Struct(_, schema) = &ty else {
                    return Err(Diagnostic::new("E0203", "expected struct type", *span));
                };
                if fields.len() != schema.len() {
                    return Err(Diagnostic::new(
                        "E0203",
                        "incorrect number of struct fields",
                        *span,
                    ));
                }
                let mut operands = vec![None; schema.len()];
                for (field, expr) in fields {
                    let index = schema
                        .iter()
                        .position(|(name, _)| name == field)
                        .ok_or_else(|| {
                            Diagnostic::new("E0203", format!("unknown field {field}"), *span)
                        })?;
                    if operands[index].is_some() {
                        return Err(Diagnostic::new(
                            "E0202",
                            format!("duplicate field {field}"),
                            *span,
                        ));
                    }
                    let expected = &schema[index].1;
                    let (op, actual) = self.expr_expected(expr, expected)?;
                    if &actual != expected {
                        return Err(Diagnostic::new(
                            "E0203",
                            format!("field {field} type mismatch"),
                            expr.span(),
                        ));
                    }
                    operands[index] = Some(op);
                }
                let operands = operands
                    .into_iter()
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| Diagnostic::new("E0203", "missing struct field", *span))?;
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Record {
                    dst,
                    ty: ty.clone(),
                    values: operands,
                });
                Ok((Operand::Local(dst), Type::Named(name.clone())))
            }
            Expr::Variant(name, variant, args, span) => {
                let ty = self.types.get(name).cloned().ok_or_else(|| {
                    Diagnostic::new("E0201", format!("unknown type {name}"), *span)
                })?;
                let Type::Enum(_, variants) = &ty else {
                    return Err(Diagnostic::new("E0203", "expected enum type", *span));
                };
                let index = variants
                    .iter()
                    .position(|(v, _)| v == variant)
                    .ok_or_else(|| {
                        Diagnostic::new("E0200", format!("unknown variant {variant}"), *span)
                    })?;
                let payload = &variants[index].1;
                if payload.len() != args.len() {
                    return Err(Diagnostic::new(
                        "E0205",
                        "incorrect enum payload count",
                        *span,
                    ));
                }
                let mut values = Vec::new();
                for (expr, expected) in args.iter().zip(payload) {
                    let (op, actual) = self.expr_expected(expr, expected)?;
                    if &actual != expected {
                        return Err(Diagnostic::new(
                            "E0203",
                            "enum payload type mismatch",
                            expr.span(),
                        ));
                    }
                    values.push(op);
                }
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Variant {
                    dst,
                    ty: ty.clone(),
                    variant: index,
                    values,
                });
                Ok((Operand::Local(dst), Type::Named(name.clone())))
            }
            Expr::Member(base, field, span) => {
                let (record, ty) = self.expr(base)?;
                let schema = match &ty {
                    Type::Named(name) => self.types.get(name).cloned().unwrap_or(ty.clone()),
                    _ => ty.clone(),
                };
                let Type::Struct(_, fields) = schema else {
                    return Err(Diagnostic::new(
                        "E0203",
                        "field access requires struct",
                        *span,
                    ));
                };
                let index = fields
                    .iter()
                    .position(|(name, _)| name == field)
                    .ok_or_else(|| {
                        Diagnostic::new("E0200", format!("unknown field {field}"), *span)
                    })?;
                let result = fields[index].1.clone();
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Member {
                    dst,
                    record,
                    field: index,
                });
                Ok((Operand::Local(dst), result))
            }
            Expr::Array(values, span) => {
                if values.is_empty() {
                    return Err(Diagnostic::new(
                        "E0203",
                        "empty array requires inference, which is not supported",
                        *span,
                    ));
                }
                let mut operands = Vec::new();
                let mut elem_type = None;
                for value in values {
                    let (operand, ty) = self.expr(value)?;
                    if elem_type.as_ref().is_some_and(|expected| *expected != ty) {
                        return Err(Diagnostic::new(
                            "E0203",
                            "array elements must have the same type",
                            value.span(),
                        ));
                    }
                    elem_type = Some(ty);
                    operands.push(operand);
                }
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Array {
                    dst,
                    values: operands,
                    element: elem_type.clone().expect("nonempty"),
                });
                Ok((
                    Operand::Local(dst),
                    Type::Array(Box::new(elem_type.expect("nonempty")), values.len()),
                ))
            }
            Expr::Tuple(values, _) => {
                let mut operands = Vec::new();
                let mut types = Vec::new();
                for value in values {
                    let (operand, ty) = self.expr(value)?;
                    operands.push(operand);
                    types.push(ty);
                }
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Tuple {
                    dst,
                    values: operands,
                });
                Ok((Operand::Local(dst), Type::Tuple(types)))
            }
            Expr::Index(array, index, span) => {
                let (array, ty) = self.expr(array)?;
                let (index, index_ty) = self.expr(index)?;
                if index_ty != Type::I64 {
                    return Err(Diagnostic::new("E0203", "array index must be I64", *span));
                }
                let Type::Array(elem, _) = ty else {
                    return Err(Diagnostic::new(
                        "E0203",
                        "indexing requires an array",
                        *span,
                    ));
                };
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Index {
                    dst,
                    array,
                    index,
                    span: *span,
                });
                Ok((Operand::Local(dst), *elem))
            }
            Expr::Field(tuple, index, span) => {
                let (tuple, ty) = self.expr(tuple)?;
                let Type::Tuple(fields) = ty else {
                    return Err(Diagnostic::new(
                        "E0203",
                        "tuple field access requires a tuple",
                        *span,
                    ));
                };
                let ty = fields.get(*index).cloned().ok_or_else(|| {
                    Diagnostic::new("E0203", "tuple field index out of bounds", *span)
                })?;
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Field {
                    dst,
                    tuple,
                    index: *index,
                });
                Ok((Operand::Local(dst), ty))
            }
            Expr::Char(c, _) => Ok((Operand::Char(*c), Type::Char)),
            Expr::String(s, _) => Ok((Operand::String(s.clone()), Type::String)),
            Expr::Integer(n, _) => Ok((Operand::Integer(*n), Type::I64)),
            Expr::TypedInteger(IntValue::I64(n), _) => Ok((Operand::Integer(*n), Type::I64)),
            Expr::TypedInteger(n, _) => Ok((Operand::TypedInteger(*n), n.ty())),
            Expr::Float(bits, _) => Ok((Operand::Float(*bits), Type::F64)),
            Expr::Float32(bits, _) => Ok((Operand::Float32(*bits), Type::F32)),
            Expr::Bool(b, _) => Ok((Operand::Bool(*b), Type::Bool)),
            Expr::Name(n, span) => self
                .names
                .get(n)
                .map(|(i, t, _, _)| (Operand::Local(*i), t.clone()))
                .ok_or_else(|| Diagnostic::new("E0200", format!("unknown name {n}"), *span)),
            Expr::Call(name, args, span) => {
                let (index, params, result) =
                    self.signatures.get(name).cloned().ok_or_else(|| {
                        Diagnostic::new("E0200", format!("unknown function {name}"), *span)
                    })?;
                if params.len() != args.len() {
                    return Err(Diagnostic::new(
                        "E0205",
                        format!("expected {} arguments, found {}", params.len(), args.len()),
                        *span,
                    ));
                }
                let mut operands = Vec::new();
                for (arg, expected) in args.iter().zip(params) {
                    let (operand, actual) = self.expr_expected(arg, &expected)?;
                    if actual != expected {
                        return Err(Diagnostic::new(
                            "E0203",
                            format!("expected {expected:?}, found {actual:?}"),
                            arg.span(),
                        ));
                    }
                    operands.push(operand);
                }
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Call {
                    dst,
                    function: index,
                    args: operands,
                    span: *span,
                });
                Ok((Operand::Local(dst), result))
            }
            Expr::Unary(op, expr, span) => {
                let (operand, ty) = self.expr(expr)?;
                if !((*op == UnaryOp::Neg
                    && (ty.is_signed_integer() || matches!(ty, Type::F64 | Type::F32)))
                    || (*op == UnaryOp::Not && ty == Type::Bool)
                    || (*op == UnaryOp::BitNot && ty.is_integer()))
                {
                    return Err(Diagnostic::new(
                        "E0203",
                        format!("invalid operand {ty:?} for {op:?}"),
                        *span,
                    ));
                }
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Unary {
                    dst,
                    op: *op,
                    operand,
                    span: *span,
                });
                Ok((Operand::Local(dst), ty))
            }
            Expr::Binary(l, op @ (BinOp::And | BinOp::Or), r, span) => {
                let (left, lt) = self.expr(l)?;
                if lt != Type::Bool {
                    return Err(Diagnostic::new(
                        "E0203",
                        "logical operands must be Bool",
                        l.span(),
                    ));
                }
                let dst = self.locals;
                self.locals += 1;
                self.instructions
                    .push(Instruction::Store(dst, left.clone()));
                let branch = self.instructions.len();
                self.instructions.push(Instruction::BranchFalse {
                    condition: left,
                    target: 0,
                });
                let jump = if *op == BinOp::Or {
                    let i = self.instructions.len();
                    self.instructions.push(Instruction::Jump(0));
                    Some(i)
                } else {
                    None
                };
                let rhs_start = self.instructions.len();
                let (right, rt) = self.expr(r)?;
                if rt != Type::Bool {
                    return Err(Diagnostic::new(
                        "E0203",
                        "logical operands must be Bool",
                        r.span(),
                    ));
                }
                self.instructions.push(Instruction::Store(dst, right));
                let end = self.instructions.len();
                if let Instruction::BranchFalse { target, .. } = &mut self.instructions[branch] {
                    *target = if *op == BinOp::And { end } else { rhs_start };
                }
                if let Some(i) = jump {
                    self.instructions[i] = Instruction::Jump(end);
                }
                let _ = span;
                Ok((Operand::Local(dst), Type::Bool))
            }
            Expr::Binary(l, op, r, span) => {
                let (left, lt) = self.expr(l)?;
                let (right, rt) = self.expr(r)?;
                let ty = binary_type(*op, lt.clone(), rt.clone()).ok_or_else(|| {
                    Diagnostic::new(
                        "E0203",
                        format!("invalid operands {lt:?} and {rt:?} for {op:?}"),
                        *span,
                    ).with_label(l.span(), format!("left operand has type {lt:?}"))
                     .with_label(r.span(), format!("right operand has type {rt:?}"))
                     .with_help("use operands compatible with this operator; numeric types do not convert implicitly")
                })?;
                let dst = self.locals;
                self.locals += 1;
                self.instructions.push(Instruction::Binary {
                    dst,
                    op: *op,
                    left,
                    right,
                    span: *span,
                });
                Ok((Operand::Local(dst), ty))
            }
        }
    }
    fn statements(&mut self, statements: &[Stmt]) -> Result<(), Diagnostic> {
        for stmt in statements {
            match stmt {
                Stmt::Let {
                    name,
                    span,
                    mutable,
                    ty,
                    value,
                } => {
                    if let Some((_, _, _, previous)) = self.names.get(name) {
                        return Err(Diagnostic::new(
                            "E0202",
                            format!("duplicate binding {name}"),
                            *span,
                        )
                        .with_label(*previous, "first declared here")
                        .with_help("choose a different binding name"));
                    }
                    let ty = resolve_type(ty, &self.types)?;
                    let (op, actual) = self.expr_expected(value, &ty)?;
                    if ty != actual {
                        return Err(Diagnostic::new(
                            "E0203",
                            format!("expected {ty:?}, found {actual:?}"),
                            value.span(),
                        ));
                    }
                    let i = self.locals;
                    self.locals += 1;
                    self.names
                        .insert(name.clone(), (i, ty.clone(), *mutable, *span));
                    self.instructions.push(Instruction::Store(i, op));
                }
                Stmt::Return(expr) => {
                    let result = self.result.clone().ok_or_else(|| {
                        Diagnostic::new("E0206", "main cannot return a value", expr.span())
                    })?;
                    let (operand, actual) = self.expr_expected(expr, &result)?;
                    if actual != result {
                        return Err(Diagnostic::new(
                            "E0203",
                            format!("expected {result:?}, found {actual:?}"),
                            expr.span(),
                        ));
                    }
                    self.instructions.push(Instruction::Return(operand));
                }
                Stmt::Assign { name, span, value } => {
                    let (index, ty, mutable, declaration) =
                        self.names.get(name).cloned().ok_or_else(|| {
                            Diagnostic::new("E0200", format!("unknown name {name}"), *span)
                        })?;
                    if !mutable {
                        return Err(Diagnostic::new(
                            "E0204",
                            "cannot assign to an immutable binding",
                            *span,
                        )
                        .with_label(declaration, "binding declared here")
                        .with_help("use a mutable local binding if reassignment is intended"));
                    }
                    let (operand, actual) = self.expr_expected(value, &ty)?;
                    if ty != actual {
                        return Err(Diagnostic::new(
                            "E0203",
                            format!("expected {ty:?}, found {actual:?}"),
                            value.span(),
                        ));
                    }
                    self.instructions.push(Instruction::Store(index, operand));
                }
                Stmt::Match { value, arms, span } => {
                    let (operand, ty) = self.expr(value)?;
                    let schema = match &ty {
                        Type::Named(name) => self.types.get(name).cloned().unwrap_or(ty.clone()),
                        _ => ty.clone(),
                    };
                    let Type::Enum(enum_name, variants) = schema else {
                        return Err(Diagnostic::new(
                            "E0203",
                            "match requires an enum value",
                            *span,
                        ));
                    };
                    if arms.is_empty() {
                        return Err(Diagnostic::new("E0207", "non-exhaustive match", *span));
                    }
                    let mut covered = std::collections::HashSet::new();
                    let mut wildcard = false;
                    for (i, arm) in arms.iter().enumerate() {
                        match &arm.pattern {
                            lamesh_parser::Pattern::Wildcard => {
                                if wildcard || i + 1 != arms.len() {
                                    return Err(Diagnostic::new(
                                        "E0207",
                                        "wildcard must be the final arm",
                                        arm.span,
                                    ));
                                }
                                wildcard = true;
                            }
                            lamesh_parser::Pattern::Variant {
                                ty,
                                variant,
                                bindings,
                            } => {
                                if ty != &enum_name {
                                    return Err(Diagnostic::new(
                                        "E0203",
                                        "pattern enum type mismatch",
                                        arm.span,
                                    ));
                                }
                                let index = variants
                                    .iter()
                                    .position(|(n, _)| n == variant)
                                    .ok_or_else(|| {
                                        Diagnostic::new(
                                            "E0200",
                                            format!("unknown variant {variant}"),
                                            arm.span,
                                        )
                                    })?;
                                if !covered.insert(index) {
                                    return Err(Diagnostic::new(
                                        "E0207",
                                        "duplicate match arm",
                                        arm.span,
                                    ));
                                }
                                if bindings.len() != variants[index].1.len() {
                                    return Err(Diagnostic::new(
                                        "E0205",
                                        "incorrect pattern payload count",
                                        arm.span,
                                    ));
                                }
                            }
                        }
                    }
                    if !wildcard && covered.len() != variants.len() {
                        return Err(Diagnostic::new("E0207", "non-exhaustive match", *span));
                    }
                    let outer = self.names.clone();
                    let mut jumps = Vec::new();
                    for (position, arm) in arms.iter().enumerate() {
                        self.names = outer.clone();
                        let mut branch = None;
                        if let lamesh_parser::Pattern::Variant {
                            variant, bindings, ..
                        } = &arm.pattern
                        {
                            let index = variants
                                .iter()
                                .position(|(n, _)| n == variant)
                                .expect("checked variant");
                            if position + 1 != arms.len() {
                                let test = self.locals;
                                self.locals += 1;
                                self.instructions.push(Instruction::VariantIs {
                                    dst: test,
                                    value: operand.clone(),
                                    variant: index,
                                });
                                let b = self.instructions.len();
                                self.instructions.push(Instruction::BranchFalse {
                                    condition: Operand::Local(test),
                                    target: 0,
                                });
                                branch = Some(b);
                            }
                            for (field, (name, span)) in bindings.iter().enumerate() {
                                if name == "_" {
                                    continue;
                                }
                                if self.names.contains_key(name) {
                                    return Err(Diagnostic::new(
                                        "E0202",
                                        format!("duplicate binding {name}"),
                                        *span,
                                    ));
                                }
                                let dst = self.locals;
                                self.locals += 1;
                                self.instructions.push(Instruction::VariantField {
                                    dst,
                                    value: operand.clone(),
                                    variant: index,
                                    field,
                                });
                                self.names.insert(
                                    name.clone(),
                                    (dst, variants[index].1[field].clone(), false, *span),
                                );
                            }
                        }
                        self.statements(&arm.body)?;
                        if position + 1 != arms.len() {
                            let jump = self.instructions.len();
                            self.instructions.push(Instruction::Jump(0));
                            jumps.push(jump);
                        }
                        let next = self.instructions.len();
                        if let Some(b) = branch {
                            if let Instruction::BranchFalse { target, .. } =
                                &mut self.instructions[b]
                            {
                                *target = next;
                            }
                        }
                    }
                    self.names = outer;
                    let end = self.instructions.len();
                    for jump in jumps {
                        self.instructions[jump] = Instruction::Jump(end);
                    }
                }
                Stmt::AssignField {
                    name,
                    span,
                    fields,
                    value,
                } => {
                    let (index, mut ty, mutable, declaration) =
                        self.names.get(name).cloned().ok_or_else(|| {
                            Diagnostic::new("E0200", format!("unknown name {name}"), *span)
                        })?;
                    if !mutable {
                        return Err(Diagnostic::new(
                            "E0204",
                            "cannot assign to an immutable binding",
                            *span,
                        )
                        .with_label(declaration, "binding declared here")
                        .with_help("use a mutable local binding if reassignment is intended"));
                    }
                    let mut path = Vec::new();
                    for field in fields {
                        let schema_type = match &ty {
                            Type::Named(name) => {
                                self.types.get(name).cloned().unwrap_or(ty.clone())
                            }
                            _ => ty.clone(),
                        };
                        let Type::Struct(_, schema) = schema_type else {
                            return Err(Diagnostic::new(
                                "E0203",
                                "field assignment requires a struct",
                                *span,
                            ));
                        };
                        let i = schema.iter().position(|(n, _)| n == field).ok_or_else(|| {
                            Diagnostic::new("E0200", format!("unknown field {field}"), *span)
                        })?;
                        ty = schema[i].1.clone();
                        path.push(i);
                    }
                    let (operand, actual) = self.expr_expected(value, &ty)?;
                    if actual != ty {
                        return Err(Diagnostic::new(
                            "E0203",
                            "field assignment type mismatch",
                            value.span(),
                        ));
                    }
                    self.instructions.push(Instruction::SetField {
                        local: index,
                        path,
                        value: operand,
                    });
                }
                Stmt::While { condition, body } => {
                    let start = self.instructions.len();
                    let (operand, ty) = self.expr(condition)?;
                    if ty != Type::Bool {
                        return Err(Diagnostic::new(
                            "E0203",
                            "while condition must be Bool",
                            condition.span(),
                        ));
                    }
                    let branch = self.instructions.len();
                    self.instructions.push(Instruction::BranchFalse {
                        condition: operand,
                        target: 0,
                    });
                    let outer_names = self.names.clone();
                    self.statements(body)?;
                    self.names = outer_names;
                    self.instructions.push(Instruction::Jump(start));
                    let end = self.instructions.len();
                    if let Instruction::BranchFalse { target, .. } = &mut self.instructions[branch]
                    {
                        *target = end;
                    }
                }
                Stmt::Print(e) => {
                    let (op, _) = self.expr(e)?;
                    self.instructions.push(Instruction::Print(op));
                }
                Stmt::If {
                    condition,
                    then_block,
                    else_block,
                } => {
                    let (op, ty) = self.expr(condition)?;
                    if ty != Type::Bool {
                        return Err(Diagnostic::new(
                            "E0203",
                            "if condition must be Bool",
                            condition.span(),
                        ));
                    }
                    let branch = self.instructions.len();
                    self.instructions.push(Instruction::BranchFalse {
                        condition: op,
                        target: 0,
                    });
                    let outer_names = self.names.clone();
                    self.statements(then_block)?;
                    self.names = outer_names.clone();
                    let jump = self.instructions.len();
                    self.instructions.push(Instruction::Jump(0));
                    let else_start = self.instructions.len();
                    self.statements(else_block)?;
                    self.names = outer_names;
                    let end = self.instructions.len();
                    if let Instruction::BranchFalse { target, .. } = &mut self.instructions[branch]
                    {
                        *target = else_start;
                    }
                    self.instructions[jump] = Instruction::Jump(end);
                }
            }
        }
        Ok(())
    }
}
fn declaration_type(
    name: &str,
    declarations: &HashMap<String, &lamesh_parser::Declaration>,
) -> Result<Type, Diagnostic> {
    let decl = declarations.get(name).ok_or_else(|| {
        Diagnostic::new(
            "E0201",
            format!("unknown type {name}"),
            Span { start: 0, end: 0 },
        )
    })?;
    fn field_type(
        ty: &Type,
        decls: &HashMap<String, &lamesh_parser::Declaration>,
    ) -> Result<Type, Diagnostic> {
        match ty {
            Type::Named(n) => {
                if decls.contains_key(n) {
                    Ok(ty.clone())
                } else {
                    Err(Diagnostic::new(
                        "E0201",
                        format!("unknown type {n}"),
                        Span { start: 0, end: 0 },
                    ))
                }
            }
            Type::Array(t, n) => Ok(Type::Array(Box::new(field_type(t, decls)?), *n)),
            Type::Tuple(ts) => Ok(Type::Tuple(
                ts.iter()
                    .map(|t| field_type(t, decls))
                    .collect::<Result<_, _>>()?,
            )),
            _ => Ok(ty.clone()),
        }
    }
    let result = match decl {
        lamesh_parser::Declaration::Struct { fields, .. } => {
            let mut names = std::collections::HashSet::new();
            let mut resolved = Vec::new();
            for (field, ty) in fields {
                if !names.insert(field) {
                    return Err(Diagnostic::new(
                        "E0202",
                        format!("duplicate field {field}"),
                        Span { start: 0, end: 0 },
                    ));
                }
                resolved.push((field.clone(), field_type(ty, declarations)?));
            }
            Type::Struct(name.to_owned(), resolved)
        }
        lamesh_parser::Declaration::Enum { variants, .. } => {
            let mut names = std::collections::HashSet::new();
            if variants.iter().any(|(v, _)| !names.insert(v)) {
                return Err(Diagnostic::new(
                    "E0202",
                    "duplicate enum variant",
                    Span { start: 0, end: 0 },
                ));
            }
            let resolved = variants
                .iter()
                .map(|(name, fields)| {
                    Ok((
                        name.clone(),
                        fields
                            .iter()
                            .map(|ty| field_type(ty, declarations))
                            .collect::<Result<Vec<_>, _>>()?,
                    ))
                })
                .collect::<Result<Vec<_>, Diagnostic>>()?;
            Type::Enum(name.to_owned(), resolved)
        }
    };
    Ok(result)
}
/// Resolve names, check types, and lower to validated LIR.
pub fn lower(ast: &Ast) -> Result<Program, Diagnostic> {
    let mut declarations = HashMap::new();
    for decl in &ast.declarations {
        let (name, span) = match decl {
            lamesh_parser::Declaration::Struct { name, span, .. }
            | lamesh_parser::Declaration::Enum { name, span, .. } => (name, *span),
        };
        if declarations.insert(name.clone(), decl).is_some() {
            return Err(Diagnostic::new(
                "E0202",
                format!("duplicate type {name}"),
                span,
            ));
        }
    }
    let mut types = HashMap::new();
    for name in declarations.keys() {
        types.insert(name.clone(), declaration_type(name, &declarations)?);
    }
    let mut signatures = HashMap::new();
    for (index, function) in ast.functions.iter().enumerate() {
        let sig = (
            index,
            function
                .params
                .iter()
                .map(|p| resolve_type(&p.2, &types))
                .collect::<Result<Vec<_>, _>>()?,
            resolve_type(&function.result, &types)?,
        );
        if signatures.insert(function.name.clone(), sig).is_some() {
            return Err(Diagnostic::new(
                "E0202",
                "duplicate function",
                function.span,
            ));
        }
    }
    let mut functions = Vec::new();
    for function in &ast.functions {
        let mut lower = Lower {
            names: HashMap::new(),
            instructions: Vec::new(),
            locals: 0,
            signatures: signatures.clone(),
            result: Some(resolve_type(&function.result, &types)?),
            types: types.clone(),
        };
        for (name, span, ty) in &function.params {
            if lower
                .names
                .insert(
                    name.clone(),
                    (lower.locals, resolve_type(ty, &types)?, false, *span),
                )
                .is_some()
            {
                return Err(Diagnostic::new("E0202", "duplicate parameter", *span));
            }
            lower.locals += 1;
        }
        lower.statements(&function.body)?;
        functions.push(Function {
            params: function
                .params
                .iter()
                .map(|p| resolve_type(&p.2, &types))
                .collect::<Result<Vec<_>, _>>()?,
            result: resolve_type(&function.result, &types)?,
            locals: lower.locals,
            instructions: lower.instructions,
        });
    }
    let mut type_list: Vec<Type> = types.values().cloned().collect();
    type_list.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
    let mut lower = Lower {
        names: HashMap::new(),
        instructions: Vec::new(),
        locals: 0,
        signatures,
        result: None,
        types,
    };
    lower.statements(&ast.statements)?;
    let p = Program {
        locals: lower.locals,
        instructions: lower.instructions,
        functions,
        types: type_list,
    };
    validate(&p).map_err(|_| {
        Diagnostic::new(
            "E0206",
            "invalid function control flow or missing return",
            Span { start: 0, end: 0 },
        )
    })?;
    Ok(p)
}
fn invalid() -> Diagnostic {
    Diagnostic::new(
        "E0400",
        "invalid LIR: local or operand type",
        Span { start: 0, end: 0 },
    )
}
fn operand_type(op: &Operand, locals: &[Option<Type>]) -> Result<Type, Diagnostic> {
    match op {
        Operand::Char(_) => Ok(Type::Char),
        Operand::String(_) => Ok(Type::String),
        Operand::Integer(_) => Ok(Type::I64),
        Operand::TypedInteger(n) if n.ty() != Type::I64 => Ok(n.ty()),
        Operand::TypedInteger(_) => Err(invalid()),
        Operand::Float32(bits) if f32::from_bits(*bits).is_finite() => Ok(Type::F32),
        Operand::Float32(_) => Err(invalid()),
        Operand::Float(bits) if f64::from_bits(*bits).is_finite() => Ok(Type::F64),
        Operand::Float(_) => Err(invalid()),
        Operand::Bool(_) => Ok(Type::Bool),
        Operand::Local(i) => locals.get(*i).cloned().flatten().ok_or_else(invalid),
    }
}
fn write_local(locals: &mut [Option<Type>], i: usize, ty: Type) -> Result<(), Diagnostic> {
    let slot = locals.get_mut(i).ok_or_else(invalid)?;
    if slot.as_ref().is_some_and(|old| old != &ty) {
        return Err(invalid());
    }
    *slot = Some(ty);
    Ok(())
}
fn valid_type(ty: &Type, types: &HashMap<String, Type>) -> bool {
    match ty {
        Type::Named(name) => types.contains_key(name),
        Type::Array(element, _) => valid_type(element, types),
        Type::Tuple(elements) => elements.iter().all(|ty| valid_type(ty, types)),
        Type::Struct(_, _) | Type::Enum(_, _) => false,
        _ => true,
    }
}
fn schema<'a>(ty: &Type, types: &'a HashMap<String, Type>) -> Result<&'a Type, Diagnostic> {
    let Type::Named(name) = ty else {
        return Err(invalid());
    };
    types.get(name).ok_or_else(invalid)
}
/// Reject invalid schemas, reads, writes, and type combinations before execution.
pub fn validate(p: &Program) -> Result<(), Diagnostic> {
    let mut types = HashMap::new();
    for ty in &p.types {
        let name = match ty {
            Type::Struct(name, _) | Type::Enum(name, _) if !name.is_empty() => name,
            _ => return Err(invalid()),
        };
        if types.insert(name.clone(), ty.clone()).is_some() {
            return Err(invalid());
        }
    }
    for ty in &p.types {
        match ty {
            Type::Struct(_, fields) => {
                let mut names = std::collections::HashSet::new();
                for (name, ty) in fields {
                    if name.is_empty() || !names.insert(name) || !valid_type(ty, &types) {
                        return Err(invalid());
                    }
                }
            }
            Type::Enum(_, variants) => {
                let mut names = std::collections::HashSet::new();
                for (name, fields) in variants {
                    if name.is_empty()
                        || !names.insert(name)
                        || fields.iter().any(|t| !valid_type(t, &types))
                    {
                        return Err(invalid());
                    }
                }
            }
            _ => return Err(invalid()),
        }
    }
    validate_code(&p.instructions, p.locals, &[], None, &p.functions, &types)?;
    for function in &p.functions {
        validate_code(
            &function.instructions,
            function.locals,
            &function.params,
            Some(function.result.clone()),
            &p.functions,
            &types,
        )?;
    }
    Ok(())
}
fn validate_code(
    instructions: &[Instruction],
    local_count: usize,
    params: &[Type],
    result: Option<Type>,
    functions: &[Function],
    types: &HashMap<String, Type>,
) -> Result<(), Diagnostic> {
    if params.iter().any(|ty| !valid_type(ty, types))
        || result.as_ref().is_some_and(|ty| !valid_type(ty, types))
    {
        return Err(invalid());
    }
    if params.len() > local_count {
        return Err(invalid());
    }
    let len = instructions.len();
    let mut states: Vec<Option<Vec<Option<Type>>>> = vec![None; len + 1];
    let mut initial = vec![None; local_count];
    for (slot, ty) in initial.iter_mut().zip(params) {
        *slot = Some(ty.clone());
    }
    states[0] = Some(initial);
    let mut queue = std::collections::VecDeque::from([0]);
    while let Some(pc) = queue.pop_front() {
        if pc == len {
            continue;
        }
        let mut locals = states[pc].clone().ok_or_else(invalid)?;
        let mut successors = vec![pc + 1];
        match &instructions[pc] {
            Instruction::VariantIs {
                dst,
                value,
                variant,
            } => {
                let operand_ty = operand_type(value, &locals)?;
                let Type::Enum(_, variants) = schema(&operand_ty, types)? else {
                    return Err(invalid());
                };
                if *variant >= variants.len() {
                    return Err(invalid());
                }
                write_local(&mut locals, *dst, Type::Bool)?;
            }
            Instruction::VariantField {
                dst,
                value,
                variant,
                field,
            } => {
                let operand_ty = operand_type(value, &locals)?;
                let Type::Enum(_, variants) = schema(&operand_ty, types)? else {
                    return Err(invalid());
                };
                let ty = variants
                    .get(*variant)
                    .and_then(|(_, fields)| fields.get(*field))
                    .cloned()
                    .ok_or_else(invalid)?;
                write_local(&mut locals, *dst, ty)?;
            }
            Instruction::SetField { local, path, value } => {
                if path.is_empty() {
                    return Err(invalid());
                }
                let mut ty = operand_type(&Operand::Local(*local), &locals)?;
                for index in path {
                    let Type::Struct(_, fields) = schema(&ty, types)? else {
                        return Err(invalid());
                    };
                    ty = fields
                        .get(*index)
                        .map(|(_, ty)| ty.clone())
                        .ok_or_else(invalid)?;
                }
                if operand_type(value, &locals)? != ty {
                    return Err(invalid());
                }
            }
            Instruction::Record { dst, ty, values } => {
                let Type::Struct(name, fields) = ty else {
                    return Err(invalid());
                };
                if types.get(name) != Some(ty) {
                    return Err(invalid());
                }
                if fields.len() != values.len() {
                    return Err(invalid());
                }
                for ((_, expected), value) in fields.iter().zip(values) {
                    if operand_type(value, &locals)? != *expected {
                        return Err(invalid());
                    }
                }
                write_local(&mut locals, *dst, Type::Named(name.clone()))?;
            }
            Instruction::Variant {
                dst,
                ty,
                variant,
                values,
            } => {
                let Type::Enum(name, variants) = ty else {
                    return Err(invalid());
                };
                if types.get(name) != Some(ty) {
                    return Err(invalid());
                }
                let payload = &variants.get(*variant).ok_or_else(invalid)?.1;
                if values.len() != payload.len() {
                    return Err(invalid());
                }
                for (value, expected) in values.iter().zip(payload) {
                    if operand_type(value, &locals)? != *expected {
                        return Err(invalid());
                    }
                }
                write_local(&mut locals, *dst, Type::Named(name.clone()))?;
            }
            Instruction::Member { dst, record, field } => {
                let record_type = operand_type(record, &locals)?;
                let Type::Struct(_, fields) = schema(&record_type, types)? else {
                    return Err(invalid());
                };
                let ty = fields
                    .get(*field)
                    .map(|(_, ty)| ty.clone())
                    .ok_or_else(invalid)?;
                write_local(&mut locals, *dst, ty)?;
            }
            Instruction::Array {
                dst,
                values,
                element,
            } => {
                if !valid_type(element, types) {
                    return Err(invalid());
                }
                let ty = element.clone();
                for value in values {
                    if operand_type(value, &locals)? != ty {
                        return Err(invalid());
                    }
                }
                write_local(&mut locals, *dst, Type::Array(Box::new(ty), values.len()))?;
            }
            Instruction::Tuple { dst, values } => {
                let types = values
                    .iter()
                    .map(|v| operand_type(v, &locals))
                    .collect::<Result<Vec<_>, _>>()?;
                write_local(&mut locals, *dst, Type::Tuple(types))?;
            }
            Instruction::Index {
                dst, array, index, ..
            } => {
                let Type::Array(elem, _) = operand_type(array, &locals)? else {
                    return Err(invalid());
                };
                if operand_type(index, &locals)? != Type::I64 {
                    return Err(invalid());
                }
                write_local(&mut locals, *dst, *elem)?;
            }
            Instruction::Field { dst, tuple, index } => {
                let Type::Tuple(fields) = operand_type(tuple, &locals)? else {
                    return Err(invalid());
                };
                let ty = fields.get(*index).cloned().ok_or_else(invalid)?;
                write_local(&mut locals, *dst, ty)?;
            }
            Instruction::Store(i, op) => {
                let ty = operand_type(op, &locals)?;
                write_local(&mut locals, *i, ty)?;
            }
            Instruction::Binary {
                dst,
                op,
                left,
                right,
                ..
            } => {
                let ty = binary_type(
                    *op,
                    operand_type(left, &locals)?,
                    operand_type(right, &locals)?,
                )
                .ok_or_else(invalid)?;
                write_local(&mut locals, *dst, ty)?;
            }
            Instruction::Unary {
                dst, op, operand, ..
            } => {
                let ty = operand_type(operand, &locals)?;
                if !((*op == UnaryOp::Neg
                    && (ty.is_signed_integer() || matches!(ty, Type::F64 | Type::F32)))
                    || (*op == UnaryOp::Not && ty == Type::Bool)
                    || (*op == UnaryOp::BitNot && ty.is_integer()))
                {
                    return Err(invalid());
                }
                write_local(&mut locals, *dst, ty)?;
            }
            Instruction::Call {
                dst,
                function,
                args,
                ..
            } => {
                let f = functions.get(*function).ok_or_else(invalid)?;
                if args.len() != f.params.len() {
                    return Err(invalid());
                }
                for (arg, ty) in args.iter().zip(&f.params) {
                    if operand_type(arg, &locals)? != *ty {
                        return Err(invalid());
                    }
                }
                write_local(&mut locals, *dst, f.result.clone())?;
            }
            Instruction::Return(op) => {
                if Some(operand_type(op, &locals)?) != result {
                    return Err(invalid());
                }
                successors.clear();
            }
            Instruction::Print(op) => {
                operand_type(op, &locals)?;
            }
            Instruction::BranchFalse { condition, target } => {
                if operand_type(condition, &locals)? != Type::Bool || *target > len {
                    return Err(invalid());
                }
                successors.push(*target);
            }
            Instruction::Jump(target) => {
                if *target > len {
                    return Err(invalid());
                }
                successors = vec![*target];
            }
        }
        for next in successors {
            let changed = if let Some(existing) = &mut states[next] {
                let mut changed = false;
                for (current, incoming) in existing.iter_mut().zip(&locals) {
                    if current.is_some() && *current != *incoming {
                        *current = None;
                        changed = true;
                    }
                }
                changed
            } else {
                states[next] = Some(locals.clone());
                true
            };
            if changed {
                queue.push_back(next);
            }
        }
    }
    if result.is_some() && states[len].is_some() {
        return Err(invalid());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_out_of_range_destination() {
        let p = Program {
            types: vec![],
            functions: vec![],
            locals: 0,
            instructions: vec![Instruction::Store(0, Operand::String("x".into()))],
        };
        assert_eq!(validate(&p).unwrap_err().code, "E0400");
    }
}
