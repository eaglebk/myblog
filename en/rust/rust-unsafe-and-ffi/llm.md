# Unsafe Rust and FFI: Raw Pointers, Undefined Behavior, Miri, and C Bindings

> A practical guide to Unsafe Rust and FFI: the 5 unsafe superpowers, *const and *mut raw pointers, Undefined Behavior (UB), cargo miri, and calling C functions via extern C.

- **URL:** https://eagle2000.space/en/rust/rust-unsafe-and-ffi/
- **Date:** 2026-12-09

- **Tags:** rust, dev, unsafe, ffi, raw-pointers, c-bindings, miri

---


## Introduction

Rust's memory safety guarantees protect you from memory leaks, dangling pointers, and data races. Still, low-level systems work often requires talking directly to hardware, calling OS syscalls, or integrating with existing C libraries.

For those cases, Rust provides **Unsafe Rust**.

One common misconception: the `unsafe` keyword **does not disable** the borrow checker or turn Rust into C. It only unlocks 5 specific operations that the compiler cannot verify statically.

In this guide, I'll walk through raw pointers, **Undefined Behavior (UB)**, checking unsafe code with `cargo miri`, and calling C libraries via FFI.

---

## 1. The Five Superpowers of Unsafe Rust

An `unsafe { ... }` block permits strictly 5 operations that are forbidden in safe Rust:

1. **Dereferencing raw pointers (`*const T` and `*mut T`).**
2. **Calling an `unsafe` function or method (including FFI C functions).**
3. **Implementing an `unsafe` trait (such as `Send` or `Sync`).**
4. **Accessing or mutating a mutable static variable (`static mut`).**
5. **Accessing fields of a `union`.**

Everything else — type checking, lifetime tracking, and exhaustive pattern matching — continues to work inside `unsafe` just as before.

---

## 2. Raw Pointers: `*const T` and `*mut T`

Unlike safe references (`&T` and `&mut T`), **raw pointers**:

* Can be null or point to invalid memory.
* Are not guaranteed to be properly aligned.
* Do not run any automatic cleanup when they go out of scope.
* Ignore aliasing rules (you can hold `*const T` and `*mut T` pointing to the same memory address at the same time).

Try creating and dereferencing raw pointers in the interactive slides below:


### 💻 Raw Pointers and Safe Abstractions


#### Step 1

```rust
// Step 1: Creating and dereferencing raw pointers (*const T and *mut T)
fn main() {
    let mut num: i32 = 42;

    // Creating raw pointers via &raw is safe, needs no unsafe block,
    // and avoids intermediate references (passes cargo miri cleanly with no UB):
    let ptr_mut: *mut i32 = &raw mut num;
    let ptr_const: *const i32 = ptr_mut.cast_const();

    println!("Memory address (const ptr): {:?}", ptr_const);
    println!("Memory address (mut ptr):   {:?}", ptr_mut);

    // Dereferencing and mutating through raw pointers requires an unsafe block:
    unsafe {
        *ptr_mut = 100;
        println!("Updated value via *ptr_const: {}", *ptr_const);
    }
}
```

**1. Working with Raw Pointers**
- Unlike regular references `&T`, raw pointers can be null, unaligned, and bypass borrow-checker aliasing rules.
- Creating pointers with `&raw mut` / `&raw const` is safe (and Miri-clean), but **dereferencing (`*ptr`)** always requires an `unsafe` block.


#### Step 2

```rust
// Step 2: Building a Safe Abstraction over Unsafe code
fn swap_raw_pointers(a: &mut i32, b: &mut i32) {
    // The internal implementation uses raw pointers,
    // while exposing a completely safe public signature:
    let raw_a: *mut i32 = a;
    let raw_b: *mut i32 = b;

    unsafe {
        let temp = *raw_a;
        *raw_a = *raw_b;
        *raw_b = temp;
    }
}

fn main() {
    let mut x = 10;
    let mut y = 20;

    println!("Before swap: x = {x}, y = {y}");
    swap_raw_pointers(&mut x, &mut y);
    println!("After swap: x = {x}, y = {y}");
}
```

**2. Safe Abstractions over Unsafe**
- Core Rust idiom: isolate `unsafe` inside small, well-audited functions and expose a safe API to callers.


---

## 3. Undefined Behavior (UB) and Miri

When you write `unsafe` code, you take responsibility for upholding Rust's safety invariants. Breaking them causes **Undefined Behavior (UB)**:

* Dereferencing a `null` or dangling pointer.
* Producing an invalid bit pattern (for example, a `bool` storing the byte `2`).
* Triggering a data race through concurrent unsynchronized writes from multiple threads.

> [!TIP]
> To catch hidden memory bugs in your `unsafe` code automatically, run **`cargo miri test`** — an interpreter for Rust's MIR (Mid-level Intermediate Representation) that detects UB during test execution.

---

