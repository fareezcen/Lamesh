# Implemented language subset

A program is `fn main() { statement* }`. Statements are `let IDENT: String = expression;` and `print(expression);`. Expressions are string literals and previously declared names. Names cannot be declared twice in the same function. `print` appends a newline. Only a single main function is accepted, with no trailing tokens. A string binding copies its initializer's value; no move, borrow, or lifetime rules exist yet. Errors abort compilation and prevent execution.

Whitespace, `//` line comments, and nested `/* ... */` block comments are ignored between tokens. An unterminated block comment is rejected with `E0004`. Source offsets are UTF-8 byte offsets; lines and columns are one-based, with columns counting Unicode scalar values. A newline starts a new line; tabs count as one scalar column. Source management can register multiple in-memory sources or load UTF-8 files, though language-level imports and multi-file compilation are not implemented.
