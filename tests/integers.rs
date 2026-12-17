use lamesh::{
    ir::{Instruction, Operand, Program},
    parser::{BinOp, IntValue},
    source::Span,
};

#[test]
fn integer_types_accept_limits_and_execute() {
    for (ty, suffix, min, max) in [
        ("I8", "i8", "-128", "127"),
        ("I16", "i16", "-32768", "32767"),
        ("I32", "i32", "-2147483648", "2147483647"),
        ("I64", "i64", "-9223372036854775808", "9223372036854775807"),
        (
            "I128",
            "i128",
            "-170141183460469231731687303715884105728",
            "170141183460469231731687303715884105727",
        ),
        ("U8", "u8", "0", "255"),
        ("U16", "u16", "0", "65535"),
        ("U32", "u32", "0", "4294967295"),
        ("U64", "u64", "0", "18446744073709551615"),
        (
            "U128",
            "u128",
            "0",
            "340282366920938463463374607431768211455",
        ),
    ] {
        let src = format!("fn id(x: {ty}) -> {ty} {{ return x; }} fn main() {{ let a: {ty} = {min}{suffix}; let b: {ty} = {max}{suffix}; print(id(a)); print(id(b)); print(a <= b); }}");
        assert_eq!(
            lamesh::run(&src).unwrap(),
            format!("{min}\n{max}\ntrue\n"),
            "{ty}"
        );
        let overflow = format!("fn main() {{ print({max}{suffix} + 1{suffix}); }}");
        assert_eq!(lamesh::run(&overflow).unwrap_err().code, "E0500", "{ty}");
    }
}
#[test]
fn integer_literals_reject_values_out_of_range() {
    for value in [
        "128i8",
        "-129i8",
        "32768i16",
        "2147483648i32",
        "9223372036854775808i64",
        "170141183460469231731687303715884105728i128",
        "256u8",
        "65536u16",
        "4294967296u32",
        "18446744073709551616u64",
        "340282366920938463463374607431768211456u128",
        "-1u8",
    ] {
        assert_eq!(
            lamesh::compile(&format!("fn main() {{ print({value}); }}"))
                .unwrap_err()
                .code,
            "E0005",
            "{value}"
        );
    }
}
#[test]
fn signed_min_negation_and_division_overflow() {
    for (ty, min, suffix) in [
        ("I8", "-128", "i8"),
        ("I16", "-32768", "i16"),
        ("I32", "-2147483648", "i32"),
        ("I64", "-9223372036854775808", "i64"),
        ("I128", "-170141183460469231731687303715884105728", "i128"),
    ] {
        for expr in ["-x".to_string(), format!("x / -1{suffix}")] {
            let src = format!("fn main() {{ let x: {ty} = {min}{suffix}; print({expr}); }}");
            assert_eq!(lamesh::run(&src).unwrap_err().code, "E0500", "{ty} {expr}");
        }
    }
}
#[test]
fn unsigned_underflow_and_type_mixing_rejected() {
    assert_eq!(
        lamesh::run("fn main() { print(0u8 - 1u8); }")
            .unwrap_err()
            .code,
        "E0500"
    );
    assert_eq!(
        lamesh::compile("fn main() { print(1u8 + 1i8); }")
            .unwrap_err()
            .code,
        "E0203"
    );
    assert_eq!(
        lamesh::compile("fn main() { print(1u8 + 1); }")
            .unwrap_err()
            .code,
        "E0203"
    );
    assert_eq!(
        lamesh::run("fn main() { print(1u128 / 0u128); }")
            .unwrap_err()
            .code,
        "E0501"
    );
}
#[test]
fn forged_ir_cannot_mix_widths() {
    let p = Program {
        types: vec![],
        functions: vec![],
        locals: 1,
        instructions: vec![Instruction::Binary {
            dst: 0,
            op: BinOp::Add,
            left: Operand::TypedInteger(IntValue::U8(1)),
            right: Operand::TypedInteger(IntValue::U16(1)),
            span: Span { start: 0, end: 0 },
        }],
    };
    assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0400");
}
#[test]
fn every_width_checks_multiplication_and_zero_division() {
    for (suffix, max) in [
        ("i8", "127"),
        ("i16", "32767"),
        ("i32", "2147483647"),
        ("i64", "9223372036854775807"),
        ("i128", "170141183460469231731687303715884105727"),
        ("u8", "255"),
        ("u16", "65535"),
        ("u32", "4294967295"),
        ("u64", "18446744073709551615"),
        ("u128", "340282366920938463463374607431768211455"),
    ] {
        for (expr, code) in [
            (format!("{max}{suffix} * 2{suffix}"), "E0500"),
            (format!("1{suffix} / 0{suffix}"), "E0501"),
            (format!("1{suffix} % 0{suffix}"), "E0501"),
        ] {
            assert_eq!(
                lamesh::run(&format!("fn main() {{ print({expr}); }}"))
                    .unwrap_err()
                    .code,
                code,
                "{expr}"
            );
        }
    }
}
#[test]
fn explicit_i64_is_compatible_with_unsuffixed_i64() {
    assert_eq!(
        lamesh::run("fn main() { print(1i64 == 1); print(2i64 + 3); }").unwrap(),
        "true\n5\n"
    );
}
