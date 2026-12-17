# Workspace architecture

The root `lamesh` package supplies the CLI and a compatibility facade. Its `compile` function calls the pipeline in order:

```text
source <- lexer <- parser <- ir <- interpreter
```

Each arrow points toward a dependency. Parser and IR also directly depend on source types, and the root facade depends on all five crates. `lamesh-interpreter` depends on `lamesh-ir`, `lamesh-parser` (operator definitions), and `lamesh-source`. There are no cyclic dependencies.

- `lamesh-source`: UTF-8 source storage, spans and diagnostics.
- `lamesh-lexer`: converts text to tokens or a diagnostic.
- `lamesh-parser`: parses tokens to the currently small AST.
- `lamesh-ir`: resolves names, lowers the AST and validates control-flow LIR, including loops, using a worklist analysis for definite initialization and types. Named type schemas are stored in the LIR type table; recursive references use nominal names rather than infinitely expanded schemas.
- `lamesh-interpreter`: validates and executes LIR.

This is an incremental split: diagnostics and AST remain in their current crates, and the planned resolver, type checker, ownership, lifetime, runtime and standard library crates do not yet exist. A dependency boundary does not by itself add language guarantees.
