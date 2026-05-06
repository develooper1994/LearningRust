# LearningRust

A well-organised Cargo **workspace** for practising the Rust programming language.
Each crate focuses on a distinct set of language concepts and contains runnable
examples together with unit tests.

---

## Workspace layout

```
LearningRust/
├── Cargo.toml                  ← workspace root
├── basics/                     ← variables, types, control flow, functions
├── ownership/                  ← ownership, borrowing, slices, lifetimes
├── structs_enums/              ← structs, enums, pattern matching
├── traits_generics/            ← traits, generics, trait objects
├── error_handling/             ← Result, Option, ?, custom errors
├── collections/                ← Vec, HashMap, HashSet, String
└── closures_iterators/         ← closures, iterators, custom Iterator
```

---

## Crate summaries

| Crate | Key concepts covered |
|---|---|
| `basics` | Immutable/mutable variables, shadowing, constants, scalar & compound types, if/else, loops, for/range, match, functions, recursion |
| `ownership` | Move semantics, clone, shared `&T` and mutable `&mut T` borrows, string slices, array slices, lifetime annotations |
| `structs_enums` | Named/tuple/unit structs, `impl` blocks, struct update syntax, enums with data, `Option<T>`, `if let`, `while let` |
| `traits_generics` | Trait definitions, default methods, `impl Trait` / trait-bound syntax, `dyn Trait` objects, generic functions/structs, `Display` |
| `error_handling` | `Result<T,E>`, `Option<T>` combinators, `?` operator, `From` conversion, custom error types with `std::error::Error` |
| `collections` | `Vec<T>` (iteration, sorting, dedup), `HashMap<K,V>` (entry API, word count), `HashSet<T>` (set ops), `String` (UTF-8 methods) |
| `closures_iterators` | Closure syntax, capturing, `Fn`/`FnMut`/`FnOnce`, higher-order functions, memoisation, iterator adapters, `fold`, custom `Iterator` |

---

## Quick start

### Prerequisites

Install Rust via [rustup](https://rustup.rs/):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Build everything

```sh
cargo build --workspace
```

### Run a specific crate

```sh
cargo run -p basics
cargo run -p ownership
cargo run -p structs_enums
cargo run -p traits_generics
cargo run -p error_handling
cargo run -p collections
cargo run -p closures_iterators
```

### Run all tests

```sh
cargo test --workspace
```

### Run tests for one crate

```sh
cargo test -p basics
```

---

## Learning path

Follow the crates in order for a smooth introduction:

1. **basics** – get comfortable with syntax and types  
2. **ownership** – master Rust's most distinctive feature  
3. **structs_enums** – model data with structs and enums  
4. **traits_generics** – write reusable, polymorphic code  
5. **error_handling** – handle failures the Rust way  
6. **collections** – work with standard data structures  
7. **closures_iterators** – embrace functional-style Rust  
