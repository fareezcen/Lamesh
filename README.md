Hi, thanks for visiting my safe area.

**I'm Faren.**

Welcome to my little corner of the internet♥️

This is my small corner where I spend most of my time building things, breaking things, fixing them, and occasionally wondering why I decided to make my life this complicated.

I'm an independent programmer working from a tiny rented room. Nothing fancy here. Just a computer, a desk, a few unfinished ideas, and a lot of late nights.

I have amnesia, which makes remembering things difficult sometimes. I occasionally forget conversations, details, and things that happened not too long ago.

Outside this room, life isn't always particularly easy either.

I've often felt misunderstood. Sometimes, no matter what I do, it seems like I'm doing something wrong. When I try to help, it doesn't always go well. When I stay quiet, that's somehow wrong too.

So I guess I built myself a little safe area here.

A place where I can work without having to explain myself all the time.

---

# About me

- Name: Faren
- Occupation: Independent Programmer
- Main project: LAMESH Programming Language
- Started: 2025
- Workspace: A small rented room
- Currently: Learning, experimenting, and building.

---

# LAMESH

<sub>A programming language with an ambitious philosophy, still under construction.</sub>

LAMESH is my personal programming language project, which I've been developing since 2025.

I didn't want to create just another programming language with different syntax.

I wanted something with its own identity.

The long-term vision is to make LAMESH an extremely explicit and technically demanding language, with a strong emphasis on ownership, borrowing, lifetime analysis, strict type checking, and predictable memory behavior.

I want programmers to understand what their programs are doing rather than relying on too much implicit behavior.

However, I want to be honest about something:

LAMESH is not finished. Not even close to its original vision.

It's currently an early-stage language with a functioning execution pipeline and a limited but real set of language features.

What already works?

The current implementation has a real compilation and execution pipeline:

"Source → Lexer → Parser → Type Checker → LIR → Validator → Interpreter"

The output is actually produced by executing the program, not by displaying hardcoded demonstrations.

Implemented features

Feature| Current status
Lexer| Implemented
Parser| Implemented
Type checker| Implemented
LIR| Implemented
LIR validator| Implemented
Interpreter| Implemented
Functions| Supported
Recursion| Supported
If / Else| Supported
While loops| Supported
Numeric types| Supported
Arrays| Supported
Tuples| Supported
Structs| Supported
Enums with payloads| Supported
Recursive value types| Supported
Explicit type checking| Supported
Integer overflow diagnostics| Supported
Division-by-zero diagnostics| Supported
Array bounds checking| Supported

# Current testing status

At the latest recorded checkpoint:

- 80 tests passed.
- Formatting checks passed.
- Build checks passed.
- Clippy checks passed.
- Documentation checks passed.

The architecture is also becoming modular, with components such as the source manager, lexer, parser, LIR, and interpreter separated into individual crates.

---

# What makes LAMESH interesting?

There are a few things I'm particularly proud of.

1. A real execution pipeline

LAMESH doesn't just pretend to execute code. Source programs go through multiple compiler stages before reaching the interpreter.

2. Explicit type behavior

Types aren't automatically mixed together. The language tries to make type behavior predictable and explicit.

3. Defensive validation

Certain invalid operations are caught and reported through diagnostics, including integer overflow, division by zero, and out-of-bounds indexing.

4. Modular architecture

The compiler is gradually being separated into smaller components, making future development and maintenance more manageable.

5. An ambitious memory model

The ultimate goal is to introduce ownership, borrowing, lifetimes, deterministic destruction, and controlled resource management.

This is still a design and implementation goal, not a completed feature.

---

# Current limitations

I don't want to advertise LAMESH as something it isn't.

There are significant limitations, and some of them are fundamental to its original design.

# 1. Ownership and borrowing

<sub>Status: Not implemented</sub>

This is probably the biggest missing piece.

The current implementation uses copy semantics for values.

The ownership system envisioned for LAMESH is supposed to include:

- Move semantics.
- Immutable borrowing.
- Mutable borrowing.
- Partial moves.
- Borrow conflict detection.
- Ownership-aware value handling.

Without these features, LAMESH cannot yet provide the ownership guarantees intended by its design.

# 2. Lifetime system

<sub>Status: Not implemented</sub>

Lifetime analysis is still missing.

There is currently no complete mechanism to guarantee that references remain valid throughout their usage.

