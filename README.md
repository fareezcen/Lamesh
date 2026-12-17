# LAMESH

**The Unforgiving Language — Rejected, Not Erased.**

LAMESH is an experimental independent language implemented in Rust. This repository contains an early milestone, not the full language described in the roadmap. The implementation lexes and parses source, resolves and checks its small implemented subset, lowers it to LIR, validates that LIR, and interprets it.

```lamesh
fn main() {
    let name: String = "LAMESH";
    print(name);
}
```

With stable Rust installed:

```sh
cargo run -- run examples/hello.lmsh
cargo run -- check examples/hello.lmsh
cargo run -- ir examples/hello.lmsh
cargo run -- explain E0501
cargo test --workspace
```

The program prints `LAMESH`. The subset supports one `main` function, typed user-defined functions, explicitly typed `String`, `Char`, signed and unsigned 8–128 bit integers, `F32`, `F64`, and `Bool` bindings, string literals (with `\n`, `\t`, `\\` and `\"` escapes), binding references, arrays, tuples, structs, recursive payload enums and exhaustive match statements, integer arithmetic, bitwise and shift operators, comparisons, unary and short-circuit logical operators, `if`/`else` and `while` statements, mutable bindings and assignment, `print`, line comments, and nested block comments. Names use Unicode alphabetic/alphanumeric characters or underscore. The source manager supports multiple files and in-memory sources. Spans are UTF-8 byte offsets; diagnostic columns count Unicode scalar values.

The expression and type systems cover only the documented subset. There is no ownership or lifetime analysis, module system, REPL, formatter, or complete runtime yet. String values currently have copy semantics; no LAMESH ownership guarantees are claimed. The workspace separates source management, lexing, parsing, LIR and interpretation into crates. Several planned components, including a separate AST, resolver, type checker and ownership analysis, have not yet been split out or implemented. See [architecture](docs/ARCHITECTURE.md). See [the roadmap](docs/ROADMAP.md) and [language subset](docs/LANGUAGE_SPEC.md).

Licensed under the MIT license.
