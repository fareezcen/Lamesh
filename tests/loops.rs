use lamesh::ir::{Instruction, Operand, Program};

#[test]
fn while_rechecks_condition_and_updates_mutable_bindings() {
    let src = r#"fn main() {
        let mut x: I64 = 0;
        let mut sum: I64 = 0;
        while x < 5 {
            sum = sum + x;
            x = x + 1;
        }
        print(sum);
        print(x);
    }"#;
    assert_eq!(lamesh::run(src).unwrap(), "10\n5\n");
}
#[test]
fn zero_iterations_and_nested_scopes() {
    let src = r#"fn main() {
        let mut x: I64 = 0;
        while false { x = 10; }
        while x < 2 { let mut y: I64 = 0; while y < 2 { print(x + y); y = y + 1; } x = x + 1; }
    }"#;
    assert_eq!(lamesh::run(src).unwrap(), "0\n1\n1\n2\n");
    assert_eq!(
        lamesh::compile("fn main() { while false { let x: I64 = 1; } print(x); }")
            .unwrap_err()
            .code,
        "E0200"
    );
}
#[test]
fn assignment_and_condition_are_checked() {
    for (src, code) in [
        ("fn main() { let x: I64 = 0; x = 1; }", "E0204"),
        ("fn main() { let mut x: I64 = 0; x = true; }", "E0203"),
        ("fn main() { missing = 1; }", "E0200"),
        ("fn main() { while 1 { print(1); } }", "E0203"),
    ] {
        assert_eq!(lamesh::compile(src).unwrap_err().code, code);
    }
}
#[test]
fn validation_handles_back_edges_and_rejects_conditional_initialization() {
    let valid = Program {
        types: vec![],
        functions: vec![],
        locals: 0,
        instructions: vec![Instruction::Jump(0)],
    };
    assert!(lamesh::ir::validate(&valid).is_ok());
    let invalid = Program {
        types: vec![],
        functions: vec![],
        locals: 1,
        instructions: vec![
            Instruction::BranchFalse {
                condition: Operand::Bool(false),
                target: 2,
            },
            Instruction::Store(0, Operand::Integer(1)),
            Instruction::Print(Operand::Local(0)),
            Instruction::Jump(0),
        ],
    };
    assert_eq!(lamesh::ir::validate(&invalid).unwrap_err().code, "E0400");
}
