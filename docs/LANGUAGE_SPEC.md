# Implemented language subset

A program is `fn main() { statement* }`. Statements are `let IDENT: String = expression;` and `print(expression);`. Expressions are string literals and previously declared names. Names cannot be declared twice in the same function. `print` appends a newline. Only a single main function is accepted, with no trailing tokens. A string binding copies its initializer's value; no move, borrow, or lifetime rules exist yet. Errors abort compilation and prevent execution.
