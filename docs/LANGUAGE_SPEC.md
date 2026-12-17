# Implemented language subset

A program is `fn main() { statement* }`. Statements are `let IDENT: TYPE = expression;` and `print(expression);`, with `TYPE` being `String`, `I64`, or `Bool`. Bindings require matching types, cannot be declared twice, and can only refer to earlier bindings. `print` appends a newline. Only a single main function is accepted, with no trailing tokens.

Expressions support string, non-negative decimal `I64`, `true` and `false` literals, names, parentheses, binary `+`, `-`, `*`, `/`, `<` and `==`. Multiplication and division bind more tightly than addition and subtraction, which bind more tightly than comparison; operators at each level associate left. Arithmetic and `<` require `I64`; equality requires matching types. Arithmetic is checked: overflow is `E0500`, division by zero is `E0501`, and out-of-range integer literals are `E0005`. Integer division truncates toward zero. Unary operators and negative literals are not yet implemented; negative values can be computed by subtraction. Values currently copy; no move, borrow, or lifetime rules exist yet. Errors abort execution.


Whitespace, `//` line comments, and nested `/* ... */` block comments are ignored between tokens. An unterminated block comment is rejected with `E0004`. Source offsets are UTF-8 byte offsets; lines and columns are one-based, with columns counting Unicode scalar values. A newline starts a new line; tabs count as one scalar column. Source management can register multiple in-memory sources or load UTF-8 files, though language-level imports and multi-file compilation are not implemented.

Statements also include `if expression { statements }` with an optional `else { statements }`. The condition must be `Bool`. Each branch has its own scope: names declared inside it are not visible outside, and existing bindings cannot be redeclared in a nested branch. Only the selected branch executes. Loops, assignment, and `else if` are not implemented.
