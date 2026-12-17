use lamesh::{
    lexer::{lex, Kind},
    source::{SourceManager, Span},
};

#[test]
fn multiple_sources_and_utf8_offsets() {
    let mut sources = SourceManager::new();
    let first = sources.add("first", "é\n猫x\n");
    let second = sources.add("<repl>", "hello");
    assert_ne!(first, second);
    let file = sources.get(first).unwrap();
    assert_eq!(file.name(), "first");
    assert_eq!(file.position(0), Some((1, 1)));
    assert_eq!(file.position(2), Some((1, 2)));
    assert_eq!(file.position(3), Some((2, 1)));
    assert_eq!(file.position(6), Some((2, 2)));
    assert_eq!(file.position(8), Some((3, 1)));
    assert_eq!(file.position(1), None);
    assert_eq!(file.position(9), None);
    assert_eq!(file.slice(Span { start: 3, end: 6 }), Some("猫"));
    assert_eq!(file.slice(Span { start: 4, end: 6 }), None);
    assert_eq!(sources.get(second).unwrap().text(), "hello");
}

#[test]
fn loads_files_and_reports_missing_paths() {
    let mut sources = SourceManager::new();
    let id = sources
        .load(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/hello.lmsh"))
        .unwrap();
    assert!(sources.get(id).unwrap().text().contains("LAMESH"));
    assert_eq!(
        sources
            .load(concat!(env!("CARGO_MANIFEST_DIR"), "/does-not-exist.lmsh"))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::NotFound
    );
}

#[test]
fn nested_block_comments_are_skipped_with_correct_spans() {
    let source = "/* α /* nested */ β */ fn";
    let tokens = lex(source).unwrap();
    assert_eq!(tokens[0].kind, Kind::Fn);
    assert_eq!(&source[tokens[0].span.start..tokens[0].span.end], "fn");
}

#[test]
fn unterminated_nested_comment_reports_code_and_span() {
    let source = "fn /* outer /* inner */";
    let error = lex(source).unwrap_err();
    assert_eq!(error.code, "E0004");
    assert_eq!(
        &source[error.span.start..error.span.end],
        "/* outer /* inner */"
    );
}
