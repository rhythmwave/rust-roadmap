# Go vs Rust Comparison

> Go `1.26.2` | Rust `1.96.0`

## Feature Comparison

| Feature | Go `1.26.2` | Rust `1.96.0` |
|---|---|---|
| **Type System** | Static, structural | Static, structural + affine |
| **Memory** | GC (automatic) | Ownership + borrowing (no GC) |
| **Null** | `nil` (runtime panic) | `Option<T>` (compile-time checked) |
| **Error Handling** | `(val, err)` return tuple | `Result<T, E>` + `?` operator |
| **Concurrency** | goroutines + channels | `async/await` + `tokio` + channels |
| **Generics** | `func F[T any]()` (Go 1.18+) | `fn f<T: Trait>()` |
| **Interfaces** | Implicit (duck typing) | Explicit (`impl Trait for Type`) |
| **Default Methods** | ❌ No | ✅ Yes |
| **Enums** | `const` + `iota` (basic) | Algebraic data types (can hold data) |
| **Pattern Matching** | `switch` (basic) | `match` (exhaustive, destructuring) |
| **Structs** | `type S struct{}` | `struct S {}` |
| **Methods** | `func (s *S) M()` | `impl S { fn m(&self) }` |
| **Mutability** | Default mutable | Default immutable (`let mut`) |
| **Variables** | `x := val` (infer) | `let x = val` (infer, immutable) |
| **Pointers** | `*T`, `&T` (unsafe allowed) | `*T`, `&T` (safe references enforced) |
| **Strings** | `string` (immutable bytes) | `String` (owned, heap) + `&str` (borrowed) |
| **Slices** | `[]T` | `Vec<T>` (owned) + `&[T]` (borrowed) |
| **Maps** | `map[K]V` | `HashMap<K,V>` |
| **Iteration** | `for range` | `for x in iter` + iterator chains |
| **Closures** | `func() { ... }` | `\|\| { ... }` (Fn, FnMut, FnOnce) |
| **Macros** | ❌ No (go generate) | ✅ `macro_rules!` + proc macros |
| **Package System** | `go mod` | `cargo` + crates.io |
| **Build** | `go build` (fast) | `cargo build` (slower, optimized) |
| **Testing** | `go test` | `cargo test` + `#[test]` |
| **Benchmarks** | `go test -bench` | `cargo bench` |
| **Documentation** | `godoc` | `cargo doc` + `///` comments |
| **Compile Speed** | ⚡ Very fast | 🐢 Slower (borrow checker) |
| **Runtime Size** | ~2MB (includes GC) | ~0.5MB (no runtime) |
| **Zero-Cost Abstractions** | ❌ (interface overhead) | ✅ (monomorphization) |
| **Unsafe** | `unsafe` (escape hatch) | `unsafe` (explicit, contained) |
| **Lifetimes** | GC handles it | `'a` annotations (elision rules help) |
| **RAII** | ❌ (defer) | ✅ (Drop trait, automatic) |
| **Operator Overloading** | ❌ No | ✅ via traits (`Add`, `Mul`, etc.) |
| **Trait Objects** | `interface{}` | `dyn Trait` (vtable) |
| **Stack Allocation** | Escape analysis | Default (heap via `Box<T>`) |
| **Send/Sync** | Race detector (runtime) | `Send`/`Sync` traits (compile-time) |

## Version Notes

| Feature | Go Version Introduced | Rust Version Introduced |
|---|---|---|
| Generics | Go 1.18 (Mar 2022) | Rust 1.0 (May 2015) |
| `range` over integers | Go 1.22 (Feb 2024) | N/A (use `0..n`) |
| `slices` package | Go 1.21 (Aug 2023) | N/A (built-in iterators) |
| `maps` package | Go 1.21 (Aug 2023) | N/A (built-in) |
| `iter` package | Go 1.23 (Aug 2024) | N/A (built-in `Iterator` trait) |
| `async/await` | ❌ (goroutines instead) | Rust 1.39 (Nov 2019) |
| `?` operator | ❌ (`if err != nil`) | Rust 1.13 (Nov 2016) |
| NLL borrow checker | N/A | Rust 1.31 (Dec 2018) |
| Edition 2021 | N/A | Rust 1.56 (Oct 2021) |
| Edition 2024 | N/A | Rust 1.85 (Feb 2025) |

## Mental Model Shifts

| Go Thinking | Rust Thinking |
|---|---|
| "GC will clean it up" | "Who owns this? When does it drop?" |
| "Check `err != nil`" | "Use `?` to propagate, `match` to handle" |
| "nil is fine" | "`Option<T>` — compiler forces you to handle `None`" |
| "Interfaces are implicit" | "Traits are explicit — `impl Trait for Type`" |
| "Mutable by default" | "Immutable by default — `let mut` to change" |
| "goroutines are cheap" | "async tasks are cheap (tokio)" |
| "panic on race" | "Won't compile if data race possible" |