## 4. Interoperating with C (FFI and `extern "C"`)

The **Foreign Function Interface (FFI)** lets you call functions from static or dynamic C libraries, or expose Rust functions to C and Python.

To declare external C signatures, use an `extern "C"` block:

```rust
// Starting with Rust 2024, extern blocks must be marked unsafe
unsafe extern "C" {
    fn abs(input: i32) -> i32;
}
```

For C strings, `std::ffi` provides two dedicated types: `CStr` (a borrowed null-terminated `\0` C string) and `CString` (an owned heap-allocated C string).

### Loading Shared Libraries at Runtime (`libloading`)

When a C library is not linked statically at compile time, you can load `.so` / `.dll` / `.dylib` files dynamically at runtime using the `libloading` crate:

```rust
use libloading::{Library, Symbol};

type GetIntFn = unsafe extern "C" fn() -> i32;

fn load_external_symbol() -> Result<i32, Box<dyn std::error::Error>> {
    let lib = unsafe { Library::new("libget_integer.so")? };
    let func: Symbol<GetIntFn> = unsafe { lib.get(b"get_my_integer")? };
    let result = unsafe { func() };
    Ok(result)
}
```

Run the interactive examples below to see `extern "C"` calls and `CStr` conversion in action:


### 💻 FFI Calls and the CStr / CString Bridge


#### Step 1

```rust
// Step 1: Declaring external C functions via unsafe extern "C"
unsafe extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    // Calling abs() from the system C library (libc)
    let negative_number = -42;
    let absolute_val = unsafe { abs(negative_number) };

    println!("C abs({negative_number}) returned: {absolute_val}");
}
```

**1. Calling C Functions with unsafe extern "C"**
- An `unsafe extern "C"` block declares external function signatures using the C ABI.
- Calling any FFI function requires `unsafe` because rustc cannot verify the C library's safety contract.


#### Step 2

```rust
use std::ffi::CStr;
use std::os::raw::c_char;
// Step 2: Safely reading null-terminated C strings with CStr
fn main() {
    // C strings end with a null byte ('\0')
    let c_string_bytes = b"Hello from C!\0";

    let c_str = unsafe {
        CStr::from_ptr(c_string_bytes.as_ptr() as *const c_char)
    };

    if let Ok(rust_str) = c_str.to_str() {
        println!("Converted to Rust &str: '{rust_str}'");
    }
}
```

**2. Converting Strings Across the C Boundary**
- C strings are null-terminated (`\0`), whereas Rust strings store an explicit byte length.
- `CStr` and `CString` in `std::ffi` bridge string data safely between Rust and C.


---

## Test Your Knowledge!

Take a short quiz on Unsafe Rust and C FFI:


### 📝 Unsafe Rust and C FFI


**1. Which specific operations does the `unsafe` keyword unlock in Rust?**

- **A)** Dereferencing raw pointers, calling unsafe/FFI functions, implementing unsafe traits, mutating static mut variables, and accessing union fields
- **B)** Disabling the Rust type checker completely
- **C)** Turning off compiler optimizations for faster execution

<details>
<summary>Show answer</summary>

**A)** Dereferencing raw pointers, calling unsafe/FFI functions, implementing unsafe traits, mutating static mut variables, and accessing union fields

An `unsafe` block permits strictly 5 low-level operations without disabling the rest of the compiler's type and lifetime checks.

</details>

**2. What is the main difference between raw pointers (`*const T` / `*mut T`) and safe references (`&T` / `&mut T`)?**

- **A)** Raw pointers can be null, unaligned, and ignore aliasing rules
- **B)** Raw pointers live exclusively in CPU registers
- **C)** Raw pointers automatically free memory when dropped

<details>
<summary>Show answer</summary>

**A)** Raw pointers can be null, unaligned, and ignore aliasing rules

Raw pointers carry no validity or aliasing guarantees, so dereferencing them must happen inside an `unsafe` block.

</details>

**3. What is Undefined Behavior (UB) in Rust?**

- **A)** Breaking memory-safety invariants so the compiled binary can behave unpredictably
- **B)** Exiting a program cleanly with exit code 1
- **C)** Skipping console log output in release builds

<details>
<summary>Show answer</summary>

**A)** Breaking memory-safety invariants so the compiled binary can behave unpredictably

UB violates assumptions the optimizer relies on, which can lead to crashes, memory corruption, and security vulnerabilities.

</details>

**4. What is the role of an `extern "C"` block in FFI code?**

- **A)** Declaring signatures of external C library functions using the C ABI calling convention
- **B)** Transpiling Rust source code into C source files
- **C)** Opening a TCP connection to a database server

<details>
<summary>Show answer</summary>

**A)** Declaring signatures of external C library functions using the C ABI calling convention

`extern "C"` tells rustc which calling convention (C ABI) to use when calling external system or C functions.

</details>

