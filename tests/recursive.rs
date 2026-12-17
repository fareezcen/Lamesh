use lamesh::{
    ir::{Instruction, Operand, Program},
    parser::Type,
};
#[test]
fn recursive_enum_can_be_constructed_matched_and_processed() {
    let s = r#"enum List { Nil, Cons(I64, List) }
        fn sum(list: List) -> I64 { match list { List::Nil => { return 0; }, List::Cons(head, tail) => { return head + sum(tail); } } }
        fn main() { let xs: List = List::Cons(2, List::Cons(3, List::Nil)); print(sum(xs)); print(xs); }"#;
    assert_eq!(
        lamesh::run(s).unwrap(),
        "5\nList::Cons(2, List::Cons(3, List::Nil))\n"
    );
}
#[test]
fn mutually_recursive_types_and_nested_values() {
    let s = r#"enum A { Done, Link(B) } enum B { Back(A), Stop }
        fn main() { let x: A = A::Link(B::Back(A::Done)); print(x); }"#;
    assert_eq!(lamesh::run(s).unwrap(), "A::Link(B::Back(A::Done))\n");
}
#[test]
fn recursive_types_reject_wrong_values_and_unknown_names() {
    for s in [
        "enum List { Nil, Cons(List) } fn main() { let x: List = List::Cons(1); }",
        "struct S { x: Missing } fn main() {}",
    ] {
        assert!(matches!(
            lamesh::compile(s).unwrap_err().code,
            "E0203" | "E0201"
        ));
    }
}
#[test]
fn forged_type_tables_and_schema_mismatches_are_rejected() {
    let schema = Type::Enum("List".into(), vec![("Nil".into(), vec![])]);
    let invalid = [
        Program {
            types: vec![schema.clone(), schema.clone()],
            functions: vec![],
            locals: 0,
            instructions: vec![],
        },
        Program {
            types: vec![Type::Struct(
                "P".into(),
                vec![("x".into(), Type::Named("Missing".into()))],
            )],
            functions: vec![],
            locals: 0,
            instructions: vec![],
        },
        Program {
            types: vec![schema],
            functions: vec![],
            locals: 1,
            instructions: vec![Instruction::Variant {
                dst: 0,
                ty: Type::Enum("List".into(), vec![("Bad".into(), vec![])]),
                variant: 0,
                values: vec![],
            }],
        },
        Program {
            types: vec![],
            functions: vec![],
            locals: 1,
            instructions: vec![Instruction::Member {
                dst: 0,
                record: Operand::Integer(0),
                field: 0,
            }],
        },
    ];
    for p in invalid {
        assert_eq!(lamesh::interpreter::execute(&p).unwrap_err().code, "E0400");
    }
}
#[test]
fn recursive_value_depth_is_bounded_without_stack_failure() {
    let s = r#"enum List { Nil, Cons(List) }
        fn make(n: I64) -> List { if n == 0 { return List::Nil; } else { return List::Cons(make(n - 1)); } }
        fn main() { let x: List = make(256); }"#;
    assert_eq!(lamesh::run(s).unwrap_err().code, "E0508");
}
#[test]
fn recursive_values_work_inside_structs_arrays_and_field_updates() {
    let s = r#"enum List { Nil, Cons(I64, List) } struct Holder { list: List }
        fn main() { let mut h: Holder = Holder { list: List::Nil }; h.list = List::Cons(7, List::Nil); let a: [List; 1] = [h.list]; print(a[0]); }"#;
    assert_eq!(lamesh::run(s).unwrap(), "List::Cons(7, List::Nil)\n");
}
