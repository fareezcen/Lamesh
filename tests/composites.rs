use lamesh::{
    ir::{Instruction, Operand, Program},
    source::Span,
};
#[test]
fn arrays_and_tuples_work_in_functions_and_nested_values() {
    let src = r#"fn pick(a: [I64; 3]) -> I64 { return a[1]; }
    fn main() { let a: [I64; 3] = [10, 20, 30]; let t: (Bool, [I64; 3]) = (true, a); print(pick(a)); print(t.0); print(t.1[2]); }"#;
    assert_eq!(lamesh::run(src).unwrap(), "20\ntrue\n30\n");
}
#[test]
fn invalid_composites_and_bounds_are_rejected() {
    for s in [
        "fn main() { let a: [I64; 2] = [1, true]; }",
        "fn main() { let a: [I64; 3] = [1, 2]; }",
        "fn main() { print((1, true).2); }",
        "fn main() { print([1][true]); }",
    ] {
        assert_eq!(lamesh::compile(s).unwrap_err().code, "E0203", "{s}");
    }
    for s in [
        "fn main() { print([1, 2][2]); }",
        "fn main() { print([1][-1]); }",
    ] {
        assert_eq!(lamesh::run(s).unwrap_err().code, "E0505");
    }
}
#[test]
fn invalid_ir_array_access_is_rejected() {
    let p = Program {
        functions: vec![],
        locals: 1,
        instructions: vec![Instruction::Index {
            dst: 0,
            array: Operand::Integer(1),
            index: Operand::Integer(0),
            span: Span { start: 0, end: 0 },
        }],
    };
    assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0400");
}
#[test]
fn composite_equality_uses_float_value_semantics() {
    assert_eq!(
        lamesh::run("fn main() { print([-0.0] == [0.0]); print((1, -0.0) == (1, 0.0)); }").unwrap(),
        "true\ntrue\n"
    );
}
