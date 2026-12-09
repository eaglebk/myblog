# Unsafe Rust and FFI: Raw Pointers, Undefined Behavior, Miri, and C Bindings

> Working with unsafe Rust and FFI: raw pointers, safety contracts, undefined behavior (UB), Miri, the C ABI, repr(C), and memory ownership across the Rust and C boundary.

- **URL:** https://eagle2000.space/en/rust/rust-unsafe-and-ffi/
- **Date:** 2026-12-09

- **Tags:** rust, dev, unsafe, ffi, raw-pointers, c-bindings, miri

---


## Introduction

Most application code in Rust doesn't need `unsafe`. The standard library and existing crates cover most of what we need. But when implementing custom data structures, working with system APIs, or integrating C libraries, we sometimes need to write unsafe code ourselves.

Take `Vec<T>`, for example. Its implementation uses unsafe code to allocate memory, manipulate pointers, and write elements into uninitialized memory. We can still call `push()` and `pop()` from safe Rust.

In this article, I'll cover how unsafe Rust works, what can go wrong when working with raw pointers, and what to look out for when calling C functions. The examples use Rust Edition 2024.

## What unsafe Rust allows

The Rust Book describes five main capabilities of unsafe Rust:

- Dereferencing raw pointers (`*const T` and `*mut T`).
- Calling `unsafe` functions and methods.
- Reading and modifying mutable statics (`static mut`).
- Implementing unsafe traits using `unsafe impl`.
- Reading `union` fields (writing to them doesn't require `unsafe`).

Implementing an unsafe trait requires `unsafe impl`, rather than an `unsafe {}` block. Rust 2024 also has `unsafe extern` blocks and unsafe attributes, so this list isn't exhaustive.

The borrow checker, type checking, and bounds checks for ordinary indexing still work inside unsafe blocks. Memory leaks, incidentally, are possible even in safe Rust: cyclic `Rc` references and `std::mem::forget` are two examples.

## Raw pointers

Rust has two raw pointer types: `*const T` and `*mut T`. Both can be used to read memory, while writing through a pointer requires `*mut T`. Unlike references, raw pointers can be null, misaligned, or point to memory that has already been freed. Creating them doesn't require `unsafe`.

```rust
fn main() {
    let mut value = 42;
    let ptr = &raw mut value;
    let const_ptr = ptr.cast_const();

    // SAFETY: value is alive, both pointers are aligned,
    // and neither access conflicts with another memory access.
    unsafe {
        *ptr = 100;
        println!("{}", *const_ptr);
    }
}
```

Both pointers come from the same variable. We write `100` through `ptr` and then read it through `const_ptr`. This is valid as long as the variable is alive and the accesses respect Rust's aliasing rules.

A raw pointer doesn't own the object it points to or keep it alive. The borrow checker doesn't track raw pointers in the same way it tracks references, so multiple `*mut T` pointers to the same memory can coexist. There are still restrictions on how we access that memory.

There's also pointer provenance to consider. Two pointers with the same numerical address don't necessarily have the same permission to access memory. To change a pointer's address while preserving its provenance, use `with_addr()`. To retrieve its numerical address, use `addr()`.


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


## Safety contracts

Suppose we need a function that takes a `*const i32` and reads the value it points to. Checking for null isn't enough: a non-null pointer can still be dangling. We should declare the function `unsafe` and document what the caller must guarantee.

```rust
/// Reads a value through a raw pointer.
///
/// # Safety
/// ptr must be aligned, valid for reading an i32,
/// and point to an initialized value.
/// The read must respect aliasing rules and must not
/// cause a data race.
unsafe fn read_value(ptr: *const i32) -> i32 {
    // SAFETY: the caller upholds the documented contract.
    unsafe { *ptr }
}

fn main() {
    let value = 42;
    // SAFETY: value is alive and valid for reading.
    let result = unsafe { read_value(&raw const value) };
    println!("{result}");
}
```

An `unsafe fn` places additional safety requirements on its caller. An `unsafe {}` block marks the code where we take responsibility for meeting the requirements of an unsafe operation.

In Rust 2024, the `unsafe_op_in_unsafe_fn` lint warns by default if an unsafe operation inside an `unsafe fn` isn't wrapped in an explicit unsafe block.

When writing a library, try to express these requirements through types where possible. A `&mut [T]`, for instance, already provides many of the guarantees we'd otherwise have to document for a raw pointer and a length. The standard library's `split_at_mut` is a good example of a safe abstraction: it checks the index and returns two non-overlapping mutable slices.

I find `// SAFETY:` comments particularly useful during code review. Explain why the pointer is valid rather than repeating what the next line of code does.

## Undefined behavior and Miri

Here's an example of a lifetime bug:

```rust
fn main() {
    let ptr = {
        let value = Box::new(42);
        &raw const *value
    };

    // UB: Box has already freed the memory.
    unsafe { println!("{}", *ptr) };
}
```

The `Box` frees its allocation when the inner block ends. The pointer remains, but reading through it is no longer valid. This code compiles and might even print `42` when run.

This is undefined behavior (UB). The compiler assumes that programs don't exhibit UB when optimizing them, so we can't rely on the result of this code, even if it appears to work repeatedly.

Other examples include producing a `bool` with a byte value of `2`, reading through a misaligned pointer using ordinary dereferencing, and data races. A data race occurs when conflicting accesses from different threads aren't properly synchronized, at least one is a write, and at least one is non-atomic.

Miri is useful for testing unsafe code. It interprets Rust's MIR and detects many errors that would otherwise go unnoticed during a normal run.

```bash
rustup toolchain install nightly
rustup +nightly component add miri
cargo +nightly miri run
cargo +nightly miri test
```

Put the `Box` example in a separate project and run `cargo +nightly miri run`. Miri should report an access to freed memory. In an existing project, it's usually more convenient to run `miri test` alongside the regular test suite.

Miri only checks the execution paths it actually runs. Passing tests don't prove that the entire program is free of UB. Miri also has limitations when working with arbitrary native C libraries.

## Calling C functions

Rust uses FFI (Foreign Function Interface) to work with C libraries. Let's start with a function that doesn't involve pointers: `abs` from the C standard library.

```rust
use std::ffi::c_int;

unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
}

fn main() {
    // SAFETY: -42 is a valid input to C abs,
    // and the declaration matches the C ABI.
    let result = unsafe { abs(-42) };
    println!("{result}");
}
```

`extern "C"` specifies the C ABI, including the calling convention. Use `c_int` here because it corresponds to C's `int` on the target platform.

Rust 2024 requires extern blocks to be marked `unsafe`. Individual functions inside them can be declared `safe` if calling them requires no additional safety guarantees. We can't do that with `abs`: the absolute value of the minimum `c_int` cannot be represented in the same type, which causes UB under C's rules.

### Passing structs

If a function takes a struct, its memory layout needs to match the C definition. Rust provides `#[repr(C)]` for this purpose.

```rust
use std::ffi::c_int;

#[repr(C)]
pub struct Point {
    pub x: c_int,
    pub y: c_int,
}
```

The corresponding C definition on the same platform is `struct Point { int x; int y; };`. `repr(C)` determines field order, alignment, and padding according to C layout rules. Adding a `String` or `Vec<T>` field, however, won't automatically make that field compatible with C.

### CStr and CString

C functions often accept strings as `*const c_char`. Rust strings carry an explicit length, whereas C strings end with a zero byte. The standard library provides `CString` for owned C strings and `CStr` for borrowed ones.

```rust
use std::ffi::{CStr, CString};

fn main() {
    let text = CString::new("Hello from Rust!").unwrap();
    let ptr = text.as_ptr();

    // SAFETY: text is alive and NUL-terminated.
    // Its memory is readable and isn't being modified.
    let borrowed = unsafe { CStr::from_ptr(ptr) };
    println!("{}", borrowed.to_str().unwrap());
}
```

`CString::new` checks for interior NUL bytes. When converting back to a Rust string, `to_str()` checks for valid UTF-8, since a C string may contain bytes in a different encoding.

One detail about `as_ptr()`: the returned pointer doesn't keep the `CString` alive. If a C function stores the pointer for later use, the buffer must remain alive for that entire period. If the original bytes are already in a Rust slice, use `CStr::from_bytes_with_nul` instead of the unsafe `from_ptr` constructor.


### 💻 FFI Calls and C Strings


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


## Memory ownership across FFI

When a C function returns a pointer, check its documentation first. Is the returned buffer borrowed, or does the caller take ownership? If the caller needs to free it, which function should it use?

For our own Rust API, we can export a pair of functions: one to create a string and another to free it.

```rust
use std::ffi::{c_char, CString};

#[unsafe(no_mangle)]
pub extern "C" fn make_message() -> *mut c_char {
    CString::new("Hello from Rust!").unwrap().into_raw()
}

/// # Safety
/// ptr must be null or a pointer returned by make_message
/// that has not already been freed.
/// C must not change the length of the string or access
/// its memory after it has been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_message(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: the caller upholds the documented contract.
        unsafe { drop(CString::from_raw(ptr)) };
    }
}
```

`into_raw()` transfers ownership of the string through a raw pointer. In `free_message`, we reconstruct the `CString` with `from_raw()` and drop it. Calling `free_message` twice with the same pointer is invalid.

To build a shared library, add this to `Cargo.toml`:

```toml
[lib]
crate-type = ["cdylib"]
```

Declare the exported functions in a C header:

```c
char *make_message(void);
void free_message(char *ptr);
```

Don't pass a string returned by `make_message` to C's `free()`. Release it through `free_message`. Likewise, don't pass a pointer allocated by a C library to `CString::from_raw`.

There's another issue to consider when exporting functions: a Rust panic that attempts to unwind across an ordinary `extern "C"` boundary will abort the process. If the API needs to report errors to its caller, provide a return code or another explicit error mechanism. `catch_unwind` can catch unwinding panics, but it won't help with `panic = "abort"`.

## Loading libraries at runtime

An application that supports native plugins might not know which library to load until runtime. The `libloading` crate is useful in this case.

```rust
use libloading::{Library, Symbol};
use std::ffi::c_int;

type GetIntFn = unsafe extern "C" fn() -> c_int;

fn load_external_symbol() -> Result<c_int, Box<dyn std::error::Error>> {
    // SAFETY: assumes a trusted library with a known contract.
    let lib = unsafe { Library::new("libget_integer.so")? };
    // SAFETY: the exported symbol matches this signature and ABI.
    let func: Symbol<GetIntFn> = unsafe { lib.get(b"get_my_integer")? };
    // SAFETY: the function requires no additional conditions to call.
    Ok(unsafe { func() })
}
```

To run this example on Linux, you'll need `libget_integer.so` exporting `get_my_integer` and a `libloading` dependency in `Cargo.toml`.

`GetIntFn` must match the exported function's actual signature. `lib.get()` looks up the symbol but doesn't verify its type. Loading a library may also execute its initialization code, so make sure you control which library gets loaded.

This is explicit runtime loading. With ordinary dynamic linking, the library dependency is established at build time.

If a C library has dozens of functions and structs, maintaining the declarations by hand gets tedious. Use `bindgen` to generate Rust bindings from C headers, or `cbindgen` to generate C headers from a Rust API. Generated declarations still need to be checked against the library's safety contracts.

## Further reading

For a deeper look at unsafe Rust, see the [Rustonomicon](https://doc.rust-lang.org/nomicon/). When writing unsafe code, I recommend keeping the [Rust Reference's list of undefined behavior](https://doc.rust-lang.org/reference/behavior-considered-undefined.html) and the [std::ptr documentation](https://doc.rust-lang.org/std/ptr/) handy. Setup instructions and limitations for Miri are documented in its [repository](https://github.com/rust-lang/miri).

---

## Test your knowledge


### 📝 Unsafe Rust and C FFI


**1. Which operation requires `unsafe`?**

- **A)** Creating a pointer with `&raw mut`
- **B)** Reading a value through a raw pointer
- **C)** Copying a raw pointer

