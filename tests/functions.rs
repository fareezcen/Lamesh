use lamesh::{
    ir::{Function, Instruction, Operand, Program},
    parser::Type,
    source::Span,
};
#[test]
fn functions_use_frames_and_support_recursion() {
    let source = r#"fn fact(n: I64) -> I64 {
        if n < 2 { return 1; } else { return n * fact(n - 1); }
    }
    fn add(a: I64, b: I64) -> I64 { return a + b; }
    fn main() { print(fact(5)); print(add(2, fact(3))); }"#;
    assert_eq!(lamesh::run(source).unwrap(), "120\n8\n");
}
#[test]
fn forward_calls_and_other_types_work() {
    let source = r#"fn main() { print(same("yes", "yes")); }
    fn same(a: String, b: String) -> Bool { return a == b; }"#;
    assert_eq!(lamesh::run(source).unwrap(), "true\n");
}
#[test]
fn invalid_function_programs_are_rejected() {
    for (source, code) in [
        (
            "fn f(a: I64) -> I64 { return a; } fn main() { print(f()); }",
            "E0205",
        ),
        (
            "fn f(a: I64) -> I64 { return a; } fn main() { print(f(true)); }",
            "E0203",
        ),
        ("fn f() -> I64 { return true; } fn main() {}", "E0203"),
        (
            "fn f() -> I64 { if true { return 1; } } fn main() {}",
            "E0206",
        ),
        ("fn main() { return 1; }", "E0206"),
        (
            "fn f(a: I64, a: I64) -> I64 { return a; } fn main() {}",
            "E0202",
        ),
    ] {
        assert_eq!(lamesh::compile(source).unwrap_err().code, code);
    }
}
#[test]
fn excessive_recursion_is_a_diagnostic() {
    let source =
        "fn loop_forever() -> I64 { return loop_forever(); } fn main() { print(loop_forever()); }";
    assert_eq!(lamesh::run(source).unwrap_err().code, "E0502");
}
#[test]
fn invalid_ir_calls_are_rejected() {
    let f = Function {
        params: vec![Type::I64],
        result: Type::I64,
        locals: 1,
        instructions: vec![Instruction::Return(Operand::Local(0))],
    };
    let program = Program {
        types: vec![],
        locals: 1,
        functions: vec![f],
        instructions: vec![Instruction::Call {
            dst: 0,
            function: 0,
            args: vec![Operand::Bool(true)],
            span: Span { start: 0, end: 0 },
        }],
    };
    assert_eq!(
        lamesh::interpreter::execute(&program).unwrap_err().code,
        "E0400"
    );
}
