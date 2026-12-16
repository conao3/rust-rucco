<p align="center"><img src="docs/assets/banner.png" alt="rucco: An early Common Lisp reader and compiler in Rust with a REPL" width="880"></p>

<p align="center"><strong>An early Common Lisp reader and compiler in Rust with a REPL</strong></p>

<p align="center"><a href="LICENSE"><img src="https://img.shields.io/github/license/conao3/rust-rucco" alt="License"></a> <a href="https://github.com/conao3/rust-rucco/stargazers"><img src="https://img.shields.io/github/stars/conao3/rust-rucco?style=flat" alt="GitHub stars"></a></p>

<p align="center"><a href="#installation">Installation</a> | <a href="#usage">Usage</a> | <a href="#license">License</a></p>

<h1>rucco</h1>

A Common Lisp implementation written in Rust.

## Overview

rucco is an experimental reader and compiler for a small subset of Common Lisp. Its REPL prints SECD-style instructions; it does not execute them.

## Features

- Interactive REPL with command history and multiline input
- Arena-based memory management for efficient allocation
- S-expression reader with support for integers, decimal floats, symbols, lists, dotted pairs, and semicolon line comments
- Compiler support for numbers, `nil`, `t`, `quote` (including `'` shorthand), and two- or three-argument `if`

## Installation

### From Source

```sh
git clone https://github.com/conao3/rust-rucco.git
cd rust-rucco
cargo build --release
```

The compiled binary will be available at `target/release/rucco`.

## Usage

Start the REPL:

```sh
cargo run
```

Or run the compiled binary:

```sh
./target/release/rucco
```

Enter one form at the `rucco>` prompt. An unfinished form continues on
the next line at the `....>` prompt. Blank and comment-only submissions do
not exit the REPL. Ctrl+C clears a pending form; Ctrl+C or Ctrl+D at the
main prompt exits.

```text
rucco> (if t
....>   '(a . b) ; then branch
....>   nil)
((ldc t) (sel ((ldc (a . b)) (join)) ((ldc nil) (join))) (stop))
```

You can also pipe input to the REPL. Piped input does not print prompts or
access interactive history.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Project Structure

```
src/
  main.rs       # REPL entry point
  lib.rs        # Library exports
  core.rs       # Read-compile-print implementation
  reader.rs     # S-expression parser
  compiler.rs   # Expression compiler
  types/        # Type definitions
    rucco_exp.rs    # Expression types (atoms, cons cells)
    rucco_atom.rs   # Atomic types
    rucco_arena.rs  # Arena allocator
    rucco_err.rs    # Error types
```

## Requirements

- A recent stable Rust toolchain (tested with Rust 1.100.1).

## License

Apache-2.0

## Author

conao3
