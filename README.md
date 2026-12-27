<p align="center"><img src="docs/assets/banner.png" alt="rucco: An early Common Lisp reader and compiler in Rust with a REPL" width="880"></p>
<p align="center"><strong>An early Common Lisp reader and compiler in Rust with a REPL</strong></p>
<p align="center"><a href="https://crates.io/crates/rucco"><img src="https://img.shields.io/crates/v/rucco" alt="crates.io"></a> <a href="LICENSE"><img src="https://img.shields.io/github/license/conao3/rust-rucco" alt="License"></a> <a href="https://github.com/conao3/rust-rucco/stargazers"><img src="https://img.shields.io/github/stars/conao3/rust-rucco?style=flat" alt="GitHub stars"></a></p>
<p align="center"><a href="#quick-start">Quick start</a> | <a href="#language-subset">Language subset</a> | <a href="#license">License</a></p>
<h1>rucco</h1>

Studying how Lisp S-expressions lower into virtual machine bytecode is easiest when you can inspect the emitted instructions interactively. `rucco` is an experimental Common Lisp reader and SECD bytecode compiler written in Rust, backed by an arena allocator and a multiline `rustyline` REPL.

## Quick start

Install from crates.io (`v0.1.0`) and launch the interactive REPL:

```bash
cargo install rucco
rucco
```

Type any supported expression to see its compiled SECD instruction list:

```lisp
> (if t '(a . b) nil)
((ldc t) (sel ((ldc (a . b)) (join)) ((ldc nil) (join))) (stop))

> '(1 2 3)
((ldc (1 2 3)) (stop))

> (if nil 42)
((ldc nil) (sel ((ldc 42) (join)) ((ldc nil) (join))) (stop))
```

Each entered expression is parsed into arena-allocated objects, compiled to SECD bytecode, and printed immediately for inspection.

## Language subset

`rucco` currently implements a small core subset covering the reader and SECD code generator:

| Category | Supported forms |
| --- | --- |
| Numbers | Integers and decimal floating-point literals |
| Atoms | Symbols, `nil`, and `t` |
| Compound data | Proper lists and dotted pairs `(a . b)` |
| Comments | `;` line comments |
| Special forms | `quote` (and `'` reader shorthand), 2-argument and 3-argument `if` |
| REPL | Multiline editing and history via `rustyline` |

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
Copyright (c) conao3.
