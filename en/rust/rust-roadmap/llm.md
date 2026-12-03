# Rust Article Roadmap: From Ownership and Traits to Files and Tokio

> Structured map of all Rust guides on EagleBlog: core syntax, ownership and lifetimes, traits, iterators, file I/O, BufReader, SIMD, and crates.

- **URL:** https://eagle2000.space/en/rust/rust-roadmap/
- **Date:** 2026-12-03
- **Categories:** rust
- **Tags:** rust, roadmap, ownership, traits, files, iterators

---
Once the Rust posts here passed a couple dozen entries, reading them in reverse chronological order stopped making sense. I put together this map to group the English guides in a practical learning order — from core syntax and memory rules to traits, file I/O, and performance.

Most posts include runnable Rust Playground slides and a short quiz at the end.

## 1. Core Types and Control Flow

- [Conditionals and Branching in Rust](../rust-conditionals/)
- [Enums in Rust: From Syntax to Pattern Matching](../rust-enums/)
- [Pattern Matching Deep Dive: Destructuring and Guards](../rust-pattern-matching-deep-dive/)

## 2. Memory, Lifetimes, and Smart Pointers

- [Memory Management in Rust: RAII, `Box<T>`, and Deref Coercion](../rust-raii-box-deref/)
- [Lifetimes Deep Dive: Elision, HRTB, and Variance](../rust-lifetimes-deep-dive/)
- [Interior Mutability: `Cell` and `RefCell`](../rust-interior-mutability/)

## 3. Traits, Closures, and Collections

- [Traits and Static Polymorphism](../rust-traits/)
- [Trait Objects (`dyn Trait`) and Dynamic Polymorphism](../rust-dyn-traits/)
- [Advanced Traits: Associated Types and Supertraits](../rust-advanced-traits/)
- [Closures in Rust: Functions with Captured State](../rust-closures/)
- [Iterators Deep Dive: Lazy Processing Without Extra Allocations](../rust-iterators-deep-dive/)
- [Choosing `std::collections`: `BTreeMap`, `VecDeque`, `BinaryHeap`](../rust-collections-overview/)

## 4. Files, I/O, and Performance

- [File Modes, `File::options()`, and `Path` / `PathBuf` in Rust](../rust-files-tempfile-and-docs/)
- [BufReader in Rust: Speeding Up File I/O](../rust-bufreader/)
- [Fast I/O in Rust: Buffering, Tests, and Error Handling](../rust-io-bufread-and-errors/)
- [SIMD in Practice (and What GTA Has to Do with It)](../rust-simd-and-gta/)
- [Production Pitfall: `202 Accepted` and a 9-Second Client Timeout](../http-202-async-email-timeout/)
- Crates of the Day: [Rayon (Data Parallelism in One Line)](../crate-of-the-day-rayon/) and [Strum (Enum Iteration and Conversion)](../crate-of-the-day-strum/)

