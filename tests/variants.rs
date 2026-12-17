use lamesh::{
    ir::{Instruction, Operand, Program},
    parser::Type,
};
#[test]
fn payloads_and_exhaustive_match_execute() {
    let s = r#"enum Message { Pair(I64, Bool), None }
    fn describe(m: Message) -> I64 { match m { Message::Pair(x, yes) => { if yes { return x; } else { return 0; } }, Message::None => { return -1; } } }
    fn main() { let m: Message = Message::Pair(42, true); print(m); print(describe(m)); print(describe(Message::None)); }"#;
    assert_eq!(lamesh::run(s).unwrap(), "Message::Pair(42, true)\n42\n-1\n");
}
#[test]
fn match_rejects_bad_arms_and_payloads() {
    for (s, code) in [
        ("enum E { A, B } fn main() { let e: E = E::A; match e { E::A => {} } }", "E0207"),
        ("enum E { A, B } fn main() { let e: E = E::A; match e { E::A => {}, E::A => {}, _ => {} } }", "E0207"),
        ("enum E { A(I64) } fn main() { let e: E = E::A(true); }", "E0203"),
        ("enum E { A(I64) } fn main() { let e: E = E::A(); }", "E0205"),
        ("enum E { A(I64) } fn main() { let e: E = E::A(1); match e { E::A => {} } }", "E0205"),
    ] { assert_eq!(lamesh::compile(s).unwrap_err().code, code, "{s}"); }
}
#[test]
fn mutable_fields_and_empty_struct_literals() {
    let src = "struct Empty {} struct Inner { x: I64 } struct Outer { inner: Inner } fn main() { let e: Empty = Empty {}; let mut p: Outer = Outer { inner: Inner { x: 1 } }; let copied: Outer = p; p.inner.x = 4; print(e); print(p.inner.x); print(copied.inner.x); if true {} }";
    assert_eq!(lamesh::run(src).unwrap(), "Empty {  }\n4\n1\n");
    assert_eq!(
        lamesh::compile("struct P { x: I64 } fn main() { let p: P = P { x: 1 }; p.x = 2; }")
            .unwrap_err()
            .code,
        "E0204"
    );
}
#[test]
fn forged_wrong_variant_extraction_is_diagnostic() {
    let ty = Type::Enum(
        "E".into(),
        vec![("A".into(), vec![Type::I64]), ("B".into(), vec![])],
    );
    let p = Program {
        types: vec![ty.clone()],
        locals: 2,
        functions: vec![],
        instructions: vec![
            Instruction::Variant {
                dst: 0,
                ty,
                variant: 1,
                values: vec![],
            },
            Instruction::VariantField {
                dst: 1,
                value: Operand::Local(0),
                variant: 0,
                field: 0,
            },
        ],
    };
    assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0507");
}
#[test]
fn empty_struct_inside_condition_call_and_match_wildcard() {
    let s = "struct E {} fn ok(x: E) -> Bool { return true; } enum N { A, B(I64) } fn main() { if ok(E {}) { print(1); } let n: N = N::B(7); match n { N::A => { print(0); }, _ => { print(2); } } }";
    assert_eq!(lamesh::run(s).unwrap(), "1\n2\n");
}
