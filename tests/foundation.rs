use lamesh::{
    ir::{Instruction, Operand, Program},
    parser::BinOp,
    source::Span,
};
#[test]
fn character_values_unicode_and_escapes() {
    let src = r"fn echo(c: Char) -> Char { return c; } fn main() { let c: Char = '猫'; print(echo(c)); print('\n' == '\n'); print('\'' == '\''); }";
    assert_eq!(lamesh::run(src).unwrap(), "猫\ntrue\ntrue\n");
    for source in [
        "fn main() { print(''); }",
        "fn main() { print('ab'); }",
        "fn main() { print('a); }",
    ] {
        assert_eq!(lamesh::compile(source).unwrap_err().code, "E0007");
    }
    assert_eq!(
        lamesh::compile("fn main() { print('\\q'); }")
            .unwrap_err()
            .code,
        "E0002"
    );
}
#[test]
fn numeric_bases_separators_and_scientific_notation() {
    let src = "fn main() { print(0xffu16); print(0b1010_0101u16); print(0o377u16); print(1_000); print(1.25e2); print(1e-2f32); }";
    assert_eq!(
        lamesh::run(src).unwrap(),
        "255\n165\n255\n1000\n125\n0.01\n"
    );
    for number in ["0x", "0b102", "1__2", "1_", "1e", "1e+", "1.2_"] {
        assert_eq!(
            lamesh::compile(&format!("fn main() {{ print({number}); }}"))
                .unwrap_err()
                .code,
            "E0005",
            "{number}"
        );
    }
}
#[test]
fn bitwise_and_shifts_are_width_checked() {
    let s = "fn main() { print(0xf0u8 & 0x0fu8); print(1u8 | 2u8); print(7i8 ^ 3i8); print(~0u8); print(1u8 << 7u8); print(-8i8 >> 1i8); }";
    assert_eq!(lamesh::run(s).unwrap(), "0\n3\n4\n255\n128\n-4\n");
    for expr in ["1u8 << 8u8", "1i8 >> -1i8", "1 << 64"] {
        assert_eq!(
            lamesh::run(&format!("fn main() {{ print({expr}); }}"))
                .unwrap_err()
                .code,
            "E0504",
            "{expr}"
        );
    }
    assert_eq!(
        lamesh::compile("fn main() { print(1u8 & 1i8); }")
            .unwrap_err()
            .code,
        "E0203"
    );
}
#[test]
fn invalid_ir_bitwise_operands_are_rejected() {
    let p = Program {
        types: vec![],
        functions: vec![],
        locals: 1,
        instructions: vec![Instruction::Binary {
            dst: 0,
            op: BinOp::BitAnd,
            left: Operand::Bool(true),
            right: Operand::Bool(false),
            span: Span { start: 0, end: 0 },
        }],
    };
    assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0400");
}
#[test]
fn type_mismatch_carries_operand_labels_and_help() {
    let error = lamesh::compile("fn main() { print(1u8 + true); }").unwrap_err();
    assert_eq!(error.code, "E0203");
    assert_eq!(error.secondary.len(), 2);
    assert!(error.secondary[0].message.contains("U8"));
    assert!(error.secondary[1].message.contains("Bool"));
    assert!(error.help.unwrap().contains("numeric types"));
}
