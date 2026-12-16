# Rust Attributes and Conditional Compilation in Practice

> How to compile Rust code for multiple OSes, work with Cargo features, configure lints, and control FFI memory layout, with real examples from Tokio.

- **URL:** https://eagle2000.space/en/rust/rust-attributes-and-cfg/
- **Date:** 2026-12-13

- **Tags:** rust, dev, attributes, cfg, inline, lints, repr-c, ffi

---


If you are coming to Rust from another language, syntax like `#[derive(Debug)]` or `#[test]` probably looks familiar. Attributes play a role similar to decorators in Python (`@staticmethod`) or annotations in Dart, Java, and Kotlin (`@override`, `@Deprecated`), with one key difference: in Rust they run at compile time, not at runtime, acting as direct instructions for `rustc`.

While a project targets a single OS, those two attributes are often all you need. Once you deal with cross-platform builds, optional Cargo features, C-compatible struct layouts for FFI, or crate-wide lint rules, the rest of the attribute system comes into play.

---

## 1. Outer `#[...]` and Inner `#![...]` Attributes

Rust attributes come in two syntactic forms that differ by a single exclamation mark.

An outer attribute (`#[...]`) applies to the item directly below it: a function, struct, module, field, or enum variant. An inner attribute (`#![...]`) applies to its enclosing container: the current file, a `mod { ... }` block, or the entire crate when placed at the top of `src/lib.rs` or `src/main.rs`.

```rust
#![allow(unused_imports)] // Applies to the entire file

#[derive(Debug, Clone)]   // Applies only to InternalConfig
#[must_use]
struct InternalConfig {
    id: u64,
}
```

Attribute arguments come in three forms: a bare name (`#[test]`), key-value (`#[must_use = "..."]`), or a comma-separated list (`#[derive(Debug, Clone)]`), which can span multiple lines. Constructs like `#[tokio::main]` or `#[serde(rename = "id")]` share the exact same syntax, though technically they are procedural macros provided by external crates rather than built-in `rustc` attributes.

### Attributes for Public APIs

When a crate is consumed by other services or external users, three standard attributes come up regularly.

If a function returns a value that callers should not silently drop (such as a `Result`, `Future`, or RAII guard), annotate it with `#[must_use]`. `rustc` will warn whenever the return value is discarded, and you can attach a custom explanation:

```rust
#[must_use = "call .finish() or the buffer will not flush to disk"]
pub fn prepare_batch(&mut self) -> BatchGuard<'_> { /* ... */ }
```

`#[non_exhaustive]` requires downstream crates to include a `_ => ...` arm when matching on a public `enum` (and prevents direct struct literal construction). That lets you add new error variants in minor releases without breaking SemVer.

`#[deprecated(since = "0.4.0", note = "use Client::connect_with_timeout instead")]` keeps legacy methods compiling while printing the replacement right in compiler warnings.

> [!TIP]
> `#[doc]` is also worth knowing: regular `///` doc comments are syntactic sugar for `#[doc = "..."]`. Writing the attribute directly lets you embed a crate's README (`#![doc = include_str!("../README.md")]`) or hide internal macro helpers from generated docs with `#[doc(hidden)]`.

---

## 2. Conditional Compilation with `#[cfg]`, `#[cfg_attr]`, and `cfg!`

Conditional compilation removes non-matching code before type checking. It is used for cross-platform crates targeting Linux, macOS, and Windows, as well as optional Cargo features.

`#[cfg(...)]` supports standard boolean combinators:

- `#[cfg(target_os = "linux")]` - checks the target OS.
- `#[cfg(not(target_os = "windows"))]` - logical NOT.
- `#[cfg(any(target_os = "linux", target_os = "macos"))]` - logical OR.
- `#[cfg(all(unix, target_arch = "x86_64"))]` - logical AND.
- `#[cfg(feature = "async-runtime")]` - checks an enabled Cargo feature.

### `#[cfg]` vs the `cfg!` Macro

The `#[cfg(...)]` attribute filters code at the AST level. When the predicate is false, the item is removed before type checking, so Windows-only APIs can live inside a `#[cfg(target_os = "windows")]` block without failing Linux builds.

