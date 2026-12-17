use lamesh::ir::{Instruction, Operand, Program};

#[test]
fn executes_only_selected_nested_branch() {
    let src = r#"fn main() {
        let n: I64 = 4;
        if n < 5 {
            let inner: String = "selected";
            if false { print(1 / 0); } else { print(inner); }
        } else { print(1 / 0); }
        if false { print("wrong"); }
        print(n);
    }"#;
    assert_eq!(lamesh::run(src).unwrap(), "selected\n4\n");
}
#[test]
fn else_is_executed_and_scopes_are_isolated() {
    assert_eq!(
        lamesh::run(
            "fn main() { if false { let x: I64 = 1; } else { let x: I64 = 2; print(x); } }"
        )
        .unwrap(),
        "2\n"
    );
    assert_eq!(
        lamesh::compile("fn main() { if true { let x: I64 = 1; } print(x); }")
            .unwrap_err()
            .code,
        "E0200"
    );
}
#[test]
fn invalid_condition_is_rejected() {
    assert_eq!(
        lamesh::compile("fn main() { if 1 { print(1); } }")
            .unwrap_err()
            .code,
        "E0203"
    );
}
#[test]
fn rejects_uninitialized_local_on_one_branch() {
    let program = Program {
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
        ],
    };
    assert_eq!(
        lamesh::interpreter::execute(&program).unwrap_err().code,
        "E0400"
    );
}
#[test]
fn rejects_bad_targets_and_non_boolean_branches() {
    for program in [
        Program {
            types: vec![],
            functions: vec![],
            locals: 0,
            instructions: vec![Instruction::Jump(2)],
        },
        Program {
            types: vec![],
            functions: vec![],
            locals: 0,
            instructions: vec![Instruction::BranchFalse {
                condition: Operand::Integer(1),
                target: 1,
            }],
        },
    ] {
        assert_eq!(lamesh::ir::validate(&program).unwrap_err().code, "E0400");
    }
}
