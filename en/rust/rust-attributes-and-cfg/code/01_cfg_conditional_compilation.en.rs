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

// ! **1. Conditional compilation with #[cfg]**
// ! - The `#[cfg(...)]` attribute strips out code that does not match the condition during compilation.
// ! - Supports logical combinators `any(...)`, `all(...)`, and `not(...)`.

// ---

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

// ! **2. The cfg!(...) macro**
// ! - The `cfg!(...)` macro keeps all code compiled, evaluating to `true` or `false`.
// ! - Lets you branch logic inside regular `if` expressions.