The `cfg!(...)` macro expands to a boolean literal (`true` or `false`). Inside `if cfg!(...)`, both branches remain in the AST and must compile on the current target, which makes `cfg!` convenient for small branches inside a single function without duplicating its signature.

Step through the slides below to compare both:


### 💻 Conditional Compilation with #[cfg] and cfg!


#### Step 1

```rust
// Step 1: Conditional compilation of functions with #[cfg]

// This function is compiled only on Linux
#[cfg(target_os = "linux")]
fn get_os_family() -> &'static str {
    "Linux OS"
}

// This function is compiled only on macOS (darwin)
#[cfg(target_os = "macos")]
fn get_os_family() -> &'static str {
    "macOS (Darwin)"
}

// This function is compiled only on Windows
#[cfg(target_os = "windows")]
fn get_os_family() -> &'static str {
    "Windows OS"
}

// Fallback implementation for all other operating systems
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn get_os_family() -> &'static str {
    "Other OS"
}

fn main() {
    println!("Current operating system: {}", get_os_family());
}
```

**1. Conditional compilation with #[cfg]**
- The `#[cfg(...)]` attribute strips out code that does not match the condition during compilation.
- Supports logical combinators `any(...)`, `all(...)`, and `not(...)`.


#### Step 2

```rust
// Step 2: Using the cfg!(...) macro
fn main() {
    // Unlike #[cfg], the cfg! macro evaluates to a bool at compile time
    if cfg!(target_pointer_width = "64") {
        println!("Compiled for a 64-bit architecture");
    } else {
        println!("Compiled for a 32-bit architecture");
    }

    if cfg!(debug_assertions) {
        println!("Build mode: Debug");
    } else {
        println!("Build mode: Release (optimized)");
    }
}
```

**2. The cfg!(...) macro**
- The `cfg!(...)` macro keeps all code compiled, evaluating to `true` or `false`.
- Lets you branch logic inside regular `if` expressions.


### Avoiding Struct Duplication with `#[cfg_attr]`

To attach `#[derive(Serialize)]` only when `feature = "serde"` is enabled, you do not need to duplicate the struct under two opposite `#[cfg]` attributes. `#[cfg_attr(condition, attribute)]` applies the attribute conditionally to a single definition:

{{< code-before-after before_label="Duplicated with #[cfg]" after_label="Clean with #[cfg_attr]" badge="DRY" caption="Comparison: #[cfg_attr] attaches an attribute conditionally without duplicating the struct" >}}
```rust
#[cfg(feature = "serde")]
#[derive(Debug, serde::Serialize)]
pub struct AppEvent {
    pub id: u64,
    pub payload: String,
}

#[cfg(not(feature = "serde"))]
#[derive(Debug)]
pub struct AppEvent {
    pub id: u64,
    pub payload: String,
}
```
===
```rust
#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct AppEvent {
    pub id: u64,
    pub payload: String,
}
```
===
Conditional derive ;; #[cfg(feature = "serde")] + struct copy ;; #[cfg_attr(feature = "serde", derive(serde::Serialize))] ;; Define the struct once and attach Serialize only when the serde feature is enabled.
{{< /code-before-after >}}

---

## 3. Inlining, `#[cold]`, and Linter Levels

Another group of attributes controls LLVM optimization hints and `rustc` / `clippy` lint severity.

### Inlining and Cold Paths

`#[inline]` allows the compiler to inline a function at its call site. Within a single crate LLVM often decides this on its own, but across crate boundaries (without LTO) non-generic functions will not be inlined unless marked `#[inline]`.

`#[inline(always)]` forces inlining aggressively. Use it only when backed by benchmarks: duplicating bodies at every call site inflates binary size and can hurt instruction cache (I-cache) locality.

For the opposite case, `#[inline(never)]` and `#[cold]` mark rare paths like fatal error handling so the optimizer keeps them out of the main hot loop.

### Linter Levels: `#[allow]`, `#[warn]`, `#[deny]`, `#[forbid]`, and `#[expect]`

