# Roadmap

This is an experimental initial slice, not a complete implementation of the master engineering prompt.

1. Expand source management, lexer, parser and structured diagnostics; split the workspace into crates with clear boundaries.
2. Introduce general name resolution, static typing, control-flow LIR and validation.
3. Design and implement control-flow-sensitive ownership and region-based lifetime analysis before claiming memory guarantees.
4. Add runtime value categories, deterministic destruction, modules and a capability-conscious standard library.
5. Develop REPL, formatter and other tools; stabilize only after specification, testing and security review.

Each milestone must document what it actually implements and include positive and negative tests.
