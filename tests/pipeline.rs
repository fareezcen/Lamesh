use lamesh::{
    ir::{Instruction, Operand, Program},
    lexer, run,
};
#[test]
fn example_executes() {
    assert_eq!(
        run(include_str!("../examples/hello.lmsh")).unwrap(),
        "LAMESH\n"
    );
}
#[test]
fn output_depends_on_source() {
    assert_eq!(
        run("fn main() { let a: String = \"other\"; print(a); }").unwrap(),
        "other\n"
    );
}
#[test]
fn undefined_name_is_rejected() {
    assert_eq!(run("fn main() { print(x); }").unwrap_err().code, "E0200");
}
#[test]
fn bad_syntax_is_rejected() {
    assert_eq!(run("fn main() { print(\"x\") }").unwrap_err().code, "E0100");
}
#[test]
fn invalid_lir_is_rejected() {
    let p = Program {
        types: vec![],
        functions: vec![],
        locals: 1,
        instructions: vec![Instruction::Print(Operand::Local(0))],
    };
    assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0400");
}
#[test]
fn unicode_positions() {
    let e = lexer::lex("é @").unwrap_err();
    assert_eq!(e.position("é @"), (1, 3));
    assert_eq!(e.code, "E0003");
}
#[test]
fn duplicate_binding_is_rejected() {
    assert_eq!(
        run("fn main() { let a: String = \"x\"; let a: String = \"y\"; }")
            .unwrap_err()
            .code,
        "E0202"
    );
}