> [!NOTE]
> A linter (in Rust, the built-in checks in `rustc` and the `clippy` tool) inspects code before it runs, flagging unused variables, suspicious patterns, and style issues.

`#[allow(...)]`, `#[warn(...)]`, `#[deny(...)]`, and `#[forbid(...)]` control how `rustc` reacts to those warnings. The difference between `deny` and `forbid` matters: `#![deny(unsafe_code)]` turns `unsafe` into a compile error, but a function can still opt out locally with `#[allow(unsafe_code)]`. `#![forbid(unsafe_code)]` at the crate root bans `unsafe` permanently with no local overrides allowed.

For temporary exceptions, `#[expect(...)]` is safer than `#[allow]`. It silences a lint the same way, but warns you once the lint stops firing so stale suppressions do not linger.

> [!TIP]
> Avoid putting `#![allow(dead_code)]` at the crate root: scope `#[allow(dead_code)]` to the specific function or struct so unused code still gets flagged.

---

## 4. Controlling Memory Layout with `#[repr(...)]`

By default, Rust structs use `#[repr(Rust)]`, letting `rustc` reorder fields to reduce alignment padding and shrink type size.

When passing a struct to C over FFI, parsing a binary wire format, or mapping hardware registers, arbitrary field order breaks binary compatibility:

- `#[repr(C)]` fixes field ordering and alignment strictly according to the C ABI.
- `#[repr(transparent)]` applies to single-field newtypes like `struct UserId(u64);`, guaranteeing the exact same memory layout and ABI passing convention as `u64`.
- `#[repr(packed)]` reduces field alignment to 1 byte. `rustc` rejects taking a normal reference `&s.field` to an unaligned field because dereferencing an unaligned pointer is Undefined Behavior in Rust.

Explore `#[inline]`, `#[allow]`, and `#[repr(C)]` in the slides below:


### 💻 Lints, #[inline], and #[repr(C)] Attributes


#### Step 1

```rust
// Step 1: Linter control and inlining (#[allow], #[inline])

// Disable the unused-struct warning on this specific item
#[allow(dead_code)]
struct UnusedConfig {
    debug_level: u32,
}

// Hint the compiler to inline this function body at call sites
#[inline(always)]
fn fast_add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let result = fast_add(10, 20);
    println!("Addition result: {result}");
}
```

**1. Lint and inline attributes**
- `#[allow(...)]` disables a specific compiler warning on the annotated item.
- `#[inline]` and `#[inline(always)]` control function body inlining at call sites.


#### Step 2

```rust
// Step 2: Comparing default Rust layout vs C-ABI (#[repr(C)])
#[allow(dead_code)]
struct RustPacket {
    tag: u8,
    payload: u32,
    flags: u8,
}

#[repr(C)]
struct CPacket {
    tag: u8,
    payload: u32,
    flags: u8,
}

fn main() {
    let rust_size = std::mem::size_of::<RustPacket>();
    let c_size = std::mem::size_of::<CPacket>();

    println!("Default #[repr(Rust)] layout: {rust_size} bytes (fields reordered)");
    println!("FFI-safe #[repr(C)] layout:   {c_size} bytes (C field order preserved)");

    let pkt = CPacket { tag: 1, payload: 42, flags: 0 };
    println!("Packet fields: tag={}, payload={}, flags={}", pkt.tag, pkt.payload, pkt.flags);
}
```

**2. C-ABI memory layout with #[repr(C)]**
- In `RustPacket`, `rustc` reorders fields (`u32`, then two `u8`s) to fit into 8 bytes.
- In `CPacket`, `#[repr(C)]` preserves the declared field order and C alignment padding (12 bytes) for FFI compatibility.


---

## 5. How Tokio Uses Attributes in Production