<details>
<summary>Show answer</summary>

**B)** Reading a value through a raw pointer

Creating and copying raw pointers is allowed in safe Rust. Reading through a raw pointer requires you to ensure that it is valid, properly aligned, and that the access follows Rust’s memory access rules.

</details>

**2. Can two `*mut i32` pointers point to the same variable?**

- **A)** No, this is always UB
- **B)** Yes, but only inside an `unsafe` block
- **C)** Yes, having two raw pointers does not itself violate Rust’s rules

<details>
<summary>Show answer</summary>

**C)** Yes, having two raw pointers does not itself violate Rust’s rules

Memory access restrictions still apply. Having multiple raw pointers does not in itself violate aliasing rules.

</details>

**3. What does checking `!ptr.is_null()` before dereferencing guarantee?**

- **A)** Only that the pointer is not null
- **B)** That the memory is readable
- **C)** That the pointer is aligned and the object is still alive

<details>
<summary>Show answer</summary>

**A)** Only that the pointer is not null

A non-null pointer can still be dangling, misaligned, or point to uninitialized memory.

</details>

**4. What is `ptr.with_addr(addr)` used for?**

- **A)** Checking whether an address is valid
- **B)** Changing the address while preserving the original pointer’s provenance
- **C)** Extending the lifetime of an object

