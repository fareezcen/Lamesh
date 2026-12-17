# Changelog

## 0.2.0 (experimental)

- Initial string-only language pipeline and LIR interpreter.
- Added source registration and loading, Unicode-aware positions, and nested block comments.
- Split source, lexer, parser, LIR and interpreter into workspace crates.
- Added I64 and Bool, typed binary expressions, checked arithmetic and LIR type validation.
- Added if/else statements and control-flow-aware LIR validation.
- Added mutable bindings, assignment, while loops and validation of cyclic control flow.
- Added typed functions, calls, return statements, recursion, and isolated interpreter frames.
- Added unary, ordering, equality, remainder and short-circuit logical operators, plus `lamesh explain`.
- Added finite F64 and F32 literals and arithmetic, source lines, secondary labels and help in selected diagnostics.
- Added signed and unsigned integer types from 8 to 128 bits, explicit suffixes and checked arithmetic.
- Added Char literals, scientific notation, numeric separators and bases, bitwise and shift operators, and operand labels for type mismatches.
- Added nested arrays and tuples, typed construction, indexing, and tuple field access.
- Added typed empty arrays, composite printing, structs and unit enum variants.
- Added tuple-like enum payloads, exhaustive enum match statements, mutable struct fields and empty struct literals.
- Added recursive named value types with validated LIR schemas and a bounded nesting depth.