A solid real-world reference is [tokio-rs/tokio](https://github.com/tokio-rs/tokio). It compiles on Linux, macOS, Windows, and WASM, supports dozens of optional Cargo features (`fs`, `net`, `rt`, `time`, `macros`), and still builds complete documentation on `docs.rs`.

### Crate-Level Inner Attributes in `tokio/src/lib.rs`

At the top of [tokio/src/lib.rs](https://github.com/tokio-rs/tokio/blob/master/tokio/src/lib.rs), Tokio sets crate-wide rules:

```rust
#![warn(
    missing_debug_implementations,
    missing_docs,
    rust_2018_idioms,
    unreachable_pub
)]
#![deny(unused_must_use, unsafe_op_in_unsafe_fn)]

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(loom, allow(dead_code, unreachable_pub))]
#![cfg_attr(windows, allow(rustdoc::broken_intra_doc_links))]
```

`#![deny(unused_must_use, unsafe_op_in_unsafe_fn)]` turns ignored `Result` / `Future` values and implicit `unsafe` operations inside `unsafe fn` into compile errors. `#![cfg_attr(docsrs, feature(doc_cfg))]` enables the nightly `doc_cfg` feature only when building docs on `docs.rs`, keeping regular builds compatible with stable Rust. `#![cfg_attr(loom, allow(dead_code, unreachable_pub))]` relaxes specific lints during deterministic concurrency tests under `loom`, where only a subset of modules is compiled.

### Wrapping `#[cfg]` in Helper Macros in `tokio/src/macros/cfg.rs`

Repeating `#[cfg(...)]` and `#[cfg_attr(docsrs, doc(cfg(...)))]` on every module gets noisy fast, so [tokio/src/macros/cfg.rs](https://github.com/tokio-rs/tokio/blob/master/tokio/src/macros/cfg.rs) wraps them in small macros:

```rust
macro_rules! cfg_fs {
    ($($item:item)*) => {
        $(
            #[cfg(feature = "fs")]
            #[cfg_attr(docsrs, doc(cfg(feature = "fs")))]
            $item
        )*
    }
}

macro_rules! cfg_windows {
    ($($item:item)*) => {
        $(
            #[cfg(any(all(doc, docsrs), windows))]
            #[cfg_attr(docsrs, doc(cfg(windows)))]
            $item
        )*
    }
}
```

`cfg_windows!` solves a subtle docs issue: `docs.rs` builds documentation on Linux, so a plain `#[cfg(windows)]` would omit all Windows APIs from the published docs. Combining `any(all(doc, docsrs), windows)` keeps them visible during docs builds, while `#[cfg_attr(docsrs, doc(cfg(windows)))]` adds the "Available on Windows only" badge.

`hyper`, `axum`, and `reqwest` use the same pattern.

---

## 6. Two Common `#[cfg]` Traps

### Flag Typos and the `unexpected_cfgs` Lint

`rustc` checks every `cfg` predicate against the features declared in `Cargo.toml` so a typo like `#[cfg(feature = "serd")]` does not silently strip your code without a warning.

If you use custom flags like `loom` or `docsrs` (as in Tokio above), declare them in `Cargo.toml` to satisfy `unexpected_cfgs`:

```toml
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(docsrs)', 'cfg(loom)'] }
```

### Mutually Exclusive Cargo Features

Cargo features are designed to be additive: they should only enable extra behavior, never conflict with one another.

If one dependency enables `feature = "tls-rustls"` and another enables `feature = "tls-openssl"`, Cargo unifies both into the same build. Mutually exclusive `#[cfg(feature = "...")]` blocks will break downstream builds and fail `cargo test --all-features`.

---

## Test Your Knowledge!

Take a short quiz on Rust attributes, conditional compilation, and memory layout:


### 📝 Attributes and Conditional Compilation


**1. What is the main difference between an outer attribute `#[...]` and an inner attribute `#![...]`?**

- **A)** `#[...]` runs at compile time, while `#![...]` is evaluated at runtime
- **B)** `#[...]` applies to the item below, while `#![...]` applies to the whole module or crate
- **C)** `#[...]` is only valid on structs, while `#![...]` is only valid on functions and traits

<details>
<summary>Show answer</summary>

**B)** `#[...]` applies to the item below, while `#![...]` applies to the whole module or crate

`#![...]` (with `!`) configures the enclosing container (`lib.rs`, `main.rs`, or a `mod` block), whereas `#[...]` annotates the item directly beneath it.

</details>

**2. How does `#[cfg(target_os = "windows")]` differ from `if cfg!(target_os = "windows")`?**