<details>
<summary>Show answer</summary>

**B)** Changing the address while preserving the original pointer’s provenance

The method preserves the original pointer’s provenance. It does not guarantee that accessing memory at the new address is valid.

</details>

**5. Who must satisfy the requirements documented in the `# Safety` section of an `unsafe fn`?**

- **A)** Only the function author
- **B)** The compiler during optimization
- **C)** The caller

<details>
<summary>Show answer</summary>

**C)** The caller

The caller must satisfy the additional safety requirements. The implementation must be sound when those requirements are met.

</details>

**6. By default, what happens in Rust 2024 when a raw pointer is dereferenced inside an `unsafe fn` without an explicit `unsafe` block?**

- **A)** The compiler emits an `unsafe_op_in_unsafe_fn` warning
- **B)** Compilation always fails
- **C)** The pointer is checked for validity at runtime

<details>
<summary>Show answer</summary>

**A)** The compiler emits an `unsafe_op_in_unsafe_fn` warning

In Edition 2024, this lint defaults to warn. An explicit `unsafe` block identifies where the unsafe operation takes place.

</details>

**7. A raw pointer is obtained from a `Box<i32>`, and the `Box` is then dropped. What happens if you read through the pointer?**

- **A)** Rust automatically extends the lifetime of the allocation
- **B)** The read causes UB
- **C)** The last written value is guaranteed to be returned

