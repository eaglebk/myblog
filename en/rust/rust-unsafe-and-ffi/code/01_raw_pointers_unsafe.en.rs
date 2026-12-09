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

// ! **1. Working with Raw Pointers**
// ! - Unlike regular references `&T`, raw pointers can be null, unaligned, and bypass borrow-checker aliasing rules.
// ! - Creating pointers with `&raw mut` / `&raw const` is safe (and Miri-clean), but **dereferencing (`*ptr`)** always requires an `unsafe` block.

// ---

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

// ! **2. Safe Abstractions over Unsafe**
// ! - Core Rust idiom: isolate `unsafe` inside small, well-audited functions and expose a safe API to callers.