- **A)** `#[cfg]` strips non-matching code from the AST, while `cfg!` type-checks both branches
- **B)** `cfg!` only works inside `Cargo.toml`, while `#[cfg]` is used inside `.rs` source files
- **C)** `#[cfg]` picks a branch at runtime, while `cfg!` evaluates the target at compile time

<details>
<summary>Show answer</summary>

**A)** `#[cfg]` strips non-matching code from the AST, while `cfg!` type-checks both branches

When `#[cfg(...)]` is false, the code is removed before type checking, so Windows-only APIs can live inside it on Linux. With `if cfg!(...)`, both branches must compile on the current target.

</details>

**3. Why use `#[cfg_attr(feature = "serde", derive(Serialize))]` instead of plain `#[cfg]`?**

- **A)** To speed up compilation by skipping type checking on the annotated struct
- **B)** To defer checking the Cargo feature flag until the binary starts running
- **C)** To attach an attribute conditionally without duplicating the struct definition

<details>
<summary>Show answer</summary>

**C)** To attach an attribute conditionally without duplicating the struct definition

`#[cfg_attr(cond, attr)]` applies `attr` only when `cond` holds true, avoiding copy-pasting the whole struct under two opposite `#[cfg]` blocks.

</details>

**4. What happens when a caller ignores the return value of a `#[must_use]` function?**

- **A)** Compilation always fails with a hard error, just like `#![deny(warnings)]`
- **B)** The compiler emits a warning about the unused return value
- **C)** The binary triggers a runtime `panic!` when the returned value is dropped

<details>
<summary>Show answer</summary>

**B)** The compiler emits a warning about the unused return value

`#[must_use]` triggers the `unused_must_use` compiler warning so callers don't accidentally drop important results like `Result`, `Future`, or a guard.

</details>

**5. What is the real downside of overusing `#[inline(always)]`?**

- **A)** The function can no longer be called across crate boundaries without LTO
- **B)** It bloats the binary size and can hurt instruction cache (I-cache) locality
- **C)** The compiler disables borrow checking inside the inlined function body

<details>
<summary>Show answer</summary>

**B)** It bloats the binary size and can hurt instruction cache (I-cache) locality

Forcing inlining everywhere duplicates machine code at every call site, inflating binary size and evicting hot code from the CPU instruction cache.

</details>

**6. What does `#[repr(C)]` guarantee on a Rust struct?**

- **A)** Fixed field order and alignment following the platform's C ABI rules
- **B)** Zero padding bytes between any fields in the struct's memory layout
- **C)** Automatic generation of a matching C `.h` header file during `cargo build`

<details>
<summary>Show answer</summary>

**A)** Fixed field order and alignment following the platform's C ABI rules

`#[repr(C)]` prevents `rustc` from reordering fields and uses C-compatible alignment. Removing padding bytes is done by `#[repr(packed)]`, not `#[repr(C)]`.

</details>

**7. What problem does `#[non_exhaustive]` solve on a public library `enum`?**

- **A)** It prevents downstream crates from using `match` on the enum altogether
- **B)** It automatically injects an `Unknown` variant during `serde` deserialization
- **C)** It requires a `_ => ...` arm in external `match`es so new variants don't break SemVer

<details>
<summary>Show answer</summary>

**C)** It requires a `_ => ...` arm in external `match`es so new variants don't break SemVer

`#[non_exhaustive]` lets crate authors add new enum variants in minor releases without breaking downstream `match` expressions.

</details>

**8. When does the `unexpected_cfgs` lint trigger?**

- **A)** On a typo in a feature name or an undeclared custom `cfg` flag
- **B)** When combining more than two predicates inside `#[cfg(all(...))]`
- **C)** When `Cargo.toml` defines a feature that is never referenced in `#[cfg]`

<details>
<summary>Show answer</summary>

**A)** On a typo in a feature name or an undeclared custom `cfg` flag

`unexpected_cfgs` catches typos like `#[cfg(feature = "serd")]` and flags custom conditions (like `cfg(loom)`) unless they are declared via `check-cfg`.

</details>