<details>
<summary>Show answer</summary>

**B)** The read causes UB

Dropping the Box frees its allocation. A raw pointer does not keep the object alive, even if the old bytes are still present at that address.

</details>

**8. All tests pass under Miri. What can you conclude?**

- **A)** The program is guaranteed to be free of UB
- **B)** All external C functions have also been checked
- **C)** Miri detected no errors on the execution paths it checked

<details>
<summary>Show answer</summary>

**C)** Miri detected no errors on the execution paths it checked

Miri checks executed paths and has limitations, particularly with native FFI. Passing tests does not prove that the entire program is sound.

</details>

**9. How do you declare a foreign function in Rust 2024 if calling it requires no additional safety conditions?**

- **A)** Declare it as `safe fn` inside an `unsafe extern "C"` block
- **B)** Declare it inside a plain `extern "C"` block without `unsafe`
- **C)** Add `#[repr(C)]` to the function

<details>
<summary>Show answer</summary>

**A)** Declare it as `safe fn` inside an `unsafe extern "C"` block

In Rust 2024, extern blocks must be marked unsafe. The author of the declaration can mark an individual function as safe if its contract permits safe calls.

</details>

**10. Why can’t the C function `abs` be declared as `safe fn` without an additional wrapper?**

- **A)** Because it returns `c_int`
- **B)** Because the absolute value of the minimum `c_int` cannot be represented in that type
- **C)** Because all C functions take pointers

<details>
<summary>Show answer</summary>

**B)** Because the absolute value of the minimum `c_int` cannot be represented in that type

Calling abs with the minimum C int value causes UB under C’s rules. A safe wrapper must exclude that argument.

</details>

**11. Is `#[repr(C)]` enough to pass a struct containing a `String` field as an ordinary C struct?**

- **A)** Yes, String is automatically converted to `char *`
- **B)** Yes, if the struct is passed by pointer
- **C)** No, the String field itself does not acquire a C-compatible representation

<details>
<summary>Show answer</summary>

**C)** No, the String field itself does not acquire a C-compatible representation

repr(C) specifies the layout rules for the struct’s fields, but it does not change the internal representation of their types.

</details>

**12. A C function stores a pointer obtained through `CString::as_ptr()`. What must the Rust code ensure?**

- **A)** The buffer stays alive and readable for as long as the pointer is used
- **B)** Keeping the numeric address is sufficient
- **C)** The CString can be dropped immediately after the C function returns

<details>
<summary>Show answer</summary>

**A)** The buffer stays alive and readable for as long as the pointer is used

as_ptr neither transfers ownership nor extends the lifetime of the CString. The buffer must not be modified through this pointer either.

</details>

**13. How should a string passed to C through `CString::into_raw()` be freed?**

- **A)** Call the C function `free()`
- **B)** Return the original pointer to Rust and reconstruct the CString exactly once with `from_raw()`
- **C)** Create a CStr with `from_ptr()` and drop it

<details>
<summary>Show answer</summary>

**B)** Return the original pointer to Rust and reconstruct the CString exactly once with `from_raw()`

CString::from_raw restores ownership of the original buffer when its safety contract is met, including the requirement that the string length has not changed. CStr does not free the memory.

</details>

**14. What happens if an unwinding Rust panic attempts to cross a regular `extern "C"` boundary?**

- **A)** C automatically receives an error code
- **B)** The panic is ignored
- **C)** The process aborts

<details>
<summary>Show answer</summary>

**C)** The process aborts

The regular C ABI does not allow a Rust panic to unwind across this boundary. You can use catch_unwind inside the function to catch unwinding panics, but it cannot catch panics with panic = "abort".

</details>

**15. What does `libloading::Library::get()` check when looking up a symbol?**

- **A)** Whether the symbol exists, but not whether it matches the specified Rust signature
- **B)** The types of all arguments and the return value
- **C)** Whether the called function is free of UB

<details>
<summary>Show answer</summary>

**A)** Whether the symbol exists, but not whether it matches the specified Rust signature

The developer specifies the symbol type and ABI. A successful lookup does not establish that the signature is correct or that calling the function is safe.

</details>