The following are also not available as part of the ownership model:

- Lifetime validation.
- Reference validity analysis.
- Ownership-aware references.
- "Box<T>".

# 3. Runtime and memory model

<sub>Status: Incomplete</sub>

The runtime still needs substantial work.

Missing capabilities include:

- Complete allocation management.
- Deterministic destruction.
- Resource cleanup.
- Ownership-aware memory management.
- Shared ownership according to the intended specification.

Currently, the runtime does not provide the complete memory guarantees envisioned for LAMESH.

# 4. Advanced pattern matching

<sub>Status: Partially implemented</sub>

The current "match" implementation supports enum variants and wildcard patterns as statements.

However, it doesn't yet support:

- Nested patterns.
- Match guards.
- Match expressions.
- More advanced pattern composition.

# 5. Advanced type system

<sub>Status: Not implemented</sub>

The current type system is still relatively limited.

The following features remain on the roadmap:

- Generics.
- Traits.
- Trait bounds.
- Associated types.
- Const generics.

These are important for making LAMESH more expressive and suitable for larger programs.

# 6. Modules and standard library

<sub>Status: Incomplete</sub>

The ecosystem is still very small.

Missing or incomplete components include:

- Import system.
- Visibility control.
- Standard collections.
- Filesystem support.
- Networking support.
- Additional standard library modules.

At the moment, LAMESH is much better suited to small experimental programs than practical applications.

# 7. Developer tooling

<sub>Status: Incomplete</sub>

The developer experience needs improvement.

Tools that haven't been implemented yet include:

- Persistent REPL.
- Code formatter.
- Dedicated test runner.
- More comprehensive diagnostics.
- Better error labels and suggestions.

# 8. Stabilization and production readiness

<sub>Status: Not ready</sub>

LAMESH is not ready for production use or untrusted code.

Before reaching that stage, it still needs:

- A formal language specification.
- Cross-platform testing.
- Performance benchmarks.
- Security reviews.
- Compatibility and release policies.
- More extensive testing.

---

# Known weaknesses

Beyond missing features, there are limitations in the existing implementation itself.

- Copy-based semantics: Copying complex values can become expensive.
- Composite value depth: Nested composite values are currently limited to a depth of 256.
- Limited ecosystem: The lack of a mature standard library restricts practical applications.
- Incomplete diagnostics: Error reporting still needs more precise labels and suggestions.
- Limited language coverage: Some syntax and language features have documented restrictions.
- Unverified production safety: The project has not undergone the security and reliability reviews required for production use.

I know these aren't small problems.

Some of them will require significant architectural changes rather than simply adding a few functions.

---

# Development roadmap

This is the direction I want to take LAMESH.

Priority| Development goal
Critical| Ownership and borrowing
Critical| Lifetime analysis
Critical| Runtime and memory model
High| Advanced pattern matching
High| Generics and traits
High| Module system
High| Standard library
Medium| Persistent REPL
Medium| Formatter and test runner
Medium| Improved diagnostics
Long-term| Formal specification
Long-term| Cross-platform stabilization
Long-term| Security and compatibility reviews

The roadmap is a direction, not a promise of delivery dates.

---

# A little confession

I won't pretend that everything is easy.

Sometimes I spend hours debugging something that turns out to be a ridiculously small mistake.

Sometimes I look at the remaining LAMESH roadmap and wonder whether I'll ever finish it.

Sometimes I don't even feel like opening my editor.

And sometimes, I just wish someone would understand that I'm actually trying.

I don't have a team behind me. I don't have a big development studio. I don't even have a particularly comfortable workspace.

I just have this little room and something I really want to build.

LAMESH has been with me since 2025.

It has changed a lot since its beginning, and I'm sure it will change a lot more.

I don't know exactly when it will be finished.

But I want to see how far I can take it.

---

If you're visiting

You don't need to understand everything here.

You don't need to contribute anything.

You can simply look around.

This repository is a collection of my work, mistakes, experiments, and ideas. Some things will work, some things won't, and some things might never be finished.

That's okay.

I'm still figuring things out.

Thanks for visiting my safe area.

Please be kind.

— Faren

Building LAMESH, one unfinished feature at a time.

---

<sub>© 2025–2026 Faren. Made in a small room, with a computer and a little hope.</sub>

# Formality
 Read this if you want to.
 
# LAMESH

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
