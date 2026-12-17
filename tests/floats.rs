use lamesh::{
    ir::{Instruction, Operand, Program},
    parser::BinOp,
    source::Span,
};
#[test]
fn float_values_flow_through_calls_and_operators() {
    let s = "fn add(a: F64, b: F64) -> F64 { return a + b; } fn main() { let x: F64 = add(1.5, 2.25); print(x); print(-x < 0.0); print(-0.0 == 0.0); print(7.0 % 2.0); }";
    assert_eq!(lamesh::run(s).unwrap(), "3.75\ntrue\ntrue\n1\n");
}
#[test]
fn float_mixing_and_zero_division_are_errors() {
    assert_eq!(
        lamesh::compile("fn main() { print(1.0 + 1); }")
            .unwrap_err()
            .code,
        "E0203"
    );
    assert_eq!(
        lamesh::run("fn main() { print(1.0 / -0.0); }")
            .unwrap_err()
            .code,
        "E0501"
    );
    assert_eq!(
        lamesh::run("fn main() { print(1.0 % 0.0); }")
            .unwrap_err()
            .code,
        "E0501"
    );
}
#[test]
fn nonfinite_literals_and_results_are_rejected() {
    let huge = format!("{}.0", "9".repeat(400));
    assert_eq!(
        lamesh::compile(&format!("fn main() {{ print({huge}); }}"))
            .unwrap_err()
            .code,
        "E0006"
    );
    let big = format!("1{}.0", "0".repeat(200));
    assert_eq!(
        lamesh::run(&format!("fn main() {{ print({big} * {big}); }}"))
            .unwrap_err()
            .code,
        "E0503"
    );
}
#[test]
fn ir_rejects_nonfinite_operands_and_type_mismatch() {
    let span = Span { start: 0, end: 0 };
    for (left, right) in [
        (
            Operand::Float(f64::NAN.to_bits()),
            Operand::Float(0.0f64.to_bits()),
        ),
        (Operand::Float(1.0f64.to_bits()), Operand::Integer(1)),
    ] {
        let program = Program {
            types: vec![],
            functions: vec![],
            locals: 1,
            instructions: vec![Instruction::Binary {
                dst: 0,
                op: BinOp::Add,
                left,
                right,
                span,
            }],
        };
        assert_eq!(
            lamesh::interpreter::execute(&program).unwrap_err().code,
            "E0400"
        );
    }
}
#[test]
fn f32_values_are_typed_and_checked() {
    let src = "fn twice(x: F32) -> F32 { return x * 2.0f32; } fn main() { let n: F32 = twice(1.25f32); print(n); print(-0.0f32 == 0.0f32); }";
    assert_eq!(lamesh::run(src).unwrap(), "2.5\ntrue\n");
    assert_eq!(
        lamesh::compile("fn main() { print(1.0f32 + 2.0); }")
            .unwrap_err()
            .code,
        "E0203"
    );
    assert_eq!(
        lamesh::run("fn main() { print(1.0f32 / 0.0f32); }")
            .unwrap_err()
            .code,
        "E0501"
    );
    let big = format!("1{}.0f32", "0".repeat(30));
    assert_eq!(
        lamesh::run(&format!("fn main() {{ print({big} * {big}); }}"))
            .unwrap_err()
            .code,
        "E0503"
    );
}
