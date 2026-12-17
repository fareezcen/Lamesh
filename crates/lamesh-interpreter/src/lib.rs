//! Interpreter for validated LIR.
use lamesh_ir::{self as ir, Instruction, Operand, Program};
use lamesh_parser::{BinOp, IntValue, Type, UnaryOp};
use lamesh_source::{Diagnostic, Span};
#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    Record(String, Vec<(String, Value)>),
    Variant(String, usize, String, Vec<Value>),
    Array(Vec<Value>),
    Tuple(Vec<Value>),
    String(String),
    Char(char),
    Integer(i64),
    TypedInteger(IntValue),
    Float(u64),
    Float32(u32),
    Bool(bool),
}
fn value(op: &Operand, locals: &[Option<Value>]) -> Value {
    match op {
        Operand::Char(c) => Value::Char(*c),
        Operand::String(s) => Value::String(s.clone()),
        Operand::Integer(i) => Value::Integer(*i),
        Operand::TypedInteger(i) => Value::TypedInteger(*i),
        Operand::Float(bits) => Value::Float(*bits),
        Operand::Float32(bits) => Value::Float32(*bits),
        Operand::Bool(b) => Value::Bool(*b),
        Operand::Local(i) => locals[*i]
            .clone()
            .expect("LIR validation guarantees initialized locals"),
    }
}
const MAX_VALUE_DEPTH: usize = 256;
fn check_depth(root: &Value) -> Result<(), Diagnostic> {
    let mut pending = vec![(root, 1usize)];
    while let Some((value, depth)) = pending.pop() {
        if depth > MAX_VALUE_DEPTH {
            return Err(Diagnostic::new(
                "E0508",
                "composite value depth exceeded",
                Span { start: 0, end: 0 },
            ));
        }
        match value {
            Value::Array(values) | Value::Tuple(values) | Value::Variant(_, _, _, values) => {
                pending.extend(values.iter().map(|v| (v, depth + 1)))
            }
            Value::Record(_, fields) => pending.extend(fields.iter().map(|(_, v)| (v, depth + 1))),
            _ => {}
        }
    }
    Ok(())
}
fn equal_values(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Float32(a), Value::Float32(b)) => f32::from_bits(*a) == f32::from_bits(*b),
        (Value::Float(a), Value::Float(b)) => f64::from_bits(*a) == f64::from_bits(*b),
        (Value::Variant(a, ai, av, ap), Value::Variant(b, bi, bv, bp)) => {
            a == b
                && ai == bi
                && av == bv
                && ap.len() == bp.len()
                && ap.iter().zip(bp).all(|(x, y)| equal_values(x, y))
        }
        (Value::Record(a, af), Value::Record(b, bf)) => {
            a == b
                && af.len() == bf.len()
                && af
                    .iter()
                    .zip(bf)
                    .all(|((an, av), (bn, bv))| an == bn && equal_values(av, bv))
        }
        (Value::Array(a), Value::Array(b)) | (Value::Tuple(a), Value::Tuple(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| equal_values(x, y))
        }
        _ => left == right,
    }
}
fn format_value(value: &Value, nested: bool) -> String {
    match value {
        Value::Record(name, fields) => format!(
            "{} {{ {} }}",
            name,
            fields
                .iter()
                .map(|(name, value)| format!("{}: {}", name, format_value(value, true)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Variant(name, _, variant, values) => {
            if values.is_empty() {
                format!("{name}::{variant}")
            } else {
                format!(
                    "{name}::{variant}({})",
                    values
                        .iter()
                        .map(|v| format_value(v, true))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(|v| format_value(v, true))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Tuple(values) => {
            let mut contents = values
                .iter()
                .map(|v| format_value(v, true))
                .collect::<Vec<_>>()
                .join(", ");
            if values.len() == 1 {
                contents.push(',');
            }
            format!("({contents})")
        }
        Value::String(s) => {
            if nested {
                format!("{s:?}")
            } else {
                s.clone()
            }
        }
        Value::Char(c) => {
            if nested {
                format!("{c:?}")
            } else {
                c.to_string()
            }
        }
        Value::Integer(n) => n.to_string(),
        Value::TypedInteger(n) => match n {
            IntValue::I8(n) => n.to_string(),
            IntValue::I16(n) => n.to_string(),
            IntValue::I32(n) => n.to_string(),
            IntValue::I64(n) => n.to_string(),
            IntValue::I128(n) => n.to_string(),
            IntValue::U8(n) => n.to_string(),
            IntValue::U16(n) => n.to_string(),
            IntValue::U32(n) => n.to_string(),
            IntValue::U64(n) => n.to_string(),
            IntValue::U128(n) => n.to_string(),
        },
        Value::Float32(bits) => f32::from_bits(*bits).to_string(),
        Value::Float(bits) => f64::from_bits(*bits).to_string(),
        Value::Bool(b) => b.to_string(),
    }
}
fn binary(op: BinOp, left: Value, right: Value, span: Span) -> Result<Value, Diagnostic> {
    if matches!(op, BinOp::Equal | BinOp::NotEqual) {
        let equal = equal_values(&left, &right);
        return Ok(Value::Bool(equal == (op == BinOp::Equal)));
    }
    if let (Value::Float32(a), Value::Float32(b)) = (&left, &right) {
        let (a, b) = (f32::from_bits(*a), f32::from_bits(*b));
        match op {
            BinOp::Less => return Ok(Value::Bool(a < b)),
            BinOp::LessEqual => return Ok(Value::Bool(a <= b)),
            BinOp::Greater => return Ok(Value::Bool(a > b)),
            BinOp::GreaterEqual => return Ok(Value::Bool(a >= b)),
            _ => {}
        }
        if matches!(op, BinOp::Div | BinOp::Rem) && b == 0.0 {
            return Err(Diagnostic::new("E0501", "division by zero", span));
        }
        let result = match op {
            BinOp::Add => a + b,
            BinOp::Sub => a - b,
            BinOp::Mul => a * b,
            BinOp::Div => a / b,
            BinOp::Rem => a % b,
            _ => unreachable!("validated operator"),
        };
        if !result.is_finite() {
            return Err(Diagnostic::new("E0503", "non-finite F32 result", span));
        }
        return Ok(Value::Float32(result.to_bits()));
    }
    if let (Value::Float(a), Value::Float(b)) = (&left, &right) {
        let (a, b) = (f64::from_bits(*a), f64::from_bits(*b));
        match op {
            BinOp::Less => return Ok(Value::Bool(a < b)),
            BinOp::LessEqual => return Ok(Value::Bool(a <= b)),
            BinOp::Greater => return Ok(Value::Bool(a > b)),
            BinOp::GreaterEqual => return Ok(Value::Bool(a >= b)),
            _ => {}
        }
        if matches!(op, BinOp::Div | BinOp::Rem) && b == 0.0 {
            return Err(Diagnostic::new("E0501", "division by zero", span));
        }
        let result = match op {
            BinOp::Add => a + b,
            BinOp::Sub => a - b,
            BinOp::Mul => a * b,
            BinOp::Div => a / b,
            BinOp::Rem => a % b,
            _ => unreachable!("validated operator"),
        };
        if !result.is_finite() {
            return Err(Diagnostic::new("E0503", "non-finite F64 result", span));
        }
        return Ok(Value::Float(result.to_bits()));
    }
    if let (Value::TypedInteger(a), Value::TypedInteger(b)) = (&left, &right) {
        macro_rules! apply {
            ($a:expr, $b:expr, $variant:ident) => {{
                let (a, b) = (*$a, *$b);
                match op {
                    BinOp::Less => return Ok(Value::Bool(a < b)),
                    BinOp::LessEqual => return Ok(Value::Bool(a <= b)),
                    BinOp::Greater => return Ok(Value::Bool(a > b)),
                    BinOp::GreaterEqual => return Ok(Value::Bool(a >= b)),
                    _ => {}
                }
                if matches!(op, BinOp::Div | BinOp::Rem) && b == 0 {
                    return Err(Diagnostic::new("E0501", "division by zero", span));
                }
                let n = match op {
                    BinOp::BitAnd => Some(a & b),
                    BinOp::BitOr => Some(a | b),
                    BinOp::BitXor => Some(a ^ b),
                    BinOp::ShiftLeft | BinOp::ShiftRight => {
                        let count = u32::try_from(b)
                            .map_err(|_| Diagnostic::new("E0504", "invalid shift count", span))?;
                        return (if op == BinOp::ShiftLeft {
                            a.checked_shl(count)
                        } else {
                            a.checked_shr(count)
                        })
                        .map(|n| Value::TypedInteger(IntValue::$variant(n)))
                        .ok_or_else(|| Diagnostic::new("E0504", "invalid shift count", span));
                    }
                    BinOp::Add => a.checked_add(b),
                    BinOp::Sub => a.checked_sub(b),
                    BinOp::Mul => a.checked_mul(b),
                    BinOp::Div => a.checked_div(b),
                    BinOp::Rem => a.checked_rem(b),
                    _ => unreachable!("validated operator"),
                };
                return n
                    .map(|n| Value::TypedInteger(IntValue::$variant(n)))
                    .ok_or_else(|| Diagnostic::new("E0500", "integer arithmetic overflow", span));
            }};
        }
        match (a, b) {
            (IntValue::I8(a), IntValue::I8(b)) => apply!(a, b, I8),
            (IntValue::I16(a), IntValue::I16(b)) => apply!(a, b, I16),
            (IntValue::I32(a), IntValue::I32(b)) => apply!(a, b, I32),
            (IntValue::I128(a), IntValue::I128(b)) => apply!(a, b, I128),
            (IntValue::U8(a), IntValue::U8(b)) => apply!(a, b, U8),
            (IntValue::U16(a), IntValue::U16(b)) => apply!(a, b, U16),
            (IntValue::U32(a), IntValue::U32(b)) => apply!(a, b, U32),
            (IntValue::U64(a), IntValue::U64(b)) => apply!(a, b, U64),
            (IntValue::U128(a), IntValue::U128(b)) => apply!(a, b, U128),
            _ => unreachable!("validated integer types"),
        }
    }
    if let (Value::Integer(a), Value::Integer(b)) = (left, right) {
        match op {
            BinOp::Less => return Ok(Value::Bool(a < b)),
            BinOp::LessEqual => return Ok(Value::Bool(a <= b)),
            BinOp::Greater => return Ok(Value::Bool(a > b)),
            BinOp::GreaterEqual => return Ok(Value::Bool(a >= b)),
            _ => {}
        }
        if matches!(op, BinOp::Div | BinOp::Rem) && b == 0 {
            return Err(Diagnostic::new("E0501", "division by zero", span));
        }
        let n = match op {
            BinOp::BitAnd => Some(a & b),
            BinOp::BitOr => Some(a | b),
            BinOp::BitXor => Some(a ^ b),
            BinOp::ShiftLeft | BinOp::ShiftRight => {
                let count = u32::try_from(b)
                    .map_err(|_| Diagnostic::new("E0504", "invalid shift count", span))?;
                return (if op == BinOp::ShiftLeft {
                    a.checked_shl(count)
                } else {
                    a.checked_shr(count)
                })
                .map(Value::Integer)
                .ok_or_else(|| Diagnostic::new("E0504", "invalid shift count", span));
            }
            BinOp::Add => a.checked_add(b),
            BinOp::Sub => a.checked_sub(b),
            BinOp::Mul => a.checked_mul(b),
            BinOp::Div => a.checked_div(b),
            BinOp::Rem => a.checked_rem(b),
            _ => unreachable!("validated operator"),
        };
        return n
            .map(Value::Integer)
            .ok_or_else(|| Diagnostic::new("E0500", "I64 arithmetic overflow", span));
    }
    unreachable!("LIR validation guarantees operand types")
}
/// Validate and execute LIR, collecting print output.
pub fn execute(program: &Program) -> Result<String, Diagnostic> {
    ir::validate(program)?;
    struct Frame {
        function: Option<usize>,
        locals: Vec<Option<Value>>,
        pc: usize,
        destination: Option<usize>,
    }
    let mut frames = vec![Frame {
        function: None,
        locals: vec![None; program.locals],
        pc: 0,
        destination: None,
    }];
    let mut output = String::new();
    loop {
        let frame = frames.last_mut().expect("main frame exists");
        let code = match frame.function {
            Some(i) => &program.functions[i].instructions,
            None => &program.instructions,
        };
        if frame.pc == code.len() {
            break;
        }
        let ins = &code[frame.pc];
        match ins {
            Instruction::VariantIs {
                dst,
                value: operand,
                variant,
            } => {
                let Value::Variant(_, tag, _, _) = value(operand, &frame.locals) else {
                    unreachable!("validated enum")
                };
                frame.locals[*dst] = Some(Value::Bool(tag == *variant));
            }
            Instruction::VariantField {
                dst,
                value: operand,
                variant,
                field,
            } => {
                let Value::Variant(_, tag, _, payload) = value(operand, &frame.locals) else {
                    unreachable!("validated enum")
                };
                if tag != *variant {
                    return Err(Diagnostic::new(
                        "E0507",
                        "enum payload does not match variant",
                        Span { start: 0, end: 0 },
                    ));
                }
                frame.locals[*dst] = Some(payload[*field].clone());
            }
            Instruction::SetField {
                local,
                path,
                value: operand,
            } => {
                let replacement = value(operand, &frame.locals);
                let mut cursor = frame.locals[*local].as_mut().expect("validated local");
                for index in path {
                    let Value::Record(_, fields) = cursor else {
                        unreachable!("validated record")
                    };
                    cursor = &mut fields[*index].1;
                }
                *cursor = replacement;
                check_depth(frame.locals[*local].as_ref().expect("validated local"))?;
            }
            Instruction::Record { dst, ty, values } => {
                let Type::Struct(name, fields) = ty else {
                    unreachable!("validated struct")
                };
                let fields = fields
                    .iter()
                    .zip(values)
                    .map(|((name, _), operand)| (name.clone(), value(operand, &frame.locals)))
                    .collect();
                let result = Value::Record(name.clone(), fields);
                check_depth(&result)?;
                frame.locals[*dst] = Some(result);
            }
            Instruction::Variant {
                dst,
                ty,
                variant,
                values,
            } => {
                let Type::Enum(name, variants) = ty else {
                    unreachable!("validated enum")
                };
                let result = Value::Variant(
                    name.clone(),
                    *variant,
                    variants[*variant].0.clone(),
                    values.iter().map(|v| value(v, &frame.locals)).collect(),
                );
                check_depth(&result)?;
                frame.locals[*dst] = Some(result);
            }
            Instruction::Member { dst, record, field } => {
                let Value::Record(_, fields) = value(record, &frame.locals) else {
                    unreachable!("validated struct")
                };
                frame.locals[*dst] = Some(fields[*field].1.clone());
            }
            Instruction::Array { dst, values, .. } => {
                let result = Value::Array(values.iter().map(|v| value(v, &frame.locals)).collect());
                check_depth(&result)?;
                frame.locals[*dst] = Some(result);
            }
            Instruction::Tuple { dst, values } => {
                let result = Value::Tuple(values.iter().map(|v| value(v, &frame.locals)).collect());
                check_depth(&result)?;
                frame.locals[*dst] = Some(result);
            }
            Instruction::Index {
                dst,
                array,
                index,
                span,
            } => {
                let Value::Array(items) = value(array, &frame.locals) else {
                    unreachable!("validated array")
                };
                let Value::Integer(n) = value(index, &frame.locals) else {
                    unreachable!("validated index")
                };
                let result = usize::try_from(n)
                    .ok()
                    .and_then(|i| items.get(i))
                    .cloned()
                    .ok_or_else(|| Diagnostic::new("E0505", "array index out of bounds", *span))?;
                frame.locals[*dst] = Some(result);
            }
            Instruction::Field { dst, tuple, index } => {
                let Value::Tuple(fields) = value(tuple, &frame.locals) else {
                    unreachable!("validated tuple")
                };
                frame.locals[*dst] = Some(fields[*index].clone());
            }
            Instruction::Store(i, op) => frame.locals[*i] = Some(value(op, &frame.locals)),
            Instruction::Binary {
                dst,
                op,
                left,
                right,
                span,
            } => {
                frame.locals[*dst] = Some(binary(
                    *op,
                    value(left, &frame.locals),
                    value(right, &frame.locals),
                    *span,
                )?);
            }
            Instruction::Unary {
                dst,
                op,
                operand,
                span,
            } => {
                let result = match (op, value(operand, &frame.locals)) {
                    (UnaryOp::Neg, Value::Integer(n)) => {
                        Value::Integer(n.checked_neg().ok_or_else(|| {
                            Diagnostic::new("E0500", "I64 arithmetic overflow", *span)
                        })?)
                    }
                    (UnaryOp::Neg, Value::TypedInteger(number)) => {
                        let overflow =
                            || Diagnostic::new("E0500", "integer arithmetic overflow", *span);
                        let value = match number {
                            IntValue::I8(n) => IntValue::I8(n.checked_neg().ok_or_else(overflow)?),
                            IntValue::I16(n) => {
                                IntValue::I16(n.checked_neg().ok_or_else(overflow)?)
                            }
                            IntValue::I32(n) => {
                                IntValue::I32(n.checked_neg().ok_or_else(overflow)?)
                            }
                            IntValue::I128(n) => {
                                IntValue::I128(n.checked_neg().ok_or_else(overflow)?)
                            }
                            _ => unreachable!("validated signed integer"),
                        };
                        Value::TypedInteger(value)
                    }
                    (UnaryOp::Neg, Value::Float32(bits)) => {
                        Value::Float32((-f32::from_bits(bits)).to_bits())
                    }
                    (UnaryOp::Neg, Value::Float(bits)) => {
                        Value::Float((-f64::from_bits(bits)).to_bits())
                    }
                    (UnaryOp::BitNot, Value::Integer(n)) => Value::Integer(!n),
                    (UnaryOp::BitNot, Value::TypedInteger(n)) => Value::TypedInteger(match n {
                        IntValue::I8(n) => IntValue::I8(!n),
                        IntValue::I16(n) => IntValue::I16(!n),
                        IntValue::I32(n) => IntValue::I32(!n),
                        IntValue::I128(n) => IntValue::I128(!n),
                        IntValue::U8(n) => IntValue::U8(!n),
                        IntValue::U16(n) => IntValue::U16(!n),
                        IntValue::U32(n) => IntValue::U32(!n),
                        IntValue::U64(n) => IntValue::U64(!n),
                        IntValue::U128(n) => IntValue::U128(!n),
                        _ => unreachable!("validated integer"),
                    }),
                    (UnaryOp::Not, Value::Bool(b)) => Value::Bool(!b),
                    _ => unreachable!("LIR validation guarantees operand type"),
                };
                frame.locals[*dst] = Some(result);
            }
            Instruction::BranchFalse { condition, target } => {
                if value(condition, &frame.locals) == Value::Bool(false) {
                    frame.pc = *target;
                    continue;
                }
            }
            Instruction::Jump(target) => {
                frame.pc = *target;
                continue;
            }
            Instruction::Call {
                dst,
                function,
                args,
                span,
            } => {
                let vals: Vec<_> = args.iter().map(|op| value(op, &frame.locals)).collect();
                let destination = *dst;
                frame.pc += 1;
                if frames.len() >= 1024 {
                    return Err(Diagnostic::new(
                        "E0502",
                        "function call depth exceeded",
                        *span,
                    ));
                }
                let mut locals = vec![None; program.functions[*function].locals];
                for (slot, val) in locals.iter_mut().zip(vals) {
                    *slot = Some(val);
                }
                frames.push(Frame {
                    function: Some(*function),
                    locals,
                    pc: 0,
                    destination: Some(destination),
                });
                continue;
            }
            Instruction::Return(op) => {
                let result = value(op, &frame.locals);
                let destination = frame
                    .destination
                    .expect("validated return belongs to a function");
                frames.pop();
                frames.last_mut().expect("function has a caller").locals[destination] =
                    Some(result);
                continue;
            }
            Instruction::Print(op) => {
                let s = format_value(&value(op, &frame.locals), false);
                output.push_str(&s);
                output.push('\n');
            }
        }
        frame.pc += 1;
    }
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn executes_store_and_print_in_order() {
        let p = Program {
            types: vec![],
            functions: vec![],
            locals: 1,
            instructions: vec![
                Instruction::Store(0, Operand::String("hello".into())),
                Instruction::Print(Operand::Local(0)),
            ],
        };
        assert_eq!(execute(&p).unwrap(), "hello\n");
    }
}
