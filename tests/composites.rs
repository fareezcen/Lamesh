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
        types: vec![],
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
#[test]
fn empty_arrays_in_expected_context_and_printing() {
    let s = r#"fn empty() -> [I64; 0] { return []; } fn show(x: [I64; 0]) -> [I64; 0] { return x; }
    fn main() { let a: [I64; 0] = []; let b: ([I64; 0], Bool) = ([], true); print(a); print(show(empty())); print(b); print(["x", "y"]); print((1,)); }"#;
    assert_eq!(
        lamesh::run(s).unwrap(),
        "[]\n[]\n([], true)\n[\"x\", \"y\"]\n(1,)\n"
    );
    assert_eq!(
        lamesh::compile("fn main() { print([]); }")
            .unwrap_err()
            .code,
        "E0203"
    );
}
#[test]
fn struct_and_enum_values_can_be_constructed_passed_and_printed() {
    let s = r#"struct Point { x: I64, y: I64 } enum Color { Red, Blue }
      fn take(p: Point) -> I64 { return p.x + p.y; }
      fn main() { let p: Point = Point { y: 3, x: 2 }; let c: Color = Color::Blue;
        print(p); print(p.x); print(take(p)); print(c); print(c == Color::Red); }"#;
    assert_eq!(
        lamesh::run(s).unwrap(),
        "Point { x: 2, y: 3 }\n2\n5\nColor::Blue\nfalse\n"
    );
}
#[test]
fn structs_and_enums_reject_invalid_declarations_and_uses() {
    for (s, code) in [
        ("struct P { x: I64, x: Bool } fn main() {}", "E0202"),
        ("enum C { A, A } fn main() {}", "E0202"),
        (
            "struct P { x: I64, y: Bool } fn main() { let p: P = P { x: 1, z: true }; }",
            "E0203",
        ),
        (
            "struct P { x: I64 } fn main() { let p: P = P { x: true }; }",
            "E0203",
        ),
        ("enum C { A } fn main() { print(C::B); }", "E0200"),
        (
            "struct P { x: I64 } fn main() { let p: P = P { x: 1 }; print(p.y); }",
            "E0200",
        ),
        ("struct P { x: Missing } fn main() {}", "E0201"),
    ] {
        assert_eq!(lamesh::compile(s).unwrap_err().code, code, "{s}");
    }
}
#[test]
fn invalid_record_and_enum_ir_are_rejected() {
    use lamesh::parser::Type;
    let types = [
        Instruction::Record {
            dst: 0,
            ty: Type::Struct("P".into(), vec![("x".into(), Type::I64)]),
            values: vec![Operand::Bool(true)],
        },
        Instruction::Variant {
            dst: 0,
            ty: Type::Enum("C".into(), vec![("A".into(), vec![])]),
            variant: 1,
            values: vec![],
        },
    ];
    for instruction in types {
        let p = Program {
            types: vec![],
            functions: vec![],
            locals: 1,
            instructions: vec![instruction],
        };
        assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0400");
    }
}
#[test]
fn struct_fields_are_evaluated_in_source_order() {
    let s = r#"struct P { x: I64, y: I64 }
      fn mark(n: I64) -> I64 { print(n); return n; }
      fn main() { let p: P = P { y: mark(2), x: mark(1) }; print(p); }"#;
    assert_eq!(lamesh::run(s).unwrap(), "2\n1\nP { x: 1, y: 2 }\n");
}
#[test]
fn invalid_empty_array_element_type_is_rejected() {
    use lamesh::parser::Type;
    let p = Program {
        types: vec![],
        functions: vec![],
        locals: 1,
        instructions: vec![Instruction::Array {
            dst: 0,
            values: vec![],
            element: Type::Named("Missing".into()),
        }],
    };
    assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0400");
}
