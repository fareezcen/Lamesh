use lamesh::{
    ir::{Instruction, Operand, Program},
    parser::BinOp,
    source::Span,
};

#[test]
fn expressions_execute_with_precedence_and_types() {
    let source = r#"fn main() {
        let n: I64 = 2 + 3 * 4;
        let result: Bool = (n - 2) / 3 == 4;
        print(n); print(result); print(1 < 2); print("a" == "a"); print(false);
    }"#;
    assert_eq!(
        lamesh::run(source).unwrap(),
        "14\ntrue\ntrue\ntrue\nfalse\n"
    );
}
#[test]
fn operators_are_left_associative() {
    assert_eq!(
        lamesh::run("fn main() { print(10 - 3 - 2); }").unwrap(),
        "5\n"
    );
}
#[test]
fn mismatched_types_fail_before_execution() {
    for source in [
        "fn main() { let a: Bool = 1; }",
        "fn main() { print(true + 1); }",
        "fn main() { print(1 == false); }",
    ] {
        assert_eq!(lamesh::compile(source).unwrap_err().code, "E0203");
    }
}
#[test]
fn invalid_literals_and_runtime_arithmetic_report_codes() {
    assert_eq!(
        lamesh::compile("fn main() { print(9223372036854775808); }")
            .unwrap_err()
            .code,
        "E0005"
    );
    assert_eq!(
        lamesh::run("fn main() { print(1 / 0); }").unwrap_err().code,
        "E0501"
    );
    assert_eq!(
        lamesh::run("fn main() { print(9223372036854775807 + 1); }")
            .unwrap_err()
            .code,
        "E0500"
    );
}
#[test]
fn interpreter_rejects_ill_typed_lir() {
    let program = Program {
        types: vec![],
        functions: vec![],
        locals: 1,
        instructions: vec![Instruction::Binary {
            dst: 0,
            op: BinOp::Add,
            left: Operand::Bool(true),
            right: Operand::Integer(2),
            span: Span { start: 0, end: 0 },
        }],
    };
    assert_eq!(
        lamesh::interpreter::execute(&program).unwrap_err().code,
        "E0400"
    );
}
