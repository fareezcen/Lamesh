use lamesh::{
    ir::{Instruction, Operand, Program},
    parser::BinOp,
    source::Span,
};
#[test]
fn precedence_unary_and_comparisons() {
    let source = "fn main() { print(-2 * 3 + 7); print(!false && 2 <= 2 || false); print(3 >= 2); print(3 > 2); print(3 != 2); print(7 % 3); }";
    assert_eq!(
        lamesh::run(source).unwrap(),
        "1\ntrue\ntrue\ntrue\ntrue\n1\n"
    );
}
#[test]
fn short_circuit_skips_runtime_errors() {
    assert_eq!(
        lamesh::run("fn main() { print(false && (1 / 0 == 1)); print(true || (1 / 0 == 1)); }")
            .unwrap(),
        "false\ntrue\n"
    );
    assert_eq!(
        lamesh::run("fn main() { print(true && (1 / 0 == 1)); }")
            .unwrap_err()
            .code,
        "E0501"
    );
}
#[test]
fn unary_boundaries_and_type_errors() {
    assert_eq!(
        lamesh::run("fn main() { print(-9223372036854775808 + 1); }").unwrap(),
        "-9223372036854775807\n"
    );
    assert_eq!(
        lamesh::run("fn main() { let x: I64 = -9223372036854775808; print(-x); }")
            .unwrap_err()
            .code,
        "E0500"
    );
    for src in [
        "fn main() { print(!1); }",
        "fn main() { print(-true); }",
        "fn main() { print(true && 1); }",
    ] {
        assert_eq!(lamesh::compile(src).unwrap_err().code, "E0203");
    }
    assert_eq!(
        lamesh::run("fn main() { print(1 % 0); }").unwrap_err().code,
        "E0501"
    );
}
#[test]
fn forged_logical_binary_is_rejected() {
    let p = Program {
        types: vec![],
        locals: 1,
        functions: vec![],
        instructions: vec![Instruction::Binary {
            dst: 0,
            op: BinOp::And,
            left: Operand::Bool(true),
            right: Operand::Bool(false),
            span: Span { start: 0, end: 0 },
        }],
    };
    assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0400");
}
